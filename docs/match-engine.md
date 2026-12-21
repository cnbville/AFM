# How the match engine works

Section 3, built 2026-10-13/14. The design is `docs/design/match-engine.md`; this page says what the code does today, what is calibrated, and what is still off. Code: `crates/afm-engine/src/game/`.

## The pieces

| File | What it does |
|---|---|
| `sim.rs` | The tracked play. 22 agents, ten updates a second. Movement is physics (sprint curve, braking, cutting), players react to what they can see, blocks are running battles, tackles play out step by step. |
| `scrimmage.rs` | One snap: alignment, assignments, QB reads, routes, coverage, run fits, the throw and the catch. |
| `kicking.rs` | Kickoffs, punts, field goals, extra points. Ball flight from leg, wind, cold and altitude; returns are full tracked plays. |
| `playbook.rs` | Personnel, formations, routes, pass and run concepts, fronts, coverages, pressures. |
| `calling.rs` | Coordinators call plays from real situational rates (nflverse), bent by scheme, aggressiveness and in-game learning. Fourth downs and the clock are coaching skill. |
| `flow.rs` | The game: downs, clock, scoring, penalties, overtime, substitutions, fatigue, injuries, momentum. Every game replays from its seed. |
| `rules.rs` | Real rules per level (quarter length, kickoff rules, overtime). Only rules differ by level; the quality of play comes from the players. |
| `stats.rs` | The play log and every stat computed from it: classic, advanced (EPA, CPOE, pressure and win rates, separation, YAC), grades, and the high school "as reported" view. |
| `tables.rs` | Real NFL expected points, pass rates, fourth-down go rates and win probability (2021-25). |
| `roster.rs`, `synthetic.rs` | Game-day players from the player model, staff and schemes; synthetic teams for the checks. |

## How a pass play works (short version)

1. Both sides line up from the call. Each defender knows his job (zone spot, man, rush, run fit).
2. The QB drops (set time by drop depth) and reads his progressions. For each receiver he plays the route forward with that receiver's own speed, acceleration and cutting, then asks how much room the nearest defender will have when the ball gets there. He throws when that window beats his threshold (caution, fatigue and panic move it).
3. The throw has an error from accuracy, distance, pressure, throwing on the move, wind and his consistency.
4. At the catch point: tipped balls in the lane, contested catches, interceptions, drops, pass interference. Then the run after the catch.

## Kickers, punters and long snappers (fix list topic 1, 2026-10-15)

Code: `roster.rs` (`depth_chart`) and `flow.rs` (`fg_kicker`, `punter`, `kickoff_kicker`).
- **Two kicking jobs, two kickers.** The field goal and extra point kicker is the first K on the depth chart. The kickoff goes to the strongest leg (kick power) among the kickers, so a team with a big-legged backup uses him on kickoffs (1.8).
- **One leg for both jobs.** The kicking jobs go to the kickers and punters a team carries. A kicker kicks and a punter punts; the other one is only the backup leg at that job. A team with only a kicker has him punt, and a team with only a punter has him kick, rated at each job from the same leg (1.9). Only a team with neither asks the best leg on the roster, so position players no longer kick field goals (in the first check run, 38% of FBS field goal tries were by position players). The old flat fallbacks (a 20-point kicker, a 30-yard punt) are gone.
- **The long snapper** is a position (1.7). His rating at the job is his hidden snapping trait (75%, five points a step) plus blocking and covering (25%). He snaps on punts, field goals and extra points, and plays nowhere else. A team with no listed snapper uses its best snapper who is not the starting QB, K or P, as before.
- **The holder** is the punter, unless the punter is the one kicking or snapping; otherwise the backup QB.
- The game-day chart dresses two at K, P and LS. Synthetic teams above high school carry one long snapper (his own random stream, so the rest of the team is unchanged); high school teams snap with a player from another position.

## Calibration (development only)

The checks compare synthetic-league games to real 2021-25 play-by-play. They never feed back into the game. Run `cargo run --release --bin match_check -- nfl 400` (or `fbs`, `hs`). The automatic version is `crates/afm-tools/tests/match_engine.rs`, with wide bands.

Latest numbers (400 games each, 2026-10-14, after the physics fixes; the figures before them are in brackets):

| Per team game | NFL engine | NFL real | FBS engine | FBS real | HS engine |
|---|---|---|---|---|---|
| Points | 29.2 (27.6) | 22.5 | 29.0 (31.5) | 27.0 | 29.3 (32.0) |
| Completion % | 65.0 (66.2) | 64.5 | 53.7 (56.7) | 60.6 | 45.0 (47.2) |
| Yards per attempt | 8.2 (7.4) | 7.05 | 7.25 (7.3) | 7.3 | 5.9 (6.1) |
| Yards per carry | 3.75 (3.9) | 4.5 | 4.9 (5.1) | 5.1 | 5.6 (6.0) |
| Third-down conversion | 40.5% (39.7) | 39.8% | 37.9% (37.1) | 40.3% | 37.2% (33.3) |
| Sack rate | 4.3% (4.1) | 6.8% | 3.8% (2.3) | 6.1% | 4.7% (2.8) |
| Interception rate | 2.3% (1.5) | 2.3% | 2.0% (1.4) | 2.6% | 2.0% (1.3) |
| Time to throw | 2.57 s | 2.71 s | 2.74 s | | 2.96 s |
| Plays | 68 (70) | 62 | 74 (76) | 67 | 79 (83) |

There is no high school play-by-play dataset yet, so the HS column has no real figure next to it.

### Known gaps (trial candidates, not fixed on purpose)
- **Points and plays run high** at every level. NFL teams pass too often (66% against 58%), and college teams pass like the NFL (64% against 50%) because calling starts from NFL tables at every level.
- **Sacks and interceptions are low** at every level.
- **NFL runs are short** (3.9 against 4.5): too many runs for no gain, too few of 10-19 yards, a few too many of 40+.
- **Red zone**: 65% touchdowns against 56%. Slants and smash near the goal line score too often against man coverage.
- **Deep throws** are a bit rare at the NFL level (9% of throws travel 20+ yards against 11.5%).
- **Kickoffs**: NFL returns average 18 against 26.5. College and high school returns average about 10, because the synthetic kickers there are weak and their kicks land short. The real kickoff data predates the NFL's 2025 rule.
- **High school plays** (83 a team) are far above real high school games (12-minute quarters).
- **FBS completion** is about 7 points under the real figure (it was 4 before the physics fixes made the quarterback count; high school fell from 47% to 45% the same way). The lower levels' receivers and coverage are as far behind as their quarterbacks, so the fix is likely in the catch and coverage, not the throw.
- **Wide runs are stuffed half as often as real** at the NFL level: 11.6% of the backs' wide runs go for no gain or a loss on the test rosters and 8.0% on world seed 1's clubs (real 23.2%), and few reach the sideline (1-4 yard wide runs 0.1% out of bounds, real 12.8%), so wide runs gain 5.6 to 6.4 yards a carry (real 4.72). The long runs themselves are at real since lane SF9b (2026-11-21: backs' 10+ 10.6% of carries, 20+ 2.26%, real 10.4% and 2.26%; 3.6% of carries gained 10+ when this list was written), in "The open-field tackle" below.
- **Returns fell** with the physics fixes: NFL punt returns average 7.3 (9.5 real, 8.7 before), kickoffs 16.7 (18.2 before). Starters no longer return kicks, so the returners are backups (a Claude pick, proposed, not confirmed; returns are on Raichel's open list).
- **Passing yards run high** at the NFL level (8.2 a throw against 7.05, 11.6% explosive against 8.8%): coordinators who know what beats what pick good passes, and the coverage doesn't yet take everything back.

## Choices Claude made (proposed, not confirmed)

These are calibration picks inside the confirmed design. Raichel has not signed them off.
- **Sprint model**: speed builds as 1 - e^(-t/tau), tau 0.55-1.0 seconds from acceleration and weight; top speed comes from the 40 time, so 40 times and 10-yard splits match the combine.
- **Below the pro range, gaps narrow**: under 60, each point of acceleration or agility counts less, so a high school athlete still moves like an athlete. Above 60 every point counts fully.
- **Throw error** grows gently as accuracy falls (about 10% wider per 20 points).
- **The QB knows his receivers**: he leads a receiver by how that receiver really runs the route.
- **The ball carrier runs at 95% of top speed** while he reads blocks.
- **Blocks in space can whiff** (about 22% base, less for better blockers, more against fast defenders).
- **Tempo**: about 37.5 seconds between snaps (33 for Air Raid and spread teams).
- **Fourth-down success** falls with distance (70% on 4th and 1, about 12% at long distance), checked against nflverse.
- **Screens**: linemen release after 0.9 seconds; defenders can "smell" a screen with play recognition.
- **Kick coverage**: the widest man on each side keeps contain.
- **Goal-line coverage**: zones and alignment compress toward the end line.
- **Long snapper rating**: 75% the snapping trait at five points a step, 25% blocking and coverage. The holder rule (punter first, then QB2). Two dressed at K, P and LS (fix list topic 1).

## Physics fixes (2026-10-14)

Built from `docs/design/engine-physics-fixes.md` after world trial 3 showed that quarterbacks and the lines barely mattered, depth counted more than starters, a running back swung games alone and play callers changed nothing. Measured with `cargo run --release --bin dynasty_check -- value [games] [seed]` (a team plays itself with one position's starters raised 10 points everywhere; `AFM_LEVEL=nfl|hs`, `AFM_ONLY=QB,coach` narrows it) and `AFM_SNAPS=1 match_check`. Real anchors: `data/real-world/position_value.json`.

### 1. QB play drives passing
- **Throw error** now grows about 2% per accuracy point through the pro range (it was 0.5%). Below 68 the gap narrows to a quarter (the `pro()` knee), because the receivers and coverage a college or high school quarterback plays with are as far behind as he is. Proposed, not confirmed.
- **Decisions**: the noise on reading a window is 1.6 minus 0.017 per point of football mind (0.6 awareness, 0.4 vision), so a sharp quarterback finds the open man and a dull one throws into coverage. Panic under pressure scales with poise, clamped so a cool passer barely feels it.
- **Getting it off**: the throwing motion takes 0.22-0.5 s by release quality. A free rusher who will arrive before the ball is out stops the throw; he has to escape, eat it or get it away. Seeing a man open and letting it go takes a beat that shrinks with football mind (anticipation).
- **The internal clock**: even in a clean pocket a quarterback gets the ball out by a little over three seconds (3.3 s, sooner for a quick mind, later for a slow one, a beat more on a shot play). Past it he takes the checkdown in front of him, a beat later forces it to whoever is least covered, and throws it away only when nobody is there or he is outside the pocket. This came out of the build: with the clock missing, four verticals against single-high man was a free 25-yard throw at five seconds, because the receivers' scramble drill began on a timer and the man defenders overran them. The drill now needs a real breakdown (the quarterback out of the pocket, or 4.6 s). Time to throw now rises from the NFL (2.57 s) to college (2.74) to high school (2.96), as in real life. Proposed, not confirmed.
- **Deep balls need the arm**: a weak arm puts more air under a 25+ yard throw, so the error grows.
- **Coverage tightened** so the quarterback's edge is a real edge: deep zone cushions shrank (1.5 yards plus 0.4 per yard per second of the receiver's speed, was 2.5 plus 1.1), and an open receiver can come back or lay out for a loose ball (0.4 yard of extra reach per yard of separation, up to 4). A beaten man defender who sees the back blocking comes up for the run.

### 2. Line play decides runs and pressure
- Run blocks: the defender's edge counts 0.05 per rating point (was 0.032), the first contact is rated for the blocker (-0.3) and the drift noise is lower (0.6, was 0.75), so the better man wins more often and sooner. A won run block is sustained: the blocker stays on his man, who is only put on the ground now and then (0.25 a half-second), instead of being released every time. A defender fights off a block only when he has leverage on it (edge above 0.3).
- Pass blocks wear the rusher more than the blocker (1.0 against 0.5 work a second).

### 3. Depth and rotation
- Fatigue is real now: energy drains six times faster (0.041 a play per unit of work), running costs 0.35 of the old work, and taking hits wears the runner (30 work a second in a tackle fight). Starting defensive linemen come out below 0.84 energy, backs below 0.86. Snap shares sit in the real bands: defensive tackles about 73%, edges about 82%, the lead back about 65% of carries, linemen and corners stay in.
- Backups are worth less than starters because the depth chart lists a player's own position first and a cross-listed man gives up 4 rating points for the spot he doesn't know (`CROSS_LIST`).

### 4. The RB bug
- Tackling in space: a free defender in the open field reaches 2.2 yards (1.6 among bodies and on returns), the tackle logit uses (evade - tackle)/50 (was /30) and a dive counts double, so a back doesn't shed every open-field tackler. Acceleration counts 0.035 a point (was 0.045) and agility 0.011 (was 0.014) above 60. Strength and elusiveness count half as much in a tackle fight, and breaking a tackle uses (back - tackler)/60 (was /35).
- Starters at running back, receiver and corner no longer return kicks when the team has two backups to do it (proposed, not confirmed). This is where the running back's hidden value was: the lead back was also the returner.

### 5. Coaching through the battles
- No flat bonus. Coordinators call from a table of what really beats what: every pass and run concept against every look, played on the engine between two average NFL teams (`crates/afm-engine/data/call_values.csv`, rebuilt with `cargo run --release --bin call_values -- 400`). The offensive coordinator weighs each concept by its expected gain against the coverages he expects, exp(0.2 × sharpness × (value − mean)), where sharpness is (skill + adaptation)/40; a poor caller barely uses it and falls back on the league's habits. The defensive coordinator does the mirror: he leans away from the coverages the passes he has seen beat.
- Game prep: each staff studies the other's film before kickoff, as if it had seen 20 × skill/20 snaps of the opponent's coverage mix and blitz rate (offense) and pass lean (defense). In-game memory then adds what it sees.
- The call still wins or loses on the field: the table only says what the geometry has already decided. Play callers 18 against 4 with the same players: 62% wins, +4.4 points a game (was +0.0 before; Claude proposes a real band of 2-5 points, not confirmed).

### The measured position values
See the table below (points of margin per rating point per starter, FBS, 1000 games, same seed; real bands are Claude's reading of draft and contract value).

| Position | Per rating point per starter | Share of QB | Band (proposed) | Before the fixes |
|---|---|---|---|---|
| QB | 0.554 | 1.00 | 1.00 | about 0.02 (last) |
| OT | 0.072 | 0.13 | 0.15-0.30 | |
| IOL | 0.098 | 0.18 | 0.08-0.18 | |
| WR | 0.243 | 0.44 | 0.15-0.30 | |
| TE | 0.215 | 0.39 | 0.07-0.18 | |
| RB | 0.412 | 0.74 | 0.05-0.15 | about -0.75 to +0.68 a game, one back |
| EDGE | 0.332 | 0.60 | 0.15-0.30 | |
| DT | 0.227 | 0.41 | 0.10-0.25 | |
| LB | 0.230 | 0.42 | 0.05-0.15 | |
| CB | 0.205 | 0.37 | 0.12-0.25 | |
| S | 0.249 | 0.45 | 0.08-0.18 | |

What this says, and why:
- **The quarterback is first by a clear gap** (1.3 times the next man, 1.7 times the pass rush). Before the fixes he was last. Met.
- **The lines are not near the top.** Tackles sit just under their band, interior linemen inside it. Line play now decides the blocks (a won block is sustained, the better man wins sooner), but five linemen share one unit of outcome, so each one's ten points move the game less than one skill player's. Not met for the tackles; Raichel's call whether the band or the engine is wrong.
- **The running back and tight end are not near the bottom.** A back raised ten points everywhere is a faster, quicker, stronger athlete every carry and every catch, and the engine pays him for it even with the open-field tackle fixed and starters off returns (which took him from 0.58 to about 0.4). The real band comes from contracts and the draft, which price how easy a back is to replace, not what ten rating points do on the field. The two are not the same question; Claude's reading, proposed, not confirmed. Linebackers and safeties sit above their bands for the same reason: they tackle on every run.
- **Backups are worth less than starters**: a cross-listed man gives up 4 points at a spot he doesn't know, and the depth chart lists each position's own players first, so a strong second string no longer beats a strong first string (trial 3's rotation finding).
- At the NFL level (600 games) the order changes: QB 0.35, EDGE 0.32, RB 0.29, CB 0.24, LB 0.22, S 0.18, TE 0.16, OT 0.14, WR 0.12, DT 0.08, IOL 0.03. The quarterback's lead is thin there because NFL coverage and pass rush are closer to him, and the pass rush is worth almost as much. Proposed reading, not confirmed.

### Depth and box count (NFL, 200 games)
- Starters' snap shares, all inside the real bands: RB 0.66 (0.55-0.70), WR 0.78 (0.75-0.90), TE 0.79 (0.70-0.85), OT 0.99, IOL 0.97, EDGE 0.82 (0.65-0.85), DT 0.73 (0.55-0.75), LB 0.91 (0.80-0.98), CB 0.99, S 0.96. The lead back takes 0.68 of the carries, a touch over the band (0.55-0.65).
- Runs into a stacked box lose on the numbers, whoever called them: 3.9 yards a carry against 6 or fewer in the box, 3.8 against 7, 2.3 against 8 or more (real 4.73, 4.22, 3.40). The stacked box costs more than in real life (a third against a quarter), part of the short-run gap above.


## Garbage time (dynasty item 3, 2026-10-15)
Raichel's yes on trial 4 topic 2 ("go ahead an execute", 2026-10-15). Code: `game/garbage.rs`, with the hooks in `game/flow.rs` and `game/calling.rs`. Every number below is fitted to real play-by-play and is proposed, not confirmed. Real targets: `data/real-world/garbage_time.json` (FBS vs FBS 2022-24, NFL 2018-25; scripts in `data/real-world/scripts/`). Check: `cargo run --release --bin garbage_check -- fbs|nfl|hs [games]`.

How it works:
- **The read.** At each new drive and each new quarter (from the 3rd quarter; the 2nd in high school) the head coach reads the comeback chance: z = lead / (10 × √(time left / game length) + 3.25), fitted to the real NFL win-probability table. His game management sets how far off his read is in this game (sd 0.03 × (21 − gm)) and at each look (sd 0.015 × (21 − gm)).
- **Who comes out, in steps.** Step 1: the quarterback, lead back, three receivers, two linebackers, three corners and two safeties. Step 2: the rest of the first team. Step 3: the second string. Kickers, punters and the snapper stay. The lead back already sits a little before step 1 (real: his share of 4th-quarter carries falls by a third up 21-27 while the quarterback still plays). College steps sit at z 4.3, 4.8 and 5.7; the NFL at 4.4 and 5.4 and never pulls the second string; high school at 3.4, 3.9 and 4.7. A coach puts his starters back only when the game is clearly alive again (0.8 z below the step).
- **Who he is.** A new hidden coach trait, sportsmanship (1-20, mean 10, sd 3.5). Each point below 10 moves his steps 0.15 z later when ahead. A late-season contender (one loss or fewer) reads as 2 points lower; facing the program that fired him, 4 lower.
- **The leader plays to end it.** From z 1.2 to 2.4 (NFL 1.4 to 2.8) his "ease" grows from 0 to 1: the pass rate moves toward 22% (twice that on 3rd and long, half on short yardage), fewer deep shots, the full play clock, no hurry-up, no timeouts, no two-point tries or onside kicks, punts instead of going for it in his own half. With his backups in, a field-goal try becomes a 4th-down try 55% of the time (25% in the NFL), more for a good sport. His defense plays two-high, blitzes less and drops Cover 0.
- **The beaten team.** It stops trying to win before it pulls anyone: from z 3.4 (NFL 5.2, high school 3.0) it runs more, takes its time, stops calling timeouts, goes for it in field-goal range 70% of the time (three points change nothing) and stops the late must-score gambles. In 45% of games (NFL 60%, high school 35%) its coach plays it out with his starters whatever the score; otherwise he pulls them like a leader, give or take 0.8 z. Fighting for his job adds 0.8 z, one or two wins short of a bowl 0.5.
- **Snaps are game experience.** The world counts every player's offensive and defensive snaps from the engine. Experience in the engine is his career college snaps in units of a starter's season (750 snaps), not his seasons on the roster, so a backup's garbage-time snaps add up slowly. Player pages show snaps per season.
- **Why lines.** Each pull is logged in plain words, e.g. "Q4 2:19: T5 pulls the rest of his first team ahead by 27, as he reads it a comeback is about 1 in 2,800,000."

Results (FBS, 3000 games between 48 synthetic teams, engine | real):

| After 3 quarters | QB1 plays in the 4th, leader | QB1, trailer | Leader Q4 pass | Leader Q4 points | Trailer Q4 points | Trailer secs/play |
|---|---|---|---|---|---|---|
| 21-27 | 0.91 / 0.90 | 0.92 / 0.85 | 0.25 / 0.26 | 6.8 / 6.9 | 5.2 / 5.7 | 25.3 / 23.6 |
| 28-34 | 0.70 / 0.68 | 0.71 / 0.73 | | | | |
| 35-41 | 0.33 / 0.37 | 0.63 / 0.65 | | | | |
| 42+ | 0.07 / 0.13 | 0.41 / 0.52 | | | | |
| 28+ | 0.44 / 0.48 | 0.61 / 0.66 | 0.23 / 0.28 | 7.5 / 6.7 | 5.1 / 4.7 | 27.7 / 27.7 |

Where the build differs from the approved wording, because the real data says so (proposed, not confirmed):
- The leader's pass rate in a rout stays about 0.23-0.27, not "almost never throws": real FBS leaders up 28+ pass 28% in the 4th quarter.
- The skill players come out with the quarterback or before him (the lead back first), not after him: that is the real order.
- With his backups in, a leader in field-goal range usually goes for it instead of kicking (real FBS up 28+: 61% go).
- Deep shots fall by up to 30%, not to none; the big change is the run rate. Claude's reading, not measured against real air yards yet.
- The trailer's coach often keeps his starters in a lost game (real FBS: the quarterback plays the 4th quarter in 52% of games down 42+), but stops trying to win well before that.

Known gaps, outside item 3: close-game pass rate is high at both levels (FBS 0.50 against 0.39 for the leader), the lead back takes too many carries in every bucket (FBS close games 0.58 against 0.42), and long field-goal tries from midfield are about three times real (college calling, dynasty item 6, and kickers, fix list topic 1). NFL trailers down 21-27 score 8.3 points in the 4th quarter (real 5.7). The NFL and high school are not on the engine in the world yet. High school has no real target; it pulls earliest by design.

Open single questions for Raichel: (a) should snaps also drive development (today development uses the depth chart role); (b) the real four-game redshirt rule, so a redshirt's garbage-time snaps don't cost him his year; (c) rivals, senior day and award candidates wait for the calendar, walk-ons and awards.

## Deep passing and scheme balance (dynasty items 1-2, 2026-10-15)
Raichel's yes on trial 4 topics 1 and 2. Every number below is proposed, not confirmed. Real targets: nflverse play-by-play and participation, 2023-24 (35,841 throws): air yards by route GO 25.2 (time to throw 2.69 s), POST 20.7, CORNER 19.4, IN/DIG 12.4, DEEP OUT 12.9, QUICK OUT 2.7; 20+ yard throws average 29.2 air yards, 35% complete. Route shares from `data/real-world/engine_targets.json`.

What was wrong: at the same time to throw, the engine's go balls were caught 12 yards deeper than real ones, 20+ yard throws were 19% of attempts (real 11.5%), some "throws" went 60-90 yards, and the quick out barely existed (1% of targets, real 17%).

What changed (`game/scrimmage.rs`, `game/playbook.rs`, `game/calling.rs`):
- **Defenders keep moving while they react.** When the QB judges a window, a defender already running with the route loses no ground during his reaction time. Deep safeties carrying a vertical now close the window they really close.
- **No throws past his arm.** A spot farther than 25 + 0.45 × throw power yards is never open to him.
- **The post breaks at 45 degrees** (was 25 yards deep for 12 across).
- **Routes are run under control**: 88% of top speed until the ball is thrown, then full speed to it.
- **A deep ball needs less room**: the QB's need for an open window drops 0.05 yards per yard past 12 (at most 1.2). An incompletion deep costs a down; a catch is worth a chunk. Real QBs throw 50-50 balls deep far more than underneath.
- **The receiver reads a long ball late.** On a throw longer than 0.6 s in the air he keeps running his route for 55% of the extra flight time (less with good hands and awareness), then adjusts. Before, he knew the landing spot at once and could run under any miss.
- **Speed outs**: a new quick-game concept (outside receivers out at four yards, the slot sitting over the ball).
- **Screens are called more**: about 9% of real NFL dropbacks are screens, whatever their average gain; the base weight for screen calls went from 0.9 to 2.25 (0.6 to 1.5 on long yardage).
- `call_values.csv` rebuilt.

Results (400 games each, engine | real NFL):

| | Before | After | Real |
|---|---|---|---|
| NFL points per team game | 30.3 | 26.9 | 22.5 |
| NFL yards per attempt | 8.09 | 7.68 | 7.05 |
| NFL 20+ yard share | 0.190 | 0.112 | 0.115 |
| NFL 20+ completion | 0.43 | 0.50 | 0.36 |
| Go route air yards | 41.9 | about 32 | 25.2 |
| Post air yards | 42.3 | about 31 | 20.7 |
| FBS points | 29.0 | 25.2 | about 28 (real FBS) |
| FBS yards per attempt | 7.09 | 6.34 | 7.29 (real FBS) |
| FBS completion | 0.542 | 0.569 | 0.606 (real FBS) |

Scheme balance (FBS, each scheme against every scheme on the other side, `AFM_MIX=1 dynasty_check schemes`, two seeds, margin against West Coast or Cover 2; noise about ±0.4; measured before the call-values rebuild):

| | Before (against the base only) | After |
|---|---|---|
| Air raid | +2.44 | -0.35 |
| Wide zone | +1.16 | +0.65 |
| Power gap | +0.37 | -0.2 |
| Spread option | +1.09 | -1.5 |
| Cover 3 | -0.59 | -0.4 |
| Quarters | -0.47 | -0.9 |
| Man pressure | +0.93 | +0.1 |

Position values (FBS, 2000 games, +10 on every attribute of a position's starters; lineup point = sum over all 22 starters):

| Position | Per rating point per starter | Share of QB |
|---|---|---|
| QB | 0.507 | 1.00 |
| OT | 0.073 | 0.14 |
| IOL | 0.049 | 0.10 |
| WR | 0.129 | 0.25 |
| TE | 0.268 | 0.53 |
| RB | 0.403 | 0.79 |
| EDGE | 0.214 | 0.42 |
| DT | 0.128 | 0.25 |
| LB | 0.223 | 0.44 |
| CB | 0.147 | 0.29 |
| S | 0.160 | 0.32 |

A lineup point is now worth 3.6 points of margin (was 4.8; target about 2.4). The QB is unchanged. Real per-player spreads (nflverse 2021-25) put a back at 0.27 of the QB and a receiver at 0.30, so the back is still about three times too valuable. Split by attribute (+10 on just these): speed and acceleration 1.5 points, strength and carrying 1.0, vision and awareness 1.0, agility and elusiveness 0.6, catching and route running 0.5, pass blocking 0.5.

Still open, measured after these changes:
- The back, tight end and linebacker sit well above their real spreads (see above).
- Wide zone and spread option: outside zone gains about 0.8 yards a carry more than inside zone and zone read (play_trace, FBS, three coverages), and spread option has no outside zone in its run mix. Cover 3 stops inside zone hard (2.6 yards).
- FBS short passes are completed too rarely (engine screens about 67-82%, real NFL screens 87%), so FBS scores below real now that deep balls no longer overpay. Real FBS completion 60.6%, engine 56.9%.
- Deep balls in the NFL still land about 7-10 yards deeper than real and are completed 50% of the time (real 36%).
- Flats and checkdowns are 32% of NFL targets (real flat and swing 9.6%, quick out 17%, screen 10%), with sacks (4.0%, real 6.8%) and throwaways too rare. Sacks are trial 4 topic 9, not approved yet.

## Build 7 engine work (2026-10-17)

- **Passing (dynasty RB value, passing side).** The ball leaves at the end of the throwing motion; the QB clock runs 0.3 s longer; roughing the passer, unnecessary roughness and face masks at a real 6 fouls a team game; beaten blockers drag the QB down; man coverage reacts a tenth sooner and misses more with depth; a catch past the end line is incomplete; kickoffs with wall and man blocking.
- **Coverage shells.** Press corners in Cover 0, 1 and 2-man; Cover 2 and Tampa 2 corners squat at 5 yards, others play off at 6.5. Flat defenders sit outside the numbers, so a hitch by the outside receiver is not undercut. Underneath zone defenders read the route late by their play recognition (0.1-0.6 s).
- **Home field (trial 4 topic 3).** Crowd noise from the stadium, night games, rivalries and stakes; the road offense works on a silent count, misses checks and false-starts at the real road ratio; travel, time zones, the body clock and altitude (`data/real-world/college_altitude.csv`) tire the visitors; warm-climate teams handle cold worse. FBS home margin 2.5 points (real 2.4); NFL 0.9 (real 2.1, finding). Minor bug 143 (2026-10-30): over 6,000 `match_check` games a level the edge had drifted to 0.8 NFL and 1.2 FBS points; a louder snap count (36), more missed calls at the line (0.06) and road receivers leaving late on the silent count (`SILENT_RELEASE`) give 2.2 and 2.5, mostly through the road passing game, as in real games (proposed, not confirmed). Minor bug 135 (the same night) gave every receiver a release off the line, which cut the NFL edge to 1.5; a road receiver now stands at the line on the silent count before his release, 0.38 s at full noise, for 2.3 NFL points (se 0.21) and 2.8 FBS (se 0.25) over 6,000 games with test staffs like the world's (below, "Throw depth and passing volume").
- **College calling (trial 4 topic 5).** Pass rate and fourth-down tables from real FBS play-by-play (cfbfastR 2023-24, `data/real-world/scripts/college_situations.py`).
- **S8-S10.** Each DC's own nickel habit; one-gap and two-gap fronts fit runs and the rush differently; no-huddle snaps stop the defense substituting, and breath comes back with time between snaps.
- **Position spots (fix list topic 3).** The engine plays each man at his listed spot: tackles by side, guards and center, nose and three-technique, middle and outside linebackers, nickel, free and strong safety, fullback (`flow.rs` `lineup`, `spots.rs`). A man at a spot he has never been listed at plays below his rating there; a man from another position group is an emergency (`PlayRecord.emergency`). High school players still go both ways.

Measured after steps 2-4 (`match_check`, 600 games): FBS 28.8 points (real FBS 27.0), completion 61.1% (real 60.6%), 7.0 yards an attempt (real 7.3), games within 8 points 38% (NFL real 54%); NFL 32.0 points (real 22.5), completion 69% (real 64.5%).

- **Plays and tactics (step 5).** Sets, motion, fronts with techniques, stunts, fire zones, robber and match coverages, RPOs, the option pitch, missed run fits; motion and disguise before the snap; knowledge per concept family and line chemistry; film, the matchup plan, tendencies and self-scouting; four calling skills; the play designer (`game/designer.rs`). The checklist is `docs/design/build7-checklist.md`, step 5.
- **The install (calendar T6.2).** `GameTeam::plan()`: the share of the book installed this week, from the coordinator's install (what his players absorb, `roster::absorb`) times the week (`roster::prep_week`: a Thursday game 0.65, a normal week 1.0, a bye 1.15). A smaller plan calls fewer concepts; calls past the install add busts (`Tactics.load`).
- **Calibration (step 5j, each proposed, not confirmed).** Kickoffs: the kicker kicks from between the hashes and trails, the safeties stay behind the wave (return touchdowns 0.11 → 0.02 a team game, real 0.012). Tackling in space: one open-field lunge of 2.5 yards (`sim::OPEN_REACH`; 2.0 on scrimmage plays since minor bug 162, `SCRIMMAGE_REACH`, below). Drops: quick 1.25 s, reads a tenth after the top of the drop (throws under 1.6 s 21% → 6%, real 10%). Quick game is one picture: the QB keys the flat defender and throws the open one of the first two routes (stick against Cover 3: 48% → 87% complete). Man coverage lags 0.12 s at the break.

Measured after step 5 (`match_check`, 400 games each):

| Per team game | NFL engine | NFL real | FBS engine | FBS real | HS engine |
|---|---|---|---|---|---|
| Points | 30.0 | 22.5 | 24.3 | 27.0 | 21.6 |
| Completion % | 65.8 | 64.5 | 57.1 | 60.6 | 49.2 |
| Yards per attempt | 7.7 | 7.05 | 6.5 | 7.3 | 4.5 |
| Yards per carry | 4.4 | 4.5 | 5.0 | 5.1 | 5.7 |
| Third-down conversion | 43.2% | 39.8% | 38.6% | 40.3% | 35.4% |
| Sack rate | 6.1% | 6.8% | 7.8% | 6.1% | 16.9% |
| Time to throw | 2.56 s | 2.71 s | 2.75 s | | 2.99 s |

Trial 7 findings from these: the engine scores more in the NFL than in FBS, the reverse of real football (the offense gains more from better players than the defense does); NFL red zone completion 63% (real 53%); yards after the catch 3.8 (real 5.2); targets to tight ends 13% and backs 12% (real 22% and 18%); flats 17% of targets (real 9%); runs of 10-19 yards too rare; Cover 4 and Cover 6 leave the flat too open (stick gains 15 yards a play against them on the engine); high school sacks 17% of dropbacks.

## The 67 attributes and the retune (2026-10-18)

Raichel agreed to 67 visible and 5 hidden attributes and a retune for trial 7 findings 1 (NFL scoring) and 2 (college stat lines). What each attribute drives is in `docs/design/attributes.md`. The retune, each proposed, not confirmed:
- **Synthetic NFL rosters look like the world's.** Each NFL position is shifted by where the world's starters sat in trial 7 (offensive line and corners high, linebackers low; `synthetic.rs`, `nfl_offset`). Inferred, not measured on a world with the new list.
- **Placement.** Each accuracy point is worth 0.5% less miss (was 1.7%). Footwork, release and anticipation are read at half their first size: NFL quarterbacks rate far above 60 in all three and threw in 2.41 s.
- **Back committees.** The more worn a starter is, the bigger the drop a coach accepts to spell him (`flow.rs`, `pick`). It used to be a flat 9 points, so a star back took nine of ten carries. The lead back now takes about 65% of the backs' carries in an NFL game (real 70%, and 59% over a season with the games he misses) and 53% in FBS; a star 15 points better about 82% (real stars about 80-85%).
- **Holding** reads the blocker against the man in front of him. Read on its own, it ran 0.7 a team game in the NFL and 2.6 in high school (real about 1.3 at each).
- **Fumbles** read the hitter's strength and tackling against the carrier's ball security. Read on their own, NFL carriers almost never fumbled (0.27 lost a team game).
- **Trait norms.** The NFL norm is 67 (was 64), measured on the shifted rosters.

Measured with `match_check`, 400 games each:

| Per team game | NFL engine | NFL real | FBS engine | FBS real | HS engine |
|---|---|---|---|---|---|
| Points | 26.5 | 22.5 | 23.9 | 27.0 | 23.0 |
| Completion % | 63.8 | 64.5 | 59.4 | 60.6 | 51.5 |
| Yards per attempt | 7.0 | 7.05 | 6.6 | 7.3 | 4.9 |
| Yards per carry | 4.1 | 4.5 | 4.9 | 5.1 | 5.8 |
| Third-down conversion | 41.1% | 39.8% | 37.9% | 40.3% | 36.9% |
| Sack rate | 4.9% | 6.8% | 8.1% | 6.1% | 15.6% |
| Time to throw | 2.58 s | 2.71 s | 2.77 s | | 3.01 s |
| Penalties | 5.0 | 6.0 | 6.1 | | 6.7 |
| Fumbles lost | 0.44 | 0.45 | 0.43 | | 0.37 |
| Lead back's share of the backs' carries | 65% | 70% | 53% | | 55% |

On main the same check gave NFL 30.0 points, 65.8% and 7.7 a throw on balanced rosters. With the NFL rosters left balanced the engine now gives about 25.7.

**Not reached: NFL points 20-25.** Passing per throw is at real, but the engine still scores 4 points over real. The yards come in the wrong shape: throws of 10-19 yards complete 59% (real 54.5%) and 20+ 41% (real 36%), yards after the catch are 3.5 (real 5.2), explosive runs are 4% of carries (real 11.6%), and red zone passes complete 62% (real 53%). The offense moves the chains steadily and rarely needs a big play. Tested and not kept: a miss that grows faster with distance put NFL scoring at 25.0, but completion fell to 62%, 6.5 a throw, and FBS to 6.2 a throw (real 7.3). Fixing the shape (run after the catch, breakaway runs) is a bigger job than this build. The NFL test band is 20-28 for now, not the agreed 20-25. The next trial measures the world's own NFL, which ran 40 points a team game in 2021-25 in trial 7 (9.2 a throw): most of finding 1 sits in the world's rosters, not in these synthetic ones.

**Finding 2 left for the next trial.** The college stat leaders against the real FBS leaders need a world, so the trial measures them. On the synthetic checks the top man's share of a team's sacks is 0.33 (real about 0.25-0.35). FBS sacks still run high, 3.1 a team game (real 2.0), as on main.

## Player tendencies (2026-10-19)

The design is `docs/design/tendencies.md`. Every player carries 15 tendencies, 1 to 20 (how often he tries something, not how well). The engine reads them through `Sim::tend`: his number, pulled back toward his old habit (`was`) under stress (late and close, playoffs, tired, less with composure), shifted by up to 2.5 on the gamble ones when his team must gamble or protect a lead, and replaced by an instruction's number on the snaps he obeys it. Obedience is decided once a play from a key, not a draw, so asking changes nothing else. `lean` is the number as -1 to +1.

Every effect is linear in the lean, so a league whose players sit at the middle plays as before, and a league at the real spread averages out (an exponential multiplier raised the averages; each was replaced). Where each one acts:

- **Bounces runs:** behind the line on a designed run, how hard he holds the called hole and how much he likes a lateral heading.
- **Contact willingness:** at the sideline with a tackler closing, steps out or turns up; quarterback slides; leg drive in the pile; his share of injuries in a hit; a shy defender sometimes passes on a bigger man.
- **Reaches the ball out:** short of the line to gain or the goal line with a tackler on him, he stretches for it (`Sim::reach`): it gets there if the line is within his arm; 3.5% (more against a strong tackler, less with ball security) it comes loose.
- **Patient or downhill:** the press pace to the line (up to a quarter slower or faster), a downhill back committing a yard behind it, a patient one reading the crease cleaner and stopping his wait when a free defender is within 3 yards.
- **Scrambles:** how readily he leaves the pocket (1 + 1.2 lean on the scramble chance).
- **Gunslinger:** how much room he needs before he throws, more downfield, the deeper man preferred when two are open, forcing it sooner; a checkdown man dumps it off sooner.
- **Holds for the big play:** his clock (up to a second longer), how long he stays on each read, and early on how much more than an open man underneath he wants.
- **Returner risk:** kickoffs in the end zone (his guess of where he will get to against the touchback, a logistic call sharpened by judgment), punts inside the 10, fair catches with coverage close.
- **Rushes upfield or keeps contain:** an edge's rush power (up to 10 rating points), whether he has run past the quarterback's depth so a step-up gets out (`free_near`), how far a contain man shuts his side, how deep he squeezes a run.
- **Times the snap:** his get-off (12 rating points at the ends) and his offside chance, a hard count getting him most.
- **Gets his hands up:** batted balls, at a little rush.
- **Goes for the strip:** fumbles forced in a hit (1 + 1.15 lean), at some missed tackles.
- **Big hit or sure tackle:** missed tackles (scaled straight on the miss chance), force in the hit, roughness flags, injuries both ways.
- **Flies downhill:** a linebacker's or safety's read time and how hard he bites on a play fake.
- **Jumps routes:** when the quarterback commits to a throw near him (`jump_route`), he breaks on it: guessed right, he plays the ball at once with more reach and a real interception chance; wrong, he bit on the fake and finds the ball late. The coach's strictness and trust still decide whether he may.

**Instructions** (`tendencies::Instruction`, ten of them): kneel deeper than N yards, fair catch inside the 10, slide, take shots, protect the ball, high and tight, keep contain, no snap guessing, wrap up, stay home. Each sets its tendency on the snaps he obeys: 0.86 for a typical player, about 0.7 at discipline 3 of 20, more under a strict coach and with trust. AI staffs give them before every game (`GameTeam::give_orders`).

**Plans against habits.** Each staff reads the other side's habits from film (`calling::read_habit`): a hard count against snap guessers, double moves against route jumpers, kicking deep against a returner who brings everything out, more draws against upfield rushers.

### What each one does (measured 2026-10-19)

`cargo run --release --bin tendency_check -- nfl 272 1 all`: 816 NFL games for the spread, then a 17-game season for 32 teams (272 games) per arm, every owner at 4 and then 16 on the same seed. 151 s on 4 threads, about 4 s an arm. The real spreads are NFL regulars 2016-2025 (`data/real-world/tendency_spreads.json`).

| Tendency | Tied stat | At 4 | At 16 | Real p5-p95 | Cost at 16 |
|---|---|---|---|---|---|
| Bounces runs | carries outside the tackles | 28.6% | 62.3% | 8.8-34.5% | stuffed 19.9 to 21.7% |
| Contact willingness | QB scrambles ending in a slide | 62% | 17% | none | injuries 0.31 to 0.52 a team game |
| Reaches the ball out | reaches a team game | 0.00 | 2.17 (42% get there) | none | 0.08 fumbles a team game |
| Patient or downhill | RB time to the line | 1.83 s | 2.15 s | 2.54-3.00 s | stuffed 16 to 26%, 5.50 to 5.68 a carry |
| Scrambles | scramble rate | 2.3% | 9.9% | 0.6-9.0% | scramble yards 5 to 27 a game |
| Gunslinger | tight-window throws | 13.1% | 16.4% | 11.4-21.2% | air yards 9.6 to 11.6; INT 2.2 to 3.1% |
| Holds for the big play | time to throw | 2.41 s | 2.74 s | 2.49-3.04 s | sacks 4.2 to 5.9%; 20+ completions 8.8 to 10.5% |
| Returner risk (FBS rules) | end-zone kicks brought out | 3.5% | 42% | 6.5-36% | start 25.0 to 23.3 |
| Returner risk | punt fair-catch rate | 56% | 18% | 23-56% | fielded inside the 10, 3 to 12% |
| Rushes upfield | scramble yards allowed | 18.7 | 20.1 | none | rush wins 0.15 to 0.32 a dropback, sacks flat |
| Times the snap | DL offside per 17 games | 0.20 | 3.61 | 0-4.25 | pressure flat |
| Gets his hands up | batted passes per DL per 17 | 0.33 | 2.02 | 0-4 | sacks 5.3 to 4.8% |
| Goes for the strip | forced fumbles per 100 tackles | 0.44 | 2.02 | 0-4.65 | missed tackles 8.7 to 11.5% |
| Big hit or sure tackle | missed tackle rate | 6.1% | 13.7% | 2.3-16.2% | roughness 0.31 to 0.62, injuries 0.32 to 0.51 |
| Flies downhill | LB and S tackles for loss per 17 | 5.2 | 6.4 | 0-15 | play action 9.6 to 10.4 a throw |
| Jumps routes | CB and S interceptions a target | 4.4% | 5.0% | 0-7.3% | 2.7 jumps a team game, 14% picked when right |

Fit: backs who bounce at 16 against 4 gain 1.10 yards a carry when fast (5.46 to 6.56) and 0.78 when slow (4.73 to 5.51), with speed, burst and elusiveness 12 points apart.

Instructions (the habit at 17, or 4 for "take shots"; free, ordered, ordered at discipline 3): slide 20/63/55% of scrambles; protect the ball INT 3.6/2.5/2.7%; take shots air yards 9.2/11.6/11.2; high and tight reaches 2.36/0.48/0.75 a game; keep contain rush wins 0.33/0.15/0.19; no snap guessing offside 4.16/0.68/2.11 per 17; wrap up missed tackles 15.8/4.5/7.1%; stay home jumps 2.25/0.17/0.72 a game; fair catch inside the 10: fielded 15/2/4%; kneel deeper than 3 (FBS rules) brought out 46/36/39%.

Levels (`match_check` 1600 games, seed 7, against main): NFL 25.6 to 25.5 points a team game, 4.22 to 4.34 a carry; FBS 23.9 to 24.0; high school 23.3 to 23.9. Sacks, interceptions, completions and scrambles stay within noise. NFL punt returns fell from 8.0 to 6.9 yards (risk-takers field more punts with coverage close).

**Not reached.** Two tied stats sit outside the real spread because of the engine, not the tendency: backs run outside about twice as often as real at every setting, and almost never end out of bounds (0.7%, real 4.2%), so contact willingness cannot show at the sideline. Time to the line runs 0.7 s under the real Next Gen number at every setting (the spread, 0.3 s, is two-thirds of real). Route jumping moves interceptions 14%, not the threefold of the real best (much of that is luck), and its cost (big plays allowed) does not show. Rushing upfield doesn't raise sacks: a won pass rush barely moves pressure in this engine (rush power plus or minus 58 points moved pressure under a point), because the beaten blocker squares the rusher up again a tick later. (The trial 8 fixes below deal with the time to the line, the sideline, route jumping and the pass rush.)

## Trial 8 fixes (2026-10-19)

Raichel agreed to every finding of world trial 8 and the five engine bugs the tendencies build reported (`docs/trials/world-trial8.md`). No trial measured these; the numbers below are `match_check` and `tendency_check`. The world side is in `docs/world-model.md`, "Trial 8 fixes".

- **A won pass rush keeps its edge (bug 1).** A beaten pass blocker can't square the same rusher up again until he has his feet back (0.35-1.3 s, by agility and pass blocking) and is between him and the quarterback again. A quarterback with a free man due in under about 0.85 s (less for a poised one, `scrimmage::quarterback`) leaves his reads and throws the best window he has; a throw already in motion comes out. Upfield rushers at 16 against 4: rush wins 0.19 to 0.33 a dropback, sacks 5.2 to 5.8% (before: flat). Pressure still moves under a point. On the world's FBS rosters a dropback ends in a sack 6.4% of the time (real 6.0%).
- **Scrambles to real (bug 4).** With the quarterback getting rid of it under a free rusher, NFL quarterbacks scramble on 4.9% of dropbacks (real 4.9%; was 7.8%).
- **Backs reach the line at the real time (bug 3).** Handoffs are 0.4 s later (zone 1.0 s from the gun, power 1.2, counter 1.4) and the press pace is about two-thirds of what it was (`RunConcept::press`), so a back reaches the line at 2.65 s (Next Gen 2.76), patient backs 2.90 and downhill 2.40 (real p5-p95 2.54-3.00). QB power keeps its old pace: the quarterback has the ball from the snap.
- **The hole read (bug 2, item 13).** A back pressing a designed run reads the called hole about 2.5 yards from the line and picks his lane: the hole if it is there, the cutback or the bounce otherwise (a bouncer leans off the called hole, vision sharpens the read). He then stays in that lane to the line instead of drifting to wherever the bodies are fewest. With no gain left at the sideline he steps out (more if he avoids contact); taken down there, he lands out of bounds when the fall crosses the line. A back who bounces at 16 now takes 37% of carries outside (62% before), but the middle of the league still runs 38% outside (real 19%). Out of bounds 2.2% of carries (real 4.2%; was 0.7%). Both still short.
- **Falling forward (item 7).** A tackled back's spot was his hips. Now the pile falls the way its weight goes (a quarter second of it, at most 1.5 yards) and the ball lands ahead of his hips by the fall plus the reach of his body, up to most of a yard more. Driven back, the spot is where he got. Yards after contact went from 1.2 to about 2.0 a carry (real 2.0, PFR 2021-25).
- **FBS run blocking (item 7).** A run block starts with the defender a little ahead (`w0` 0.15; it started with the blocker well ahead, -0.3): the get-off against the read decides the first leverage. Climbing blockers take an angle to a linebacker on the move; a linebacker fills to the line and leaves it for the runner only when he is nearly on him (1.8 yards, more if he flies downhill; he went from 4 and made 9.6 tackles for loss a season, real 5.3); a lunge for a block misses a little less often (0.17). On the world's FBS rosters (2045 of trial 8, `AFM_ROSTERS`, tendencies centred as fix 3 does), counting plays as below: 5.08 yards a carry (real 5.12), 24.5 points a team game (real 27.0 over 2022-24, when 2022 still stopped the clock on every first down), 63.0 plays (66.6), 7.6 yards an attempt (7.3). The block start was first set at 0.05 for 5.14 a carry, before plays wiped out by a penalty left the count: those carries had counted for no yards, and without them 0.05 gave 5.52.
- **What is still wrong with runs (item 13, not fixed).** The shape. A back is first hit either behind the line or 3 or more yards past it: on the world's FBS rosters 31% of runs gain nothing (real 18%), 19% gain 1-3 yards (real 37%), 37% gain 4-9 (real 34%). Linebackers make 18% of first tackles (real 37%), defensive backs 42% (real 30%). Why (traced): blocks are one on one, with no double teams that hold a tackle and then climb to a linebacker, so a lineman either sheds early (a stuff) or the back is through to the safeties. Moving the block start trades one for the other (at the old start: 6.0 a carry, 19% stuffs). Synthetic NFL teams now run 3.39 a carry with 43% stuffs (real 4.50 and 18%); the world's NFL ran 0.7 a carry above its synthetic check in trial 8, so about 4.1 is expected there. Needs a run-fit build: combination blocks and linebacker fits (Raichel agreed 2026-10-19; it is in the fix list for the section 6 build, `docs/design/fix-list.md`).
- **Route jumpers give up big plays (bug 5).** A jumper who guesses wrong drives for the break he guessed; his man turns it upfield past him (the sight adjustment receivers are taught), the throw leads the man deep, and the jumper needs 0.5-0.9 s (by anticipation) to plant and turn before he can chase. Every coverage player at 16 against 4: completions of 20+ yards 10.4 to 11.2% of attempts (before: 10.4 to 10.7), yards a throw on a wrong guess 9.7 (8.6), interceptions 4.1 to 5.1% of targets.
- **The clock between plays (item 6, pace).** The clock waited for the snap after every stoppage, so a play that stopped it was followed by the next snap 5.6 s of game time later (real 15.2, nflverse 2021-25) and NFL teams ran 70.0 plays a game (real 61.9). Now it starts again on the referee's ready signal where the rules say so (NFL rule 4-3, NCAA and high school rule 3-3): after an accepted penalty on a play that would have left it running, once the penalty is marked off, with the 25-second play clock (15 of the usual 40 gone); after an NFL runner or receiver goes out of bounds, once the ball is spotted (7 seconds, proposed, not confirmed); after the chains are set on a first down (high school always, college in the last two minutes); after a pre-snap foul with the clock running. Late in a half (the last two minutes of each, and at the NFL the last five of the game) it waits for the snap. Running plays already used about real time (38.2 s snap to snap, real 36.9). Still short: 9.2 s after a stopped play (real 15.2); few NFL plays end out of bounds in normal time (1.4% of plays; in the fix list for the section 6 build). `match_check` shows each snap-to-snap time against nflverse's.
- **Plays wiped out by a penalty (item 6, count).** A play an accepted penalty wipes out (holding, a defensive foul taken instead of the play, offsetting fouls) counted as a play, a pass attempt, a completion for no yards, a carry for no yards, a sack or an interception. Real box scores and nflverse count it as a no-play, with only the penalty. It now counts only its snaps, the penalty and its time (`PlayRecord::nullified`). A personal foul after a gain, marked off from where the play ended, and intentional grounding (an incomplete pass) leave the play standing, with its yards. This took about 3.5 plays a team game off the NFL count and put third downs at real (12.8 a team game, real 12.7). It also showed that NFL test teams throw for 7.9 yards an attempt (real 7.05): the wiped-out attempts had counted for no yards.
- **NFL test teams** (`synthetic::nfl_offset`) now sit where trial 8's NFL starters sat in its final year (QB +6.9 over FBS, OT +5.3, EDGE +3.8 and so on), so the NFL check plays rosters like the world's: 26.2 points a team game (real 22.5), 64.0 plays (61.9), 7.87 yards an attempt (7.05), 2.13 touchdown passes (1.46), 1.03 interceptions (0.76). The rest of the world's extra points is passing on world-like rosters; the world's NFL ran 31.2 points in trial 8 and the next trial measures it with these fixes (item 6).

Checks (`match_check`, 600 games): NFL 26.2 points, 64.0 plays, 3.39 a carry, 5.6% sacks, 64.0% completions; FBS 21.2 points, 62.8 plays, 3.79 a carry; high school 14.0 points, 51.3 plays, 4.48 a carry (high school stopped the clock until the snap after every first down; there is no real high school target in the data). The test bands in `tests/match_engine.rs` widened with these numbers (NFL points to 30, NFL carries from 3.0, FBS points from 18, FBS third downs from 0.29, FBS carries from 3.3: test backs run a 4.78 forty against the world's 4.57, and the world's FBS runs 1.3 a carry above them).

New in `match_check`: `AFM_ROSTERS=file.json` plays the exported rosters of a division instead of synthetic teams (`tools/rosters/export_rosters.py` writes the file from a trial's raw export); `AFM_DUMP=file.json` writes the synthetic teams in the same form; rows for dropbacks with a rush win and for who makes the first tackle on runs (line, linebackers, backs) and the gain when they do (real from nflverse 2021-25).

## Fix list S6.1 and S6.2 (build 9, 2026-10-19)

Raichel put both in the fix list for the section 6 build (2026-10-19 17:13). Checked with `match_check` only, no trial; trial 9 measures the world.

- **Run fits (S6.1).** Run blocks were all one on one, so a lineman either shed early (a stuff) or the back was through to the safeties. Now zone, draw and duo plays call two combination blocks and gap plays one (`scrimmage::run_blocking`): an uncovered lineman with a linebacker to climb to helps a neighbour on a down lineman, play side first. The helper adds his power to the block (`Engagement::helper`), and climbs (`Agent::climb`) once the down man is controlled (leverage past -0.15 for 0.35 s), after a second whatever happens, or at once when the linebacker comes downhill. With the doubles holding, a run block starts even (`w0` 0.0; it was 0.15). On the world's FBS rosters (trial 8, 2045): runs gaining nothing 31% to 27.7% (real 18.2%), 1-3 yards 19% to 22.3% (37.1%), 4-9 yards 37% to 37.6% (34.2%), 10-19 yards 10.0% (8.2%); linebackers make 29.9% of first tackles (was 18%, real 37%), defensive backs 41.2% (was 42%, real 30%); 5.02 yards a carry (real 5.12). Linebacker gap fits (each linebacker owning a gap and filling it) were tried in two forms and dropped: both lowered linebackers' tackles and raised the carry. The shape is still short: too many stuffs and too few 1-3 yard runs. Synthetic NFL teams run 3.48 a carry (real 4.50).
- **Plays ending out of bounds (S6.2).** NFL plays in normal time (outside the last two minutes of a half and the last five of the game) ended out of bounds 1.6% of the time (nflverse 2023: 10.7%; completions 4.2% against 20.7%, designed runs 0.1% against 5.5%). Two changes, both proposed, not confirmed: a carrier within 10 yards of the sideline (was 6) reads the angle sooner and takes the sideline rather than a hit for nothing (step-out weight 10, was 6; threat 0.3, was 0.5); and a man taken down within 6 yards of the sideline is driven out by the tackle, surely inside a yard and a half, more when the pile is going that way (`Sim::tackled`). NFL (400 games): plays out of bounds 5.3%, completions 13.9%, designed runs 0.5%; the clock after a stopped play 11.6 s snap to snap (was 8.7, real 15.2); 3.48 a carry (3.52 before, the same within noise); 26.6 points (was 27.5). Wider step-out settings reached 11.9% of completions but cost a quarter of a yard a carry. What is left, traced: only 3.5% of tackles happen within 3 yards of the sideline and 61% within 9 yards of the middle. Short outs are 5.0% of targets (real 17.4%), and designed runs almost never reach the edge. Both are route and run-path geometry, not the sideline rule; they are on the list for Raichel. `match_check` now shows the three out-of-bounds rows against nflverse at the NFL.

## Trial 9 findings (build 10, 2026-10-20)

- **The run game (finding 2).** S6.1 left runs a little too hard: in trial 9, 4.85 yards a carry in FBS (real 5.12) and 3.99 in the NFL (real 4.50). Two causes, two changes (`match_check` on trial 9's 2045 rosters, 400 games each):
  - Defenders read run or pass on the raw play recognition scale, while the offense's timing (the blocks, the back's path) is the same at every level, so an average NFL defender knew a run 0.14 s sooner than an average FBS one and NFL runs were stuffed 33-36% of the time (real 18%). Recognition is now read against the level, anchored at FBS (`scrimmage.rs`, `level_read`; high school defenders read later). NFL 3.84 to 4.13 a carry; FBS unchanged.
  - A run block starts with the blocker a little ahead (`w0` -0.1, was 0.0). NFL 4.13 to 4.32, FBS 5.09 to 5.24.
  - The world ran 0.24 below these checks in FBS and 0.15 above in the NFL in trial 9 (schedules, depth, weather), so the world should land near 5.05 and 4.45. Synthetic rosters: NFL 3.88, FBS 4.12, high school 4.87. The shape is still off: runs gaining nothing 31% in the NFL check (real 18.2%), 1-3 yards 23% (37.1%); a front-seven tackler stops the back 1.5-1.7 yards past the line (real 2.4-3.4).
- **Injuries (finding 13).** A hit injured at 0.0042 times its force term, which gave 0.20 injuries costing a week or more a team game in the NFL and 0.17 in FBS, against about 1.0 and 0.9 real (game-status reports 2012-2025; NCAA surveillance, `docs/research/development-and-injuries.md`). Now 0.022 (`sim.rs`, `injury_check`): NFL 1.05 a team game, FBS 0.77. Scoring barely moves (NFL synthetic 26.4, FBS 21.2). Practice injuries are on the world side (`docs/world-model.md`).

## Live games, officials and the toss (final build lane 2, 2026-10-22)

Game day (section 9, `docs/design/game-day.md`) needs a game that stops between snaps for your call. The screens' side is in `docs/game.md`, "Game day".

- **A game that pauses (`game/live.rs`, `LiveGame`).** `play_game_ctl` is the same loop as `play_game` with a `Control`: your team, your settings (which snaps stop, the clock), your answers keyed by the number of the point they answered, and your week's work (`Prep`). At a point that stops for you the game records what the staff would do (the call and why, the next choices from the same box, the analytics numbers, the replay assistant's word) and pauses. Answering replays the game from kickoff with every answer so far, about 35 ms for a whole NFL game, so a pause holds no half-played state and a save keeps only the seed and the answers. Points before the latest answer never stop again, so changing the settings mid-game doesn't move an answered snap.
- **Identical when the staff calls it.** With every answer "the staff's", a paused game gives the same result as the one-loop game, play for play (`tests/live_game.rs`; the career test `afm-game/tests/gameday.rs` checks the day keeps the game the morning built). Your options (the next choices, the plays for a go on 4th down) are drawn on their own streams, so offering them changes nothing.
- **Your calls.** A call you pick replaces the staff's; a play off the week's sheet is less practiced (bust chance as for a play with 0.35 less install). Your 4th-down chart and two-point chart decide your team's choices on the snaps that don't stop for you; the AI coaches keep their own judgment.
- **Officials who make mistakes (G2).** Each play can be a close call (a catch at the sideline, a fumble or down by contact, the ball across the goal line, the spot against the line to gain, an interception or a trapped ball). A crew of average eye gets 16% of close calls wrong (`WRONG_SHARE`); each crew's eye is drawn per game (0.7 sharp to 1.4 poor) on the officials' own stream, so no other draw moves. A wrong ruling stands unless replay sees it and the video is clear (78%, `EVIDENCE`). Replay by level and era (`Replay::of`): NFL coach's challenges from 1999 (two, a third from 2004 when both win; a lost one costs a timeout), the booth on scoring plays (2011) and turnovers (2012) and inside two minutes, replay assist from 2023; college booth reviews of any play from 2006 and one coach's challenge; high school none. AI coaches challenge by their replay assistant's read and the stakes. The replay assistant reads a wrong ruling right clamp(0.80 + 0.025 × (game management - the level's typical head coach's, `coach_norm`), 0.55, 0.92) of the time (minor bug 140: read against 10, NFL staffs sat at the cap, threw only on sure things, 0.29 challenges a game won 54%), and says "throw it" on a right one about a third as often as he misses. Measured over 1,000 NFL games (`match_check nfl 1000 7`): 0.89 wrong rulings a game (target about 0.8), 0.38 coach's challenges a game won 38% (real 2024: 0.47 a game, 50 of 133 won), 0.85 booth reviews a game with 56% reversed (real about 0.7, a little over half), 0.28 wrong rulings left standing; most close calls are catches, then goal-line rulings, spots, fumbles and interceptions. The challenges run a little rare and the booth a little busy: proposed, not confirmed. Each close call is kept on its play record (`Officiating`) for the game page.
- **The coin toss (G3).** A real choice on its own stream: receive, defer, kick or take the wind; the winner of a deferred toss chooses again at halftime. AI winners in the NFL defer about 82% (more with better game management) from 2008 (before, they receive); college 78%, high school 60%. In overtime NFL winners receive (88%); college and high school winners take defense first (90%). The wind changes ends each quarter.
- **Records for the game page.** Each throw keeps where across the field it was snapped and where it arrived (`throw_y`), for the pass chart. Each 4th down keeps the model's true win chance of going, punting and kicking and the chance to convert (`fourth`), for the game page's ledger. Both are output only.
- **Measured.** `match_check nfl 200` before and after the lane: points 27.19 to 27.27 a team game, plays 65.3 to 64.9, interceptions 1.01 to 0.96, penalties 5.99 to 5.91; within the noise of the officials' rulings, the only change to results. Toss winners defer 78% in the NFL (target 82%), 76% in FBS (78%) and 56% in high school (60%). `match_check` now prints the officials and the toss.
- **Box score turnovers** count interceptions and lost fumbles only (a missed field goal, a turnover on downs or an onside kick recovered by the kickers used to count), each to the team that gave the ball away.

## Final build, lane 3: engine physics (2026-10-21/22)

Agreed items D1-D4 (`docs/design/dynamic-links.md`) and A5, A7-A10 (`docs/final-build/list.md`). `match_check`, 1,000 games a level, on main before the lane and after it:

| | NFL before | NFL after | FBS before | FBS after | HS before | HS after | Real |
|---|---|---|---|---|---|---|---|
| Points a team game | 27.4 | 27.7 | 22.1 | 22.3 | 15.6 | 17.2 | NFL 22.5, FBS 27.0, HS about 26 |
| Completion | 64.2% | 64.5% | 57.9% | 59.4% | 51.2% | 54.9% | NFL 64.5%, FBS 60.6% |
| Sack rate | 5.5% | 5.5% | 8.3% | 7.0% | 13.2% | 12.6% | NFL 6.8% |
| Interceptions a game | 1.01 | 0.98 | 0.71 | 0.80 | 0.35 | 0.48 | NFL 0.76, FBS 0.80 |

NFL points (agreed band 20-25) and FBS points stay parked tuning, not this lane's.

- **D1, size at the catch point.** Each man's highest reach is his standing reach (0.82 of his height plus his arm, plus 4 inches) plus the jump he has left: his vertical (the combine's fit from jumping and burst for his weight) loses up to a third at full speed and 40% when he can't see the ball (`scrimmage.rs`, `high_reach`). A ball thrown up high goes to the longer man more often: the reach difference counts like 18 contested-catch points per 10 inches, only as the ball arrives above 6 feet. A ball over the defender's reach is one he can't play. The defender's reach at the catch point now counts his arms too.
- **D2, the quarterback sees the size mismatch.** On a vertical or breaking route 8+ yards down (anything but the flat in the red zone), a covered receiver who reaches 2+ inches higher than the man on him counts as open by about 0.07 yards per inch past two, more for a quarterback who reads it (football IQ, decisions) and a receiver who wins contested balls (`size_window`). Thrown for that reason, it is a jump ball put just under his high point; a back-shoulder throw against a trailing defender who can't see it.
- **D4, the 12 Dynamic Links** (`links.rs`). Each is 2-4 body traits measured against his position on the real combine (`combine_by_position.csv`; the athletic traits the combine doesn't test are read against a combine class the player model makes). The weakest part sets the strength, smooth from the top 30% to full at the top 5%. Nothing is drawn: a link is read from his body and traits as they are, so weight programs, age and injuries move it. A full link is worth 5 rating points in its own situations only; in one situation the strongest counts in full, the next at half, a third at a quarter. Where each acts: Highpointer the reach and timing at the catch point; Burner 1.25% top speed on deep routes, past the line, on returns and chasing from behind (`link_speeds`); Sudden the cut, the first man missed, slipping hands in space, the release; Low center of gravity balance through contact, run-block leverage; Battering ram through arm tackles at speed, broken tackles, the thumper's hits and wearing tacklers down; Length first contact in blocks and rushes, the jam, batted balls, tackling reach and the catch window; Big man who moves pass sets against speed, reaching the second level, finesse rushes, splitting doubles; Anchor the bull rush and doubles on both sides; Get-off the first step; Bend the speed rush and the tight turn at speed; Lungs fatigue and recovery (`flow.rs`); Pocket frame batted balls, the read over the line and shrugging the arm tackle in the pocket. How common (the unit test, synthetic rosters, each link at least partial): high school 0%, FBS 0.1%, NFL 10.8% on average per link. Measured on today's body, a high school link is very rare because boys' athletic traits are still far below their grown ones; staffs therefore recruit the projected link (D3).
- **A7, high school scoring** (15.6 to 17.2). Three causes found, each fixed where the engine read a rating on the pros' scale with nothing on the other side to match it: the receiver's catch radius (jumping and body control) now uses the passer's `pro` scale, as his aim does (41% of high school throws missed their man, 22% in the NFL; completion 51% to 55%); the quarterback's choice to scramble or throw it away when nothing is open does too (high school quarterbacks scrambled at a quarter of the pros' rate and took the sack: scrambles 1.3% to 4.8% of dropbacks, real NFL 4.9%; sack rate 13.2% to 12.6% with the wider team spread); and `match_check`'s high school teams now differ as real ones do (quality sd 6, not 2.5: real winners average a 26-point margin). Still short of about 26: the rest is pressure (43% of dropbacks against 28% NFL, as high school rushers' burst outruns blockers' technique), returns (17 yards a kickoff return) and fewer drives (9.4). Not tuned further with flat knobs; the next trial measures the world.
- **A8, help against the best rusher.** Each staff's plan names the other team's best rusher when he is clearly (3+ points, as its film study sees it) better than its tackles (`calling.rs`, `help_on`). On a pass a spare lineman or back slides to him and doubles him first; with no spare man, a back or tight end on his side chips him (0.25 of a block's win, 0.6 s) before his route (`slide_to`). A high school defensive tackle 20 points better than everyone: 62% of his team's sacks and 3.4 a game before, 54% and 2.3 after.
- **A9, the best receiver gets the ball.** When the best receiver in a pass's progression (by his receiving rating) isn't its first read, the play's first look goes to him 10% plus 2% per rating point of edge over the next man, up to 55% (`FEED_*`).
- **A10, interceptions.** A defender's hands on a ball he can play are read half against his level (`ball_hands`): the throws below the NFL are already worse, so a high school ball hawk is one among high school passers. High school interception rate 1.5% to 2.3% of throws; FBS 0.71 to 0.80 a game (real 0.80).
- **A5, lower-division outliers.** A dominant rusher's line came partly from offenses never adjusting to him; A8 makes them. What is left comes from his ratings against his level, and his staff and scouts see those ratings.
- **High school games in a live save.** Every high school game of a live season runs on the engine (`hs_year.rs`, `hs_on_engine`); a school that can't dress a team forfeits. `friday_check` (small world, scale 0.05): the busiest Friday plays about 300 games in 3.1 s on 4 cores, heap flat at 0.46 GB through the season. A full-scale Friday is about 20 times that, near a minute.

The coaches' call table (`call_values.csv`) was not rebuilt: rebuilt on this engine it lifts NFL scoring from 27.7 to 28.7 and drops the NFL sack rate to 4.1% (real 6.8%), further from real, so it waits for the parked NFL tuning.

### Decided in the final build (Claude's pick)
- Links are read, not drawn: a "random stream" would have made a link a label; reading it from the body keeps it real and lets it change over a career.
- A full link's 5 points go into the composite of its situation (the rush power, the block, the evade), not into one attribute under it.
- Burner 1.25% top speed: 5 speed points take about 0.047 s off a forty.
- Help on a rusher when he is 3+ points better than the tackles; the chip costs 0.25 of a block's win.
- Feeding the best receiver: 10% plus 2% a point, at most 55%.
- Defenders' hands half against the level (all of it doubled high school interceptions past the real rate).
- High school match checks use a team quality sd of 6.

## Frames for the views (final build, lane 13)

The 2D and 3D game views (later extras topics 2 and 3) watch a game by playing it again from its seed with frames on. How the film room works on screen is in `docs/game.md`, "The film room".

- **Frames are output only** (`pose.rs`). Each tracked tick (0.1 s) of a recorded play keeps every man's spot, his facing, his action (stance, run, block and the man he blocks, engaged, rush, cover, pocket, throw, catch, carry, tackle and whom, wrapped, fall, down, get up, celebrate, a fake or the mesh), the ball's spot, height (a pass's arc from release to the catch point, a kick's hang) and mode, and who holds it. They are read from the play as the engine already has it and never draw a number or change a player: `tests/views.rs` plays NFL, FBS and high school games with and without frames and gets the same game snap for snap.
- **Frames only for a game a screen shows.** Nothing records frames during the world's games. A game of yours that you keep (the last 40) keeps its setup (`replay.rs`, `ReplaySetup`: both teams as dressed, the rules, the conditions, the seed, the kickoff hour and roof for the views), packed with MessagePack and zstd to about 50 KB. Watching plays it again with frames on.
- **A game you called live replays with your calls.** The setup keeps the live game's answers (`Control`), so the replay makes your calls at the same snaps; the test plays a live game with calls in the first half and gets it back exactly, film and all, and a different game without the answers.
- **An engine change makes old setups play a different game.** The film room checks the replay against the kept box score (score, plays, each play's kind and yards) and says the game can't be played back when they differ.
- **Receivers near the goal line** (found by the film checks: a go route from the 10 ran through the back of the end zone, and a man was tracked 15 yards past the end line). A route's points now stop a yard inside the end line (a go route becomes a fade to the back line), and a receiver still running at the end line slides along it toward the middle of the field. This changes results slightly in the red zone.

## The other leagues' rule books (final build lane 4, X7)

`game/books.rs` gives each other league its rules by season: `Rules::for_book(book, year)`, with the rule book's own settings in `Rules.code`. An American game (`Book::American`, every NFL, college and high school game) takes the engine's old paths, so its results per seed don't move. The field of the game running on a thread is `geom::field()`, set for a game by `FieldGuard`. Everything that knew the field was 100 by 53.3 yards now reads `goal()`, `end_line()` and `width()`. Where a league's published rule book couldn't be checked line by line, the rule below is Claude's reading of its reported rules, marked "(reading)".

- **CFL** (`cfl`):
  - **Field and players:** 12 a side on a field 110 yards long and 65 wide, with 20-yard end zones from 1986 (25 before). From 2027 the field is 100 yards with 15-yard end zones and the posts at the back. Three downs. The hash marks are 24 yards in.
  - **Before the snap:** the defensive line sits a yard off the ball. Every back may be moving and receivers may run forward at the snap.
  - **Kicks:** no fair catch (a 5-yard halo). The single (rouge) scores for a kick not brought out of the end zone; under the 2026 rule only one that settles there scores, and one through the end zone comes out to the 40. A missed field goal is a live kick.
  - **The convert:** a kick from the 5 and two from the 5; from 2015 the kick is from the 25 (a 32-yard try) and two from the 3.
  - **The clock:** the three-minute warning, and the clock stopping after every play in the last three minutes. The play clock is 20 seconds from the referee's whistle (about 30 from the end of the play), 35 from the end of the play from 2026.
  - **Challenges and timeouts:** none to 2006, one to 2013, then two. One timeout a game, two from 2013.
  - **Overtime:** possessions from the other team's 35, at most two rounds in the regular season, and a two-point convert required after a touchdown from 2010.
  - **Calling:** the league's pass lean is -0.16. It brings the CFL's three-down passing to 40.2 attempts a team game on synthetic rosters (it was 42).
- **Arena football** (`arena`):
  - **Field and players:** 8 a side on a 50-yard field 85 feet wide, with 8-yard end zones, posts 9 feet wide at the end line and rebound nets beside them. Most players go both ways until 2006 (`ironman`).
  - **Kicks:** no punting; drop kicks allowed. Kickoffs go from the goal line. A kick off the nets stays live, and one over the side walls comes to the 20.
  - **Tries:** a kick from the 3 or a play from the 3.
  - **Defense:** man coverage only (a zone call becomes the man look with the same safeties), and at most four rushers.
  - **Motion and clock:** one receiver in motion toward the line. The clock runs in the last minute (reading).
  - **Overtime:** one possession each, then the next score wins.
  - **Calling:** the pass lean is +0.28.
- **The World League and NFL Europe:** the NFL rules of the era, plus the two-point try all along and four points for a field goal from 50 yards. 15-minute quarters and sudden death.
- **The XFL of 2001:**
  - **Tries:** no kick; one point for a play from the 2, and from the playoffs two from the 5 and three from the 10.
  - **Punts:** no fair catch (5 yards for the returner), and a punt past 25 yards is a live ball.
  - **Other:** one back may run toward the line at the snap, and the play clock is 35 seconds.
  - **Overtime:** four downs from the 20 each, and only a touchdown counts.
- **The XFL of 2020 and 2023 and the UFL from 2024:**
  - **Kickoff:** the XFL kickoff, with both lines set five yards apart and nobody moving until the catch. A short kick comes out to the 45, one into the end zone to the 35.
  - **Tries:** plays for one, two or three from the 2, 5 and 10.
  - **Punts:** a punt touchback comes out to the 35.
  - **Onside alternative:** fourth and 15 from the 25 in 2023, fourth and 12 from the 28 in the UFL.
  - **Clock and timeouts:** two timeouts a half, and a 25-second clock from the spot.
  - **Overtime:** a shootout of tries from the 5, five rounds in 2020 and three after.
  - **The UFL of 2026:** a kicked point from the 15 again, two from the 2 and three from the 8. Four points for a field goal from 60 yards, no punting from past midfield outside the last two minutes of a half, and one foot in bounds.
- **The AAF (2019):**
  - **No kickoffs:** the ball starts at the 25.
  - **Tries:** no kicked try; a two-point play from the 2.
  - **Onside alternative:** fourth and 12 from the 28 when behind by 17 or in the last five minutes.
  - **Rushers:** at most five.
  - **Overtime:** one round from the 10, with a two-point try after a touchdown.
- **The USFL of 1983-85:** NFL rules with the two-point try from the 2, and sudden death.
- **The USFL of 2022-23:**
  - **Kickoff:** from the 25.
  - **Tries:** a kicked point, or plays for two from the 2 and three from the 10.
  - **Onside alternative:** fourth and 12 from the own 33.
  - **Overtime:** a best-of-three shootout from the 2.
- **The UFL of 2009-12:** NFL rules with the two-point try.

**What the leagues' plays share.** The players and the play come from the same engine: only the rules change.
- **Personnel:** with 12 a side the offense adds a receiver and the defense a defensive back. With 8 a side the offense and defense are cut to arena football's sets (`for_players`).
- **Tries:** a two-point (or one- or three-point) try is booked as a try, never as a scrimmage touchdown. This fixed the American game's two-point try too: it was booked as a six-point play in the stats.
- **Playoffs:** a playoff game plays its overtime out (`GameSetup.playoff`), so no title game ends tied.
- **The other fields:** every place that read a 100-yard field now reads the game's field. That covers fourth-down and field-goal choices, the expected points behind your own calls and replay rulings, the officials' spots near the goal, and kicking distances (`kick_add`).

**Measured** (`match_check <book> 300`, synthetic NFL-level rosters, points a team game against each league's real average): CFL 27.6 (24), arena 51.6 (52), NFL Europe 25.6 (21), XFL 2001 26.3 (20), XFL 2020/23 27.1 (20.5), AAF 27.4 (20.2), USFL 1983 24.7 (23.5), USFL 2022 27.5 (20.4), UFL 2009 25.3 (21), UFL 27.7 (20.5). The engine's NFL on the same rosters runs 21.9% over real points, 31% over passing yards and 12% over attempts, so the spring leagues are about 10% above that bias. Their real rosters were thinner at quarterback than synthetic NFL rosters; in the world (`leagues_check 2025 5`) the CFL scores 22-27 and arena 50-57, but the spring leagues still score 26-30 (`docs/world-model.md`, "The other leagues as full leagues").

**Thin rosters:** an arena team dresses 20-odd men, so a blowout can pull nearly all of them. The pulled starters come back for a kick unit before it takes the field short, as they already did on offense and defense (`Side::kick_unit`); a test world once crashed on a kickoff with nobody to field it.

**Known gaps:** CFL teams punt about 9.7 times a game (real about 6-7). The spring leagues run 14-18% more plays than real. The CFL's best passers throw for more than the league's real record (6,619 yards).

## The game boards' records (update 2, lane 9)

What the six game boards read (`docs/game.md`, "Lane 9: the game boards") that the engine didn't keep before. New records are kept only for your own games and your coming opponents' film, in small fixed-size structs, this season and last at most; nothing is kept for the rest of the world. Every new field reads empty from a save made before them.

- **The line chart** (`game/chart.rs`, `PlayRecord::line`). On each snap of a game that keeps its setup (your games) or is played live: every block's rep (the two men, the leverage when it ended, how long it held, the defender's last move, whether it was a pass block, a shed, a double team or a pancake, where each man lined up), every pass rusher (the gap he aimed at from the line's spots, whether he was a down lineman, picked up at the snap or in the stunt) and the protection (man, a slide either way, max) with the men kept in. 16 bytes a rep and 8 a rusher in memory: about 50 KB a game. No other game charts. It only reads what the snap already did, so a game plays the same with it: `tests/win_chance.rs` plays NFL and high school games with and without it and gets the same plays and score.
- **Timeouts at the snap** (`PlayRecord::timeouts`), for the win chance.
- **The film's throws** (`world/tape.rs`, `Throw`). Each pass on your coming opponents' tapes keeps its air yards and yards after the catch, where across the field it was snapped and where it got to (half yards), the time to throw, the receiver's separation, and whether it was thrown away or dropped: 8 bytes. Your own passer's throws come from your games' play logs.
- **Each level's numbers** (`world/charts.rs`, `Tally`). Every engine game adds both sides to its level's tally (the NFL, FBS, FCS, the small colleges, high school): dropbacks, pressure and sacks, throws at a man by depth with their air yards and time to throw, designed runs with their yards, yards before contact, stuffed runs and runs of 10 or more. This season's and last season's, about 100 bytes a level.
- **Your state's high school polls** (`charts.state_polls`). With a high school seat, each poll of your state (preseason, weekly, final) keeps its top 25 and your school, all classes and your class, this season and last. The college polls and the NFL standings were already kept; the NFL's playoff picture week by week is rebuilt from the season's results by its own seeding rule (`World::nfl_race`).
- **Pair chemistry** (`charts::pair_chemistry`, `chemistry::pair`): the seasons two men have played together, read as the engine's chemistry, for the locker room.
- **Names in your kept games** (`world/seat_names.rs`, `SeatGame::gone`). A player who leaves football at the year's turn leaves the world, but last season's games are still kept. Before he goes, each of your kept games keeps his id, name and position, so its pages and boards still name him (only the men in those games: a few dozen at most).

### The win chance

`game/win_chance.rs`: the chance to win before each snap, for the boards, the game page's chart and key plays and the game day screen. The engine's own quick read (`live::win_prob`, what the coaches weigh) is untouched, so games play out the same.

- **The drive first, then the rest of the game**, the way the public models do (Pro Football Reference's, nflfastR's). The drive's touchdown and field goal chances come from the spot, scaled so the drive is worth the down, distance and spot's real expected points (read between the table's 5-yard rows), and shrink when the half's clock is too short to get there: about six yards and six seconds a snap in a hurry, plus about sixteen seconds of running clock unless a timeout stops it. A drive that stalls near the edge of range is part punt, part missed kick. Each ending takes its own time: a scoring drive about eight yards a snap, a stall about four and a half snaps. The drive's split has small kinks where kicks give way to punts, so a spot's split is never read as worth less than one up to 25 yards further back, the clock still running from the real spot. Late, the habits blend in with the clock rather than switching on at one moment (the old switch at 5:00 moved the chance in one second and left two-score comebacks near zero): a side level or ahead burns the clock from 7:00 of the fourth, fully from 3:00 (its four downs first, about 36 seconds a snap less 30 for each timeout the other side spends); the side behind in the fourth picks its pace, usual (27 seconds a snap), in a hurry (14, scoring as soon as the short clock lets it) or slow (to leave the other side little time: the play clock run down every snap, and never forced to score sooner than from up to 25 yards further back); anyone short of time plays for the kick from 6:00 of the half, fully from 4:00, and from outside range must get there first (the chance falls off over 25 yards; a fourth down out there is one snap). On the half's last snap a side kicks from where it is, nothing past the longest kick, or throws for the end zone. A kick's make falls away to nothing over the last seven yards to the longest one. The margin moves more a minute in the last ten (the side behind goes for it and kicks onside), and a drive's length is read at seven lengths around its usual one, so no moment of the clock is a step. A field goal's make comes from the distance by level (the NFL's and FBS's from their real 2021-25 kicks). After the drive, the final margin is about normal around the lead plus the pregame line spread over the time left, with a spread that shrinks with the square root of the time left (Stern 1991). With no line (high school, the other leagues, a game the books skip) the gap between the sides is unknown, so the score so far also hints at it: a normal prior on the gap, as wide as the books' lines spread at the level, updated by the lead beyond what the home field said, which moves the rest of the game's mean and widens its spread (`Params::without_line`). A leader with the ball who can kneel out the clock against the other side's timeouts has won. Overtime plays by its level's rule (the NFL's timed period, college's possessions from the 25, high school's from the 10). In college and high school the log is followed round by round (`home_series`): the side that answers knows what it needs (level, any score wins it), and a try ends the possession, so the other side's chance is read from the spot, not a kickoff; an answering side's try settles the round. The game day screen's bar reads the same model before the next snap, try or kickoff (`home_now`).
- **Per level**: the quarter's length, the two-minute warning, the play clock, field goal makes, the try's worth, where a kickoff starts and the margin's spread (13.5 points over a game in the NFL, 16 FBS, 16.5 FCS and small colleges, 18 high school), fitted to each level's games on the engine.
- **The line.** The pregame spread is the closing line where the books hung one (stored with each kept game, playoff and Super Bowl lines included), else the home field (1.7 points in the NFL, 2.5 elsewhere, none at a neutral site), with the score read as a hint of the gap (above).
- **Checked** (`tests/win_chance.rs`): sane at known states at every level (the opening snap near even, a 7-point favourite well ahead, a kneel-out won, down 14 with two minutes left nearly lost, up 10 at the half well ahead), never falling as the lead grows and never by more than one percentage point as the ball moves closer (the expected points table has small kinks); on the last second a kick only from range and as often as it is good (down 2 at midfield reads under 8%, no cliff a yard apart); for the side behind in the fourth, no step at any second (never more than 2 points), from its own 25 never a gain from 6:00 to 5:00 (it can use all that time itself), and at most 1.2 points in one second (a side whose drive would use the clock anyway gains a little as the other side's time to answer shrinks, as in real play); college and high school overtime possessions and tries read as above; and calibrated on 600 engine games in the NFL and 240 each in FBS and high school (each pairing both ways, no line, the home field as the boards read it; lane 4 raised it from 60, where one engine change moved the NFL's 20-40% fifth by 0.2): a Brier score of 0.130 in the NFL over 101,773 snaps, 0.162 in FBS over 41,903 and 0.078 in high school over 32,387. In the NFL and FBS each fifth of the range the side won within 0.08 of the chance said (the test holds 0.15); the NFL's side behind wins a little less than said (0.31 said, 0.23 won). High school's synthetic league is far more lopsided than real high school (final margins about 36 points from even, real about 25), so a lead there decides more than in life: its middle fifths read 0.30 and 0.70 where the side won 0.06 and 0.81. Before the deeper game plan (lane 5) changed the engine's games, the same league's 30 games read 0.101 with every fifth inside 0.15.

## The deeper game plan (update 2, lane 5, 2026-10-25)

G1-G23 reach the engine through each team's staff (`Staff::guide`) and the week's prep (`roster::Prep`); the screens are in `docs/game.md`, "Lane 5", and every team plays by the same rules (the AI's guidelines: `docs/world-model.md`, "The head coach's guidelines").

- **Guidelines** (`game/guide.rs`, G1-G2). A head coach's base front, man share, pressure rate, system, personnel group, tempo, run share and stick to the card, each with a firmness that pulls the coordinator's own habit toward it: firm 85%, a lean 55%, his call 15% (`expected`). `call_defense` moves its coverage weights to the expected man share inside man and inside zone (`steer_man`, so a third and long still gets its coverage), sends five or more toward the expected rate and plays the base front or nickel against base personnel as asked; against three or more receivers a 4-3 team still goes to nickel. `call_offense` leans its run share, personnel group and no-huddle share the same way, and the down, the distance and the score still rule. The spring system pick weighs the guideline (`world::guide::install_bonus`), and a coordinator calls what he is asked as well as he knows it (`systems.rs` knowledge through his calling fit), never with a flat penalty. Tested in `tests/gameplan.rs`: a man guideline's share rises strictly with its firmness and lands near halfway at a lean; a firm 4-3 still plays nickel against 11 personnel most of the time.
- **The call sheet** (`game/sheet.rs`, G7-G13). Both play callers call from the sheet when they stick to it (`Prep::stick`, `dstick`, each his own habit moved by the program's stick guideline). Offense (`off_call`): the opening script in its order on normal early downs, not when the clock or the plan forces a run or a throw; a per-side counter moves only when a script call is snapped, so an audible doesn't repeat one and a pre-snap foul doesn't skip one (`Side::scripted`). Shot plays between the 35s, never in the hurry-up, on a two-point try, in the four-minute offense, in a decided game or on a forced call. Then the first box for the situation (`boxes`): the two-minute box only when the offense must hurry (`Situation::hurry`), the four-minute box when it leads late (the same window as the four-minute plan's tempo). A box reads the ball's hash list and then its either-hash plays; a ball in the middle reads both hash lists in turn, then the either-hash plays (`box_list`). The play caller has read the snap as a run or a throw: a box without that kind leaves his own call standing (the two-point list is called whole). A box is his menu, not a ranking (proposed, not confirmed): his own call stands when its play is on the box; else he thinks the snap over the way he calls any snap, up to 8 times (`REREAD`), until his call is on it; else he takes the box's play most like his own (the same play, then the same depth with or without play action or the same run family, then the same kind), the box's order breaking ties (each next 0.85 as likely, `ORDER`). So the order counts in full only on the shot plays, and a box changes his calls only where it leaves plays out. A shot play replaces a throw he called, never a run. The wet version in bad weather.
- **The defensive sheet** (`def_call`, G8): inside the coordinator's own read. He has called man or zone and a four-man or bigger rush. His call stands when the box has it (with his pressures on it on every down when he is sending pressure); else he thinks it over, keeping his rush of four or of more, up to 8 times; else the box's call of his kind closest to his (the same coverage, then the same shell), and with none of his kind his call stands. The pressure package comes out on passing downs only when he was sending pressure anyway. A decided game (his easing) or a call tipped by a man with your words stays his own. The defense's script (up to 12 calls, 8 drafted) runs in order on early downs, counted like the offense's. Every staff drafts one (below).
- **The week against one opponent** (G15-G20). The answer to each personnel group (package, man share, five-man rush: `Memory::plan.answers`). Snap limits, base downs only and the line's rotation by series (`Side::held`) count on scrimmage snaps only: the limit and base downs on both sides, the rotation only while the team defends, so a two-way man's offensive snaps and the kick units are never rested by it; "every other series" splits its men into two turns by their place on the board, half sitting odd series and half even. The instructions for this opponent (through the tendencies' instructions). The quarterback's four checks at the line: out of a run into a loaded box; out of a throw, to the run, against a light box with two deep; a hot throw against Cover 0 (not when the shell fooled him); to the run against two high on early downs. The "if they do this, we go to that" lines, checked at each new drive and fired once when the trigger shows in this game's snaps (40% blitz on passing downs, three scrambles, 60 yards to their top receiver, 5 yards a carry after 10 carries, six or fewer in the box on 60% of snaps, two catches of 15 yards on a corner).
- **Every team's checks and lines** (Cain's rule: the same rules for every team). A team without a week's plan (every AI team) has its staff read the quarterback's checks and the "if" lines off the opponent's film at kickoff (`roster::staff_checks`, `staff_ifs`): the hot throw when Cover 0 shows on one snap in twelve or more, the run against two high when half their coverages are two-deep; bracket the top receiver and attack a corner always, screens and draws when they blitz a quarter of their defensive snaps, a safety down when they run 45% of the time. Your staff's picks on the week's plan are the same reading, which you can change.
- **Special teams** (G18; `game/kicking.rs`, `game/flow.rs`). A squib is a ground ball: aimed about their 24-32 (12-18, inside the NFL's landing zone), an up-back fields it 2-6 yards on, 3.5-4 seconds after the kick, with the coverage running all that time and no fair catch. The coffin corner is tried from their 45 in and aims 19 yards from the middle; farther out it is a punt like any other. A fake punt or a surprise onside kick "if the look shows" goes when the return unit shows it and the kicking staff reads it: on a punt, nobody home, from the returner's ReturnRisk tendency and the front men's Discipline against the level's norm (about one punt in seven from an average unit, 4-35%); on a kickoff, the front line leaving early, from its Discipline (about one in fifteen, 2-16%); the staff reads it at 0.45 + 0.025 × its film study (50-95%) (`return_look`, `sees_look`). The look is drawn from its own key, so the game's stream is unchanged, and kept in the play log (`PlayRecord::look`) so the next opponent's tape shows it. "At the first chance" goes once. A surprise onside kick is logged and spent only once your onside answer stands. The fake is played from the punt formation against the return unit's own men (R25; `Game::fake_punt_play`, `Snap::fake_punt`; `scrimmage.rs`, `punt_spot`, `return_spots`, `return_jobs`). The punt team: the snapper over the ball, its four heaviest on the line, its two fastest wide as gunners, the punter 15 yards deep (14 in college, 12 in high school) and its best runner (ball carrier vision, ball security and speed) as the up-back 5.5 yards back, who takes the snap and runs a power. The return unit lines up as it does for a punt: the returner 40 yards deep (38, 32), never inside 10 yards of the goal line, its two fastest jamming the gunners, its four heaviest on the line, two more on the edges and two 5 yards off the ball. Without the look, the line and edges rush the punter and the two off the ball sit in short zones. With it (nobody home) the front has already turned to set up the return, bailing to about 15 yards downfield, and reads the run 0.25 s late, times 0.5-1.5 by Discipline. Proposed, not confirmed: the roles from the units, the depths, the bail and the delay. `match_check` with `AFM_FAKE=2` (every team fakes at the first chance) and `AFM_FAKE=1` (only when the look shows), 400 games: in the NFL a fake into a set return unit converts 31% for 2.5 yards a try (271 fakes), one against the look 67-73% for 5.9 (39-41); in FBS 43% for 4.5 (327) and 75-78% for 5.7-6.9 (45-47). There is no real fake-punt rate in the research yet.
- **The four-minute plan** (G4). Run it out (39.5 s and a run 60% of the time) and keep attacking use one window for the tempo and the calls: the 4th quarter, ahead by 1-16, 5:00 or less, the last two minutes included (`sheet::four_minute`).
- **Call words** (G5). A man who left with your words reads a call like a tell (`DefCtx::tip` for their defense, a defense's disguise off for their offense) about one snap in nine, three in ten at most. He counts from the side's own words: a coach on the side he came up on, so new words for one side close that side's leak only (`world/plans.rs`, `knowers`). The week new words go in, each man's bust chance gains 1/770 × max(1.3 - IQ/100, 0.3) / 0.7 (`Prep::learn`; `game/scrimmage.rs`): about one more bust in 70 snaps for a side of average minds (60), more for a slow learner, less for a sharp one.
- **Measured** (`match_check nfl 400` and `fbs 400`; the synthetic teams draw guidelines the way the world does). Before the lane, after it, and after the review round (AI staffs reading checks and "if" lines off film, the rotation on defense only, the squib and coffin corner, the look for fakes and onside kicks): NFL points 27.78, 27.46, 27.21 a team game; passing yards 292.8, 286.6, 284.7; rushing 101.7, 104.1, 105.3; sacks 2.17, 2.21, 2.20; interceptions 1.005, 0.981, 0.921; man share 27.6%, 27.3%, 27.2%; pressure 30.7%, 30.7%, 30.6%; field goals from 40-49 84.5%, 87.2%, 87.5%; 4th-down tries 1.85 a game in both later runs. FBS points 22.03, 21.86, 21.65; passing 239.9, 240.6, 239.4; rushing 123.7, 121.8, 122.9; interceptions 0.736, 0.795, 0.820; man share 27.5%, 27.3%, 27.1%. Every move is inside the run-to-run noise of 400 games.
- **Every staff drafts a call sheet** (lane 5 follow-up; Cain's rule that every team plays by the same rules, and every real staff drafts one). A team with no week's plan (every AI team) has its coordinators draft one at kickoff, the same draft as your seat's (`world/plans.rs`, `kickoff_card`), from the other team's film and the tells in its own film (`film_tells`), kept on the game's side (`Side::card`) and dropped with the game, so the world stores nothing more. A draft costs 4-6 ms on one core (22 offense lists of 21-25 plays, 15 defense boxes of 11 calls) against 17-21 ms for a game without one (`match_check`: 20.9 ms a game with no drafts, 29.8 with two, NFL). A season of history played on the engine at every level, a tenth of the world (`memory_check 2026 2 0 0.1` with `AFM_ENGINE_FROM=2025`): 391 s with no drafts, 371 s with college and NFL staffs drafting, 558 s with high school staffs too (6,884 high school games), peak memory 0.96-0.97 GB in all three. So college and NFL staffs draft at kickoff and high school AI staffs don't (`sheet::KICKOFF`, proposed, not confirmed): their drafts would add about 43% to every season on the engine, and a sheet is no edge (below), so your high school team's own sheet stays fair against them. Proposed, not confirmed: a box is the play caller's menu (above); a box holds the plays behind 98% of his drafted calls there, one line a play, at least its own size and at most 30 a list (12 a defense box); the script is his first 15 calls in its situations in the order he made them; a shot play replaces only a throw he called. Why: the earlier short boxes (3-8 plays, the first drawn most) cut the tail of his calls and left his most-valued plays, worth 1.0-1.7 points a team game when every team drafted (NFL 28.2-28.8 against 27.1-27.4 with none), and the sorted script and the shots that replaced runs added their own; a real sheet holds more plays than a game uses, and the engine's play callers were set against real games, sheets and all. `match_check` (`AFM_SHEET=every`, every team drafting at every level; unset, the game's college and NFL drafts; `none`; or `home`, the home team only), 400 games: NFL 27.37 points a team game with every team drafting, 27.21 with none (1,200 games: 27.70 and 27.38), the home margin 0.52 (se 0.83) and 0.33 (se 0.81); FBS 22.18 and 21.65 (1,200 games: 22.28 and 21.98), margin 1.46 (se 0.95) and 1.20 (se 0.89); high school 16.86 and 16.67, margin 0.62 (se 1.31) and 1.73 (se 1.23). The home team alone with a sheet: margin 1.45 in the NFL, 0.74 in FBS and 1.43 in high school, against 0.33, 1.20 and 1.73 with none, inside the noise both ways. The play caller's own call is on the box on 92-93% of box snaps, a second thought finds it on 6-7%, the closest play stands in on about 1%; on defense 84%, 9-10% and 6-7%. The defense's man share 32.1% with sheets and 31.2% without, its blitz share 20.9% and 20.7% (NFL).


## Throw depth and passing volume (minor bugs 135 and 93, 2026-10-30)

Cain said yes to both on 2026-10-30, knowing the fix lowers NFL yards an attempt, which he had kept as it was on 2026-10-19.

- **Why NFL throws went too deep (135).** Receivers left the line at a full sprint and the slant broke at 45 degrees, so at the real time to throw every route was caught deeper than real, and deep balls were caught too often. Over 6,000 `match_check nfl` games at the branch's start: 15.5% of targets at 20+ air yards (real 11.5%, nflverse 2021-2025), 36.2% at 0-9 (real 50.1%), 32.0% at 10-19 (real 20.7%); 10-19 throws complete 59% (real 54.5%) and 20+ 42% (real 36%).
- **The release** (`game/scrimmage.rs`, `footwork`, `RELEASE` 0.5, `RELEASE_PACE` 0.25). A wide receiver or tight end starts each route with 0.5 × clamp(1.3 - 0.006 × Release, 0.7, 1.3) s of footwork at a quarter of his top speed, straight ahead: the stance, the release move and the first steps of the stem. None for a man in motion at the snap (moving 1.5 yd/s or more), a bubble or a tunnel screen; a jam the corner wins adds to it (`jam_at_line`, "The jam at the line" below); the quarterback doesn't read him until it ends. Backs keep their own start (the blitz check, the check-release, the screen's wait).
- **The slant** (`game/playbook.rs`, `Route::shape`) breaks at about 30 degrees: real NFL slants are caught 6.2 air yards past the line (NGS 2023-2025, nflverse participation, `data/real-world/nfl_route_depth.json`), the old shape at about 12.
- **Deep balls** (`throw`): the error along the line grows 3.5% a yard past 12 yards downfield (was 2.2%).
- **The world threw deeper still (135).** After the release, the test teams threw 13.6% of NFL passes at 20+ air yards, but a 15-season world on the same engine threw 19.4% (the book's `G8.nfl_deep_share`), with completion 58.7% (real 64.5%). The world's play callers read at about 14 of 20 (their coordinators: NFL 14.4, FBS 14.1, FCS 12.0, high school 9.9) and the test staffs at 10, so the world's trusted the coaches' table of what beats what (`trust`) about twice as much. That table was measured on an older engine and rated the deep and intermediate concepts 3-5 yards a snap above the rest against every look (dagger 11.2, Y-cross 11.0, play-action dig 11.0 against mesh 1.8), so the sharper the caller, the more of them he called.
- **The table, rebuilt and centered** (`game/calling.rs`, `values`; `crates/afm-engine/data/call_values.csv`). Rebuilt on this engine at 2,000 snaps a cell (it was 400, at which one cell could be off by a yard or more), and each pass concept's row is now centered on its own average over the looks, as the runs' rows already were: a sharp caller leans toward what beats the looks he expects, not toward the concepts that gain the most everywhere. The defense's coverage choice is unchanged (its costs all move by the same amount). Proposed, not confirmed.
- **Test staffs like the world's** (`game/synthetic.rs`, `finish_team`). The test teams' play callers now read and adapt around the level's own (`coach_norm` - 1: NFL 14, FBS 13, FCS 12, small colleges 11, high school 8; spread 2.5), as their head coaches have since minor bug 140, so `match_check` sees what the world's callers do. With the old table this alone took the test teams back to 15.6% deep. Proposed, not confirmed.
- **The silent count stands first.** A road receiver waits at the line for `SILENT_RELEASE` (0.38 s × crowd × focus) before his footwork; it was 0.3 s and he then ran, which the release made worth less (above, "Home field").
- **Season lines (93).** The world added each pro's playoff games into his season line, so a Super Bowl team's passer threw for 21 games and counted them in his 4,000-yard seasons, records and career totals. Playoff lines are now kept apart (`ProSeason::playoffs`; `world/pro/games.rs`, `record`), as real season lines are.
- **`match_check`.** Yards an attempt are now gross, before sacks, as the real figure is (the team's passing yards are net of sacks); a table of targets by route group against NGS 2023-2025 (share, catch rate, yards a target, air yards, time to throw; `data/real-world/scripts/route_depth.py`).

Measured over 6,000 `match_check` games a level (seed 11). Base: the branch's start (3f875ea) with the old test staffs; release: the release, slant and deep-ball changes with the old test staffs; now: everything, with test staffs like the world's.

| NFL | base | release | now | real |
|---|---|---|---|---|
| points a team game | 25.0 | 22.4 | 20.7 | 22.5 |
| pass attempts | 33.6 | 33.4 | 33.9 | 33.3 |
| completion | 64.0% | 64.1% | 65.7% | 64.5% |
| yards an attempt (gross) | about 8.0 | 7.21 | 6.64 | 7.05 |
| passing touchdowns | 1.84 | 1.52 | 1.35 | 1.46 |
| air yards < 0 / 0-9 / 10-19 / 20+ | 16.2 / 36.2 / 32.0 / 15.5% | 16.1 / 46.6 / 23.7 / 13.6% | 19.6 / 48.8 / 20.7 / 10.9% | 17.6 / 50.1 / 20.7 / 11.5% |
| completion by depth | 79 / 71 / 59 / 42% | 80 / 72 / 53 / 39% | 80 / 72 / 53 / 36% | 79 / 71 / 55 / 36% |
| sack rate | 6.2% | 6.1% | 5.6% | 6.8% |
| time to throw | 2.55 s | 2.55 s | 2.47 s | 2.71 s |
| pressure | 32.8% | 32.7% | 33.9% | 28.3% |
| tight end targets | 11.5% | 13.2% | 13.5% | 21.9% |
| home margin | 2.2 (se 0.22) | 2.2 (se 0.22) | 2.3 (se 0.21) | 2.1 |

Targets by route now (share, real): go, fade and seam 4.5% (8.1%), post 4.8% (4.7%), corner 4.0% (4.2%), dig, in and cross 9.2% (9.0%), slant 5.8% (6.2%), drag 6.2% (6.8%), screen 9.9% (10.5%); with the old table and world-like staffs the posts were 9.2% and the digs 15.2%.

FBS now: points 18.4 a team game (real 27.0, mostly the run game: 4.0 yards a carry against 5.1, which Cain kept as it is on 2026-10-19), yards an attempt 6.65 gross (real 7.29; college sacks count as runs, so real college passing yards are gross), passing touchdowns 1.18 (real 1.57), completion 60.9% (real 60.6%), 20+ air yards 10.3% of targets, home margin 2.8 (se 0.25; real 2.4); at the base 21.1 points, about 7.7 yards an attempt, 1.48 touchdowns, 58.5%. High school (2,000 games): points 16.8 at the base, 15.8 now. Yards an attempt in `match_check` before this branch were net of sacks, so the bases above are estimated from its sack counts at about 6 yards a sack.

Why the test teams now pass for less than real with the depth mix at real: yards after the catch, 4.3 a completion against the real 5.2 (the world's 4.0), short on every route (slants 1.2 against 4.6, screens 7.4 against 9.6, from `nfl_route_depth.json`'s yards a target, catch rate and air yards). The deep throws had covered it: minor bug 162, fixed next (below, "Yards after the catch").

The world (93 and 135): a 15-season world at a quarter's scale (seed 2026), against the same world at the branch's start. NFL throws at 20+ air yards 19.0% to 12.7% of attempts (real 11.5%), air yards an attempt 12.6 to 9.1, completion 60% to 63% (real 64.5%), yards an attempt 8.6 to 6.7 (qualified passers; real 7.15), 4,000-yard passers 17-19 to 4-5 a year in 2022-2025 (real 6-10, mean 7.75), the top passing season 6,500-7,080 yards to 4,500-5,060 (real record 5,477), 1,000-yard receivers 46-59 to 10-16 (real 20-28), sacks 6.2-6.6% to 4.6-5.1% of dropbacks (real 6.8%). FBS points 25.7 to 21.1 a team game (real 27.0), completion 58% to 61% (real 60.6%). So passing volume went from far over real to a little under it, for the yards after the catch (4.2-4.4 a catch in the world, real 5.2): minor bug 162 (below). The world before this fix (release and slant only, the old table) threw 19.4% at 20+ yards (the book's `G8.nfl_deep_share`) with 6-13 4,000-yard passers a year.

Still off, not touched: go routes caught at 33 air yards (real 25) and thrown to 4.5% of the time (real 8.1%), posts and corners at 23-25 (real 19-20), digs and crossers at 15.5 (real 12.5); time to throw 2.47 s (real 2.71) and pressure 33.9% (real 28.3%); tight end targets (minor bug 137); NFL yards a carry 3.9 on the test rosters (real 4.5; the world's runs sit near real). Proposed, not confirmed: the release's time and pace, the slant's shape, the deep ball's 3.5% a yard, the 0.38 s silent count, the centered table and the test staffs' level.

## Yards after the catch (minor bug 162, 2026-10-31)

Found while fixing 135: with NFL throws at their real depth, passing ran a little under real because yards after the catch ran a yard short, at every depth.

- **Why.** A free defender in space more than 3 yards past the line got his tackle try from 2.5 yards (`OPEN_REACH`, plus up to 0.4 for a sure tackler and his arms): a full-length dive, from anywhere around the runner. So the nearest defender tackled a receiver at the catch from up to three yards away (a slant receiver caught 2.4-2.7 yards from a linebacker sitting behind him went down where he caught it: in the world 43% of slant catches gained under a yard after the catch), and second-level tackles on runs came as early. The reach was raised from 2.2 to 2.5 against long runs (above), which hid the yards lost everywhere else.
- **The fix** (`game/sim.rs`, `SCRIMMAGE_REACH` 2.0): on scrimmage plays a free man's reach in space is 2.0 yards, arm's length and a lunge step; returns keep 2.5, which the return fixes of minor bug 139 were measured on. Everything else in the try and the miss is unchanged. Proposed, not confirmed.

Measured over 6,000 `match_check nfl` games (seed 11), before and after:

| NFL | before | after | real |
|---|---|---|---|
| yards after the catch | 4.29 | 4.86 | 5.20 |
| by air yards < 0 / 0-9 / 10-19 / 20+ | 7.30 / 3.13 / 2.70 / 3.61 | 7.69 / 3.62 / 3.34 / 4.55 | 9.05 / 4.12 / 3.69 / 5.61 |
| yards an attempt (gross) | 6.63 | 6.98 | 7.05 |
| yards a carry | 3.87 | 4.37 | 4.50 |
| runs of 10+ yards | 4.4% | 6.5% | 11.6% |
| runs of 20-39 / 40+ yards | 0.8 / 0.5% | 1.1 / 0.9% | 1.8 / 0.5% |
| points a team game | 20.6 | 23.1 | 22.5 |
| passing / rushing touchdowns | 1.34 / 0.66 | 1.54 / 0.84 | 1.46 / 0.91 |
| third downs converted | 37.5% | 38.3% | 39.8% |

Real yards after the catch by depth from nflverse 2021-2025 (`nfl_situations.json`, `pass_by_air_yards`). FBS (3,000 games): points 18.2 to 21.2 (real 27.0), yards a carry 3.95 to 4.48 (real 5.12), yards an attempt 6.63 to 7.04 (real 7.29). High school (2,000 games): points 15.7 to 17.8, yards a carry 4.80 to 5.39.

The world: the same 15-season quarter world as above (seed 2026), before and after. NFL yards after the catch 4.4 to 4.9 a catch in 2025 (0-9 air yards 3.3 to 3.9, 20+ 3.6 to 4.9), points 19.9 to 22.8 a team game (real 22.5), yards an attempt 6.71 to 7.06 (real 7.05), yards a carry 3.99 to 4.69 (real 4.50; against 8+ in the box 4.27 to 4.76, real 3.50, minor bug 136), third downs 36.4% to 38.5% (real 39.8%), 4,000-yard passers 4-7 a year in 2022-2025 (real 6-10), 1,000-yard receivers 11-20 (real 20-28), the receiving leader 1,274 to 1,371 yards (real 1,811). FBS points 21.1 to 24.1 (real 27.0), yards a carry 4.73 to 5.33 (real 5.12), the receiving leader 912 to 1,328 (real 1,360). In 2025's NFL plays, slants gain 2.0 to 2.8 yards after the catch, drags 2.7 to 3.7, digs 3.2 to 3.7.

Tried and dropped (each over 4,000 games): a reach that shrinks with the runner's speed away from the tackler (yards after the catch at real by depth, but return touchdowns doubled); with the gap's opening speed instead (almost no effect); a reach that grows with the tackler's own speed toward the runner (return touchdowns to real, but punt returns of 20+ yards fell from 3.8% to 2.5%, real 8%).

Still off: runs past 20 yards go past 40 about four times in ten, as they already did at 2.5 (real about two in ten). The shorter reach lifts all runs, so 40+ runs now come 0.9% of carries against 0.5% real. Not the blocks downfield (a defender coming off his block near the runner lowered all long runs alike), not the deep safety's fit depth (deeper fills only moved tackles from 4-9 yards to 10-19) and not the pursuit angle: past the second level the chasers are behind the runner and close about a yard a second. Logged as minor bug 163 and fixed in the next section. Also still short: slants (about 1.4 yards after the catch against 4.6; caught at 7.7 air yards against 6.2), drags and screens.

## Long runs (minor bug 163, 2026-10-31)

Of NFL designed runs that reach 20 yards, 45% went past 40 in the engine; real is 21%.

- **Real long runs** (nflverse play-by-play 2022-2024, regular season, designed runs without kneels): 2.34% of carries reach 20 yards and 0.50% reach 40. Of the runs past 20, 40% end in the next five yards, 30% go out of bounds and 20% score. Inside runs are no different: up the middle or over a guard, 21% of the runs past 20 go past 40 and 37-44% end before 25. Runs to the end reach 20 most often (3.8% of them, against 1.5% up the middle).
- **The engine's** (4,000 `match_check nfl` games, every designed run traced at the 10 and the 20): the tosses and jet sweeps, run at the sideline, were already real (21% of their runs past 20 went past 40, 35% ended out of bounds). The inside runs were the bug: 41-64% of inside zone, power, counter, draw, trap and iso runs past 20 went past 40, 3-14% went out of bounds and 36-53% scored. On the runs that went 40+, the runner at the 10 had 0.12 free defenders ahead of him; the corners and the nickel had been in a receiver's block on nine in ten of them and half were still in it, behind him. At the 20 every defender was 7 to 10 yards behind him, so it was a footrace he won. The open-field tackling itself is real: free defenders miss about 10% of their tries on backs past the line, at every depth, like PFF's missed tackle rates (from memory).
- **The check:** the same games with backs that no block can hold bring the 40+ share to 20%, real (but runs of 10+ yards fall to 2.9%), so the blocks on the backs are the cause, not the chase.
- **The fix** (`game/sim.rs`, proposed, not confirmed): a block in space holds a back only while the runner comes at him. Once the runner is past the line and more than 3 yards to his side (`SPACE_BLOCK_GAP`), a corner, nickel or safety in a block works off it, at 0.6 a tick (`SPACE_BLOCK_LEAVE`, about a tenth of a second), and pursues: a receiver's stalk block mirrors a man and can't hold one who runs around it. The last man in front of the runner takes a deeper angle, 1.4 times the meeting point along the runner's path instead of 1.1 (`LAST_MAN_LEAD`), so he keeps the runner in front of him and inside while the pursuit comes.

Measured over 6,000 `match_check nfl` games (seed 11), before and after:

| NFL | before | after | real |
|---|---|---|---|
| designed runs of 10-19 / 20-39 / 40+ yards | 5.7 / 1.1 / 0.9% | 5.4 / 1.2 / 0.5% | 8.2 / 1.8 / 0.48% |
| share of runs past 20 that go past 40 | 45% | 29% | 21% |
| yards a carry | 4.37 | 4.20 | 4.50 (designed runs 4.29) |
| kickoff / punt return touchdowns a team game | 0.020 / 0.019 | 0.014 / 0.009 | 0.012 / 0.012 |
| yards after the catch | 4.86 | 4.88 | 5.20 |
| yards an attempt (gross) | 6.98 | 6.96 | 7.05 |
| points a team game | 23.1 | 22.6 | 22.5 |

The deeper angle also brings return touchdowns to real (minor bug 139: kick returns 0.022-0.028 against 0.012). FBS (4,000 games): runs of 40+ 0.8% to 0.5% of designed runs, the 40+ share of runs past 20 36% to 28%, yards a carry 4.49 to 4.31 (real 5.12), points 21.4 to 20.6 (real 27.0; these rosters score low, see above).

The world: the same 15-season quarter world as above (seed 2026), before and after. In 2025's NFL designed runs, 40+ yards 0.9% to 0.4% (real 0.48%), 20-39 1.6% to 1.3% (real 1.8%), 10-19 7.1% to 7.6% (real 8.2%), the 40+ share of runs past 20 25% (real 21%; 31% for inside runs, 18% outside), 21% of runs past 20 score (real 20%) and 16% end out of bounds (real 30%), designed yards a carry 4.70 to 4.20 (real 4.29). The book: NFL yards a carry 4.69 to 4.33 (real 4.50; the gap left is the stuffs, minor bug 164), return touchdowns 0.042 to 0.023 a team game (real 0.024), plays ending out of bounds 8.2% (real 10.7%; 5.8% on the quarter world minor bug 141 was found on), the spread of backs' yards a carry 0.70 (real 0.57; 0.81 after minor bug 136's fix), against 8+ in the box 4.76 to 4.65 (real 3.50), points 22.8 to 22.6 (real 22.5), yards an attempt 7.06 to 7.16 (real 7.05), third downs 38.5% to 39.9% (real 39.8%). FBS yards a carry 5.33 to 5.12 (real 5.12), FBS points 24.1 to 22.9 (real 27.0).

Tried and dropped (each over 4,000 games): the runner's pace with the ball (0.90 of his top speed instead of 0.95 brings the 40+ share to 32% and 0.85 to 13%, but real ball carriers reach about their top speed on long runs, from memory of Next Gen Stats); taking the pursuers' meeting time past 4 seconds or cutting it to 2 (no change); a chaser's try from behind made surer (42%); the deep safety breaking down later or coming forward faster (40-44%); escorts that block pursuers less often past 10 yards (43-45%); backs shedding toward a runner within 4-6 yards whoever leads the block (36-40%, and yards a carry fell to 3.1-4.1); run blocks that stop driving the man back after a second (41-43%, and yards a carry rose to 4.8-4.9).

Still off (minor bug 164): the short end. 30.5% of designed runs gain nothing against 18.2% real and 22.9% gain 1-3 yards against 37.1%, while 4-9 yards run 39.5% against 34.2%. When a lineman makes the first tackle the run has gained 1.0 yard (real 2.44), a linebacker 1.7 (real 3.35), and linebackers make 26% of first tackles against 37% (backs 44% against 30%). With the short end short, runs of 10-19 yards (5.4% against 8.2%) and 20-39 (1.2% against 1.8%) stay short too.

## The run game: stuffs, first tackles and the box (minor bugs 164 and 136, 2026-11-04)

NFL designed runs were stuffed 30% of the time (real 17.6%), linemen and linebackers made their stops a yard or two too short, an eighth man in the box barely mattered, and backs' yards a carry spread too wide (0.79-0.84 against 0.57). Real numbers are nflverse play-by-play and participation 2021-24, backs' designed runs, regular season, the first tackler grouped by the role PFF lists (interior and edge are the line, off-ball linebackers the linebackers): line 43.1% of first tackles at 2.50 yards, linebackers 27.8% at 3.69, backs 29.1% at 6.96. `match_check`'s rows used the roster position before, which put 3-4 edge rushers with the linebackers (line 33.0%, linebackers 37.1%), while the engine's EDGE is a lineman.

What the run diagnostic (`AFM_RUNDIAG=1`) showed on main: 48% of backs' runs met their first tackler behind the line; linemen hit at a yard behind it and linebackers at the line, so the yards came in two humps (nothing, and 5-7 yards to a safety) with a hole at 2-4; receivers took defensive ends in their stalk blocks; linebackers were blocked to the whistle 1.5 times a run; a won block drove its man back for as long as it lasted; and a safety rolled into the box fitted at 6.5 yards like any safety, so the extra man made no stops.

What changed (`game/sim.rs`, `game/scrimmage.rs`; every number proposed, not confirmed):

- **Blocks fade.** A man driven back goes back for 2 seconds at most (`RUN_PUSH_BACK`, at most 1.6 yards), and a defender driving his blocker into the backfield does it for 1 second, still sliding toward the runner (`RUN_PUSH_UP`).
- **Linemen make the stop as the runner goes by.** Any block not sealed pulls the defender toward the runner within 2.2 yards at a full 2 a second at least (`SHED_RUNNER` 1.0, with leverage only and at 0.2-1.5 before); a second-level man feels him from 3.5 yards and pulls harder (`SHED_SECOND`). The blocker starts a little further ahead (w0 -0.4, was -0.1) so the runs still go.
- **Linebackers fill past the line.** They fill to 2 yards past it (was half a yard), hold 1.5 past it once they leave the fill instead of chasing the back into the backfield, and stop at their floor and let him come. The phone booth (always hit) is now only within 1.5 yards of the line, so a waiting linebacker can slip a climbing blocker (`PHONE_BOOTH`). Receivers no longer stalk down linemen.
- **The box counts.** A back inside 7 yards and 7.5 to the side of the ball (the box count) fits at 4.5 and attacks once the runner is 1.5 past the line; the other deep backs fit at 8.5 and attack at 3.5, the post's numbers (were 6.5 and 2.5).
- **The fall forward.** The pile moves at 3.0 (was 2.2), the runner falls 0.3 s of its momentum (was 0.25) and his body reaches up to 1.05 yards (was 0.9).

6,000 `match_check nfl` games (seed 11), main and after:

| NFL | main | after | real |
|---|---|---|---|
| backs' designed runs stuffed (0 or less) | 29.9% | 16.7% | 17.6% |
| runs of 1-3 / 4-9 / 10-19 / 20-39 / 40+ yards | 24.1 / 36.4 / 5.5 / 1.3 / 0.6% | 35.3 / 37.9 / 6.0 / 1.0 / 0.4% | 37.1 / 34.2 / 8.2 / 1.8 / 0.5% |
| first tackle: line, share at yards | 29.5% at 0.81 | 42.4% at 2.08 | 43.1% at 2.50 |
| first tackle: linebackers | 28.8% at 1.50 | 21.3% at 2.80 | 27.8% at 3.69 |
| first tackle: backs | 41.7% at 6.67 | 36.3% at 6.51 | 29.1% at 6.96 |
| yards a carry (backs' designed runs) | 4.13 (3.83) | 4.38 (4.11) | 4.50 (4.29) |
| run EPA | -0.168 | -0.085 | -0.050 |
| neutral downs, 6 / 7 / 8 / 9 in the box | 4.11 / 3.99 / 3.85 / 3.36 | 4.39 / 4.29 / 3.95 / 3.76 | 4.75 / 4.64 / 4.27 / 3.76 |
| 2 or less to go, 6 / 7 / 8 / 9 in the box | 4.23 / 3.88 / 3.37 / 1.33 | 4.32 / 4.08 / 3.42 / 1.73 | 4.18 / 3.45 / 2.79 / 1.13 |
| all runs, 6 or fewer against 8 or more | -0.56 | -0.71 | -1.26 |
| team seasons' yards a carry, sd | 0.77 | 0.59 | 0.45 |
| backs' 204-carry blocks, sd | 0.84 | 0.67 | 0.57 |
| yards after the catch | 4.81 | 5.09 | 5.20 |
| yards an attempt | 7.03 | 7.18 | 7.05 |
| third downs | 38.7% | 41.7% | 39.8% |
| points a team game | 22.9 | 23.9 | 22.5 |

Why the points rose: main matched real points only because its runs lost 0.17 EPA a carry; with runs near real (-0.085), the passing side's small excess shows (yards an attempt and third downs). The fall forward also gives receivers about a quarter yard after the catch (bug 162 had them a yard short).

The world: the released seed-1 world played one season on the engine (`play_on ... 365 ... engine`), main and after: NFL backs with 120+ carries 37 and 49 (real about 40 a season), their yards a carry 3.97 and 4.19 (real 4.32), spread 0.79 and 0.56 (real 0.57); the league's yards a carry 4.14 and 4.36, yards an attempt 7.25 and 7.33.

FBS (2,000 games): yards a carry 4.46 to 4.79 (real 5.12), run EPA -0.142 to -0.059, points 20.9 to 22.4 (real 27.0), yards an attempt 7.06 to 7.28 (real 7.29), third downs 35.2% to 38.8% (real 40.3%). High school (2,000 games): yards a carry 5.16 to 5.74, points 16.8 to 17.9 (no real target).

Tried and dropped (1,000 games each): a wider or surer arm grab from a blocked man (no change: the runner rarely passes within its reach); a head start for every second-level block (more early sheds everywhere, linebackers 22%); a slide of the whole fight toward the runner's track (more stuffs by linemen); leading the linebacker's fill by the runner's sideways speed (fewer yards, no more linebacker stops); a safety in the box chasing straight at the runner (stuffs by backs 15%, real 11%).

Still off: linebackers make 21% of first tackles (real 28%) and their stops come 0.9 yards short, so backs make too many (36%, real 29%); runs of 10-39 yards are still short (7.0% against 10.0%), which is most of the 0.18 yards a carry still missing; short yardage gains too much against 7 and 8 in the box; light boxes gain too little (5 in the box 4.17, real 5.75), so light against stacked is -0.71 against -1.26.

## Passing, the sideline and the pocket (minor bugs 137, 138 and 141, 2026-11-04)

Three passing gaps from the trial 10 book. NFL wide receivers drew 68.7% of targets in `match_check` (real 59.3%), tight ends 12.8% (real 21.9%), backs 18.5% (real 18.1%). Quarterbacks threw the ball away on 0.4% of attempts (real about 3%: FTN charting 2022-24 has 3.5% of dropbacks), FBS teams took 2.20 sacks a game (real 2.00, cfbfastR 2022-24) and college sacks per pressure ran 0.21 against the NFL's 0.15. NFL plays ended out of bounds 5.9% of the time (real 10.7%: completions 16.2% against 20.7%, designed runs 0.8% against 5.5%). Real NFL numbers are nflverse play-by-play and participation 2021-25 unless a line says otherwise.

What was wrong:

- **Tight ends ran the wrong routes.** They ran a route on 20% of pass snaps but drew 13% of targets (0.13 targets a route, wide receivers 0.22) and were the first read 5% of the time. The library gave them sits, flats and blocks: they ran no posts (real NFL targets on posts: 19% to tight ends), 2% of corners (real 26%) and no wheels (real 27%).
- **NFL teams went four wide like a college spread.** 19% of NFL dropbacks came from 10 personnel (real 1.0%, nflverse participation 2023-24), so a tight end wasn't even on the field.
- **Nobody gave up on a play.** Past his clock a passer forced the ball to anyone within a step of his man (window -1.2 or more). The throwaway chance was 0.3 of the formula, and a rusher who could reach him within the whole throwing motion stopped it, so almost every throwaway try in the pocket failed.
- **No scramble drill.** A passer who didn't run stayed in the pocket: there was no way to break out with his eyes downfield, so nothing ended outside the pocket but scrambles and sacks.
- **Tacklers pushed runners out only from 6 yards of the sideline.**

What changed (`game/playbook.rs`, `game/calling.rs`, `game/scrimmage.rs`, `game/sim.rs`; every number proposed, not confirmed):

- **Tight end routes.** Eight concepts give the tight end a real route: slant-flat (slant), flood (the 11-yard out, read first), Y-cross (read first), the play-action shot (read second), the play-action dig (a 10-yard post), fades (slant), drive (the drag, read first) and shallow cross (the 10-yard dig, read second).
- **The NFL's 10 personnel.** NFL play callers weigh 10 personnel at a tenth of college's and stay in 11 when they hurry (95%, was 70%) (`pick_personnel`).
- **Giving up.** With his best man still covered (window below 0) when he would force it, he gives up with chance clamp(0.8 + 0.015 × (sense - 75), 0.05, 0.95), sense the mean of Decisions and Football IQ on the passer's scale (`GIVE_UP`). From then he throws it away as soon as he can, or runs if a lane opens (three times as readily).
- **The flick.** A throwaway is stopped only by a rusher who reaches him within half the throwing motion, and the chance a tenth of a second is the full 0.06 + 0.003 × pro(Decisions) + 0.12 outside the pocket (was 0.3 × that).
- **The scramble drill.** With a lane, nothing open or pressure above 0.5, and 1.6+ seconds gone, a passer breaks out of the pocket at 0.15 a tenth of a second × clamp(1 - 0.5 × lean(Scramble), 0.3, 1.7) (a runner mostly takes off instead), toward the side with no free rusher, never within 5 yards of the sideline (`EXTEND`). Out there he takes whoever comes open, throws it away legally, or after 1.2 s runs three times as readily (`EXTEND_RUN`).
- **Pushed out.** A tackler within 8 yards of the sideline can drive the runner out (`PUSH_OUT`, was 6).
- The coaches' call table is rebuilt for the new routes (2,000 snaps a cell).

2,000 `match_check` games at each level, main and after:

| | main | after | real |
|---|---|---|---|
| NFL targets to WR / TE / RB | 68.7 / 12.8 / 18.5% | 65.6 / 17.2 / 17.2% | 59.3 / 21.9 / 18.1% |
| NFL pass snaps in 10 personnel | 18.9% | about 3% | 1.0% |
| NFL plays ending out of bounds | 5.9% | 6.6% | 10.7% |
| completions / designed runs out of bounds | 16.2 / 0.8% | 18.2 / 1.0% | 20.7 / 5.5% |
| NFL throwaways an attempt | 0.4% | 2.3% | about 3% |
| NFL intentional grounding a team game | 0.003 | 0.024 | 0.070 |
| NFL scramble rate | 5.0% | 4.8% | 4.9% |
| NFL sacks a team game | 1.87 | 1.90 | 2.41 |
| NFL sacks per pressure | 0.150 | 0.153 | 0.139 |
| NFL completion % | 66.0% | 65.0% | 64.5% |
| NFL yards an attempt | 7.17 | 7.14 | 7.05 |
| NFL interceptions a team game | 0.85 | 0.81 | 0.76 |
| NFL plays a team game | 62.4 | 63.4 | 61.9 |
| NFL points a team game | 23.7 | 24.4 | 22.5 |
| FBS sacks a team game | 2.20 | 2.01 | 2.00 |
| FBS sacks per pressure | 0.207 | 0.190 | |
| FBS throwaways an attempt | 0.4% | 2.8% | |
| FBS targets to TE | 12.6% | 15.1% | |
| FBS completion % / yards an attempt | 61.3% / 7.28 | 59.9% / 7.12 | 60.6% / 7.29 |
| FBS points a team game | 22.4 | 22.4 | 27.0 |
| High school sacks a team game | 2.31 | 2.21 | |
| High school throwaways an attempt | 0.8% | 2.8% | |

Why: a throwaway is an incomplete attempt, so completion % and yards an attempt fall by about its share, which put the NFL's completion % at real. FBS sacks fell to real because the passer who used to hold it until the rush got home now gives up first or breaks out of the pocket. NFL points rose 0.7: more plays stop the clock (36.0%, was 33.9%), so the NFL runs a play more a team game (stopped-clock time between snaps was already short: 12.6 s against real 15.2), and the rebuilt call table moves callers toward the concepts that gain more now (shallow cross with the tight end's dig went from 5.9 to 9.5 yards a snap in the table; yards an attempt 7.08 before the table, 7.14 after). Scrambles first fell to 4.4% with the give-up alone (the passer threw it away when he used to run); letting a passer who has given up run when a lane opens put them back at 4.8%.

Tried and dropped (400-1,000 games each): pursuers taking an inside-out angle to herd the runner to the sideline (points 27.8 to 38.3); runners stepping out more readily near the sideline (fewer yards a carry and explosive runs); pushing out from 10 yards (completions out 22.4%, past real 20.7%).

Still off:

- **Designed runs end out of bounds 1.0% (real 5.5%).** Wide runs are 27% of runs and only 2.4% of them end out (real end runs about 20%): the carrier's path turns upfield and ends 15+ yards from the sideline about two times in three. Fixing it means bending the run path to the sideline, which reworks the run game tuned in minor bugs 164 and 136.
- **Tight ends draw 17% of targets (real 22%).** Their targets go 9 air yards deep (real 6.4), so most of the targets still missing are short ones. NFL 12 personnel is 12.8% of pass snaps (real 17.6%) and 21 is 8.2% (real 4.9%).
- **NFL sacks 1.90 a team game (real 2.41)**, from before this lane: the ball comes out too soon (time to throw 2.49 s against 2.71, thrown after 3.94 s 2.5% against 10%), the gap minor bug 135 left for the trial.
- **NFL time between snaps on a stopped clock is short** (12.6 s against 15.2, late in halves 6.0 against 8.4), so the NFL runs 63.4 plays a team game (real 61.9), from before this lane; it is minor bug 254.
- In the last diagnostic build the NFL's throwaways came in the pocket about 1.9% of dropbacks against real 1.4 and outside it about 0.5% against 2.1 (FTN charting): the scramble drill gets few passers out before the play is dead.

## What bodies and ratings change: the A/B test fixes (minor bugs 274-289, 2026-11-07)

The A/B tests (`ab_check`, `afm/ab-tests/report.md` in the project folder) move one body number or rating for every player at a position, play the same games on the same seeds, and set the change in a stat against the real NFL's slope (nflverse, PFR and MockDraftable 2018-25, held equal on draft slot) or against how much real regulars differ. Bugs 274-287 are their misses; 288 and 289 are Cain's two yeses to the report's proposals (2026-11-07). Every size here is proposed, not confirmed, fitted so the A/B row lands in the real band.

What was wrong and what changed (`game/scrimmage.rs`, `game/sim.rs`, `game/flow.rs`, `game/kicking.rs`, `game/synthetic.rs`, `links.rs`):

- **A corner's arms barely moved the catch rate he allowed (274).** His reach at the catch point read 0.012 yard an inch of height and 0.02 an inch of arm; now 0.025 and 0.10 (`D_REACH_HEIGHT`, `D_REACH_ARM`). The cornerback research (2026-11-07) corrected the real target: with the depth of target held, height moves the catch rate allowed only -0.13 pts an inch (tall corners cover the deeper routes, bug 300), arms -0.67.
- **A tall, long receiver caught more of his targets; real ones catch fewer (275).** Real tall receivers get the harder balls. The passer now trusts a big man in a tighter window 5+ yards downfield and in the red zone, a window unit every 4 inches of height (arm counting twice) over his level's typical man at his position (`BIG_TRUST`), and the receiver's own catch radius reads half what it did an inch (0.0075 and 0.01).
- **A fast quarterback took fewer sacks; real fast ones take more (276).** Real scramblers hold the ball to extend plays. His clock gains 0.2 s and his hurry waits 0.07 s more a 10 Speed points over his level's typical passer (`LEGS_HOLD`, `LEGS_WAIT`); his choice to take off waits half of that (`LEGS_RUN`): all of it and his scrambles came late and lost their extra yards, none of it and they rose 1.8 times real's slope while his sacks fell to 0.4 times real's.
- **A tall quarterback had fewer batted balls and completed more over the middle (277).** Real batted balls don't move with height. The batted-ball check drops his own height (his level's typical height stays in it), and a tall passer in the pocket trusts a tighter window inside, 0.7 of a window unit every 2 inches over his level's typical passer (`OVER_LINE`).
- **A heavy carrier forced fewer missed tackles; real ones force as many (279).** The first tackler's whiff check read 0.5 Elusiveness, 0.3 Agility and his weight; now 0.8 Elusiveness and 0.2 Speed, with weight and agility left to his burst, braking and cut.
- **A fast receiver drew too few deep targets (280).** Past 15 yards the passer trusts a man who can run under it, 0.4 a 10 points of deep speed over his level's typical receiver, and his own arm the same over his level's typical passer (`DEEP_LEGS`, `DEEP_ARM`, the arm for bug 283).
- **Three ratings swung their stat more than real regulars differ (282).** Corner Discipline in defensive holding (×0.7), the hitter's part in forced fumbles (0.020 a point against the carrier's 0.025, `FUMBLE_HIT`) and Punt Power (0.14 yard a point, was 0.215; the net punt's swing is 0.90 of real regulars' spread, was 1.28).
- **Many ratings barely moved their stat (283), the ones with a clear place:** Arm Strength on deep throws (above), Decisions in the room a passer wants (0.02 a point, was 0.008), Pocket Presence in the sack escape (0.5 on the logit a 10 points), Route Running against man (0.02 s of the defender's lag a point of each man's distance from his position's typical man, was 0.0065 on the raw gap) and through the break (`BREAK_RR`).
- **Defensive tackles were credited 8.6 times PFR's pressures (284).** A pressure was logged when the nearest rusher got within 2.6 yards from the snap, with everyone within 2.8 credited, so a tackle lined up over the center counted next to a quarterback under center (60% of all pressures). Now the nearest rusher within 3.2 yards once 0.6 s are gone, crediting the nearest and any free or winning rusher within 2.6 (`PRESS_NEAR`, `PRESS_FROM`, `PRESS_CAUSE`). It is a label: play reads the passer's felt pressure, not this. Team pressure is 23.3% of dropbacks (PFR 22.2%), and the tackles' rate a snap is 0.6 of the edges' (real 0.6).
- **Heavy defensive tackles pressured more; real heavy ones pressure less (285).** An interior rusher's get-off now reads his Acceleration as his 10-yard split shows it at his weight: 0.38 a pound off his level's typical man at his position. Improved, not closed (below).
- **An edge's 10-yard split drove his pressures; real shows it doesn't once talent is known (286).** An edge on contain takes 0.15 of his get-off from raw Acceleration (was 0.6, the rest to Finesse Rush and Flexibility, `EDGE_BURST`) and half his speed rush's Speed and Acceleration (the rest to Finesse Rush, Flexibility and Hand Use, `EDGE_ARC_LEGS`), both read about his level's typical edge, who rushes as before. Improved, not closed.
- **Consistency wasn't game-to-game form (287).** Each man now draws his form once a game, N(0, 3) rating points on everything, 4.1 at Consistency 4 and 1.9 at 16 (`FORM_SD`). The engine's passers already varied from game to game a little more than real ones (true sd of EPA a dropback 0.167 against nflverse's 0.154), so form stays small: at 5 it added 1.4 points of runs stuffed at the line.
- **A tackle's arm length gave no reach in the hand fight (288, Cain's yes).** A rating point an inch over 34 in his pass set against speed and finesse in the NFL (`block_base`); at the other levels the pivot moves with their typical tackle's arm, so their typical tackle blocks as before.
- **The Scramble habit didn't enter the spy (289, Cain's yes).** The running threat a defense spies adds 0.5 × (Scramble - 10.5) / 9.5 (`qb_spy`).

Two rules keep the levels where they were:

- **Each new read is about the level's typical player** at the position (`synthetic::typical`, `typical_body`: mean ratings and body on 64 synthetic teams a level, the rosters `trait_norm` was measured on). Centred on NFL players, the deep reads took 2 window units off every FBS deep throw and the legs read 0.26 s off every NFL clock: FBS yards an attempt fell from 7.12 to 6.77 and NFL sacks from 1.90 to 1.69. Old reads whose slope changed keep their old value at the level's typical man (the corner's reach, the catch radius, the fumble, the punt, Decisions, the man lag).
- **A base off the trust a passer has in a big or fast man** (0.35 and 0.1 window units, `BIG_BASE`, `DEEP_BASE`; high school takes none off the big man, where 0.35 cut 0.3 points a team game and sent more throws behind the line, `big_base`). He takes his best target, so a trust that differs from man to man makes him throw more often even where it averages zero: without the base the NFL's 20+ yard share went from 11.1% to 12.2%, interceptions from 0.81 to 0.85 a team game and throwaways from 2.3% to 1.7%.

2,000 `match_check` games a level, main and after (real NFL from nflverse 2021-25, PFR for pressure; FBS real from cfbfastR 2022-24):

| | main | after | real |
|---|---|---|---|
| NFL points a team game / sd | 24.4 / 10.45 | 24.5 / 10.83 | 22.5 / 9.9 |
| NFL sacks a team game | 1.90 | 1.89 | 2.41 |
| NFL pressure rate (PFR's count) | 31.8% | 23.3% | 22.2% |
| NFL sacks per pressure | 0.15 | 0.20 | 0.28 |
| NFL completion % / yards an attempt | 65.0% / 7.14 | 65.2% / 7.20 | 64.5% / 7.05 |
| NFL interceptions a team game | 0.81 | 0.81 | 0.76 |
| NFL 20+ yard share of throws | 11.1% | 11.2% | 11.5% |
| NFL scramble rate / throwaways an attempt | 4.8% / 2.3% | 5.0% / 2.1% | 4.9% / about 3% |
| NFL targets to tight ends | 17.2% | 17.8% | 21.9% |
| NFL runs for 0 or less | 19.4% | 20.2% | 18.2% |
| NFL offensive holding a team game | 1.42 | 1.49 | 1.26 |
| FBS points a team game | 22.4 | 22.4 | 27.0 |
| FBS sacks a team game | 2.01 | 2.11 | 2.00 |
| FBS completion % / yards an attempt | 59.9% / 7.12 | 60.3% / 7.15 | 60.6% / 7.29 |
| FBS interceptions a team game | 0.66 | 0.69 | 0.80 |
| High school points / yards an attempt / sacks | 18.3 / 6.42 / 2.21 | 17.7 / 6.39 / 2.22 | |

The A/B rows after the fixes, NFL, 2,000 games an arm (high against low; real held equal):

| Bug | What moves | Stat | Engine | Real (band) | |
|---|---|---|---|---|---|
| 274 | corner height, an inch | catch rate allowed | -0.20 pts | -0.13 (-0.42 to +0.17), depth held | in band |
| 274 | corner arm, an inch | catch rate allowed | -0.87 pts | -0.67 (-0.14 to -1.21), depth held | in band |
| 274 | corner arm, an inch | breakups | +0.93 pts | +0.44 (+0.06 to +0.83) | at the edge |
| 275 | receiver height / arm, an inch | catch rate | -0.51 / -1.00 pts | -0.61 / -1.31 | in band |
| 275 | receiver height, an inch | red zone touchdowns a target | +0.17 pts | +0.57 (+0.10 to +1.04) | in band |
| 276 | QB forty, 0.1 s slower | scrambles / yards a scramble / sacks | -0.99 pts / -0.12 / -0.25 pts | -0.82 / -0.22 / -0.43 | all in band |
| 277 | QB height, an inch | batted passes / completion over the middle | +0.01 / -0.59 pts | +0.01 / -0.64 | flat, in band |
| 278 | back's forty, 0.1 s slower | runs of 20+ | -0.16 pts | -0.48 | 0.3× (waits on 292) |
| 279 | back's weight, 10 lb | missed tackles forced / yards after contact | +0.05 pts / +0.04 | +0.20 / +0.06 | flat, in band |
| 279 | back's weight, 10 lb | yards before contact | -0.04 | -0.12 (-0.05 to -0.20) | 0.3× (main -0.07, bug 304) |
| 279 | back's 3-cone, 0.1 s slower | missed tackles forced | -0.20 pts | +0.29 (-0.05 to +0.64) | miss (main -0.64) |
| 280 | receiver forty, 0.1 s slower | share of targets 20+ yards | -2.11 pts | -2.85 (-1.86 to -3.85) | in band |
| 281 | corner forty, 0.1 s slower | depth of targets on him | +0.01 (flat) | -0.33 | miss (role) |
| 282 | corner Discipline / safety Hitting / Punt Power ±15 | holding / forced fumbles / net punt | 0.85 / 0.80 / 0.85 of real regulars' spread | 0.1 to 1.0 | in range |
| 283 | Arm Strength ±15 | air yards / 20+ share | 0.35 / 0.41 of the spread | 0.1 to 1.0 | in range |
| 283 | Pocket Presence, Route Running ±15 | sacks / separation | 0.11 / 0.11 | 0.1 to 1.0 | in range |
| 283 | Decisions ±15 | time to throw / picks / sacks | 0.05 / 0.07 / 0.01 | 0.1 to 1.0 | still small |
| 285 | DT weight, 10 lb | pressures a defense snap | +0.42 pts | -0.22 (-0.15 to -0.29) | miss |
| 286 | edge 10-yard split, 0.1 s slower | pressures a defense snap | -1.92 pts | +0.49 (-0.01 to +0.99) | miss |
| 286 | edge forty / weight | pressures a defense snap | -0.18 pts a 0.1 s / -0.42 a 10 lb | -0.04 / -0.02 | miss |
| 287 | everyone's Consistency, 4 against 16 | QB's game-to-game EPA form | -0.012 | | no clear effect yet |
| 288 | tackle arm, 32.5 to 35.5 in | his man's pressures a pass block | -0.25 pts | | the right way (was flat) |

Raw rows: `afm/ab-tests/batch9/` in the project folder.

Expected completions (`game::stats::XCOMP`) refitted at every level with `xcomp_fit -- 600`: the pressure flag moved, so the old weights read CPOE -0.5 to +0.3. The analysts' tables (`decide_fit -- 1500 1`), expected rush and YAC (`xyards_fit -- 600`) and expected pass rate (`xpass_fit -- 600 7`) were refitted on the same engine; none of them feeds play. The coaches' call table was not rebuilt: it is played between two average NFL teams, where every new read is zero by construction.

Still off:

- **285, heavy defensive tackles still pressure more** (+0.42 pts a 10 lb, real -0.22). From 284 to 307 lb the slope is +0.11; the step comes above that (3.05% to 4.71% of snaps at 330 lb), from the Anchor and Battering ram links and the power rush's 0.08 a pound, which by design are the bull rush. Real's negative slope is likely role: heavy tackles are two-gap noses who come off the field on passing downs. A passing-down package is the likely fix.
- **286, the edge's split still drives his pressures** (-1.92 pts a 0.1 s, main -1.97; real +0.49), and his weight now costs more (-0.42 a 10 lb, main -0.24, real -0.02): the new pressure count credits the rusher who wins, and a heavy edge's power wins come slower than a light one's arc. Moving his get-off and arc to rush craft barely moved the split, so the rest likely sits in how fast he covers the ground, not in the rush scores.
- **278, a fast back's long runs** waits on bug 292 (safeties' run tackles, proposal 4).
- **281, fast corners see shallower targets**: real fast corners are the ones sent to cover deep threats; the engine's corners keep their spots whatever their speed, so it belongs with who covers whom (bug 300, proposal C1 of the cornerback research).
- **A heavy back's yards before contact** fall 0.04 a 10 lb (real 0.12, main 0.07): his weight used to cost him the first tackler's whiff, which the real broken-tackle numbers say it shouldn't (279). Real heavy backs reach the line slower; logged as minor bug 304.
- **Long corners gain at the catch without their flag cost** (bug 301: real long and heavy corners draw more holding). The cornerback research says fix them together (proposals C2 and C3); C3 waits with C1.
- **FBS sacks 2.11 a team game** (main 2.01, real 2.00): fast passers holding the ball add more sacks than slow ones save. NFL sacks stay under real (1.89 against 2.41), the gap minor bug 135 left.
- **The score spread widened** (NFL sd 10.83, main 10.45, real 9.9): more of a game rides on who the players are (the trust reads, form).
- **High school points fell 0.5** (18.3 to 17.7, no real target): form is a weakest-link cost (a bad day on the line hurts more than a good day helps), 0.4 of it in high school; the rest is noise at 2,000 games.
- **Runs stuffed at the line rose 0.8 points** (form; real 18.2%) and NFL offensive holding 1.49 a team game (main 1.42, real 1.26).

## Inside runs, the box and the carrier's spread (minor bugs 253, 342 and 334, 2026-11-08)

The batch before the Jan 1 rebuild (gate row 13). Real numbers are nflverse play-by-play and participation 2021-25 (`data/real-world/engine_targets.json`): designed runs by where they crossed (outside the tackles 5.06 a carry on 23.1% of runs, inside 4.05) and by the box (6 or fewer / 7 / 8 or more: 45.9 / 36.3 / 16.0% of runs at 4.73 / 4.22 / 3.40 a carry).

What was wrong on main (4,000 `match_check nfl` games, `AFM_RUNDIAG=1`):

- **Outside runs gained 3 yards a carry more than inside ones (253):** outside 6.05, inside 3.08 (real 1.0 apart). Nobody turned a wide run back in: the back on that side kept his deep fit while the runner got outside the box, and inside runs died at the line (linemen made 40% of first tackles at 1.96 yards, real 43% at 2.50).
- **Eight or more in the box on a quarter of runs (342):** 34.2 / 41.1 / 24.7%. Motion did it: against jet or across motion the strong safety spun down to 5.5 yards, inside the box count, whatever his depth before; and in zone the defender over the jet man lined up where he was in mid-motion, inside the tackles.
- **A back's broken tackles followed him from block to block about twice as much as real (334):** over two 182-carry blocks, r 0.44 (real 0.21), sd 0.041 a carry (real 0.030, chance alone 0.029). The miss and break-tackle checks read the whole gap between his evade and strength scores and the typical back's.

What changed (`game/scrimmage.rs`, `game/sim.rs`; every size proposed, not confirmed):

- **The force.** Once the runner is 4 yards outside the ball on a back's side (`FORCE_WIDE`), that back (not a deep zone) takes the box fit and attacks the edge, and a corner on that side stops holding his outside leverage (`defend`; 3 and 5 yards moved outside runs about 0.1 a carry either way).
- **The run block starts further ahead** (w -0.75 for runs, was -0.4, `RUN_BLOCK_START`) and **a lineman on a block sheds a little less as the runner goes by** (`SHED_RUNNER` 0.9, was 1.0), so the stops at the line come later. A start of -0.8 alone barely moved more (4.44 a carry); `SHED_RUNNER` 0.5-0.7 alone took linemen to 33-36% of first tackles.
- **The strong safety spins at his own depth** (`ss_depth`, the depth he had before the motion: the typical man just outside the box, a hitter inside it), and **zone defenders set to the jet man's spot before the motion** (`align_defense`).
- **The carrier's spread:** the miss and broken-tackle checks read 0.45 of his gap from his level's typical man at his position (`CARRIER_SPREAD`), who evades and breaks tackles as before. Since 2026-12-09 they read his whole gap ("Backs' yards after contact" below).

4,000 `match_check nfl` games, main and after:

| NFL designed runs | main | after | real |
|---|---|---|---|
| yards a carry | 4.28 | 4.52 | 4.50 |
| inside / outside the tackles | 3.08 / 6.05 | 3.64 / 5.81 | 4.05 / 5.06 |
| crossing outside the tackles | 29.1% | 27.6% | 23.1% |
| 0 or less / 1-3 / 4-9 yards | 22.6 / 35.2 / 32.1% | 18.6 / 33.4 / 38.5% | 18.2 / 37.1 / 34.2% |
| 10-19 / 20-39 / 40+ yards | 8.9 / 1.0 / 0.3% | 8.3 / 0.9 / 0.3% | 8.2 / 1.8 / 0.5% |
| box 6 or fewer / 7 / 8 or more, share | 34.2 / 41.1 / 24.7% | 42.4 / 43.2 / 14.4% | 45.9 / 36.3 / 16.0% |
| box 6 or fewer / 7 / 8 or more, a carry | 4.23 / 3.99 / 3.45 | 4.47 / 4.29 / 3.39 | 4.73 / 4.22 / 3.40 |
| first tackle: line | 39.9% at 1.96 | 39.7% at 2.34 | 43.1% at 2.50 |
| first tackle: linebackers | 23.4% at 3.45 | 22.6% at 3.49 | 27.8% at 3.69 |
| first tackle: backs | 31.6% at 6.48 | 32.9% at 6.75 | 29.1% at 6.96 |
| backs' broken tackles over two 182-carry blocks, r | 0.44 | 0.27 | 0.21 |
| yards an attempt | 7.37 | 7.33 | 7.05 |
| points a team game | 24.5 | 25.1 | 22.5 |

Points rise 0.6 with the runs: the passing side's excess (yards an attempt) is the rest, and NFL passing stays as it is for now (Raichel, 2026-10-19). FBS (2,000 games): yards a carry 4.66 to 4.95 (real 5.12), inside 3.33 to 4.05 and outside 6.69 to 6.40, points 22.6 to 23.5 (real 27.0; these rosters score low). High school (2,000 games): 5.54 to 5.86 a carry, points 17.4 to 18.5 (no real target).

Tried and dropped: a contain end who widens with a runner outside him (no change); the carrier's pace in the open field (little change); a pursuer who leads a fast carrier as the typical man runs (no change); the press of the back's legs into the hole, read from his 10-yard split (no change); a linebacker who scrapes over the top by his speed and a slow one who fits under (bug 306: its A/B rows got worse).

Still off: inside runs 0.4 a carry short and outside runs 0.75 long, too many runs cross outside, runs of 20+ are half of real (bug 278), and linebackers still make too few first tackles. The coaches' call table and the expected rush model are refit on the new runs with the other engine lanes before the Jan 1 rebuild (its step 1: `call_values`, `xyards_fit`, `decide_fit`, `xpass_fit`), so the numbers above are on the old table.

After merging the rest of minor bug 283 (#287) and the edge lane (#279, main 1a0024d), 4,000 `match_check nfl` games give the same run rows within noise: 4.50 a carry, inside 3.62 and outside 5.81, the box 42.4 / 43.3 / 14.3% at 3.37 a carry against 8 or more, backs' broken tackles r 0.26 and 7.37 yards an attempt; points fall to 24.3 with the edge lane's sacks (2.33 a team game); FBS 4.94 a carry. Growth from results is refit on this engine (`results_fit -- 2000`): reads on in high school 18, FBS 19, FCS 20, small colleges 20, the NFL 19 (17, 20, 20, 20 and 19 on #287's fit), 32 to 36 rows a level; the rows that flipped sit near t 4 and flip both ways between refits (`docs/reference/how-it-works/development.md`). `results_ab 20000 1`, arm B: a season's overall moves 0.06 points sd (0.07 on #287's fit), a starter season's top skill +0.88 and -0.87 at the 90th and 10th percentiles (±0.93), a named big game in 13.4% of starter seasons (15.5%), a big season in 7.7% (8.5%) and a rough one in 7.6% (8.8%); the NFL's short throws spread 0.0457 (0.047, real 0.037) and carry 0.72 into the next season (0.74, real 0.23).

After merging the edge sack tail (#290, main 6f5f85d), 4,000 `match_check nfl` games give the same run rows within noise once more: 4.53 a carry, inside 3.64 and outside 5.85, the box 42.5 / 43.3 / 14.2% at 3.38 a carry against 8 or more, backs' broken tackles r 0.27 and 7.34 yards an attempt; sacks are 2.17 a team game after that lane (2.33 before) and points 24.7; FBS 4.96 a carry. Growth from results is refit on this engine too: reads on in high school 18, FBS 17, FCS 19, small colleges 19, the NFL 20, 32 to 36 rows a level, and among the 165 rows on in both fits the slope moved 5% at the median. The `results_ab` sizes above were measured on the fit one lane earlier and were not run again.

Measured in the same batch, not fixed (`ab_check`, 2,000 NFL games an arm, seed 1, after the changes above):

- **A fast back's long runs (278):** from a 4.78 to a 4.38 forty, runs of 20+ go 0.80% to 1.28% of his carries, 0.3× real's slope (real held equal +0.48 pts a 0.1 s). The run changes above left it where it was; the carrier's open-field pace and the pursuers' angle on a fast man did not move it.
- **A heavy back's yards before contact (304):** -0.048 yards a carry a 10 lb (real -0.124, band -0.050 to -0.198), just outside the band, as on main (-0.047); missed tackles forced stay flat with weight, as real. The press of his legs into the hole did not move it.
- **A linebacker's speed and run tackles (306):** across the whole position the fast men still collect the run tackles (-0.0017 a defense snap a 0.1 s slower, real +0.0037). Read within the field, against the linebackers beside him (`lb_tk_within`, the way real's same-draft-slot slope is a cross-section), the engine gives -0.2 to -1.0 pts a snap a 0.1 s slower, real +0.37: the miss is in the engine, not the measurement.
- **A corner's speed and target depth (281):** read within the field, against the corners beside him (`cv_adot_within`), the engine gives -0.32 to -0.54 yards a 0.1 s slower (real -0.33, band -0.15 to -0.51), so the miss was the A/B's whole-position read, which can't show a cross-section.

## Edge rushers: bend, arms, strength and rare freaks (E1-E3, minor bugs 286, 328, 330 and 339, 2026-11-08)

The edge research (`afm/ab-tests/research-edge.md` in the project folder) set the engine's edges against 978 real edge seasons (2018-25). Cain said yes to its three proposals on 2026-11-08 with one rule: "it's important to not limit strength or force into this build. A 6'0, lean Aaron Donald should still exist." So nothing here caps a rating, a body or what a combination can reach: every new read is a tilt about the level's typical edge (`synthetic::typical`, `typical_body`), and the size terms add for one body without taking from another. Every size is proposed, not confirmed.

What changed (`game/sim.rs`, `game/scrimmage.rs`, `body.rs`, `links.rs`, `athlete.rs`):

- **E1, bend finishes the rush.** The sack check gives an edge on contain extra reach to the quarterback for Flexibility over the typical edge's, 0.2 yard a 10 points, from -0.3 to +0.6 (`BEND_REACH`): a man who bends the corner flattens to the quarterback. His get-off, arc and speed move read less Flexibility (`EDGE_GETOFF_BEND`, `EDGE_ARC_BEND`, `EDGE_SPEED_BEND`), the rest as Finesse Rush. A tall man's bend counts more at the corner, above the typical edge's height only (`EDGE_TALL_BEND`); a short man's keeps its value. The 3-cone reads more bend (0.45 Agility, 0.2 Acceleration, 0.35 Flexibility; was 0.2 Flexibility), and an edge's 3-cone and shuttle knacks go together 0.7 (`EDGE_KNACK_TOGETHER`), so drafted edges' two drills go together 0.60 (real 0.62; 0.42 before).
- **E2, arms finish for the power rusher and close for the quick one.** Still on his blocker, an edge reaches 0.18 yard an inch of arm over the typical edge's, scaled by his weight (none at 13 lb under the typical, up to three times at 26 over; `ARM_REACH`). On a run, a quick edge's long arms reach 0.15 yard an inch farther as he closes, one step for each 0.15 s his forty beats the typical edge's, up to two (`close_reach`, `EDGE_CLOSE_REACH`). Short-armed and slow men lose nothing. The run reach is half the first size: at 0.3 yard every edge's arms added +0.27 pts of run tackles a defense snap an inch (main +0.10, real +0.08, band -0.04 to +0.21).
- **E3, strength pays with mass.** The power move adds 0.3 a Strength point over the typical edge's for each 10 lb over the typical edge's weight, up to 20 lb (`EDGE_STRENGTH_MASS`, `EDGE_MASS_SPAN`). At or below the typical weight Strength keeps its full value. Without the 20 lb span, 295 lb men at edge reached 34 sacks a season.
- **339, too few pressures ended in a sack.** Every rusher's reach in the sack check now adds a finish: 0.2 yard a 10 points of Tackling and Pursuit over 60, read half his own and half the typical man's (`FINISH_REACH`, `FINISH_MARK`, `FINISH_OWN`). Read on his own in full, the best finishers ran away with it (34 sacks a season). An NFL edge is about 74 in both, an FBS one 54 and a high school one 33, so the lower levels barely move.
- **286, the 10-yard split drove an edge's pressures.** His get-off no longer reads raw Acceleration (`EDGE_BURST` 0; the typical edge's burst, plus 0.8 of his Finesse Rush and 0.2 of his Flexibility about the typical edge's), and his arc keeps a quarter of his raw speed and burst (`EDGE_ARC_LEGS`, was half). On a pass rush an edge slower off the mark than the typical edge builds up speed as the typical edge does; a quicker one keeps his own burst (`rush_feet`). His weight, turn and top speed stay his own: reading every edge's feet as the typical edge's brought the split row to +0.3 but failed the freak check (heavy edges took 35% of the top seasons, light ones none).
- **328, the agility drills drove pressures too hard.** Agility's share of an edge's finesse move is 0.12 (was 0.25), the rest read as Finesse Rush and Hand Use about the typical edge's (`EDGE_FINESSE_AGILITY`). A 99 Agility man still beats a 90.
- **330, the generator's tall edges rushed worse at the same overall.** It gave a 6-5½ edge about 1.2 points an inch more coverage and recognition and less rush craft than a 6-2 one. Now 1.4 points an inch over the combine's height move back from Zone Coverage, Play Recognition, Pursuit and Anticipation to Hand Use, Finesse Rush and Power Rush, the overall kept (`EDGE_TALL_LEAN`). The spread is untouched. Gone since the frame tilt lane (2026-12-20): the tall edge's lean was the spot choice's tilt on the leanings seen through height, now taken off at its source for every spot (`athlete.rs`, `untilt`; `docs/reference/how-it-works/body.md`).

The freak check (`freak_check`, new): ten seasons of 32 synthetic NFL teams on combine bodies, every edge season with 200+ defense snaps, and one 6-0, 240 lb edge given 99 Strength, Agility and Finesse Rush (team 0's best edge, his other ratings his own). Seeds 82 and 83; main is c0bc6f9, after is this lane merged with dd9ac18 (real: 2018-25 edges, the top 9-10% of pressure seasons):

| | main 82 | after 82 | main 83 | after 83 | real |
|---|---|---|---|---|---|
| under 250 lb, top 10% / all | 10.6% / 7.7% | 11.7% / 7.8% | 17.0% / 6.4% | 13.3% / 6.2% | 18% / 19% |
| 290 lb or more, top 10% / all | 5.8% / 10.6% | 11.7% / 10.7% | 0% / 17.0% | 0% / 17.1% | |
| arms under 33 in, top 10% / all | 67.3% / 67.4% | 69.9% / 66.9% | 81.1% / 68.1% | 83.8% / 68.5% | 32% / 24% |
| 6-5 or taller, top 10% / all | 10.6% / 18.7% | 11.7% / 18.7% | 12.3% / 20.6% | 4.8% / 20.8% | 21% / 29% |
| best sack season | 21 | 27 | 20 | 29 | 22.5 and 23 |
| sacks a season, top 1% / 5% | 16 / 11 | 22 / 15 | 17 / 12 | 22 / 16 | |
| the freak's median rank in pressures (best) | top 6.5% (0.2%) | top 2.5% (0.1%) | top 22% (5.6%) | top 31% (3.3%) | with the best |
| the freak's sacks a season | 6-18 | 11-23 | 6-15 | 5-20 | |
| sacks a pressure, all edges | 22.2% | 27.4% | 22.2% | 28.1% | 27.3% |

Light and short-armed edges hold at least their share of the top seasons, and nothing caps the freak: on seed 82 he is a top 2.5% rusher most years with 11-23 sacks, more than on main. The seed 83 freak has lower Acceleration, Flexibility and Speed (88, 79, 80); his pressures rank lower than on main, his sacks higher. One man's rank swings a lot from season to season (top 2% to top 60% for the same ratings), so a median over ten seasons moves about 10 points from noise. The synthetic league's bodies come from the combine, so its shares of light (7%) and short-armed (67%) edges differ from real regulars'; the check is the top share against the league's own.

2,000 `match_check` games a seed, NFL averaged over seeds 82-85 (main dd9ac18 and this lane merged with it; real NFL from nflverse 2021-25, PFR for pressure; FBS from cfbfastR 2022-24):

| | main | after | real |
|---|---|---|---|
| NFL sacks a team game | 1.90 | 2.39 | 2.41 |
| NFL sack rate a dropback | 5.2% | 6.6% | 6.8% |
| NFL pressure rate (PFR's count) | 23.3% | 23.8% | 22.2% |
| NFL sacks a pressure | 0.216 | 0.266 | 0.283 |
| NFL time to throw | 2.48 s | 2.46 s | 2.71 s |
| NFL points a team game / sd | 23.6 / 10.71 | 23.1 / 10.77 | 22.5 / 9.9 |
| NFL completion % / yards an attempt | 66.4% / 7.32 | 66.5% / 7.34 | 64.5% / 7.05 |
| NFL interceptions a team game | 0.73 | 0.71 | 0.76 |
| NFL scramble rate | 4.6% | 4.3% | 4.9% |
| FBS sacks a team game (seed 82) | 2.11 | 2.20 | 2.00 |
| FBS points a team game | 22.9 | 22.6 | 27.0 |
| High school sacks / sack rate / points (seed 82) | 2.39 / 10.2% / 17.5 | 2.46 / 10.6% / 17.4 | |

The A/B rows at the NFL (`ab_check`, 4,000 games an arm, seed 82, on the lane before main was merged in, the arm row after; pure moves the body or drill with ratings fixed, against real held equal on draft slot; as recruited uses the generator's athletes at the same overall, against real raw):

| Bug | What moves | Stat | main | after | real (band) |
|---|---|---|---|---|---|
| 286 | split, 0.1 s slower | pressures a defense snap, pure / recruited | -1.68 / -2.01 | -0.89 / -1.16 | +0.49 (-0.01 to +0.99) |
| 286 | forty, 0.1 s slower | pressures a defense snap, pure | – | -0.11 | -0.04 (-0.15 to +0.08) |
| 286 | weight, 10 lb | pressures a defense snap, pure / recruited | -0.41 / – | -0.37 / -0.23 | -0.02 (-0.13 to +0.08) |
| 328 | 3-cone, 0.1 s slower | pressures a defense snap, pure | -0.45 | -0.31 | -0.03 (-0.11 to +0.06) |
| 328 | 3-cone, 0.1 s slower | sacks a pressure, pure (E1) | +0.25 | -0.63 | -0.40 (-0.82 to +0.02) |
| 328 | shuttle, 0.1 s slower | pressures a defense snap, pure | -0.52 | -0.48 | -0.17 (-0.32 to -0.02) |
| 330 | height, an inch | pressures a defense snap, recruited | -0.46 | -0.16 | +0.02 (flat) |
| 330 | arm, an inch | pressures a defense snap, recruited | -0.26 | -0.06 | flat |
| E2 | arm, an inch | sacks a pressure / run tackles a defense snap, pure | +0.01 / +0.10 | +0.68 / +0.20 | +0.65 (-0.24 to +1.54) / +0.08 (-0.04 to +0.21) |
| E1 | height, an inch | pressures a defense snap, pure | – | +0.01 | -0.03 (flat) |

The combination grids (2,000 games a cell): a heavy edge's arms now add sacks a pressure (20.5% to 24.4% across the arm rows at 285 lb) and a light one's stay flat (E2); five more bench reps add pressures for a heavy edge (6.73% to 7.56% at 285 lb) and not for a light one (10.02% to 9.56% at 243 lb), the real shape (E3). Every row in the table is at or closer to real than main; the ones that got worse are below. The main rows are c0bc6f9, except the arm row's (the research run on 1831b94).

Still off:

- **The split, weight, 3-cone and shuttle still move pressures 2-4 times real** (bugs 286 and 328). Each fix that closed them took the quick, light edges out of the top seasons, which Cain's rule puts first. The cause is wider: an edge's skills (Finesse Rush, Hand Use) move his pressures less than his athleticism, and a speed win needs the feet because NFL passers throw quickly (2.46 s a dropback, real 2.71). A rush craft lane would weigh the skills up and the feet down together, holding the freak check.
- **The best sack seasons reach 27-29** (real 22.5 and 23; the top 1% of seasons 22 sacks), most of them heavy power rushers. Sacks a team game at the NFL sit at real, so the tail, not the level, is long. The synthetic league plays fixed depth charts, with no rotation by body.
- **Tall edges are under their share of the top seasons** (5-12% of the top, 19-21% of all; real 21% of 29%; main 11-12%).
- **As recruited, a long-armed edge's pressures end in a sack too often** (+2.2 pts of sacks a pressure an inch, real raw +0.66), though pure arms are at real (+0.68, real +0.65).
- **FBS sacks rose to 2.20 a team game** (main 2.11, real 2.00): the finish reads FBS edges' Tackling and Pursuit, about 54, a little over 60 for the best.

## Ratings that move their own stats: the rest of minor bug 283 (2026-11-08)

Minor bug 283 (from the A/B tests' spread check): on main Decisions, Football IQ and Play Recognition moved picks and sacks 0.01 to 0.12 of real starters' spread and EPA not at all (Decisions the wrong way), Short Accuracy moved completion 0.05, and Man and Zone Coverage moved the catch rate allowed 0.01 to 0.09. Growth from results reads those stats, so it barely rewarded passers, receivers and the secondary. Every size below is proposed, not confirmed, fitted with `ab_check` (NFL, +15 against -15, 2,000 games an arm, real held equal) to land in the agreed band of 0.1 to 1.0 of the spread, with `match_check` holding each level's totals.

- **The typical starter.** Every new slope sits about his level's typical starter at his position, the mean of the men the depth charts start on the 64 synthetic teams (`synthetic::typical_starter`). Starters rate above the dressed average: about the dressed man the steeper slopes lifted every starting secondary and passer, and picks ran 2.6% a throw against 2.3%.
- **Decisions** (`DECISIONS_TRUST`, `READ_DECIDE`, `MISREAD_EYES`, `MISREAD_LANE`, `PLACE_READ`, `GIVE_UP_DECIDE`, `THROW_AWAY_DECIDE`): his read of the field is 0.7 Decisions and 0.3 Play Recognition (half each before). A poor reader sees more room than there is: he misses the man sitting in his lane (1 yard of window a 10 points) and the defender reading his eyes (0.3 s); a good one sees it as it is and so trusts a tighter window (0.06 less room a point; the old +0.02, more room for the better man, made him throw short and hold it into sacks, and EPA a dropback fell). With a defender within 4 yards of the spot a good reader puts the ball away from him (1 yard a 10 points). His clock no longer shortens with Decisions within a level.
- **Football IQ** (`BLITZ_ID`, `BLITZ_ID_LOOK`, `GIVE_UP_IQ`): a passer who knows the pressure sees the free rusher 0.1 s sooner a 10 points (0.6 Football IQ, 0.4 Play Recognition) and gets rid of it.
- **Accuracy** (`AIM_SHORT`, `AIM_MEDIUM`, `AIM_DEEP`, `AIM_BASE`): the miss falls 2%, 2.5% and 1.4% a point of accuracy about the typical starter at short, medium and deep depth (main had 0.5% a point), sized on real starters' spread by depth (nflverse 2023-24: completion under 10 air yards p5 68.7% to p95 77.8%, 10-19 45.5% to 65.0%, 20+ 26.9% to 49.3%). A wider spread of passers costs more catches than it gains, so the base came down from 1.3 to 1.25 to hold each level's completion.
- **Coverage** (`MAN_LAG_MC`, `ZONE_LAG`, `BALL_COVER`, `MAN_FEEL`, `BREAKUP_COVER`): the man defender's lag is 0.03 s a point of Man Coverage (0.02 before, with no 0.1 s floor); the zone defender's 0.012 s a point of his zone read (0.004, floor 0.1 to 0.05); a better cover man breaks on the ball 0.15 s sooner a 10 points of his job's coverage; a man defender with his back turned feels the throw 0.25 s before his man's hands go up (man coverage was completed 67-68% of the time in the NFL against about 57% real; now 66%, with the aim base holding the league); the breakup reads his job's coverage at 0.012 a point.
- **Where picks come from** (`FRONT_PICK` 0.27, was 0.22; `TIP_PICK` 0.065, was 0.13): FTN charting (NFL 2023-24) has 87% of picks on throws it calls interception-worthy, 53% of those picked and 0.33% of the rest. The engine picked a ball off a receiver's hands as often as one thrown to a defender in front of it, so a careful passer saved few picks.
- **The coverage read in growth from results** (`results::pass_trials`): the catch on his man against what an open man catches at that depth and pressure; it was against the receiver's separation, which leaves out most of what coverage does.

The A/B rows after the fix (NFL, +15 against -15, 2,000 games an arm; the share is of real starters' p5 to p95):

| Rating | Stat | Main | Now |
|---|---|---|---|
| Decisions | picks an attempt | -0.15 pts (0.12) | -0.32 pts (0.26) |
| Decisions | sacks a dropback | +0.17 pts (the wrong way) | -0.22 pts (0.04, the right way) |
| Decisions | EPA a dropback | -0.008 | +0.021 |
| Decisions | completion / intended air yards | | +1.65 pts / -0.56 |
| Play Recognition | picks an attempt / EPA | -0.04 (no clear effect) / +0.005 | -0.49 pts (0.39) / +0.011 |
| Football IQ | sacks a dropback | +0.05 (no clear effect) | -0.89 pts (0.15) |
| Short Accuracy | completion (under 10 air yards) | 0.05 of the spread | +3.19 pts (0.40); +4.71 under 10 air yards |
| Medium Accuracy | completion (10-19) | | +4.25 pts (0.54); +5.26 at 10-19 |
| Deep Accuracy | completion (20+) | | +3.38 pts (0.43); +11.8 at 20+ |
| Corner Man Coverage | catch rate / yards a target allowed | 0.01-0.09 | -2.31 pts (0.15) / -0.38 (0.23) |
| Corner Zone Coverage | catch rate / yards a target allowed | | -8.99 pts (0.58) / -1.33 (0.79) |
| Linebacker Zone Coverage | catch rate allowed | | -6.48 pts (0.50) |
| Safety Zone Coverage | catch rate allowed | | -8.11 pts (0.62) |

League totals on synthetic rosters (`match_check`, 1,000 games a level; main in brackets): NFL 24.9 points (25.0), completion 65.2% (65.6%, real 64.5%), 7.33 yards an attempt (7.33), picks 2.3% (2.3%), dropback EPA 0.098 (0.103); FBS 22.6 (22.5), 60.5% (60.4%, real 60.6%), 7.28 (7.33), 1.9% (2.0%); high school 18.0 (17.2), 55.7% (56.0%), 6.45 (6.42), 1.6% (1.9%).


Growth from results after the refit (`results_fit -- 2000`, then `results_ab 20000 1`):

- **Reads on** (`Fit::on`: b > 0 with t of 4 or more): high school 17 reads, FBS 20, FCS 20, small colleges 20, the NFL 19 (13, 13, 17, 13 and 14 before), on 31 to 35 read-and-position rows a level (27 to 31). Rows near t 4 flip between refits: refit again after merging main (the NFL clock of minor bug 254 and the kickers' season form of 334 changed every game), the NFL's linebacker zone coverage (t 4.7 to 3.5), receivers' separation and high school backs' ball security went off and the NFL's backs' hands and tight ends' separation came on. The passers' intermediate, deep and pressure reads and the man and zone coverage reads came on.
- **Regulars in the fit** are men who play half their side's snaps a game or more, with the snaps a side counted from the team's own plays. It was 0.6 of a full-season starter's snaps a game, which no FCS or small-college back reached, so their reads had no spread among regulars and stayed off.
- **What results do to growth** (`results_ab 20000 1`, arm B, results on top of the dice and pulling down, against the game reps lane's run on main): results move a season's overall by 0.07 points sd (0.07); a starter's season moves his top skill +0.91 and -0.93 at the 90th and 10th percentiles (±0.93); a named big game in 15.5% of starter seasons (16.1%), a big season in 8.5% (8.6%), a rough one in 8.8% (8.7%); growth a season by level and role within 0.03 points of the dice alone (the 21 top programs' redshirt passers 0.12).
- **The NFL's short throws in `results_ab`**: completion over expected spreads 0.047 across NFL starter seasons (0.033 before, real 0.037) and carries 0.74 into the next season (0.48, real 0.23). In the fit's own regulars Short Accuracy alone spreads it 1.1 points (`b` 0.0016 a point times `sk` 6.6, real about 1.4 true), so the extra most likely comes from `results_ab`'s synthetic careers, whose starters spread their ratings wider than the depth charts' regulars, and from the other passing ratings that now move it too.
- **Practice**: neither `results_fit` nor `results_ab` plays practice; `Mode.practice` is read only by the world's practice days (`training/practice.rs`), so these numbers are the same with practice on or off. The practice world check runs on this code in the game reps lane.

Still off:

- **Linebacker Man Coverage** still shows no clear effect on the catch rate allowed (+0.09 pts, ±0.85), though it moves yards a target (-0.45, 0.24 of the spread): a linebacker's man is mostly a back or tight end on short routes, where the lag matters little.
- **Time to throw** barely moves with Decisions, Play Recognition or Football IQ (0.01-0.06 of the spread), and sacks with Decisions and Play Recognition (0.03-0.04).
- **High school picks** fell from 1.9% to 1.6%: high school balls off receivers' hands were a larger share of its picks, and those are rarer now. FBS picks were already short of real (0.60 a team game against 0.80).
- **The Decisions read in growth from results stays off**: picks are too rare for one season of games to show his rating (t under 2 at every level in `results_fit`), though the A/B shows it.

## The edge sack tail: shared sacks, an edge's weight, edges rotating (minor bugs 358-360, 2026-11-09)

The edge lane's freak check left three bugs: the best edge sack seasons ran past real's (358), tall edges looked under their share of the top seasons (359), and as recruited a long-armed edge's pressures ended in a sack too often (360). All three are measured here on new seeds 86-95, pooled, since one seed's top seasons are a few men. Real numbers are PFR and nflverse snap counts, 2018-25, edges with 200+ defense snaps: 983 seasons from PFR's season totals, so a traded man's stints add up (the edge research split them by team, 978 seasons). Nothing caps a rating, a body or a season (Cain 2026-11-08: no caps on freaks). Every size is proposed, not confirmed.

What was wrong:

- **No sack was ever shared.** The second man had to be one of the tacklers within 1.1 yards, and none ever was: 0.0% of sacks were shared, real 10.8%. Every sack went whole to one man.
- **The best edges never came off.** AI and synthetic teams rotate the line only on fatigue. At the edge's 0.84 line and 60 rating points a unit of energy, the best edges played 88-90% of their team's snaps (real 90th percentile 77%). The top sack seasons were volume.
- **Heavy edges finished more of their pressures.** Pure, 10 lb added +0.53 pts of sacks a pressure; real held equal is -0.49. The best seasons (34-51 sacks) were 290 lb power rushers.
- **NFL sacks rose to 2.57 a team game** with the bug 283 merge (#287; real 2.41), the pocket collapsing on a quarterback who held on.
- **359 is seed noise.** Pooled over ten seeds, 6-5 and taller edges were at or over their share of the top pressure seasons (1.09 of their share, band 0.91-1.29). One seed's top 10% is about 100 seasons of a few dozen men.
- **360 is mostly the A/B tool.** `ab::recruit` never ran the world's weight program (`athlete::set_position`), so drawn edges played at their frame weight (sd 30 lb), and the long-armed ones were heavy men. Placing them alone takes the row from +1.98 to +1.57 pts an inch (in the real band).

What changed (`game/scrimmage.rs`, `game/flow.rs`, `crates/afm-tools`):

- **Shared sacks.** The nearest other rusher within 2.25 yards of the quarterback when he goes down, free or winning his own pass block (w > 0.45), shares the sack, half to each (`SHARE_RADIUS`). The man who brings him down has the tackle and the second an assist, as the NFL and the NCAA keep it. 10.8% of sacks are shared (real 10.8%).
- **An edge's weight in his reach** (removed 2026-12-20 by the pass rush weight lane, "Weight in the pass rush"). An edge's reach to the quarterback, free or on his block, loses 0.07 yards every 10 lb over the typical edge and gains it every 10 lb under (`WEIGHT_REACH`). It reads no strength or force: a heavy man still sheds and drives the pocket as before.
- **Edges rotate.** An edge's energy line is 0.90 and a coach gives up 600 rating points a unit of energy under it to spell him (`EDGE_LINE`, `EDGE_ALLOW`; DTs and every other spot unchanged). A user's own rotation plan (G15) still overrides it.
- **One backup spells one starter** (every position; found in this lane's review). A tired starter sat whenever any fresh backup was within his allowance, even one already named to spell another starter, so one fresh edge sat both tired starters and the fourth edge played, outside the second starter's allowance. At 60 points a unit it almost never happened; at the edge's 600 it did on most such snaps (`pick`).
- **Pocket feel.** A rusher winning his block within 3 yards weighs 1.0 (was 0.6) on the quarterback's feel for the pocket at full win (`POCKET_FEEL`), so he slides or gets rid of it a beat sooner.
- **The A/B tool** places each drawn athlete on his position's weight program, as the world places a class, and counts a shared sack as half in its sack rows (`ab::recruit`, `sacks_by`). As recruited rows from before this change were unplaced.
- **`freak_check`** takes a seed range (`freak_check 10 86-95`) and pools it. It gives bands by man (400 resamples; a world file's men count once however many seeds replay them), cuts 6-5 at 76.5 in (real heights are whole inches), counts PFR pressures (hurries, hits and every sack he is in on, a shared one whole to each man, as PFR does), and prints the sack tail, the share of team snaps the top seasons play and each line's rotation. `AFM_FREAK_DUMP=file.csv` writes every season.

The freak check (`freak_check 10 86-95`, ten seasons of 32 synthetic NFL teams a seed, every edge season with 200+ defense snaps, the 6-0, 240 lb freak left out of the pool; main is 1a0024d; real shares are of the top 10% by pressures a defense snap):

| | main | after | real |
|---|---|---|---|
| shared sacks | 0.0% | 10.8% | 10.8% |
| sacks a season, top 1% (band) | 24.0 (23-26) | 19.5 (18.5-20.5) | 17.5 |
| sacks a season, top 5% / 10% / 50% | 17.0 / 15.0 / 6.0 | 15.0 / 12.5 / 6.0 | 12.5 / 10.5 / 4.0 |
| seasons of 20+ sacks a 1,000 (band) | 29.0 (22.8-35.5) | 9.4 (6.2-12.6) | 2.0 |
| best season | 51 | 32.5 | 22.5 and 23 |
| sacks a defense snap, top 1% | 2.57% | 2.44% | 2.40% |
| team snaps the top 1% / 10% of sack seasons play | 90% / 86% | 79% / 76% | 77% / 74% |
| edges with 200+ snaps a team season; median / 90th percentile share | 3.21; 76% / 88% | 3.12; 69% / 79% | 3.84; 47% / 77% |
| under 250 lb, top 10% by pressures against their share (band) | 1.33 (0.74-1.99) | 1.27 (0.56-2.03) | 0.84 |
| arms under 33 in, the same | 0.96 (0.85-1.06) | 0.96 (0.87-1.05) | 1.58 |
| 6-5 or taller, the same | 1.09 (0.91-1.29) | 1.10 (0.90-1.30) | 0.69 |
| 290 lb or more, the same | 1.70 (1.24-2.13) | 1.62 (1.25-2.05) | (0.6% of real edges) |
| the freak's best season, by seed | top 0.1-5.1% | top 0.1-3.3% | |
| the freak's median season, by seed | top 2.4-24.4% | top 3.1-19.1% | |
| the freak's sacks a season | 7-37 | 4-38 | |
| the freak's share of team snaps | 82-94% | 68-80% | |

The freak still ranks with the best on every seed: he loses snaps to the rotation, not reach. Light edges hold more than their share of the top (1.27, real 0.84); short-armed ones sit just under theirs (0.96, band 0.87-1.05), short of real's 1.58, though the engine's arms run an inch short (bug 370), so its short-armed men are two thirds of all edges and real's a quarter.

2,000 `match_check` games a seed, NFL averaged over seeds 86-89 (real NFL from nflverse 2021-25, PFR for pressure; FBS from cfbfastR 2022-24):

| | main | after | real |
|---|---|---|---|
| NFL sacks a team game | 2.57 | 2.39 | 2.41 |
| NFL sack rate a dropback | 7.0% | 6.4% | 6.8% |
| NFL pressure rate (PFR's count) | 24.7% | 24.4% | 22.2% |
| NFL sacks a pressure | 0.274 | 0.258 | 0.283 |
| NFL time to throw | 2.46 s | 2.46 s | 2.71 s |
| NFL points a team game | 23.76 | 24.03 | 22.51 |
| NFL completion % / yards an attempt | 66.0% / 7.50 | 66.0% / 7.49 | 64.5% / 7.05 |
| NFL scramble rate | 4.4% | 4.5% | 4.9% |
| FBS sacks a team game (seed 86) | 2.49 | 2.34 | 2.00 |
| High school sacks / sack rate (seed 86) | 2.48 / 9.8% | 2.38 / 9.3% | |

The A/B rows (`ab_check`, NFL, 2,000 games an arm, seed 86; seed 87 in brackets; per 10 lb or an inch; pure moves the body with ratings fixed, against real held equal on draft slot; as recruited uses the generator's athletes at the same overall, against real raw; main's as recruited rows are unplaced):

| What moves | Stat | main | after | real (band) |
|---|---|---|---|---|
| weight, pure | sacks a pressure | +0.53 | -0.41 | -0.49 (-1.26 to +0.28) |
| weight, as recruited | sacks a pressure | +0.43 | -0.55 | -0.62 (-1.42 to +0.18) |
| weight, pure | sacks a defense snap | -0.05 | -0.10 | -0.03 (-0.06 to +0.01) |
| arm, as recruited | sacks a pressure | +1.98 | +1.03 [+1.00] | +0.66 (-0.28 to +1.61) |
| arm, as recruited | sacks a defense snap | +0.14 | +0.08 [+0.09] | 0.00 (-0.06 to +0.06) |
| arm, pure | sacks a pressure | +0.78 | +0.64 [+0.80] | +0.65 (-0.24 to +1.54) |
| height, as recruited | pressures a defense snap | -0.15 | -0.05 | +0.02 (-0.08 to +0.11) |

Still off:

- **The sack tail is shorter but still long**: the top 1% of edge seasons 19.5 sacks (real 17.5), 20+ sack seasons 9.4 a 1,000 (real 2), the best 32.5 (the same 295 lb power rusher three times on seed 94). What is left is pressure, not the finish. Over back-to-back seasons, an edge's pressures a snap go together at r 0.75 (real 0.46), while his sacks a pressure barely carry over, as real (r 0.04; real -0.02, band -0.10 to 0.07; main 0.08). So reading less of his own finish (`FINISH_OWN`) would not help. A rush craft lane (the rest of bugs 286 and 328) would weigh the rush skills up and the feet down and narrow the pressure spread.
- **Heavy and tall edges are still over their share of the top pressure seasons** (290 lb or more 1.62; 6-5 or taller 1.10, real 0.69). Part of it is the bodies: the generator's NFL edges are bigger than real ones (bug 369).
- **Teams still use too few edges** (3.12 with 200+ snaps a team season, real 3.84; the median one plays 69% of snaps, real 47%) and **DTs don't rotate** (2.99 a team season, the 90th percentile on 85% of snaps; real 4.35 and 70%; their line and allowance don't move it). Real staffs rotate the line by plan, AI teams here only on fatigue (bug 368).
- **Pure weight takes sacks a defense snap down too steeply** (-0.10 per 10 lb, real -0.03): the weight reach sits on top of bug 286's pressure slope (-0.40 pts of pressures a defense snap per 10 lb, real -0.02).
- **As recruited, long arms still add sacks a defense snap** (+0.08 to +0.09 an inch, real 0), and on seed 87 pressures too (+0.14, real -0.07).
- **NFL sacks a pressure fell to 0.258** (real 0.283) with the pocket feel, while sacks a team game are at real. NFL points rose 0.27 (24.03, real 22.51), about what 0.18 fewer sacks a game is worth.
- **FBS sacks are still over real** (2.34 a team game, real 2.00).

## Coach fire (2026-11-17)

Design: `docs/design/coach-fire.md` (Cain "yes", 2026-11-17). How it works: `docs/reference/how-it-works/match-engine.md`, "Fire on the field". Every size is Claude's, proposed, not confirmed, except the caps (3 points of power and effort, 3 of fine and thinking work, 3 tendency points).

What was wrong:

- **A talk lifted every rating the same way.** Toward his position's pitch, up to 1.5 points on all 67 ratings through his momentum edge; overshooting cost focus only. A fired-up safety threw no harder a hit and a fired-up quarterback threw no worse.
- **No habit read a talk.** Big hit, strip, downhill, contact, snap guessing and jumping routes were his own all game.
- **No targeting.** Every hit foul was unnecessary roughness at every level, and the league office's fines, hit suspensions and college ejections were draws of their own, not the games' flags.
- **A big hit did nothing** past the fumble and injury checks: no lift on the sideline, no flinch in the man hit.

What changed: see the how-it-works page. In short, each man has his own pitch (his position's, moved by his temper, competitiveness, Physicality, Composure and, for a quarterback, how much of a gunslinger and a scrambler he is); fire toward it is power and effort, past it costs fine and thinking work and pushes the fire habits; hits draw targeting by each level's rule and era, flagrant ones an ejection; the league office rules on the games' flags; a big hit, a forced fumble or a 4th down stop sparks the sideline and the man hit hears footsteps; the play log shows it.

The big hit's line and what fire does in a team game (`fire_check hits`, 400 games a level, seed 1, the engine's test rosters, each head coach's own read):

| A team game | NFL | FBS | FCS | High school |
|---|---|---|---|---|
| hardest hit on a play, 97th percentile (the big hit's line) | 2,111 | 1,804 | 1,677 | 1,358 |
| big hits | 1.40 | 1.53 | 1.51 | 1.26 |
| sparks (a big hit, a forced fumble or a 4th down stop) | 2.53 | 2.76 | 2.69 | 2.13 |
| unnecessary roughness (accepted) | 0.432 | 0.449 | 0.422 | 0.371 |
| targeting (accepted) | the NFL has none | 0.040 | 0.036 | 0.030 |
| ejections | 0.009 | 0.058 | 0.054 | 0.007 |
| hot plays | 0.001 | 0.003 | 0.005 | 0.006 |
| heard footsteps | 0.004 | 0.006 | 0.001 | 0.003 |

Real: FBS targeting 0.031 to 0.043 a team game (cfbfastR 2022-2025); the NFL throws out about 6 men a season for hits (21 ejections of every kind in 2023, Football Zebras), 0.011 a team game, and the test league's 0.009 is about 5. College ejections are targeting's, nearly all of them since 2013, and a few flagrant hits. High school throws out only the flagrant ones.

League totals against main (`match_check`, 400 games a seed, seeds 1-12 at each level; the branch less main, with its standard error over the seeds). Penalties a team game hold: NFL +0.00 (± 0.04), FBS -0.03 (± 0.04), high school +0.02 (± 0.03). The hit fouls hold, the college ones now split into targeting and unnecessary roughness (FBS 0.488 together, main 0.485). What moved two standard errors or more, all within 5%:

| Level | Stat | main | after | real |
|---|---|---|---|---|
| NFL | completion % | 65.75 | 65.57 (± 0.07) | |
| NFL | points a team game | 24.67 | 24.48 (± 0.10) | 22.51 |
| FBS | pass interference | 0.287 | 0.275 (± 0.006) | |
| FBS | missed tackles a run | 0.174 | 0.171 (± 0.001) | |
| FBS | yards a carry | 4.82 | 4.79 (± 0.014) | 5.12 |
| high school | offside | 0.460 | 0.483 (± 0.012) | |
| high school | fumbles lost | 0.247 | 0.257 (± 0.005) | |
| high school | sacks | 2.19 | 2.23 (± 0.02) | |

Why: the AI head coaches' own read is mostly the captain's calm word (44 of 64 NFL pregame picks on seed 1, `fire_check talks`; main's worth would pick it 64 times). On main it settled the room and lifted every rating a little; now its settling reads only as composure, and its fire works by the kind of work, which for a calm word means a little less power under his pitch and a little fine work back past it. The habits it moves are under a tenth of a point.

Speed (`match_check`, 400 games, a quiet machine, main and after in turn): NFL 9.3 ms a game on main against 9.5 after (five runs each, 8.7 to 10.9), FBS 9.7 against 9.5 and high school 6.7 against 6.7 (two runs each). No change past the noise.

The rooms (`fire_check run`, 2,720 NFL games an arm, seed 1). Team 0's best safety made a Branch type (temper 3, competitiveness 17, Physicality 17 on the level's scale, Big hit 16: his pitch 0.62) and its best quarterback a calm pocket passer (temper 16, rarely scrambles, takes the checkdown: his pitch 0.38), both under each prototype coach's room talk (pregame, halftime, and the tone of his sideline words), against his own coach's read (the captain's calm word before the game). First what each pregame talk leaves on them, in a regular-season game (the test league's stakes 0.25) and a playoff game (stakes 0.8):

| Room (the talk) | safety: fire, power, fine, habits | passer: fire, power, fine, habits | playoffs: safety fine, habits; passer fine |
|---|---|---|---|
| own read (one draw of it: the captain, calm, us) | 0.50 to 0.49, -0.2, 0, -0.1 | 0.34 to 0.32, -0.2, 0, -0.1 | +0.2, -0.2; +0.2 |
| Firebreather (challenge, fiery, them) | 0.50 to 0.63, +1.5, -0.1, +0.6 | 0.34 to 0.45, +0.5, -0.8, +1.0 | -1.5, +1.5 (heat +0.25); -1.3 |
| Drill Sergeant (criticize, fiery, us) | 0.50 to 0.58, +0.9, 0, +0.3 | 0.34 to 0.41, +0.5, -0.3, +0.5 | -0.9, +0.9; -0.8 |
| Needler (criticize, firm, us) | 0.50 to 0.53, +0.4, 0, +0.1 | 0.34 to 0.38, +0.4, 0, +0.2 | -0.4, +0.4; -0.4 |
| CEO (straight, calm, the plan) | 0.50 to 0.47, -0.4, 0, -0.1 | 0.34 to 0.30, -0.4, 0, -0.2 | +0.4, -0.4; +0.4 |
| Players' Coach (praise, warm, us) | 0.50 to 0.51, +0.1, 0, 0 | 0.34 to 0.35, +0.1, 0, 0 | -0.1, +0.1; -0.1 |
| Preacher (straight, fiery, the stakes) | 0.50 to 0.58, +1.0, 0, +0.3 | 0.34 to 0.41, +0.5, -0.4, +0.6 | -1.1, +1.1 (heat +0.15); -1.0 |
| Professor (ask, calm, the plan) | 0.50 to 0.46, -0.5, 0, -0.2 | 0.34 to 0.29, -0.6, 0, -0.2 | +0.5, -0.5; +0.6 |

In the playoffs both come in past their pitch (the safety at 0.70, the passer at 0.56), so a talk gives no power and fiery words only cost fine work.

What it did, each room less his own coach's read (± the standard error over 40 blocks of games):

| Room | S big hits a game | S forced fumbles a tackle | S personal fouls a game | S hot plays a game | QB completion over expected, points | QB interceptions a dropback |
|---|---|---|---|---|---|---|
| own read, regular season | 1.43 | 0.0198 | 0.156 | 0 | +8.0 | 0.0146 |
| Firebreather | +0.17 (0.03) | +0.0033 (0.0015) | +0.000 (0.012) | 0.11 | +0.17 (0.21) | +0.0001 (0.0006) |
| Drill Sergeant | +0.08 (0.03) | +0.0021 (0.0014) | -0.011 (0.010) | 0.09 | +0.44 (0.20) | 0.0000 (0.0006) |
| Preacher | +0.09 (0.03) | +0.0023 (0.0015) | -0.007 (0.012) | 0.08 | +0.40 (0.20) | +0.0003 (0.0006) |
| CEO | -0.05 (0.04) | +0.0023 (0.0014) | -0.027 (0.012) | 0 | +0.04 (0.20) | +0.0006 (0.0006) |
| Professor | -0.08 (0.04) | -0.0008 (0.0012) | -0.009 (0.012) | 0 | +0.10 (0.24) | +0.0001 (0.0006) |
| own read, playoffs | 1.37 | 0.0207 | 0.147 | 0 | +8.4 | 0.0146 |
| Firebreather | +0.25 (0.03) | +0.0013 (0.0011) | +0.045 (0.009) | 0.82 | -0.47 (0.21) | +0.0008 (0.0007) |
| Drill Sergeant | +0.11 (0.03) | +0.0023 (0.0012) | +0.020 (0.010) | 0.11 | -0.16 (0.23) | +0.0002 (0.0005) |
| Preacher | +0.18 (0.03) | +0.0030 (0.0012) | +0.022 (0.010) | 0.26 | -0.44 (0.23) | -0.0002 (0.0006) |
| CEO | -0.02 (0.03) | -0.0013 (0.0010) | -0.003 (0.010) | 0 | +0.09 (0.17) | +0.0004 (0.0005) |
| Professor | -0.04 (0.03) | -0.0011 (0.0010) | -0.006 (0.011) | 0 | +0.22 (0.24) | +0.0002 (0.0006) |

(The Needler and the Players' Coach move little either way; the full tables print with the tool.) Why:

- **The safety's big hits follow the room's fire**: +12% under a Firebreather in a regular-season game, +19% in a playoff game, -4% to -5% under the calm rooms. Fire toward his pitch is Strength, Lower Body and Pursuit, 1% on his hit a point, and his Big hit habit; a calm room takes him further under his pitch.
- **His flags come with the hits only past his pitch.** In a regular-season game he comes in at 0.50, under his 0.62, and the Firebreather takes him just to it: his Discipline holds (fine work -0.1) and the heat is small, so his personal fouls hold (+0.000 ± 0.012). In a playoff game he comes in at 0.70; the Firebreather takes him to 0.83: 1.5 points off his Discipline and reads, 1.5 on the habits, heat +0.25: personal fouls +30%, big hits +19%, 0.8 plays a game his fire carried, 0.4 more points a game against his team. That is the Brian Branch pattern the design asked for.
- **His forced fumbles rise with the fiery rooms** (+17% under a Firebreather in a regular-season game, ± 8%): the Strip habit and the harder hit.
- **The pocket passer pays only in big games.** In a regular-season game he comes in at 0.34, under his 0.38 pitch; a Firebreather costs him 0.8 points of accuracy, Touch, Decisions and reads, but lifts the power of his line and receivers (who come in under theirs), and his completion over expected doesn't fall. In a playoff game the whole room comes in past its pitch: a Firebreather costs him 1.3 more points and his teammates gain nothing, and he loses half a point of completion over expected (-0.47 ± 0.21; the Preacher -0.44 ± 0.23); his interceptions may rise a little (+5% ± 5%). The calm rooms give him back +0.1 to +0.2.
- **The CEO's room took 17% off the safety's personal fouls in a regular-season game** (± 8%), where its pregame talk alone would take well under 1% (his habits 0.06 points lower than under his own coach's read). The Professor's calm room took 5% (± 8%). Not settled: part of it may be the calm tone of the room's sideline words and halftime talk, part noise.

Still off:

- **The AI coaches rarely fire up a room.** Their own read is mostly the captain's calm word, before and after this lane, so in the world fire's big effects come from your talks and the rare fiery AI room. Whether the AI should read its own players' pitches better is the talks' job, not this lane's.
- **Flags on a sliding quarterback are a guess** (`SLIDE_HIT`): no real count was found. About 1 in 100 of the test league's slides draws one.
- **"Heard footsteps" is a rare tag** (0.001 to 0.006 a team game): the flinch reads on Contact on every play, but the tag needs a short-armed ball over the middle with a man close, and big hits on receivers are few.
- **The NFL throws out about 5 men a season for hits on the test rosters**, against about 6 real (small counts: 7 ejections in 800 team games).

`fire_check` (`crates/afm-tools/src/bin/fire_check.rs`) is the lane's tool: `hits <level>` for the big hit's line and the fire counts a team game, `talks <level>` for the AI coaches' picks against main's, `run [games] [seed] [stakes]` for the rooms (stakes 0.8 for a playoff game).

## A blocked man is out of the play (scheme-fit lane SF3, 2026-11-17)

Scheme-fit item 7 (`docs/design/scheme-fit.md`), in Cain's words: a defender in a block he isn't winning can't tackle the runner, and he has to shed first; one who is beating his blocker can still get an arm out. The target: the league's run game stays where it is, and the line explains real-sized gaps (backs' yards before contact have a true spread of 0.36 a carry between seasons, PFR 2018-25).

What was wrong on main (4,000 `match_check nfl` games on seed 11, `AFM_RUNDIAG=1`, with a count at the hit):

- **The shed as the runner comes read nobody.** Every run block that wasn't sealed got the same pull off it as the runner came within 2.2 yards (`SHED_RUNNER`, minor bugs 164 and 253), whoever was winning it, so a back met the same men at the same spots behind a good line or a bad one. The line's edge (its five blockers' Run Blocking less the other side's four linemen's Block Shedding) moved the backs' yards before contact 0.030 a carry a point, and on world seed 1's NFL clubs nothing (-0.006).
- **The tackle from a block was small.** The audit's 34% (first tackles by a man in a block he never shed) reads the play log's block records, which also hold a man put down earlier or picked up by a blocker after his hit (minor bug 404). Counted at the hit, 4.9% of the hits that start the tackle on designed runs came from a man on a block, and 0.6% from one he wasn't winning (the gate let him try from w -0.2, at 0.25 + 0.3 × w).
- **The runner counted a sealed man as 0.15 of a free one** when he picked his lane.

What changed (`game/sim.rs`; every size proposed, not confirmed):

- **The shed reads the block** (`update_blocks`, `SHED_EDGE`): the pull is scaled by e^(edge / 9), the edge being the defender's lead in rating points (his shed power against the blocker's block power, a helper's and both men's flaws and tools). A man beating his blocker by 9 points comes off 2.7 times as hard as one on an even block, and one losing by 9 at 0.37 of it.
- **The tackle** (`tackles`, `ARM_OUT`): a man on a block tries only while he is winning it (w above 0), with chance 0.55 × w a try (the same 0.55 at the shed as before), inside his reach less 0.55 yards.
- **The runner's read** (`run_carrier`): a man on a block counts as 0.5 × (w + 1) / 2 of a free man: nothing sealed, a quarter on an even block, a half at the shed (0.15 to 0.5 before).
- **Tools:** `match_check` prints who starts the tackle by his block at the hit (`sim::FIRST_TACKLE_BLOCK`), the line's edge against yards before contact and the backs' lasting spread before contact, and plays a world's 32 NFL clubs with `AFM_AB_WORLD`.

4,000 `match_check nfl` games, main and after (with the call table's run rows rebuilt, below), on the test rosters (seed 11) and on world seed 1's NFL clubs (seed 1):

| NFL | test, main | test, after | world, main | world, after | real |
|---|---|---|---|---|---|
| yards a carry | 4.45 | 4.50 | 4.46 | 4.50 | 4.50 |
| designed runs for 0 or less | 18.4% | 19.3% | 18.7% | 19.5% | 18.2% |
| inside / outside the tackles | 3.56 / 5.38 | 3.72 / 5.39 | 3.60 / 6.26 | 3.71 / 6.32 | 4.05 / 5.06 |
| 8 or more in the box, a carry | 3.18 | 3.20 | 3.26 | 3.27 | 3.40 |
| first tackle: line / linebackers / backs | 43.8 / 21.0 / 35.2% | 42.4 / 21.8 / 35.8% | 42.9 / 22.3 / 34.8% | 40.8 / 24.0 / 35.2% | 43.1 / 27.8 / 29.1% |
| the hit that starts the tackle from a man on a block | 4.9% | 2.2% | 3.9% | 1.8% | – |
| the same, a block he isn't winning | 0.6% | 0 | 0.5% | 0 | – |
| backs' yards before contact a point of the line's edge | 0.030 | 0.065 | -0.006 | 0.020 | – |
| backs' yards before contact, lasting spread (204-carry blocks) | 0.34 | 0.45 | 0.32 | 0.37 | 0.36 between seasons |
| backs' yards a carry, sd over 204-carry blocks | 0.56 | 0.68 | 0.51 | 0.56 | 0.57 |
| missed tackles a run | 0.143 | 0.125 | 0.118 | 0.105 | – |
| points a team game | 24.0 | 24.3 | 26.2 | 26.2 | 22.5 |
| points sd / games within 8 | 11.1 / 41.5% | 11.4 / 40.1% | 9.6 / 56.6% | 9.9 / 52.9% | 9.9 / 53.5% |

The two rows on the hit that starts the tackle are counted after coach fire (main 010fd83 against this branch merged with it), on every designed run but an RPO pulled into a throw. A code review found the first count read the run's pace, so it took in pulled RPOs and left out tosses, jet sweeps, sneaks and options; it gave 4.9% to 2.1% on the test rosters and 3.9% to 1.7% on the world's clubs. The count changes no play: the same 4,000 games come out the same, row for row. The lasting spread is the covariance of one back's consecutive 204-carry blocks (a real season's carries), so it is what stays with a back and his team. In `match_check` the rosters never change, so it keeps all of the line's part, where real seasons lose some to line changes. The test rosters are wider apart than the world's clubs or the real NFL (points sd 11.1, real 9.9; 41.5% of games within 8, real 53.5%), so the line's new reach shows larger there: their backs' yards a carry spread 0.68 over 204-carry blocks against real 0.57, where the world's clubs come to 0.56. On the world's clubs yards a carry, inside runs, the 8-man box, the linebackers' first tackles, both spreads and close games move toward real; the stuffs, outside runs (a little) and the line's share of first tackles move away. Fewer missed tackles: a man on a block tried with an arm (the miss logit +1.5), and those tries are fewer.

FBS (4,000 games, seed 11): yards a carry 4.76 to 4.76 (real 5.12), runs for 0 or less 16.4% to 17.9%, first tackles by the line 43.9% to 43.8%, the line's edge 0.037 to 0.080 a point, points 23.2 to 23.5 (real 27.0), points sd 12.1 to 12.9 and games within 8 35.2% to 31.5%. High school (2,000 games): 5.74 to 5.77 a carry, the line's first tackles 44.2% to 44.8%, points 18.6 to 18.8, points sd 15.0 to 16.3. Kick and punt returns don't move (NFL 25.4 and 8.2 yards a return before, 25.4 and 8.3 after).

The coaches' call table (`call_values.csv`, `call_values 2000`, 2,000 snaps a cell): SF3 moves its run cells by -0.41 yards on average (spread 0.81, up to 3.2) and its pass cells by almost nothing (spread 0.06, up to 0.32), so its 15 run rows are rebuilt and the pass rows kept. The pass rows were already off on main: the tool's pass cells had drifted from the table by a spread of 3.3 yards a cell (up to 17.6), and in its two fixed teams Stick and Mesh into Cover1Robber come out at -9 and -13 (the table has +6 and +4) from a storm of picks that full games don't show (minor bug 405). The numbers above are on the new table; on the old one the league came out the same within noise (NFL test rosters 4.50 a carry and 24.1 points, world clubs 4.52 a carry).

Speed: the same within noise. `match_check nfl 4000` takes 29.6 s against 29.9 s on main after coach fire, and took 33.0 s against 32.0 s in a pair before it (two runs each, 4 cores, the same build).

Every table above is over main b9fa58d, before coach fire merged. On main 010fd83, with coach fire, the same runs move the same way: the NFL test rosters 4.42 to 4.52 a carry, the line's edge 0.030 to 0.065 a point, points 23.8 to 24.1; world seed 1's clubs 4.46 to 4.50 a carry (real 4.50), the backs' lasting spread before contact 0.28 to 0.38 (real 0.36), yards a carry sd over 204-carry blocks 0.49 to 0.57 (real 0.57), points sd 9.6 to 9.9 (real 9.9) and games within 8 55.7% to 54.1% (real 53.5%); FBS 4.76 a carry both, the line's edge 0.037 to 0.080, points 23.5 to 23.3; high school 5.70 to 5.76 a carry, points 18.2 to 19.0, points sd 14.8 to 16.4. The call table's cells come out the same on it, cell for cell. `fit_check` on FBS seed 151 again (3,000 games an arm, main 010fd83 against this branch merged with it): a lineman's Run Blocking -0.02 to +0.07 a carry on main (3 of 13 arms past the noise) and +0.01 to +0.15 after (11 of 13), a defensive tackle's Block Shedding -0.04 to +0.02 allowed (1 of 5) and -0.12 to -0.08 (5 of 5), an edge's -0.05 to -0.03 and -0.12 to -0.11, the Mike's -0.06 to -0.04 and -0.11 to -0.07, and the back's Speed +0.08 to +0.10 and +0.07 to +0.11 a carry.

`fit_check` (team 0 the typical team, each arm one change on the same games; FBS seed 151 at 3,000 games an arm and NFL seed 161 at 2,400; * past the noise), main and after:

| +15 on team 0 | FBS 151, main | FBS 151, after | NFL 161, main | NFL 161, after |
|---|---|---|---|---|
| a lineman's Run Blocking: yards a carry | -0.00 to +0.08 (5 of 13 arms*) | +0.02 to +0.14 (8 of 13*) | -0.02 to +0.04 (0 of 13*) | -0.01 to +0.15 (10 of 13*) |
| the same: run blocks won, of 100 | +7.3 to +11.6 | +8.4 to +16.9 | +6.0 to +10.3 | +5.9 to +14.1 |
| the same: team run success, points | -0.0 to +0.8 | +0.5 to +1.7 | -0.1 to +0.7 | +0.4 to +1.6 |
| a tight end's Run Blocking: yards a carry | +0.01 to +0.06 | +0.05 to +0.09 | +0.01 to +0.10 | +0.05 to +0.15 |
| a defensive tackle's Block Shedding: yards a carry allowed | -0.02 to -0.01 (0 of 5*) | -0.12 to -0.08 (5 of 5*) | -0.03 to +0.01 (0 of 5*) | -0.13 to -0.06 (5 of 5*) |
| the same: his first tackles on runs a season | -2.8 to +2.0 | -0.1 to +7.3 | -6.9 to +2.1 | -1.7 to +7.2 |
| an edge's Block Shedding: yards a carry allowed | -0.05 to -0.03 | -0.13 to -0.09 | -0.03 to -0.00 | -0.14 to -0.13 |
| the Mike's Block Shedding: yards a carry allowed | -0.05 to -0.04 | -0.11 to -0.09 | -0.07 to -0.05 | -0.10 to -0.07 |
| the back's Speed: yards a carry | +0.12 to +0.13 | +0.07 to +0.11 | +0.09 to +0.11 | +0.12 to +0.14 |
| the back's Ball Carrier Vision: yards a carry | +0.03 to +0.11 | +0.03 to +0.04 | +0.02 to +0.06 | +0.04 to +0.07 |

The arms are the center, left guard and left tackle in power gap, West Coast and wide zone, the right guard and right tackle in the first two, the tight ends in 12 and 13 personnel and West Coast, and the defensive tackles, edges and the Mike in the West Coast and 3-4 contexts (`fit_check list`). Points move a little: a lineman's +15 is -0.1 to +0.8 points a game (8 of 26 arms past the noise, 1 before) and a defensive tackle's -0.6 to -0.3 allowed (-0.5 to +0.1 before), since one man is a fifth of the line and runs are under half the snaps. The right tackle moves the least (-0.01 to +0.09 a carry). On FBS seed 171, the repeat seed, the same: a lineman's Run Blocking -0.03 to +0.07 a carry before (5 of 13 past the noise) and +0.02 to +0.15 after (10 of 13), a defensive tackle's Block Shedding -0.03 to -0.00 allowed (0 of 5) and -0.11 to -0.05 (5 of 5).

The back's own ratings keep what they had. Speed: +0.07 to +0.14 a carry. Ball Carrier Vision averages +0.04 a carry over its eight arms after (wide zone and power gap in four runs: FBS 151, FBS 171, NFL 161 and FBS 151 after coach fire) against +0.05 before, inside the noise: one arm's read carries about ±0.03 a carry, so two builds' reads of it differ by about 0.04. In wide zone it first read lower after (+0.04, -0.01 and +0.04 at FBS 151, FBS 171 and NFL 161, from +0.11, +0.06 and +0.06), but main itself fell from +0.11 to +0.03 at FBS 151 when coach fire merged, which doesn't touch the back's read, and on that main this change takes it to +0.06.

Tried and dropped (NFL test rosters, seed 11):

- **The tackle rule alone** (the gate and `ARM_OUT`): the line's edge 0.031 a point, 4.48 a carry. The stop came from the shed, not the tackle.
- **The gate and the runner's read:** 0.034 a point.
- **No floor on the pull** (2 × 0.9 × (0.5 + w)₊, so a man well behind on his block gets none): 5.03 a carry, linemen 33.9% of first tackles (real 43.1%).
- **An added drift of 0.2 × the edge while the runner is near:** 0.058 a point but 4.58 a carry and 2.54 yards before contact, so the league's run game moves.
- **e^(edge / 6) and e^(edge / 12):** 0.070 and 0.058 a point, 20.2% and 19.0% of runs for 0 or less; 9 sits between.
- **A blocker can't pick up a man already in the tackle** (minor bug 404): the play log's count falls from 37.5% to 24.8% and yards a carry rise to 4.47 with the pile and yards after contact, a change outside item 7, so it is left for its own call.

Still off: inside runs 0.3 a carry short and outside runs 0.3 long (world clubs 1.3), linebackers make too few first tackles, and runs of 20+ are half of real (item 9, lane SF9). Short yardage (item 8) is measured again after this lane, as its spec asks: team 0's backs convert 77-78% of designed runs on 3rd and 4th and 2 or less at the NFL (78-80% before) and 81-84% at FBS (82-84% before), against 67% real, and its quarterbacks 89-95% (real 79%), so it stays lane SF9's. Runs of 20+ don't move (NFL 0.9-1.2% of the backs' carries, FBS 1.3-1.8%, real 2.2%).

## Play action that works (scheme-fit lane SF1, item 3, 2026-11-17)

Design: `docs/design/scheme-fit.md`, item 3 (Cain: yes, "result breaking"), and his pick on 2026-11-17, "fake on any dropback play": play action is a tag any dropback concept can carry, and the coaches' table learns each concept with and without it. How it works: `docs/reference/how-it-works/match-engine.md`, "Play action", and `play-calling.md`, "Play action". Real numbers are FTN charting with nflverse play-by-play, RPOs left out: 2024 for the spec's targets (screens left out too), 2022-2025 for the call habit (screens in, since a screen can come off a fake). Every size is Claude's, proposed, not confirmed.

What was wrong:

- **The fake was a straight drop with a pause.** The quarterback backed up for 0.35 s more with no back meeting him, the line pass-set as on any dropback, and the fake reached only the coverage: later reads, and until they read it, men not in a deep zone or on a wide receiver stepped toward the line. The rush came at once into a quarterback who was later to his set: 22.9% of play-action dropbacks were sacks (real 6.6%), worth -0.09 EPA a dropback on the test league (real +0.15).
- **The boot ran into the rush.** It kept the standard protection, and the quarterback set 7 yards toward the strength side, where his tackle was already blocking: 47% sacked (real 5.7% on boots and rollouts).
- **Only three concepts could fake** (the shot, the dig and the boot), so play action was 7.9% of NFL dropbacks (real 21.2%).

What changed (`game/scrimmage.rs`, `game/sim.rs`, `game/calling.rs`, `game/playbook.rs`, `game/sheet.rs`, `game/tables.rs`, `game/flow.rs`; the panel in `afm-game`, `lane_gameplan/likeus.rs`):

- **The tag and the call.** Any dropback concept but the RPO halves and the three play-action concepts (which fake already) can carry the fake; screens too (27% of real screens come off a fake). It is decided with the throw, before the look, so a fake comes from the run's own personnel and backfield. How often: the league's real habit for the down, distance, score, clock and field (`data/real-world/nfl_play_action_rate.csv`), leaned on the odds by the scheme (wide zone 1.75, wing-T 1.6, power 1.35, West Coast 1.0, spread option 0.7, Air Raid 0.55), by your word to a player promised play action, and by what the coaches' table says the fake adds against the looks this defense shows. A throw off the call sheet fakes at the caller's own habit too: it keeps the fake of his own call when that was a throw, and when it replaces a run (which has no fake to keep) it fakes at his habit for the spot.
- **The fake.** The back takes the run's path through the mesh (0.8 s under center, 0.7 in the pistol, 0.6 in the shotgun), the quarterback rides it and pulls it, and the back carries the fake 0.45 s into the line before he takes his job in the pass. The quarterback finishes his drop at least 2 yards past the mesh (a deeper drop keeps its depth, and the boot keeps its own spot), 0.45 s later to his set than on a straight drop.
- **Who it holds.** Everyone who keys the backfield plays the run he is shown until he reads the pass (his own read time, which the fake already lengthens by his Play Recognition, Discipline and Downhill habit and the passer's Ball Handling against his level's typical starter): the rushers, the zone defenders, and a man on a tight end or a back. A man on a wide receiver has his eyes on his man. A fooled rusher in a block plays it as the run: he gets no nearer the passer, and the block stands where it is until he reads the pass, or the quarterback throws or tucks it and runs (rolling out on the boot or breaking the pocket to throw on the move does not end it).
- **The protection.** With the back in it, a half-slide (not on the boot, below, where the back has no man of his own and blocks only a free rusher who comes into him on his path): the guard and tackle on the side he fakes to block the down linemen over them (the tackle has the end), the center and the far side slide a gap away, and the back has the first rusher left on his side from the center out. He blocks a free rusher who comes into him on his path, and from the mesh on his own man if that man comes and he sees him (Football IQ and Pass Blocking against the blitzer's Blitzing); otherwise he carries the fake, then blocks or releases. When he runs a route, the standard protection.
- **The hot throw.** Once his eyes are back from the mesh (0.2 s after it under center, at once in the shotgun and the pistol), a passer with a free man coming can throw before he sets, by his own poise and blitz reading (`urgent`); the hot read's window runs the fake's 0.45 s later. A throw he decides on in that window goes when it would have, even if the blitzer is picked up first; outside it he reads nothing new until a tenth of a second after he sets, and the back still carrying out the fake is nobody's target.
- **The boot.** The guard on the boot side pulls to the end man there; the blocker who had the end takes the guard's man, and if nobody had the end, a lineman with no man of his own blocks back on the guard's man. The quarterback keeps rolling outside and back toward the line at 0.48 of his top speed (about 4.8 yd/s, 10.7 mph, for the NFL's typical starter; a quick passer gets outside sooner), eyes downfield, and a back lined up on the ball runs his route to the side the quarterback rolls to (the back who fakes the run away from the roll runs his later, from where the fake left him).
- **The coaches' table** (`crates/afm-engine/data/call_values.csv`, `call_values`) has a play-action row for every concept that can carry the fake, played from the shotgun against every look, and a caller weighs the fake against the look as he weighs the concept. The straight pass rows stay as on main (minor bug 405: the tool's fixed teams throw a storm of picks into the Cover 1 robber), so each faked row is its straight row plus what the fake changes on the same snaps (`tools/call_values/compose.py`); the three play-action concepts' rows and the runs are rebuilt on this lane (it moves only the draw, by the fake's sell, at most 0.28 a cell).
- **The line chart** counts a back who blocks after the fake in the protection, with the man the half-slide gave him, so a seven-man play-action protection is charted as Max (the usage promises read it).
- **The game plan's "teams like us" panel** reads a faked play as the play the sheet names ("play-action flood" is flood), and a play with motion too.

The league's play action (`match_check`, 2,000 games at each level, seed 1, every team on its own staff, college and NFL teams on their own call sheet too (high school staffs draft none, as in the game); main with SF3 merged, then after; real is the NFL, and no college charting is on file):

| | NFL | FBS | High school | Real |
|---|---|---|---|---|
| play action, share of dropbacks | 7.9% to 19.6% | 7.1% to 19.9% | 8.7% to 19.9% | 21.2% |
| the same on 1st, 2nd, and 3rd and 4th down | 10.5%, 6.6%, 5.8% to 31.2%, 20.0%, 3.3% | 9.3%, 6.2%, 5.1% to 31.7%, 19.5%, 2.8% | 11.9%, 6.5%, 6.7% to 32.5%, 19.2%, 2.7% | 36.6%, 20.8%, 4.2% |
| EPA a dropback, play action | -0.086 to +0.189 | -0.281 to +0.070 | -0.423 to +0.066 | +0.149 |
| EPA a dropback, straight drops | +0.119 to +0.112 | +0.071 to +0.056 | -0.081 to -0.103 | +0.031 |
| play action over a straight drop | -0.205 to +0.077 | -0.352 to +0.014 | -0.342 to +0.169 | +0.118 |
| sacked, play action | 22.9% to 4.7% | 20.7% to 5.6% | 27.2% to 5.7% | 6.6% |
| sacked, straight drops | 4.7% to 4.8% | 5.7% to 5.9% | 8.9% to 9.1% | 7.3% |
| sacked, the boot | 46.9% to 2.4% | 44.8% to 2.6% | 39.5% to 2.0% | 5.7% (every play action that leaves the pocket) |
| the boot, share of play action | 35.1% to 2.1% | 29.2% to 1.9% | 41.5% to 5.5% | (36% leave the pocket, flushed passers too) |
| pressured, play action against straight drops | 2.00 to 0.93 times | 1.75 to 0.92 | 1.56 to 0.75 | 1.19 |
| time to throw, play action and straight (s) | 3.20 and 2.41 to 2.82 and 2.42 | 3.33 and 2.50 to 2.93 and 2.52 | 3.58 and 2.58 to 3.10 and 2.58 | 3.15 and 2.66 |
| yards an attempt, play action and straight | 11.02 and 7.38 to 8.59 and 7.28 | 9.41 and 7.18 to 7.95 and 7.13 | 8.92 and 6.44 to 7.77 and 6.34 | 8.60 and 6.93 |
| air yards a play-action attempt | 20.1 to 11.8 | 20.4 to 11.3 | 18.3 to 10.0 | 9.2 |
| play-action throws behind the line | 0.4% to 5.7% | 0.8% to 6.5% | 1.1% to 6.5% | 14.8% |
| play action from under center | 40.7% to 56.9% | 37.6% to 50.2% | 59.9% to 65.7% | 58.1% |
| straight drops from under center | 26.6% to 25.8% | 20.5% to 20.8% | 26.3% to 26.2% | 4.0% |
| sacks a team game | 2.08 to 1.65 | 2.05 to 1.85 | 2.24 to 1.85 | 2.41 (FBS 2.00) |

Why it moved: the fake holds the rushers and the box until their reads, so play-action pressure fell below a straight drop's and the sacks fell with it; the half-slide gives the back a man of his own; on the boot the guard has the end man, so the roll is rarely sacked (2.4% at the NFL), though a third of boots are still pressured. The call habit puts the fake on early downs from run looks (57% of NFL play action from under center, real 58%), and air yards a play-action attempt fell by 41% at the NFL (45% at FBS and in high school) because any concept, short ones too, can carry the fake now.

The typical team (`fit_check`, the spec's own measure: team 0 of each test league is the level's typical team, here in the West Coast context; FBS seeds 151 and 171 at 3,000 games an arm, the NFL's 161 at 2,400; main with SF3 merged, then after):

| Measure (West Coast) | FBS 151 | FBS 171 | NFL 161 | Real |
|---|---|---|---|---|
| play action, share of dropbacks | 3.5% to 21.7% | 3.3% to 20.8% | 4.2% to 20.7% | 21.2% |
| EPA a dropback, play action | -0.211 to +0.151 | -0.195 to +0.125 | -0.032 to +0.210 | +0.149 |
| EPA a dropback, straight drops | +0.195 to +0.197 | +0.172 to +0.164 | +0.163 to +0.168 | +0.031 |
| play action over a straight drop | -0.406 to -0.046 | -0.367 to -0.039 | -0.195 to +0.042 | +0.118 |
| sacked, play action | 19.9% to 5.2% | 19.1% to 5.1% | 21.9% to 5.0% | 6.6% |
| sacked, straight drops | 3.9% to 3.9% | 3.7% to 3.8% | 4.2% to 4.3% | 7.3% |
| the boot, share of dropbacks | 1.1% to 0.3% | 1.1% to 0.3% | 1.3% to 0.4% | |
| sacked, the boot | 44.5% to 2.0% | 39.7% to 2.4% | 51.3% to 1.8% | 5.7% (every play action that leaves the pocket) |

By system, after: the share of dropbacks with a fake, then play action over a straight drop (EPA a dropback):

| System | FBS 151 | FBS 171 | NFL 161 |
|---|---|---|---|
| Air Raid | 15.2%, -0.022 | 14.6%, -0.024 | 14.5%, +0.026 |
| spread option | 16.7%, +0.026 | 15.8%, +0.011 | 15.3%, +0.049 |
| West Coast | 21.7%, -0.046 | 20.8%, -0.039 | 20.7%, +0.042 |
| power gap | 25.2%, +0.016 | 24.1%, +0.004 | 23.9%, +0.054 |
| wide zone | 30.2%, +0.069 | 28.8%, +0.016 | 28.3%, +0.096 |

Play action itself is near real on the typical team at FBS (+0.15 and +0.13 EPA a dropback) and above it at the NFL (+0.21; real NFL +0.15); its straight drops run far above real (+0.16 to +0.20, real +0.03), so the gap between them comes out short (below, "Left open").

The quarterback's two play-action ratings, re-measured (+15 on team 0's quarterback, points a game ± one standard error; main with SF3 merged, then after):

| +15 on team 0's quarterback | FBS 151 | FBS 171 | NFL 161 |
|---|---|---|---|
| Ball Handling, West Coast | -0.18 ± 0.22 to +0.37 ± 0.27 | -0.20 ± 0.21 to +0.40 ± 0.26 | +0.08 ± 0.17 to +0.11 ± 0.20 |
| Ball Handling, wide zone | -0.12 ± 0.15 to +0.26 ± 0.23 | -0.03 ± 0.17 to -0.10 ± 0.23 | +0.06 ± 0.17 to +0.05 ± 0.19 |
| Ball Handling, spread option | -0.24 ± 0.27 to -0.06 ± 0.27 | -0.06 ± 0.18 to -0.23 ± 0.23 | +0.09 ± 0.20 to +0.25 ± 0.24 |
| Throw on the Move, West Coast | -0.02 ± 0.10 to +0.22 ± 0.10 | +0.02 ± 0.09 to +0.14 ± 0.10 | +0.16 ± 0.09 to -0.08 ± 0.11 |
| Throw on the Move, wide zone | -0.07 ± 0.13 to +0.04 ± 0.16 | +0.11 ± 0.09 to -0.03 ± 0.10 | +0.10 ± 0.11 to -0.14 ± 0.11 |

One cell of the fifteen is past the noise (Throw on the Move in the West Coast at FBS seed 151, +0.22 ± 0.10; +0.14 ± 0.10 on seed 171 and -0.08 ± 0.11 at the NFL), about what chance gives, and each arm moves EPA a dropback by under 0.02. +15 Ball Handling makes the fake's own part of each fooled man's read 16% longer (`SELL_PER_POINT`), about 0.05 s or 5% of his whole read for a typical starter, and only on the 15-30% of dropbacks with a fake (and on draws): over the nine cells it averages about a tenth of a point a game. Throw on the Move reads only on a throw at over 3 yd/s, and the boot is 2% of play action in the league (left open, below; on the typical team 0.3-0.4% of dropbacks in the West Coast, 1.2-1.5% in wide zone), so few throws read it.

The league totals that moved (`match_check`, seeds 1-12 at 400 games each, at every level; main with SF3 merged, then after, with the change ± its standard error over the 12 seeds). Every total stays inside its band in `tests/match_engine.rs`.

| A team game | NFL | FBS | High school | Real |
|---|---|---|---|---|
| sacks | 2.11 to 1.64 (-0.47 ± 0.03) | 2.04 to 1.76 (-0.28 ± 0.02) | 2.18 to 1.88 (-0.30 ± 0.03) | 2.41 (FBS 2.00) |
| pressure rate | 22.3% to 20.2% | 24.2% to 22.8% | 31.4% to 29.4% | 22.2% |
| pass attempts | 33.5 to 34.6 (+1.09 ± 0.07) | 31.6 to 32.9 (+1.28 ± 0.09) | 21.2 to 22.0 (+0.77 ± 0.07) | 33.3 (FBS 31.0) |
| net pass yards | 234.8 to 247.5 (+12.7 ± 0.7) | 219.3 to 232.4 (+13.1 ± 0.9) | 122.8 to 132.6 (+9.8 ± 0.8) | 218.6 |
| yards an attempt | 7.38 to 7.44 (+0.06 ± 0.01) | 7.32 to 7.39 (+0.07 ± 0.03) | 6.45 to 6.58 (+0.13 ± 0.02) | 7.05 (FBS 7.29) |
| points | 24.73 to 25.61 (+0.88 ± 0.10) | 23.54 to 24.32 (+0.78 ± 0.18) | 17.76 to 18.41 (+0.65 ± 0.10) | 22.51 (FBS 26.97) |
| EPA a play | +0.036 to +0.057 | +0.016 to +0.030 | -0.011 to +0.004 | -0.004 |
| snaps under center | 40.3% to 43.4% | 31.8% to 34.3% | 43.5% to 45.9% | 31.9% |
| tight ends' share of targets | 17.1% to 16.3% | 13.5% to 13.3% | 13.5% to 13.7% | 21.9% |

Why: the sacks play action gave away are gone (above), so those snaps are throws now (0.47 a team game at the NFL, 0.28 at FBS, 0.30 in high school). With fewer scrambles and more plays a game (+0.47, +0.88 and +0.48; why is not measured), that is about one more attempt, 10 to 13 more net yards and most of a point a team game at each level. The NFL test league already scored above real (24.7, real 22.5); FBS moves toward its real 27.0. Straight drops were sacked short of real before this lane and still are (4.9% at the NFL over the 12 seeds, real 7.3%), so the NFL's sacks are further below real now (1.64, real 2.41), and FBS's went from about real (2.04, real 2.00) to below it (1.76) (left open, below). Snaps under center rise because a fake comes from the run's own backfield, on top of straight drops that already came from under center too often (left open). Tight ends' share of targets slips at the NFL (17.1% to 16.3%, real 21.9%); why is not measured, and their routes are lane SF2's.

Seed 181's 32 NFL clubs (the world file from main 61ab9cc, `AFM_AB_WORLD`): `match_check` 2,000 games with every club on its own staff and call sheet, and `fit_check` with club 1 as team 0 (NFL seed 161, 2,400 games an arm, the West Coast context); main with SF3 merged, then after:

| | Every club (`match_check`) | Club 1 (`fit_check`) | Real |
|---|---|---|---|
| play action, share of dropbacks | 6.8% to 16.2% | 4.3% to 17.7% | 21.2% |
| EPA a dropback, play action | -0.092 to +0.197 | -0.269 to +0.099 | +0.149 |
| EPA a dropback, straight drops | +0.090 to +0.094 | +0.013 to +0.030 | +0.031 |
| play action over a straight drop | -0.182 to +0.103 | -0.282 to +0.069 | +0.118 |
| sacked, play action | 22.0% to 3.8% | 28.8% to 5.1% | 6.6% |
| sacked, straight drops | 4.3% to 4.2% | 5.9% to 5.7% | 7.3% |
| sacked, the boot | 44.0% to 1.2% | 54.1% to 6.1% | 5.7% |
| sacks a team game | 1.75 to 1.36 | | 2.41 |
| points a team game | 23.58 to 24.66 | | 22.51 |
| net pass yards a team game | 225.3 to 237.1 | | 218.6 |

On the world's clubs the gap is near real (+0.103, real +0.118). They fake on 16.2% of dropbacks, the test league's teams on 19.6%. Partly the schemes: 12 of the world's 32 clubs run the Air Raid, which fakes least, 10 the West Coast, 5 wide zone, 3 power gap and 2 the spread option; the test league has 9 Air Raid, 6 West Coast, 5 wide zone and 12 power gap teams. On the typical team's shares by system that mix gives about half of the 3.4 points; the rest is not measured. Their points stay inside the world's agreed 20-25.

Speed (`match_check`, 2,000 games at seed 1, the machine otherwise quiet, main with SF3 merged and after in turn, three rounds; the games' own time): NFL 15.4 s on main against 16.2 after (+5.6%), FBS 16.2 against 17.1 (+5.1%), high school 11.6 against 12.1 (+4.3%). Every round was slower after (+2.6% to +10.5%).

Left open:

- **The league's sacks.** Play action is sacked near real now (4.7% at the NFL, real 6.6%), but straight drops were short of real before this lane and still are: 4.8% (real 7.3%), and 5.0% on 3rd and 4 or more on the 240 games below (real 10.6%). Sacks a team game are 1.64 at the NFL over the 12 seeds (real 2.41), 1.36 on seed 181's clubs. The pass rush is lane SF8's.
- **The gap is short of real** at the NFL (+0.077 EPA a dropback, real +0.118) and at FBS (+0.014; no college charting on file). Play action itself is at real: +0.177 on 240 NFL test-league games (seeds 1001-1240) without screens and RPOs, real +0.150 (2024); their straight drops are +0.131 (real +0.032), a gap of +0.046 on those games. The straight drops are too good, most of all on 3rd down, three tenths of them: +0.263 on 3rd and 1 to 3 (real -0.127) and +0.159 on 3rd and 4 or more (real -0.034; real is 2024's 3rd downs alone). With those at real the gap on those games would be about +0.12. This lane leaves straight drops about as they were (+0.119 to +0.112 at the NFL); they are the pass rush's and the coverage's lanes (SF8, SF5 and SF7).
- **The boot, the shot and the dig** (minor bug 410, fixed 2026-11-18): the coaches' table centered the faked row of each by its own mean, so their own edge went out with their level (they fake on every snap and have no straight row) and each weighed one of 27 off a fake, about 2% of play action. The faked row is now shifted by the mean of the straight concepts of its own depth, as an ordinary concept's is by its own straight row, so the edge the fake gives them counts. On the NFL test league (`match_check nfl 2000`, seed 1): the boot 2.1% to 7.1% of play action, the shot 2.2% to 4.8%, the dig 2.3% to 5.8%; play action's EPA a dropback +0.189 to +0.214, its air yards an attempt 11.8 to 12.5 (real 9.2; the shot and the dig go deep, still the left-open short throws below). Real boots and rollouts are a larger share still (36% of play action out of the pocket, flushed passers too), so the boot is still below real.
- **Short play-action throws.** 5.7% of play-action throws are behind the line (real 14.8%), and air yards a play-action attempt are 11.8 (real 9.2).
- **Pressure.** Play action is pressured 0.93 times as often as a straight drop (real 1.19), and its time to throw is 2.82 s (real 3.15).
- **Straight drops from under center** (minor bug 411, fixed 2026-11-18): the gun draw added the system's gun lean and the caller's tell to a drop, and 21 and 22 personnel went under center whatever the play, 26% of straight drops (real 4%). A straight drop is now under center by a tenth of the system's under-center lean, led by the caller's tell, and a two-back package throws from the gun. NFL test league: straight drops under center 25.8% to 5.9% (a league with more under-center systems than the world's), dropbacks 31.9% to 15.4% (real 14.1%), snaps 44.1% to 33.6% (real 31.9%), runs 61.3% to 60.4% and play action 56.9% to 52.1% (real 58.0% and 58.1%). Screens, called after the look, go from 41.1% to 24.0% (real 18.7%). Straight drops from the gun are quicker and sacked less, which uncovers the pass rush's gap (SF8): sacks 1.64 to 1.43 a team game at the NFL (real 2.41), points 25.5 to 26.1 (test band 20-28), FBS 23.8 to 24.4, high school 18.6 to 18.9.
- **The two-high floor test** reads 87% two-high under a 0.95 floor (main 91%): the coordinator leans off two-high against an offense that fakes and runs well from run looks.
- **The scramble drill** (minor bug 409, fixed 2026-11-18): the passer who breaks out of the pocket headed for a spot three yards away, so the spot's distance set his pace (2.2 a yard, 6.7 yd/s) for every passer. He now aims three steps ahead at 0.67 of his top speed, the same 6.7 yd/s for the NFL's typical starter, 6.2 for a 5.2 forty and 7.1 for a 4.5 (`EXTEND_PACE`).
- **Faked throws count as play action** (minor bug 412, fixed 2026-11-18): `OffCall::family` reads the fake, `Film.faked` keeps how many throws of each concept came off one, and `Film::families` moves them from their concept's family (a faked flood is no longer a flood) to play action, screens excepted; so the film's mix, the ideas that spread from it, a new idea's surprise and how well a man knows his job (busts) see the fake. A new field on the film, empty in older saves.

## The inside line's rotation and the weather's size (engine gaps items 29 and 30, 2026-11-18)

Items 29 and 30 of `docs/design/engine-gaps.md`, one small-fixes lane. Every size is Claude's under Cain's proxy (2026-11-18), proposed, not confirmed. Real numbers: nflverse play-by-play 2021-25 (regular season, outdoor and open-roof games) and snap counts 2021-25 (2023-24 for the 4-3 split); the scripts are in the project folder at `afm/engine-gaps/tools/small_fixes_*.py.txt`.

What was wrong on main:
- **The inside line never rotated.** A tired man sits only for a backup above the same energy line (`pick`). Once the room has played a few snaps nobody is above it, so the starters play on: the top two tackles played 82% and 74% of their team's snaps, the fourth 5%. Moving the line or the allowance did nothing (0.90 and 600, 0.95 and 3,000, 0.99 and 9,000 all left 82-89% and 69-77%), as bug 368's sweep found. Letting a backup in when he is only fresher than the starter moved it 1-3 points. Real staffs rotate tackles by plan.
- **The wind's miss grew evenly with its speed** (0.010 a mph). Real dry games barely move to 10 mph and then fall fast, so main charged too much for a breeze and too little for a strong wind: 17 mph cost 1.7 points a team against the default 5 mph (real 15-19 mph against under 10: 2.7).
- **A wet ball's miss was a flat 10%.** Real rain hits long throws hardest (20+ air yards: 37.2% to 31.3% complete; under 10: 72.8% to 70.0%). Main's rain cost 1.7 points a team and 0.47 yards an attempt (real 3.4 and 0.75; 2.9 points in rain under 10 mph, as rain games are windier).

What changed (`game/flow.rs`, `game/scrimmage.rs`):
- **The staff rotates the inside line in waves** (`line_waves`, `DT_WAVE_SPREAD` 40, `DT_WAVE_STAY` 2). Each tackle's planned share of the room's snaps is ∝ e^(-gap / 40), gap his points behind the room's best man; the men furthest behind their share go in first, and a man on the field counts 2 snaps ahead, so they come in waves of a few snaps. The energy rule still spells a man who is spent. Not on kick units, not against a no-huddle (the men on stay on), and not when your own rotation plan (G15) names a man of the room. A star 20 points better than his backups still plays most snaps; a room of equals splits them.
- **Wind: 0.00129 × wind² / (1 + (wind / 20)²) × (1 + 0.01 × distance)** on the miss (`WIND_MISS`, `WIND_GALE`). A passer allows for a breeze but not a gale's gusts, and in a gale he throws lower and harder, so it levels off past 20 mph (real 20+ mph games, 18 of them at 23 mph on average, lose 0.46 yards an attempt, less than 15-19 mph's 0.65).
- **Rain or snow: 1 + 0.007 × distance** on the miss (`WET_THROW`): 3.5% at 5 yards, 21% at 30. The catch's ×0.97 in the wet is unchanged.
- Tried and dropped: footing (both sides' burst and cut 10% lower on a wet field raised yards after the catch by 0.5 a catch, real -0.37, because tacklers lose their closing burst more than carriers lose their cut) and a slower first step after a wet catch (no change in yards after the catch). Both are in `GAPS.md`, with ball placement after the catch.

`match_check` against main fe3e2b3 (the game code is the same as d6f1d71's), same seeds (seed 1; NFL and FBS 2,000 games, high school 1,000; `AFM_RAIN=1` and `AFM_WIND` runs at the NFL; `AFM_SNAPS=1` prints the rank shares, new here):

| NFL | main | after | real |
|---|---|---|---|
| tackles' snaps a game, ranks 1-4 | 82%, 74%, 38%, 5% | 71%, 63%, 48%, 14% | 68%, 50%, 31%, 16% (4-3 teams 68%, 54%, 36%, 23%) |
| points a team game, default (5 mph across) | 24.73 | 24.84 | 22.51 |
| rain against default: points | -1.72 | -2.36 | -3.45 (se 0.96); -2.87 under 10 mph |
| rain: yards an attempt | -0.47 | -0.68 | -0.75 |
| rain: completion, all / 20+ air / under 10 | -3.3 / -4.1 / -3.8 pts | -4.1 / -7.0 / -4.5 | -3.5 / -5.9 / -2.8 |
| wind 10 mph against none: points | -1.23 | -1.38 | -1.36 (10-14 against 0-4) |
| wind 17 against none: points / yards an attempt | -2.45 / -0.53 | -3.11 / -0.69 | -3.03 / -0.65 (15-19, se 0.15) |
| wind 22 against none: points / yards an attempt | -3.56 / -0.64 | -4.05 / -0.84 | -1.17 (se 2.0) / -0.46 (se 0.27; 20+) |
| wind 17 against the default | -1.70 | -2.34 | -2.69 (15-19 against under 10, se 0.8) |
| sacks / pressure rate | 2.08 / 0.221 | 2.07 / 0.219 | 2.41 / 0.222 |

- FBS: tackles 77% to 66% (top two); ranks 70%, 62%, 49%, 25%; points 23.32 to 23.66 (noise is about 0.3). High school (three tackles a roster): top two 82% to 68%, ranks 71%, 65%, 54%; points 18.21 to 18.19. No real snap counts for college or high school.
- Every other count in `AFM_GAPS=1` moved inside noise (injuries by position vary by about 0.02 a team game between seeds).
- The second tackle stays above real because the engine's fronts always field two tackles (three in a 3-4 base): real 4-3 teams line up 1.83 inside men a snap, sliding edges inside on passing downs, and the engine has no such package (`GAPS.md`).
- Rain's short completions fall 1.7 points more than real, all from the catch's ×0.97, which this lane kept; its long ones 1.1 more. Both sit inside rain's 60 games.
- `match_check nfl 2000` takes 14.8 s (main 14.5 s) on 4 cores.
- The coaches' call table and `decide_fit` were not rerun: in the default games the change is inside noise (points +0.11, yards an attempt +0.05), and the weather moves only bad-weather games, which the tables don't model.

Measured again over main ea85aad (with scheme-fit lane SF1's play action), the same seeds:

| NFL | main | after | real |
|---|---|---|---|
| points a team game, default | 25.49 | 25.80 | 22.51 |
| yards an attempt / a carry, default | 7.29 / 4.28 | 7.40 / 4.33 | 7.05 / 4.52 |
| rain against default: points / yards an attempt | -1.85 / -0.40 | -2.89 / -0.70 | -3.45 / -0.75 |
| wind 17 against none: points / yards an attempt | -2.79 / -0.58 | -3.13 / -0.72 | -3.03 / -0.65 |
| sacks a team game | 1.65 | 1.64 | 2.41 |

- Tackles by rank are the same as before (71%, 63%, 48%, 14%); FBS top two 77% to 66%, high school 82% to 68%.
- Over this main the rotation costs the defense more than before: points +0.31 at the NFL, +0.32 at FBS and +0.43 in high school, yards a carry +0.03 to +0.07. The backups play more snaps, and the rest the starters get doesn't yet win it back (`GAPS.md`).

## Personnel that fits the play and tight ends who run routes (scheme-fit lane SF2, items 1 and 2, 2026-11-18)

Design: `docs/design/scheme-fit.md`, items 1 and 2 (Cain: "personnel is a preference but scheme should still decide the play"; the backup tight ends' routes "a gamebreaking miss", because they get no receiving stats to grow on). Built on lane SF1, which decides play action with the throw, before the look. How it works: `docs/reference/how-it-works/play-calling.md` (the order of the call, personnel, the guidelines, a man with no route) and `docs/reference/how-it-works/match-engine.md` (the first read). Real numbers are 2024 NFL, nflverse play-by-play with its participation data and FTN charting (each target's man and the snap's personnel from the participation data); the league's totals (below) keep `match_check`'s own real columns: nflverse 2021-25 for the targets, FTN charting 2022-25 for where the quarterback lines up and for screens off a fake. Every size is Claude's, proposed, not confirmed.

What was wrong (on main, with SF1):

- **A preference took the group's place on any call.** The call fit its groups to the play (heavier on runs and fakes, lighter on straight dropbacks, by the caller's tell), then the head coach's group replaced the one drawn with chance 0.55 × his firmness, whatever the call: 47% of normal downs for a firm want. 13 personnel had no fit of its own, since it came only from that or from short yardage. So a power team set firmly to 13 threw on 41% to 46% of its 13 snaps (real 36%) and on 34% to 39% of its 12 snaps (real 46%): the heavier group threw more.
- **No concept read the second or third tight end.** The library draws the second tight end a route in 22 concepts, but none had him in its reads, and the quarterback throws only to his reads (feeding the best man and the scramble drill pick among them too). So the man in that role was never thrown to, and the third ran no route; the second and third on the depth chart caught the ball only on the snaps they played the first's role. With every team of the engine's test league set firmly to 13, tight ends drew 31% of the targets in 13 personnel at the NFL and 35% at FBS (real 56%) and the backs 30% (real 17%); set to 12, 21% of 12's (real 33%).

What changed (`game/calling.rs`, `game/playbook.rs`, `game/scrimmage.rs`, `game/flow.rs`, `game/sheet.rs`, `world/plans.rs`):

- **The group fits the play.** Each receiver a group trades for a blocker leans it toward runs and throws off a run fake by the caller's tell, and away from a straight dropback by the same: each weight × h^heavy, h = 1 ± 2 × tell (at least 0.2), heavy 10 personnel -1, 11 0, 12 and 21 1.25, 13 1.75, 22 2.75 (`Personnel::heavy_fit`; main had 12, 21 and 22 at 1 and 13 at none). A predictable caller (tell 0.33) matches his groups to his calls; a creative one (0.07) shows the same looks for both, so he still throws from heavy sets. For the NFL's typical caller (creativity about 14, tell 0.15), 12 and 21 come out on straight dropbacks 0.47 times as often as 11 for their share of the runs and fakes, 13 0.34 times and 22 0.19 (real 2024 NFL on first and ten, screens, RPOs and sneaks left out: 0.46, 0.47, 0.34 and 0.20). They are sized on first and ten, where the down doesn't pick the group. The fit is the fielded group's: a lean to 13 with two healthy tight ends fits like 12 (`available`).
- **A preference is a lean.** The head coach's group, or the one your word needs, gains its firmness × the scheme table's whole weight before the fit (`Groups::of`), so it comes out on every kind of call but mostly on the plays it fits. On normal downs and on 3rd and 1, a power team set to 13 passes as often as one with no preference (a unit test, `personnel_fit.rs`). Short yardage and the hurry-up keep their own groups.
- **The extra tight ends take the missing receivers' places.** Each receiver a concept reads that the group lacks gives his place in the reads to the group's next tight end past the first, in the concept's read order (12 and 22: the second; 13: the second, then the third; `stand_in`, `reads_in`). In the first inside place (the slot's) he keeps the slot's route only when it is a tight end's own, the seam, the corner or the drag (real playbooks' Y-seam, Y-corner and mesh), and otherwise runs the concept's own short route for the second tight end (the flat in 14 of the 22 concepts that draw one), or the slot's in Texas, which draws him none. In the flanker's place he runs the flanker's route when he lines up on the flanker's side (13's second tight end), and his own route when he lines up across the ball from it (22's second, inline on the weak side, and 13's third): the flanker's route is drawn for the other side of the play, the flood's corner on the boot, which rolls away from him (`route_in`, `strong_side`). Across the ball from the slot's place he keeps its route only when it works from either side (the seam, the drag, or a route the concept draws in both inside places, smash's two corners), so in snag 12 and 22's second tight end runs his own sit, not a corner away from its triangle. And he runs his own job wherever the borrowed route would finish within three yards of another receiver's (`lands_on`, the designer's rule that one defender covers both): from the wing beside the first tight end, the flanker's slant, hitch and curl and the slot's seam and drag ran on top of the tight end's own, so 13's second and 22's from the wing run their own in slant-flat, hitches, curl-flat, four verticals and mesh, and 12's from the wing in four verticals and mesh. Max protection keeps them in, a screen keeps its own men, and an RPO keeps its own read and routes. 11, 10 and 21 personnel read as before.
- **The split end steps off the line beside an inline tight end** (`align`, `off_line`). With a tight end attached on his side, the split end, and the flanker atop a stack, line up 1.2 yards off the ball (0.8 on it before), as in real two-tight-end sets, so the tight end is the end man of the line and eligible (`designer::legal`). Before, 12 and 22's second tight end and 13's third, now read and thrown to, stood covered inside the split end, and so did the tight end inside a stack's flanker (a unit test runs every concept from every heavy set through the designer's rules). The designer itself still counts a man exactly a yard off the ball, where the slots stand, as on the line, so it reads 11 personnel's slot as an end man (only your own designs see it); and in 10 personnel's doubles, trips and empty sets the flanker lines up off the ball, which leaves that group six on the line by the rule book's yard (atop a stack he is on it, and in a bunch the point man is; minor bug 416).
- **The concept fits the group as the rule book fields it**: it is drawn among the concepts that have one of their reads on the field (`readable`, `readable_library`). 13 and 22 personnel have no flanker for the tunnel screen; the CFL's 12-man sets and arena football's 8-man set for them do, and the call reads them (`OffCtx::players`, `Personnel::for_players`). One read on the field is enough, so a group with no slot can still call the bubble screen on the split end alone, a hurried throw at the screen's timing (minor bug 417, the same before this lane).
- **Third down reads the routes the group runs.** The caller's check for routes that reach the sticks takes the first two reads as his group lines up, so in 12 personnel Y-option's second read is the tight end's flat, not the slot's 10-yard curl (`sticks_depth`). The coordinators' kickoff sheet keeps its weights in a memo, which on those downs keys them by the group and, for 12, 13 and 22, by the set, which moves the extra tight ends' routes (`route_set`: 22's second tight end runs drive's 12-yard in from the wing and his own flat from across the ball), so it draws the same calls as working them out each time (two unit tests, one over every scheme, group and roster).
- **A sheet's throw fakes as its look says** (`sheet::faked`, `calling::sheet_fake_chance`). A sheet line keeps the throw's group, backfield, set and concept, not its fake, and the drafted call fitted the group, the backfield and the set to its fake, so the game reads the fake back from them: Bayes' rule on the call's own chances of that look off a fake and off a straight drop, in the snap's situation. Before (SF1's rule), a sheet's throw took his chance of a fake on any throw, or his own throw's fake, whatever the line's look, so the opening script's 13 under center faked no more often than its four wide in the gun. A unit test checks the read-back against the call's own throws, look by look.
- **An RPO's throw goes to a man on the field** (`pick_rpo`, `rpo_chance`): it is drawn among the RPO throws the group can run as the rule book fields it. 12 and 21 personnel, which have no slots, drew the RPO bubble on a third of their RPOs, and the snap played as a plain run filmed as an RPO.
- **The game plan's identity board** (`afm-game`, `lane_gameplan/identity.rs`) reads the personnel guideline as the engine applies it: on normal downs firmness k closes k / (1 + k) of the gap to the wanted group, 35% at Lean, where it showed main's swap (0.55k, 30%).
- **Your sheet in another league.** Your coordinators' call sheet for the week in the CFL or arena football (`draft_with`, drafted on plan day) is drafted on that league's own rule book, its players a side and its two-point line (`world/plans.rs`, `seat_book`); it used to take the NFL's (`level_of`). The sheet drafted at kickoff already read the game's rules; it now reads its players a side too, and so does `match_check`'s timing of it under another league's book.
- **Speed.** The groups sit on the stack, the runnable library concepts are a bit mask worked out once a group (`readable_library`), a group that runs the whole library draws its concept as before without asking each one (`LIBRARY_ALL`), a man who isn't an extra tight end leaves the stand-in check at once, third down reads its two routes one at a time (`reads_of`), and the fit has no `powf`.

Item 1, a power team set firmly to 13 personnel or to 12 (`fit_check`'s `pg13` and `pg12` beside `pg`, the same team with no preference; the audit's seeds, 3,000 games an arm at FBS and 2,400 at the NFL; SF1's engine head, then after; real 2024 NFL league-wide):

| | FBS 151 | FBS 171 | NFL 161 | real |
|---|---|---|---|---|
| set to 13: its snaps in 13 | 36% > 36% | 36% > 36% | 36% > 35% | |
| set to 13: pass rate from 11 / 12 / 13 | 65 / 37 / 44% > 69 / 41 / 40% | 63 / 34 / 41% > 67 / 38 / 37% | 70 / 39 / 46% > 75 / 43 / 40% | 65 / 46 / 36% |
| set to 13: the tight ends' share of 13's targets | 32% > 63% | 29% > 61% | 28% > 57% | 56% |
| set to 13: points a game | 26.29 > 28.13 | 25.93 > 26.95 | 23.63 > 25.35 | |
| no preference: points a game | 27.95 > 28.29 | 26.75 > 27.37 | 24.97 > 25.59 | |
| set to 12: pass rate from 12 | 42% > 43% | 40% > 41% | 45% > 44% | 46% |
| set to 12: the tight ends' share of 12's targets | 19% > 31% | 18% > 31% | 19% > 32% | 33% |
| set to 12: points a game | 27.54 > 28.43 | 26.42 > 27.07 | 24.95 > 25.52 | |

Why: on main the want replaced the group on 47% of normal downs whatever the call, so 13 threw at the team's whole pass rate and took straight dropbacks from 12. Now 13 gets its weight before the fit, which leans it toward runs and fakes, so the straight dropbacks go back to 12 and 11. Its share of the snaps is the same, because the lean is as big as the old swap. Points: on main a power team set to 13 scored 0.8 to 1.7 a game less than the same team with no preference, since its second and third tight ends' places were never thrown to and it threw from 13 at its whole pass rate; after, 0.2 to 0.4 less (one arm's noise is about 0.2 to 0.25 points a game, from the repeat table's z-scores). The typical team with no preference scores more too: 0.5 to 0.6 points a game in the West Coast context, the audit's base, which lines up in 12 personnel on 22% of its snaps, where its tight ends now draw 36% of the targets (22% to 23% before). The test league's own teams line up in 12 on 11% of their snaps (the league tally with no team set to a group), so the league's points rise less (`match_check`, below).

Item 2, the targets by group, league-wide (the engine's test league with every team set firmly to 12 or to 13, 2,000 games a level, seed 1; each team's tight ends ranked by their snaps, each target by his rank among the tight ends on the field; SF1's engine head, then after; real 2024 NFL):

| | NFL | FBS | real |
|---|---|---|---|
| 12 personnel: targets to the receivers / tight ends / backs | 58 / 21 / 21% > 53 / 33 / 14% | 58 / 21 / 21% > 55 / 31 / 14% | 33% to the tight ends |
| 12: the second tight end's share of the tight ends' targets | 0% > 53% | 1% > 50% | 43% |
| 13 personnel: targets to the receivers / tight ends / backs | 38 / 31 / 30% > 28 / 55 / 16% | 36 / 35 / 30% > 26 / 59 / 15% | 28 / 56 / 17% |
| 13: the first / second / third tight end's share of the tight ends' | 86 / 14 / 0% > 32 / 48 / 21% | 77 / 22 / 1% > 33 / 44 / 23% | 47 / 29 / 24% |
| air yards a target, 12: the first / second tight end | 9.5 / 7.1 > 10.1 / 8.0 | 9.2 / 8.9 > 9.7 / 7.8 | 7.0 / 6.3 |
| air yards a target, 13: the first / second / third | 8.5 / 7.4 / none > 9.0 / 7.9 / 6.9 | 8.7 / 7.4 / 6.6 > 8.9 / 7.6 / 6.9 | 7.6 / 6.5 / 4.5 |

With no team set to a group, the same: the tight ends draw 20% > 31% of 12 personnel's targets at the NFL and 21% > 31% at FBS, and 31% > 57% and 37% > 68% of 13's, where 13 comes only from short yardage and the goal line. With every team set to 12, on main the second tight end's few targets (46 at the NFL in 12 personnel, of 11,909 to tight ends) came on the snaps he played the first's role. The second tight end's targets in 12 personnel (NFL, after, every team set to 12): the flat 57%, the sit 19%, the drag 8%, the corner 6%, the seam 6%, the out 5%. Real: the quick out 34%, the hitch and curl 16%, the drag 9%, the corner 8%, the in and dig 8% (FTN's route names). The third's in 13 (NFL, after, every team set to 13): the flat 54%, the sit 25%, the out 10%, the seam 3%.

A backup tight end has a line of his own now, and his own skills move it (`fit_check`, the power team set to 12 or 13 on the audit's seeds; Catching +15 for that one man; a season is 12 games at FBS and 17 at the NFL; SF1's engine head, then after):

| | FBS 151 | FBS 171 | NFL 161 |
|---|---|---|---|
| set to 12, the second tight end: targets a game, yards a season | 0.94, 83 > 2.67, 267 | 0.80, 71 > 2.50, 250 | 0.51, 64 > 2.61, 365 |
| Catching +15: targets, yards | +0.08, +3 > +0.24, +33 | +0.07, +5 > +0.22, +24 | +0.06, +10 > +0.26, +50 |
| set to 13, the second: targets a game, yards a season | 1.79, 152 > 3.71, 362 | 1.48, 123 > 3.36, 334 | 0.86, 108 > 3.31, 481 |
| Catching +15: targets, yards | +0.05, +6 > +0.25, +48 | +0.00, +7 > +0.28, +34 | +0.04, +6 > +0.15, +38 |
| set to 13, the third: targets a game, yards a season | 0.07, 8 > 1.94, 193 | 0.06, 6 > 1.80, 176 | 0.04, 7 > 1.29, 183 |
| Catching +15: targets, yards | +0.00, +1 > +0.32, +32 | +0.00, +1 > +0.32, +27 | +0.00, -0 > +0.24, +37 |

Every Catching cell after is past the noise; before, only the second tight end's in 12 personnel were (+0.06 to +0.08 targets a game on all three seeds, and +10 yards a season at the NFL). The third's Catching +15 is the repeat table's claim for item 2 (`fit_check repeat`): +32, +27 and +37 yards a season on the three seeds, against +0.6, +0.6 and -0.2 (inside the noise) on SF1's head.

The league's totals hold (`match_check`, 2,000 games at each level on seeds 1-4, every team on its own staff, college and NFL teams on their own call sheet (high school teams draft none); SF1's engine head, then after, the change ± its standard error over the four seeds). Every total stays inside its band in `tests/match_engine.rs`, and the coaches' table doesn't move: `call_values` writes the same file on SF1's engine head and after, so the committed table stands.

| | NFL | FBS | high school |
|---|---|---|---|
| points a team game | 25.63 > 25.76 (+0.13 ± 0.07) | 24.16 > 24.40 (+0.24 ± 0.11) | 17.91 > 18.03 (+0.12 ± 0.02) |
| yards an attempt | 7.48 > 7.51 (+0.03 ± 0.01) | 7.42 > 7.48 (+0.06 ± 0.01) | 6.59 > 6.65 (+0.07 ± 0.02) |
| interceptions a team game | 0.736 > 0.732 (-0.004 ± 0.006) | 0.613 > 0.621 (+0.008 ± 0.004) | 0.342 > 0.338 (-0.004 ± 0.002) |
| targets to the wide receivers / tight ends / backs | 68.1 / 16.1 / 15.8% > 67.3 / 18.2 / 14.5% | 70.1 / 13.9 / 15.8% > 69.8 / 15.5 / 14.6% | 63.1 / 14.9 / 19.0% > 62.3 / 17.4 / 17.5% |

Real NFL targets: 59.3 / 21.9 / 18.1%. The tight ends move toward it; the backs move away, because on main they drew the throws the missing tight ends' places would have (30% of 13 personnel's targets, real 17%; now 16%). The league's backs were short of real before this lane, in 11 personnel, which it doesn't touch: 13% of 11's targets at the NFL on main and after. FBS points move toward their real 27.0. The sheet's fake (above) moves where play action comes from: at the NFL 56.0% > 60.4% of play action comes from under center (real 58.1%), at FBS 47.8% > 51.1%. Straight drops from under center fall too, 26.5% > 25.1% at the NFL (real 4.0%; minor bug 411 then took the rest, see "Play action that works", left open, fixed) and 18.7% > 17.4% at FBS, and not from the sheet alone: high school teams draft no kickoff sheet, and there straight drops from under center fall 22.6% > 22.0% (on all four seeds; 22.4% with the first build's fit sizes) while play action from under center holds (63.8% > 64.0%). That part is likely the group fit's: 21 and 22 personnel line up under center but in the hurry-up, and the fit sends them out on fewer straight drops. Screens off a fake rise from 34.2% to 36.9% of the NFL's screens and from 31.3% to 33.0% of FBS's (real 27.3%): the sheet's screens now fake as often as the same calls from the same look do when called live, and those fake more often than real (SF1's sizes). In high school they fall a little (24.7% > 24.1%); neither the concept filter nor the fit's sizes, each turned back off alone, moves that, and its cause is not traced. High school's points rise too over SF1's head (+0.12 ± 0.02 a team game; +0.03 ± 0.06 over main 349eefb, below), and the cause is not traced. Its teams line up in 12 personnel on 10% of their snaps and in 22 on 5% (the league tally with no team set to a group, 2,000 games at seed 1), and their second tight end drew 6% of 12's targets and 7% of 22's on SF1's head, 18% and 30% after, while the backs fell from 26% to 17% and from 34% to 21%; pass yards rise 2.1 a team game (± 0.5). But the lane's first build already threw to him (19% of 12's targets and 26% of 22's; the backs 17% and 23%), and there high school's points fell 0.06 (± 0.05). The rise came with the second review's fixes (below) together, +0.18 ± 0.05 over the first build, though each of five of them, turned back off alone, moves high school points 0.06 or less (the split end off the line and the fit's sizes the most, -0.06 ± 0.05 and -0.06 ± 0.03). Item 1 and item 2 were not turned off alone.

Measured again over main 349eefb, which has engine gaps items 29 and 30 (the inside line's rotation by plan and the weather at its real size, above; they change the games), the same way (2,000 games at each level on seeds 1-4; main 349eefb, then the lane merged into it at cc4e7a7):

| | NFL | FBS | high school |
|---|---|---|---|
| points a team game | 25.81 > 26.02 (+0.22 ± 0.09) | 24.44 > 24.63 (+0.20 ± 0.09) | 18.17 > 18.20 (+0.03 ± 0.06) |
| yards an attempt | 7.57 > 7.60 (+0.03 ± 0.02) | 7.52 > 7.56 (+0.04 ± 0.03) | 6.68 > 6.69 (+0.01 ± 0.03) |
| interceptions a team game | 0.741 > 0.740 (-0.001 ± 0.006) | 0.595 > 0.612 (+0.017 ± 0.007) | 0.334 > 0.338 (+0.004 ± 0.002) |
| targets to the wide receivers / tight ends / backs | 68.0 / 16.2 / 15.8% > 67.1 / 18.3 / 14.6% | 70.2 / 13.9 / 15.8% > 69.7 / 15.5 / 14.6% | 63.2 / 14.8 / 18.9% > 61.9 / 17.3 / 17.7% |

The tight ends gain as they did over SF1's head (+2.1, +1.6 and +2.5 points of the targets at the NFL, FBS and in high school). At the NFL and FBS the wide receivers and backs give up about the same shares as before; in high school more of it comes from the wide receivers here (-1.3 ± 0.2 points, -0.8 ± 0.1 over SF1's head) and less from the backs (-1.25 ± 0.15, -1.6 ± 0.05). High school's points barely move over this main: its pass yards still rise (+1.5 ± 0.6 a team game, +2.1 ± 0.5 over SF1's head), but its rush yards fall a little (-0.6 ± 0.4, -0.1 ± 0.4 over SF1's head) and its passing touchdowns hold (+0.001 ± 0.010, +0.017 ± 0.007 over SF1's head). Four seeds give only a rough spread: high school's change was ± 0.02 over SF1's head and ± 0.06 here. Over all eight pairs of runs, both mains, the lane adds 0.18 ± 0.05 points a team game at the NFL, 0.22 ± 0.07 at FBS and 0.07 ± 0.04 in high school.

Speed (`match_check`, 2,000 games at each level on seeds 1-4, SF1's engine head and after in turn on an otherwise quiet machine, two rounds; the games' own time): the NFL +2.3% and +2.7% (12.90 s to 13.25 on the second round), FBS +3.0% and +2.4% (13.78 to 14.10), high school -1.5% and +0.8% (9.32 to 9.40). Of the 8 pairs of runs at each level, the NFL and FBS were slower after in 6, high school in 2 (and tied in 1). Counted in instructions (callgrind, 160 FBS games at seed 1 on one thread): the games +2.1%, and 86% of that is the coordinators' kickoff sheet, which each college and NFL team drafts at kickoff and high school teams don't (+11.6%: each of its 3,080 calls fits the groups to the call, draws the concept among the ones the group can run and, on third and fourth down, reads the routes the group runs); the plays themselves +0.4% (the extra tight ends run their routes and are read). The speed fix (a group that runs the whole library draws its concept without asking each one, `LIBRARY_ALL`; a man who isn't an extra tight end leaves the stand-in check at once; third down reads its two routes one at a time, `reads_of`) plays the same games as the lane before it, line for line, on all 12 runs; the mask of the concepts a group can run (`readable_library`) and the fit without `powf` were in the lane from its first build.

The routes a tight end runs in a receiver's place are Claude's rule, proposed, not confirmed. Three were tried on the second tight end in 12 personnel (the league tally, FBS, 400 games, on the lane's first build):

- the slot's own routes: 9.8 air yards a target (real 6.3), with too few flats and outs;
- the library's own route for the second tight end alone: 5.1, with no corners or seams;
- the slot's route when it is a tight end's own (the seam, the corner, the drag), else the library's (built): 7.8 at FBS and 8.0 at the NFL on the final build (every team set to 12, 2,000 games), about two yards under the first tight end (9.7 and 10.1; real 0.7).

The rule across the ball came from a code review: on the boot, 22's second tight end (inline on the weak side) ran the flanker's corner, drawn for the flood on the strong side, toward the weak sideline, away from the roll, so the quarterback rolled away from his own read. He runs the concept's own job for him now (the drag back across into the roll), and so does 13's third in the flanker's place. A second review found the routes that finished on the first tight end's, snag's corner, the covered spots, the sizes worked out at creativity 10 rather than the level's typical caller, the RPO bubble from 12 and 21, the sheet's fake and the identity board's old rule; the tables here are measured after those fixes.

Still off:

- **A better tight end is fed more but scores no more.** Catching or Route Running +15 on the first tight end adds 0.19 to 0.45 targets a game, past the noise in all 18 cells (the West Coast, `pg12` and `pg13` on three seeds), and moves his team's points -0.38 to +0.44, none of the 18 past the noise (SF1's head: -0.32 to +0.43, one past it). His run blocking feeds him nearly as much as his hands (Run Blocking +15: +0.16 to +0.40 targets). On some dropbacks (10% plus 2% a point of his edge over the next man, at most 55%) the quarterback's first look goes to the man rated best at his own spot, whatever made him best, ahead of the concept's own order, and with more tight ends in the reads that feed picks them more (item 25, lane SF4).
- **In 13 personnel the second tight end out-draws the first** (48% of the tight ends' targets at the NFL against the first's 32%; real 29% and 47%). He takes the flanker's place, which many concepts read before the slot's, while the first keeps his own routes, and where the flanker's route would land on the first's he runs his own short job, which the quarterback finds more often. Who the quarterback reads first is lane SF4's (items 5, 6 and 25).
- **Tight ends' targets run deep.** Across the league, 1.1 to 3.1 air yards a target deeper than real at every rank (12 personnel at the NFL: the first 10.1, real 7.0; the second 8.0, real 6.3), and the power team's backups deeper still (the second 8.7 to 10.8, the third 8.0 to 10.6). Main's first tight end already ran 9.5; his is up because the second now draws many of the short throws he used to draw. The second's corners and seams are 12% of his targets in 12 personnel (real corners 8%, and no seam in FTN's top five for him). The depth of each route is the engine's own, not this lane's.
- **A team that lives in 13 still throws more of its 13 snaps than real** (the power team 37% to 40%; with every team of the test league set to 13, 48.8% at the NFL and 42.0% at FBS; real 36% league-wide). Real 13 personnel is a situational group used mostly for runs, and the fit leans a call only by the caller's tell. That a team in 13 on a third of its snaps throws from it more than the league's 36% is likely, but there is no real number on file for such teams.

`fit_check` (`run`, then `read`) gives the item 1 and backup tight end tables: `_personnel.md` for the groups, `TE1.md` to `TE3.md` for the men; `fit_check repeat` the repeat table. The league tally is a scratch tool of the lane (not committed): the engine's test league with every team's guide set to 12 or 13, the targets by group and by each team's tight end ranks.

## Ball security: the loose ball, snaps, strips and backs (engine gaps lane EG2, 2026-11-18)

Engine gaps items 4-7 (`docs/design/engine-gaps.md`; Cain agreed to the audit on 2026-11-17, and the sizes were picked under his proxy): a fumble stays live under each level's recovery and advance rules, snaps go on the ground, sacks strip the ball at the real rate, and backs fumble at the real rate. The targets are nflverse 2021-25 from scrimmage: 0.983 fumbles a team game, 45.5% lost (0.447 a team game), 8.5% out of bounds, 28% of the defense's recoveries advanced and 13.6% for 10 yards or more, return touchdowns 0.032 a team game; fumbled snaps 0.185 a team game (0.467% of snaps under center, 0.228% in the shotgun), 75% kept; 12.4% of sacks, 0.75% of designed runs and 1.13% of catches fumbled.

What was wrong on main (2,000 `AFM_GAPS=1 match_check nfl` games, seed 1):

- **Every fumble was dead where it fell.** The ball bounced up to 3 yards and a weighted roll gave it to one side (nearness, Anticipation and Competitiveness, `fumble`): no return, no ball out of bounds, no scoop and score, no touchback or safety from a fumble.
- **No snap went on the ground** (real 0.185 a team game).
- **4.9% of sacks fumbled** (real 12.4%). The sack's own check read his Ball Security raw and neither the rusher's force nor his strip habit.
- **Backs fumbled twice the real rate:** 1.39% of designed runs (real 0.75%). The tackle's rate was fitted to the league's lost fumbles (0.45 a team game) while snaps never went on the ground and strips ran under two fifths of real, so the carries made up the missing fumbles. The carrier's Ball Security was read against the hitter's Strength and Tackling rather than a typical carrier's, and college and high school hits against the NFL's force.

What changed (every size proposed, not confirmed; the formulas are in `docs/reference/how-it-works/match-engine.md`, "Fumbles"):

- **The loose ball** (`game/sim.rs`, `fumble_going`, `loose_tick`, `loose_react`, `loose_grab`, `scoop_chance`, `loose_won`, `loose_end`; item 4). A fumble is `Ball::Loose`: it pops off the pile at 1-12 yards a second on top of the pile's own way, bounces, slows and skids, and every man on his feet goes for where it will be once he has seen it (his Anticipation and Play Recognition against his level's typical starter's, later with his back to it). The man who lost it and his tacklers are on the ground first. Nearest first, a man in traffic falls on it and one with room runs onto it and scoops it (his Catching and Agility); one who can't hold it knocks it on. Traffic is a man of the other side within 2 yards in the NFL, where a man who falls on it untouched gets up and runs; in college and high school, where falling on it ends the play, only a man of the other side less than half a yard farther from it than he is (`LOOSE_RACE`), so he scoops whenever he is first to it. In a pile the other side can come out with it (Strength and Competitiveness). A man on the ground is down in college and high school, and in the NFL when the other side touches him before he is up. Up with it, he runs like any carrier, his side blocking. The fumbling side covers its own ball. Out of bounds it is the fumbling team's (back at the spot of the fumble when it went forward); in an end zone a touchdown, a touchback or a safety by who put it there and who has it, with the momentum rule. A kick return's fumble plays the same.
- **Each level's rules** (`game/rules.rs`, `FumbleRule`, `Rules::fumble_rule`; `game/flow.rs`, `FumbleSnap`; `game/books.rs`). The NFL: only the fumbler may advance his own team's fumble on fourth down, on a try and after the two-minute warning of either half (since 1979, every era the world plays). College: fourth down and a try. High school: anyone, and a try ends when the defense has it; a state on college rules plays the NCAA's; a forward fumble out of bounds comes back to the spot from 2025 (NFHS 2025 rule change). The CFL: anyone, and a ball out of bounds belongs to the team that touched it last. A muffed snap is anyone's.
- **Fumbled snaps** (`game/scrimmage.rs`, `run_snap`; item 5). Every snap: under center 0.49% (the quarterback's Ball Handling 70%, the center 30%), in the shotgun 0.247% (40% and 60% the center's Shotgun Snap), each against the level's typical starter, more with a wet ball; half of the center's share under center and a quarter in the shotgun never reach the quarterback. The ball goes down at his feet or off his hands, live. A quarterback who picks up his own snap behind the line on a pass goes on with the play. A handoff goes on the ground 0.06% of the time for typical hands, by the back's Ball Security and the quarterback's Ball Handling (one in 500 before, read raw).
- **Strip sacks** (`sack_check`, `saw_coming`; item 6). 6.35% of sacks at the level's typical sack, 2.3 times when he never saw the rusher, 1.6 times in his throwing motion, by the rusher's force and strip habit and the passer's Ball Security against the level's typical starting back's. A strip in the motion is a fumble as he throws, kept on the sack.
- **The tackle's fumble** (`hit_effects`, `hit_scale`, `reach`; item 7). 0.0064 × (force / (1,700 × the level's share))^1.5, by the carrier's Ball Security against the level's typical starting back's (one scale for every carrier), the hitter's Strength and Tackling against his position's typical man, rain, snow and cold and the strip habit; 2.6 times inside half a second of a catch, before it is tucked away. The level's share of the NFL's typical hit (`hit_scale`, measured on `match_check`) is 0.82 at college and 0.62 at high school, 0.96 and 0.76 for a sack.
- **What a fumble ends as** (`game/flow.rs`, `resolve`; `game/stats.rs`). A lost fumble's yards run to where it came out, and the return is the defense's; a fumble on an interception return is a new series; the replay's overturn takes the loose ball with it (`officiate`); the play log's why names who lost it, who came up with it, which side and how far he ran; the recovering man's line counts `fumble_rec`.
- **A flag on the return** (`resolve`). Only the side with the ball blocks, so a holding or an illegal block by the defense is a foul on its own return, an interception's included: the ball stays its own, marked back from the spot of the foul (or from where the return ended, if that is short of it), half the distance to its own goal at most, and a score on the return comes off the board. Before, the offense could take that foul and the ball back with it, and a score on the return still counted (CI's loose ball test found one); a defense's score now counts as 7 points against the penalty, as the offense's does. A strip sack's time to throw ends when the ball comes out, not when its return does (`run_snap`).
- **Tools.** `AFM_GAPS=1 match_check` counts fumbles by how the ball came out and the fumbler's position, by nflverse's kinds (lost, out of bounds, advanced, 10+, scores and who came up with it: the defense, the fumbler or a teammate), and each kind's rate by the sacker's, the carrier's or the catcher's position. `tests/loose_ball.rs` checks the rules by level and that loose balls play out (returns, scores, out of bounds, both kinds of snaps; a lost fumble is always the defense's ball or out of bounds).

2,000 `AFM_GAPS=1 match_check nfl` games on seed 1, main (70c8cbf: play action and personnel that fits the play, lanes SF1 and SF2, the play action leftovers, minor bugs 409-412, the inside line's rotation, engine gaps items 29 and 30, and the 14-year-olds' recentred habits) and after (with the call table's run rows rebuilt and the flag on the return, below and above), against nflverse 2021-25:

| NFL, from scrimmage | main | after | real |
|---|---|---|---|
| fumbles a team game | 0.762 | 0.860 | 0.983 |
| lost a team game (share) | 0.374 (49.1%) | 0.385 (44.8%) | 0.447 (45.5%) |
| out of bounds | 0 | 3.8% | 8.5% |
| the defense's recoveries advanced / 10+ yards | 0 / 0 | 30.8% / 12.7% | 28.0% / 13.6% |
| fumble return touchdowns a team game | 0 | 0.0192 | 0.032 |
| who comes up with it: the defense / the fumbler / a teammate | – | 46.4 / 22.6 / 27.3% | 44.8 / 21.4 / 25.3% |
| sacks fumbled; a team game, lost | 4.9%; 0.067, 41% | 13.1%; 0.190, 44% | 12.4%; 0.298, 51% |
| designed runs fumbled; a team game, lost | 1.39%; 0.353, 48% | 0.69%; 0.174, 60% | 0.75%; 0.197, 58% |
| catches fumbled; a team game, lost | 1.26%; 0.309, 55% | 1.18%; 0.289, 57% | 1.13%; 0.244, 50% |
| snaps fumbled under center / in the shotgun | 0 / 0 | 0.517% / 0.239% | 0.467% / 0.228% |
| fumbled snaps a team game, lost | 0 | 0.173, 15% | 0.185, 25% |
| points a team game | 26.68 | 26.63 | 22.51 |
| interceptions a team game | 0.802 | 0.820 | 0.756 |
| carries / pass attempts a team game | 25.97 / 35.40 | 25.93 / 35.09 | 26.22 / 33.28 |

The totals move with the seed: a game's draws part from the first snap, so the arms play different games. Over seeds 1-7 (2,000 games each) the lane takes lost fumbles from 0.362 to 0.371 a team game (+0.009, standard error 0.003), interceptions from 0.754 to 0.769 (+0.015 ± 0.006: the ones a flag by the defense on its own return no longer hands back, above) and points from 26.71 to 26.78 (+0.07 ± 0.04, with 0.13 points of return touchdowns, 0.0192 a team game). Each kind's rate a play over the seven seeds: 12.5% of sacks, 0.69% of designed runs, 1.19% of catches, 0.511% of snaps under center and 0.249% in the shotgun.

Lost fumbles stay 17% short of real (0.371 a team game over the seven seeds, real 0.447; main 0.362), but for another reason. On main, backs fumbled twice the real rate, which made up for the snaps and strips that were missing. Now each kind fumbles at its real rate a play, and the shortfall is the sacks: the engine has 43% fewer (1.37 a team game over the seven seeds, real 2.41: lane SF1 fixed play action's own 23% sack rate, 2.10 a team game before it, and since minor bug 411 lined straight drops up in the gun as real, a straight drop is sacked 3.9% of the time, real 7.3%, and play action 4.7%, real 6.6%; the pass rush is lane SF8's, the quarterback off script lane EG7's). On seed 1 (0.385 lost a team game) sacks fumble 0.190 a team game against 0.298 and are lost 44% of the time (real 51%: the defense comes up with 46%, the passer himself 21%), 0.068 a team game short of real; fumbled snaps are 0.020 short (kept 85% of the time, real 75%) and designed runs 0.011, and catches 0.042 over (0.164 lost a team game, real 0.122: 1.18% of catches fumble, real 1.13%, but the engine completes more passes, and 57% of those fumbles are lost, real 50%). Before play action merged, the same seed lost 0.423 a team game against main's 0.373, and the flag on the return took interceptions from 0.749 to 0.771 (on the same build without it): before it, a flag by the defense on its own return let the offense take the ball back. Each kind's rate by the man's position (the seven seeds pooled): sacks by edges fumble 16.2% of the time, by linebackers 9.3% (3,715 sacks), by defensive tackles 8.4% (real: the edge's spots 12.6-15.7%, inside linebackers 7.2%, tackles 7.7-9.3%); catches by backs 0.94%, tight ends 1.29%, receivers 1.01% (real 1.14%, 1.23%, 1.09%); designed runs by backs 0.69%, quarterbacks 0.66% (15,385 runs; real 0.70% and 2.12%, below).

FBS (2,000 games): fumbles 0.805 to 0.950 a team game, lost 0.388 to 0.397 (real, FBS against FBS in 2023 from cfbfastR's play text, 0.43), return touchdowns 0 to 0.021 (real 0.044), the defense's recoveries advanced 34%, sacks fumbled 5.0% to 12.9%, designed runs 1.33% to 0.79%, catches 1.21% to 1.22%, snaps 0.475% under center and 0.237% in the shotgun, points 24.8 to 25.0. High school (1,000 games): fumbles 0.588 to 0.724, lost 0.269 to 0.315, return touchdowns 0.0145, sacks fumbled 5.5% to 10.6%, designed runs 1.24% to 0.73%, catches 0.96% to 1.17%, snaps 0.493% and 0.205%, points 19.5 to 19.2. College and high school have no full real count of fumbles (`GAPS.md`).

The coaches' call table (`call_values.csv`, `call_values 2000`, 2,000 snaps a cell, played on main and on the lane over 1f3e8b4, and again over 70c8cbf): the lane moves its run cells +0.17 yards on average (up to 0.68), fewer fumbles on runs, so the 15 run rows are rebuilt (over 1f3e8b4; over 349eefb and dcdde89 the lane's tool writes the same rows, and over 70c8cbf, whose recentred 14-year-old habits redraw the tool's two teams' flaws, rows within 0.07 yards of them, 0.012 on average). Every pass row is kept. Over 70c8cbf the tool's straight pass cells move -0.14 on average (strip sacks: four verticals -0.7 a cell, the longest to throw), the three play-action concepts' -0.09 (the shot and the dig against Cover 0 -1.1 and -1.5) and the faked rows' +0.03, but cell by cell that is mostly noise (a row's cells spread 0.43 yards around its own mean), the tool's straight pass cells are still off from minor bug 405, and composing the faked rows on the kept straight rows, as SF1 did, would have handed the fakes the straight rows' strip-sack losses (+0.17 a cell, play-action four verticals +2.1; `docs/reference/how-it-works/play-calling.md`). The analysts' fourth-down, try and win expectancy tables (`world::tally::decide`, `decide_fit 1500` on seeds 1 and 2): the lane's fit is as far from main's as two fits of one engine on the two seeds are from each other (on main 70c8cbf, the lane against main on each seed, then main's and the lane's own two seeds: conversions a mean 0.008-0.009 a cell against 0.010-0.011, goal-to-go 0.035-0.041 against 0.035-0.041, gains 0.29-0.33 yards against 0.31, punts 0.47-0.51 yards against 0.79-0.88, field goals 0.016-0.020 against 0.021). One table moves one way on both seeds: a converted play gains 0.15 and 0.12 yards more (of 13.6), likely the runs that no longer end in a fumble (the call table's run cells, +0.17), but each cell's change is inside the seeds' spread, and over 349eefb and dcdde89 the same mean went both ways (-0.01 and +0.09, +0.02 and -0.08). So the tables stay: none of them feeds play, and the rebuild's first step refits them after the engine lanes.

Speed: the same. `match_check nfl 4000` takes 41.4 and 41.5 s against 41.3 and 41.6 s on main 70c8cbf (back to back, 4 cores, the same build settings; the same over dcdde89 and 349eefb, and 25.9 and 26.4 s against 26.0 and 26.2 s on a faster machine before play action merged).

Tried and dropped (NFL, seed 1):

- **The first loose ball:** a pop of 1-6 yards a second carried a third of the pile's way, slowing by e^(-1.5 t), and every man within 1.5 yards going for it at once. The fumbling side, nearest the pile, covered most of them: the defense got 33% (real 45.5%) and scored 0.0095 a team game. A livelier ball (1-12 yards a second with the pile's full way, slowing by e^(-0.5 t)) gave 40% and 0.027, and a man with his back to it going 0.6 s later and a fall on it that holds 60% of the time brought it to 43.5%. The NFL's touch on the ground (a man within a yard before he is up) took the defense's recoveries advanced from 51% to 32%.
- **Fewer get-ups in the NFL:** a touch within 2 or 2.5 yards: 21-29% of the defense's recoveries advanced, but return touchdowns fell to 0.019. A slower get-up (1 s): 31% and 0.024. A touch on the ground within 1.5 yards: 25%.
- **Breaking up blocks within 4 yards of the ball (3 kept), and the fumbler going after it at 0.7 s (0.55 kept):** no gain.
- **The hit he never sees** (1.6-2 times the tackle's fumble from outside his view): catches fumbled about as often as runs (0.89% and 0.83%, real 1.13% and 0.75%). The ball not yet tucked away after a catch splits them (`FRESH_CATCH`).
- **College's traffic:** the NFL's 2 yards: FBS ran back 0.015 a team game for scores. 1 yard: 0.034, but lost fumbles fell to 0.40 as defenders ran at balls the offense dove on. A man of the other side as near as him plus a quarter yard: 0.030 and 0.42; plus a yard: 0.015 and 0.42. Half a yard keeps lost fumbles at real.

Still off (`GAPS.md`): fumbles go out of bounds less than half as often as real (3.8%, real 8.5%: plays seldom end near the sideline, designed runs out of bounds 1.1% against 5.5%); the defense gets 46% of sack fumbles (real 50%) and the passer 21% (15%); catch fumbles are run back 44% of the time (real 31%) and sacks' 22% (33%); fumbled snaps are lost 15% of the time (25%); a passer hit as he throws never fumbles (passes without a catch fumble 0.021 a team game, real 0.036, all on interception returns); a quarterback's designed runs fumble a third of the real rate (0.66%, real 2.12%); a muffed punt was still a roll until 2026-12-08 ("Muffed punts as live balls" below); a fumbled return the return team downs in its own end zone is a touchback, not a safety; and FBS runs back 0.021 a team game for scores against 0.044 real.

## Who comes up with a strip sack (engine gaps item 22, 2026-12-08)

Engine gaps item 22 of 2026-12-08 (from the `GAPS.md` entries with no proposed fix, agreed under Cain's rule of that day: don't ask what logic answers; not the 2026-11-17 audit's item 22, the rules at 0:00): fumbles' out-of-bounds share and who comes up with a strip sack should match real. The targets are nflverse 2021-25 from scrimmage, and for who came up with it, its players table with NGS's position first: nflverse lists many edge rushers as linebackers (Myles Garrett, Micah Parsons and Trey Hendrickson among them), so its own positions put a third of the line's recoveries on linebackers.

What was wrong (`AFM_GAPS=1 match_check nfl`, 2,000 games on each of seeds 1-7, main and the lane on one build):

- **The sacked passer got up with the rushers and chased the ball.** A passer stripped on a sack went down 0.4-0.9 s, as a runner hit in the open does, and was after it 0.55 s on. He came up with 19.0% of his strip sacks (real 15.3%), on main a mean 2.8 yards from the spot (real 1.7; 38% of real passers' own recoveries are at the yard where it came out). Real passers cover it where it fell, under the man who sacked them, or not at all.
- **Linemen saw a ball behind them.** A man's eyes follow his feet (`step`), so a pass blocker in his set, whose feet go backward, saw the pocket behind him; and within 0.8 yards a man fell on a ball he had never seen come out. His linemen came up with 32.0% of strip sacks (real 21.3%) and 29.0% of fumbled snaps (real 0.8%).
- So the defense came up with 41.6% of strip sacks (real 50.3%), lost 39.7% of the time (real 51.0%), and ran back 20.1% of its recoveries (real 32.7%).

What changed (every size proposed, not confirmed; the formulas are in `docs/reference/how-it-works/match-engine.md`, "Fumbles"):

- **A strip sack buries the passer** (`game/sim.rs`, `fumble_going`; `LOOSE_FIND_SACKED`, `SACKED_DOWN`). Stripped on a sack or in his throwing motion, the passer lands where the ball left his hands and reaches for it as he lands, 0.2 s on, then stays down 0.8-1.8 s under the man who sacked him. A runner hit in the open keeps his 0.4-0.9 s and 0.55 s.
- **Eyes at a loose ball** (`loose_seen`, `in_view`). A man in a block has his eyes on his man, and a blocker out of one on the man he is going to block, or upfield with nobody to block. Everyone else sees where he faces, as before. Only the loose ball reads it; every other read of a man's eyes is unchanged.
- **Nobody goes for a ball he doesn't know is out** (`loose_grab`). Within 0.8 yards a man used to go for it at once, seen or not; now he goes once he has seen it come out, or 0.6 s later with his back to it, as a man farther off does. The man who lost it always knows.
- **Tools.** `AFM_GAPS=1 match_check` prints who came up with each kind by group (himself, his line, his other teammates, the defensive line, linebackers, the secondary, out of bounds) beside the real table in its comment (`real_groups.py`, in the project folder at `afm/item22-fumbles/` with the other scripts).

NFL, 2,000 games on each of seeds 1-7, against nflverse 2021-25:

| NFL, from scrimmage | main | after | real |
|---|---|---|---|
| strip sacks lost | 39.7% | 52.7% | 51.0% |
| strip sacks: the defense / the passer / a teammate / out of bounds | 41.6 / 19.0 / 39.2 / 0.2% | 55.4 / 14.5 / 29.9 / 0.2% | 50.3 / 15.3 / 30.5 / 3.8% |
| strip sacks by group: himself, his line, his other teammates, the defensive line, linebackers, the secondary | 19.0, 32.0, 6.9, 31.9, 7.2, 2.8% | 14.5, 23.6, 6.1, 42.0, 9.6, 3.9% | 15.3, 21.3, 9.1, 34.6, 10.3, 5.6% |
| the defense's strip-sack recoveries advanced / 10+ yards | 20.1 / 8.2% | 36.7 / 13.2% | 32.7 / 14.7% |
| strip sacks returned for a score | 3.2% | 5.9% | 5.7% |
| fumbled snaps lost; the defense / himself / a teammate | 15.3%; 15.4 / 28.9 / 55.7% | 21.5%; 21.7 / 33.3 / 45.1% | 24.7%; 23.7 / 37.4 / 36.4% |
| fumbled snaps by his linemen | 29.0% | 17.6% | 0.8% |
| designed runs: the defense / himself / a teammate | 54.6 / 13.6 / 30.1% | 55.5 / 13.7 / 29.1% | 56.4 / 18.5 / 19.3% |
| catches: the defense / himself / a teammate / out of bounds | 54.6 / 23.2 / 10.7 / 11.5% | 53.7 / 24.6 / 10.8 / 10.9% | 48.8 / 15.6 / 16.6 / 19.0% |
| all fumbles out of bounds | 4.4% | 4.2% | 8.5% |
| fumbles lost a team game | 0.374 | 0.409 | 0.447 |
| fumble return touchdowns a team game | 0.0209 | 0.0259 | 0.032 |
| points a team game | 26.70 | 26.80 | 22.51 |

Strip sacks' defense is 5 points over real, and the out of bounds 3.6 under: real sacks end out of bounds 2.4% of the time and no engine sack comes out within 8 yards of the sideline (the pocket's, below), so the balls that would roll out go to the defense. With them out it would be about 52%. The line comes up with 42.0% against 34.6%, the linebackers and the secondary a little under. The 0.10 points a team game are 1.2 standard errors (the arms play different games once a ball comes out differently).

FBS (2,000 games on seeds 1 and 2): strip sacks lost 38.6% to 51.7%, the defense / the passer / a teammate 39.9 / 19.3 / 40.6% to 53.9 / 13.6 / 32.3%; fumbles lost 0.386 to 0.422 a team game (real, FBS against FBS in 2023, 0.43); return touchdowns 0.0221 to 0.0259 (real 0.044); points 25.64 to 25.90. The defense runs back 47.6% of its strip-sack recoveries (main 26.5%): in college a man who falls on it is down, so he picks it up whenever he is first to it (`LOOSE_RACE`). High school (1,000 games on seeds 1 and 2): strip sacks lost 43.7% to 50.4%, the passer 18.5% to 12.4%; fumbles lost 0.307 to 0.316 a team game; return touchdowns 0.0165 to 0.0217; points 20.48 to 20.45. Blocked kicks play on the same loose ball and are unchanged within noise (blocked punts returned for a score 12.3-16.3% a seed on main, 11.7-15.3% after).

Measured again on one build with the kickoff fair catch (engine gaps item 19), the kick fouls lane (item 21, not merged yet) and an earlier head of the muffed punt lane (item 20; a muff runs through the same loose ball), NFL, 2,000 games on seeds 1-7: strip sacks lost 41.3% to 53.3%, and the kicking team comes up with 37.2% of muffs before and 38.4% after (real 36.1%), the same within noise. Kneels and the two-minute warning (item 27), goal-line runs (item 12), the throw's miss, the value model gaps and the muffed punt lane as merged came in by merges and were not measured again.

Tried and dropped (NFL, 2,000 games on seeds 1 and 2, with temporary knobs and a per-fumble read-out):

- **The ball off the passer's own hands, not the pile.** A strip sack's ball goes off with the passer and rusher's pile (`sack_check`), so with the rusher coming from in front, 53% of recoveries are behind the spot and 23% ahead of it (real 38% and 39%). Starting it from the passer's own way put 40% behind and 32% ahead, but the ball then travelled less (6 yards or more from the spot 8% of the time, real 19%) and the defense's share hardly moved (42.6%, main 40.6%). The pile is physics; where the rushers come from is the pass rush's, in a parallel lane, so the ball keeps the pile.
- **The passer down 0.8-1.8 s and finding it 0.55 s on:** the defense 55.9%, the passer 6.1% (real 15.3%). Reaching for it on the next tick: the passer 23.9%. Two ticks, kept: 14.5%.
- **Every fumbler down under his tacklers** (a runner and a catcher too): the catcher's own share fell toward real (18.2%), but the defense ran back 58% of catch fumbles (real 31%): with the catcher down, the defense's first man has room and picks it up. Left in `GAPS.md`.
- **A man with his back to it finding out 0.9 s later** (0.6 kept): strip sacks' teammates 32.1%, but the defense ran back 39.5%.

Still off (`GAPS.md`): fumbles go out of bounds half as often as real, and the loose ball isn't why: from where it comes out near the sideline it goes out (on main, catch fumbles within 3 yards of it went out 68% of the time, from 3-8 yards 21-48%, from 12 or more 0.4%), but too few come out there. Real catch fumbles go out about as often as real catches end out of bounds (19% and 21%; to the left and right 23% and 26%, the middle 5% and 4%), where the engine's catches end out at the real rate (22.4%) and only 10% of its catch fumbles come out within 3 yards of the line: 41% of its catches out of bounds step out untouched and 46% are pushed out by a roll at the tackle (fix list S6.2) with the carrier a mean 2.8 yards inside the line, so the drive that knocks a ball loose at the sideline never happens. 92% of designed runs' fumbles come out 12 yards or more from the sideline (runs end out of bounds 1.5%, real 5.3%), and no sack comes out within 8 yards of it. Catch fumbles are run back 41.9% of the time (real 31.3%), the catcher comes up with 24.6% (real 15.6%); designed runs' teammates 29.1% (real 19.3%); linemen still come up with 17.6% of fumbled snaps (real 0.8%), and a quarterback goes on with a pass after 23% of his fumbled snaps (real 1%).

## Each level's rule book and the flags (engine gaps lane EG5, 2026-11-18)

Engine gaps items 23-28 (`docs/design/engine-gaps.md`): penalty yards and first downs by level, state and era, half the distance near the goal lines, kick rules by level, ineligible downfield (minor bug 406), pass interference at the real rate and size, the fouls the engine lacked, and illegal blocks in the back, which ran about ten times real. Cain agreed to the engine gaps on 2026-11-17 and gave full proxy; every size below is proposed, not confirmed. How each piece works is on the how-it-works page (`docs/reference/how-it-works/match-engine.md`, "Penalties", the pass rush, the throw and the catch).

What was wrong on main (4b7fb86, with scheme-fit lane SF1; 2,000 `AFM_GAPS=1 match_check` games at the NFL and FBS and 1,000 at high school, seed 1; the NFL's real is nflverse 2021-25 on scrimmage plays):

- **One table marked every foul at every level** (`FoulKind::yards`): no book and no era; half the distance only when the full yards reached the goal line, and then from the line of scrimmage; no safety for the offense's foul in its own end zone (0 a team game, real NFL 0.0044); the defense's holding 5 yards at every level; pass interference near the goal at the 1 at every level; and a personal foul after a gain booked the play's gain in its penalty yards too (19.5 yards an accepted unnecessary roughness, real 13.1).
- **Fouls the engine never called:** illegal contact, illegal use of hands, neutral zone infractions, the defense's twelfth man, kickoffs out of bounds and short of the landing zone (all 0; real NFL 0.121, 0.110, 0.226, 0.068, 0.070 and 0.079 a team game), and unsportsmanlike conduct after the play (0.003, real 0.025). Every offside killed the play, so there was no free play (0.002 a team game).
- **Ineligible downfield** (minor bug 406): 0.339 a team game at the NFL (real 0.106), 0.482 at FBS and 0.656 at high school, all on RPOs. Every lineman past the limit was flagged, a won pass block drove its man back downfield, pass blockers walked up to meet a blitzer and took him on 2-3 yards downfield (a pass thrown past the line found one there on a dropback in seven), and an RPO lineman moving on a slant had to turn to stop at the limit and ran a yard or two past it on a fifth of RPO throws.
- **Illegal blocks in the back** 0.281 a team game (real 0.031): every block from behind was thrown, and 7.5% of them were flagged.
- **Pass interference** was flagged 0.667 a team game and accepted 0.372 (real 0.561 and 0.497): the contact changed no catch, so the offense declined 44% of the flags, and the accepted ones came out 11.7 yards (real 15.8).
- **The rest off:** the offense's holding 1.141 and the defense's 0.506 (real 0.893 and 0.322), offside 0.524 (0.253), illegal formation 0.422 (0.224), false starts 0.935 (1.131) and delays 0.206 (0.295), with third and fourth down's false starts at first down's rate (real 1.76 and 4.7 times it), and intentional grounding 0.017 (0.077), a flat 8% of the pocket's throwaways and never outside it.
- **High school in the world** played today's book in every season (`Rules::for_level`), so targeting was called before 2013, and Texas and Massachusetts got only college hash marks (Massachusetts in every season), not the college book.

What changed (`game/fouls.rs`, new; `game/flow.rs`, `game/scrimmage.rs`, `game/sim.rs`, `game/kicking.rs`, `game/rules.rs`):

- **Three books** (`fouls.rs`): the NFL's, the NCAA's and the NFHS's, each foul's yards, first down and loss of down by season (`penalty`). Texas high schools play the NCAA's every season and Massachusetts through 2018 (`Rules::high_school`); the other leagues keep the NFL's. World high school games read the season's rules (`world/hs_year.rs`, `world/front_office/school.rs`).
- **Marking** (`defense`, `offense`, `half`): the previous spot, or the end of the run for a defensive foul during a run that ended past the line and for any personal foul after a gain; the offense's hold or block from the previous spot or its own spot as the book says; half the distance at every level; pass interference's own spots near the goal; a safety for the offense's hold, illegal block or grounding in its own end zone; live-ball fouls at the snap (the offside a free play in the NFL and college, encroachment under NFHS rules).
- **Kicks:** a missed field goal by book (`missed_fg_spot`), a kickoff out of bounds by book and era (`kick_out_spot`), both kickoff fouls booked.
- **Ineligible downfield at its roots:** a pass blocker never sets past 0.4 yards behind the line and lets a blitzer come to him (`PASS_SET`); a won pass block holds its man where they met; an RPO's line stops 0.3 yards short of the limit give or take his feel (`RPO_MARGIN`, `RPO_FEEL`, `RPO_IQ`), slowing along his own heading (`hold_at`); every pass thrown past the line is checked; the crew flags a man plainly past the limit (`IDF_SEEN`, `IDF_CLEAR`), with no Football IQ in its eye.
- **Pass interference:** from a yard past the line, sized by air yards (`PI_DEPTH`); the contact hinders the catch (`PI_HINDER`) and is flagged when the ball falls incomplete and on 12% of the catches made through it (`PI_CAUGHT`); the push-off helps the catch and is always flagged (`OPI_HELP`).
- **The hand fight** in man coverage: one draw for holding, illegal use of hands and (NFL) illegal contact (`HAND_FIGHT`, `DEF_HANDS`, `CHUCK`); the offense's flagged holds include his hands to the face (`OFF_HANDS`).
- **Illegal blocks in the back:** a blocker lets a man with his back turned go unless he throws it (`IBB_THROW`), and one in two he throws is flagged (`IBB_SEEN`).
- **Pre-snap:** the twelfth man (`TWELVE_MEN`, `TWELVE_DEAD`); the jump split into neutral zone infractions before the snap and offside at it (`JUMP_EARLY`, `JUMP_EARLY_HARD`); delays by down and by the quarterback's Football IQ (`DELAY`); false starts by the cadence on third and fourth down (`CADENCE`, and `CADENCE_COLLEGE` under the NCAA's and the NFHS's books); the delay to back up a punt from the other side's 30-50 by distance (`BACK_UP_MID`, `BACK_UP_SLOPE`, `BACK_UP_COLLEGE`); fouls before a kick's snap (`kick_snap_foul`); and the hard count on fourth and short (`hard_count_gambit`).
- **The hit fouls:** the NFL's men, who are fined, draw 0.7 as many of them on the same hits (`fouls::hit_restraint`); face masks 0.0122 and late hits 0.0196 a tackle before the man's own read (0.0087 and 0.023), the flagged hits at the catch point and on a slide at 0.85 of before (`CATCH_HIT_FOUL`, `SLIDE_HIT`); roughing the passer by the book's share of the same hits (`fouls::roughing_share`).
- **Targeting:** the tackle's helmet-first share is 0.09 (`HIGH_ON_TACKLE`, 0.07 before). At 0.07, with the late hits at FBS's real count, FBS targeting fell to 0.029 a team game, under its real band (cfbfastR 2022-2025, 0.031 to 0.043); at 0.10 it came to 0.042, and at 0.09 it is 0.037 (0.040 over main's SF1). Nearly all of it comes from tackles: the catch point gives 0.002 flagged hits a team game and scrambles 0.012. The NFL has no targeting foul, so it plays the same games either way.
- **Unsportsmanlike conduct after the play** (`after_play_conduct`), and grounding read from the passer's sense and where the ball goes, in the pocket and outside it (`GROUND_POCKET`, `FLICK_CARRY`, `GROUND_SEEN`).
- **Tools:** `match_check`'s penalty rows are the real kinds, each on its own (nflverse 2021-25; the 2025 counts for the kickoff fouls), and `AFM_GAPS=1` adds "Rule books and flags": each kind flagged, accepted, declined, its yards and first downs against real; safeties on the offense's foul; pass interference by air yards; ineligible downfield by call and where the lineman stood; kickoffs; free plays; throwaways and grounding; pre-snap fouls a snap by down; delays on fourth down; fouls before a kick's snap; the hard count; the defense's hit fouls by where.

2,000 `AFM_GAPS=1 match_check nfl` games, main and after (seed 1, the test rosters; real is nflverse 2021-25 on scrimmage plays, and 2025 for the kickoff fouls):

| NFL, a team game | main | after | real |
|---|---|---|---|
| accepted penalties on scrimmage plays | 5.62 | 5.08 | 5.24 |
| their yards | 48.1 | 40.5 | 42.6 |
| offensive holding | 1.141 | 0.917 | 0.893 |
| false start | 0.935 | 1.145 | 1.131 |
| pass interference, accepted (flagged) | 0.372 (0.667) | 0.565 (0.600) | 0.497 (0.561) |
| the same, yards an accepted one | 11.7 | 13.9 | 15.8 |
| defensive holding | 0.506 | 0.324 | 0.322 |
| illegal contact | 0 | 0.114 | 0.121 |
| illegal use of hands | 0 | 0.099 | 0.110 |
| offside | 0.524 | 0.229 | 0.253 |
| neutral zone infraction | 0 | 0.255 | 0.226 |
| delay of game | 0.206 | 0.269 | 0.295 |
| unnecessary roughness | 0.431 | 0.275 | 0.271 |
| the same, yards an accepted one | 19.5 | 12.7 | 13.1 |
| roughing the passer | 0.226 | 0.202 | 0.181 |
| illegal formation | 0.422 | 0.239 | 0.224 |
| offensive pass interference | 0.112 | 0.128 | 0.128 |
| face mask | 0.116 | 0.116 | 0.124 |
| ineligible man downfield | 0.339 | 0.053 | 0.106 |
| too many men on the field | 0 | 0.063 | 0.068 |
| intentional grounding | 0.017 | 0.040 | 0.077 |
| illegal block in the back | 0.281 | 0.033 | 0.031 |
| unsportsmanlike conduct | 0.003 | 0.022 | 0.025 |
| kickoff out of bounds | 0 | 0.081 | 0.070 |
| kickoff short of the landing zone | 0 | 0.085 | 0.079 |
| safeties on the offense's foul | 0 | 0.0037 | 0.0044 |
| false starts a snap, downs 1-4 | 0.0135, 0.0136, 0.0142, 0.0120 | 0.0127, 0.0137, 0.0252, 0.0500 | 0.0132, 0.0125, 0.0232, 0.0620 |
| delays a snap, downs 1-4 | 0.0031, 0.0029, 0.0029, 0.0030 | 0.0015, 0.0023, 0.0056, 0.0441 | 0.0014, 0.0022, 0.0053, 0.0816 |
| points | 25.49 | 26.09 | 22.51 |
| sacks; pressure, of dropbacks | 1.65; 20.2% | 1.54; 20.0% | 2.41; 22.2% |
| third and fourth down converted | 42.5%, 53.6% | 42.7%, 52.7% | 39.8%, 53.7% |

Before a kick's snap, a kick snap (false start, delay, the other side's jump; main had none): punts 0.0137, 0.0060, 0.0010 (real 0.0128, 0.0055, 0.0015), field goals 0.0029, 0.0047, 0.0025 (0.0039, 0.0043, 0.0026), tries 0.0029, 0.0038, 0.0028 (0.0036, 0.0036, 0.0015). The hard count on fourth and short: 0.025 a team game, 0.024 of them ending in a delay (real NFL delays of this kind 0.024). Free plays (a live-ball offside and the play ran): 0.361 a team game, the offense taking the offside on 63% of them.

Points rise because the offense's drive-killing fouls fall to real: its holding, ineligible downfield, illegal formation and blocks in the back come to 1.24 a team game against main's 2.18, and the defense's accepted pass interference gives 7.9 yards a team game against main's 4.4. On seeds 2-4 (2,000 games each) main to after is +0.51, +0.39 and +0.71 points (+0.60 on seed 1), so EG5 adds about half a point a team game; before main's SF1 merge it was +0.54 to +0.72 on seeds 2-4. Points were already high on main (25.5, real 22.5), which is EG6's (the red zone: 64.9% completions on main and 64.0% after, real 53.0%). Sacks fall 0.05-0.10 a team game at every seed: a pass blocker now lets a blitzer come to him, so fewer blitzers beat a blocker who had walked up to meet them (sacks a pressure 0.209 to 0.199, real 0.283); sacks are SF8's and EG7's, and SF1 already took them below real (1.65 on main, real 2.41). Accepted penalties on scrimmage plays come to 4.98-5.08 a team game over the four seeds (real 5.24).

FBS (2,000 games, seed 1; real is cfbfastR 2023-24, FBS against FBS): accepted penalties 6.73 a team game to 5.86 (real 5.25 in 2023 and 5.54 in 2024, cfbfastR's penalty flag) and their yards 54.9 to 48.0 (40.6 and 45.5, but 0.45-0.68 accepted flags a team game carry no yards in cfbfastR, so the real yards run higher). By kind, main to after against the plays whose text names the foul (kick plays in, so a rough count): holding by both sides 2.05 to 1.56 (about 1.15), false starts 1.11 to 1.33 (1.19), pass interference by both sides 0.38 to 0.59 (0.67), ineligible downfield 0.48 to 0.07 (0.11), illegal blocks in the back 0.37 to 0.04 (illegal blocks of every kind 0.08), delays 0.33 to 0.30 (0.31), unsportsmanlike conduct 0.01 to 0.17 (0.23), face masks 0.13 to 0.19 (0.21), roughing the passer 0.22 to 0.11 (0.12), targeting 0.038 to 0.040 (0.031-0.043 over 2022-25), grounding 0.044 to 0.048 (0.080). False starts by down: 0.48, 0.35, 0.37 and 0.11 a team game (real 0.40, 0.32, 0.31 and 0.15; main 0.49, 0.36, 0.23 and 0.03); delays on fourth down 0.10 (0.15), 0.03 of them to back up a punt (0.05). Points 23.9 to 25.5 (real 27.0), third downs converted 39.6% to 41.2% (40.3%), sacks 1.85 to 1.71 (2.00).

High school (1,000 games, seed 1, the NFHS book; no real count by kind): accepted penalties 6.18 a team game to 5.12 and their yards 49.8 to 42.5; ineligible downfield 0.66 to 0.06, illegal blocks in the back 0.34 to 0.04, holding by both sides 1.88 to 1.51, illegal formation 0.55 to 0.24, encroachment (booked as offside) 0.44 to 0.51, unsportsmanlike conduct 0.01 to 0.13, targeting 0.036 to 0.034, and the defense's twelfth man, illegal participation at 15 yards, 0.06. Points 18.6 to 19.8, third downs converted 36.4% to 38.2%. Texas and (through 2018) Massachusetts take the NCAA's book (`Rules::high_school`), which `match_check hs` doesn't play.

The coaches' call table (`call_values 2000`, 2,000 snaps a cell, main and after): EG5 moves its run cells by -0.005 on average with a spread of 0.18 (at most 0.47), the noise of a build's new draws, and its straight pass cells by -0.09 with a spread of 1.16 (up to 9.5): little against four rushers (a spread of 0.4-0.7 by coverage) and most against blitzes (Cover 0 3.1, the man blitzes 1.4-1.8), where a pass blocker now waits for the blitzer. SF1's faked rows move the same way: what the fake adds (a faked cell less its straight one) moves by a spread of 0.5-0.9 against four rushers and 1.3-3.3 against blitzes. The run rows stay. The pass rows, straight and faked, stay too: the straight rows already differed from the tool by a spread of 3.4 on main, each faked row is built on its straight row (`tools/call_values/compose.py`), and minor bug 405 holds their refit for SF5 or SF10 (the storm of picks in the tool's two fixed teams), which comes after this lane. The analysts' tables (`world/tally/decide.rs`, `decide_fit -- 1500 1`) are refitted on the merged branch; no play reads them.

Speed: the same within noise. Back to back on the same machine over main 4b7fb86 (main, then the branch, twice at each level, `AFM_GAPS=1`, 4 cores), the NFL took 9.2 and 9.2 ms a game on main against 9.2 and 9.3 after, FBS 10.3 and 9.8 against 10.2 and 10.0, and high school 6.9 and 7.4 against 6.9 and 7.0. Before main's SF1 merge it was 9.0 and 9.0 against 8.9 and 9.1 at the NFL, 9.6 and 9.3 against 9.6 and 9.4 at FBS, and 6.7 and 6.9 against 6.7 and 7.0 in high school.

Measured again over main 569e61f (with engine gaps items 29 and 30, the inside line's rotation and the weather's size, scheme-fit lane SF2, personnel that fits the play, minor bugs 409-412, the play action leftovers, the 14-year-olds' recentred habits, which redraw the test rosters' flaws, and engine gaps lane EG2, ball security, which merged first), the same games and seeds; the real seasons' range is nflverse 2021-25, each season on its own:

| NFL, a team game | main | after | real |
|---|---|---|---|
| accepted penalties on scrimmage plays | 5.63 | 5.01 | 5.24 (4.95-5.62) |
| their yards | 48.5 | 40.3 | 42.6 (40.0-45.2) |
| offensive holding | 1.113 | 0.902 | 0.893 (0.825-1.028) |
| defensive holding | 0.472 | 0.303 | 0.322 (0.287-0.387) |
| pass interference, accepted (flagged) | 0.388 (0.702) | 0.560 (0.597) | 0.497 (0.561) |
| the same, yards an accepted one | 11.7 | 14.4 | 15.8 |
| ineligible man downfield | 0.367 | 0.051 | 0.106 |
| illegal block in the back | 0.300 | 0.032 | 0.031 |
| unnecessary roughness; yards an accepted one | 0.426; 19.7 | 0.259; 12.9 | 0.271; 13.1 |
| points, seeds 1-4 | 26.63, 27.54, 26.90, 25.91 | 27.73, 28.33, 27.59, 26.55 | 22.51 |
| sacks; third downs converted (seed 1) | 1.38; 44.1% | 1.25; 45.2% | 2.41; 39.8% |

- On the branch no kind of foul moves more than 0.048 a team game from the runs over ad17262 at any level (FBS's unnecessary roughness), and 0.044 from those over 4b7fb86, so the tables and counts above stand. EG2's flag on the defense's own return is marked by the book's yards (10 at every level) and kept out of the books' marking of the down. On main, SF2's RPO throws and the play action leftovers lift ineligible downfield at FBS from 0.48 to 0.59 and in high school from 0.66 to 0.71; the branch's are 0.088 and 0.062.
- The holding pair rides the test league's man coverage. Seed 1's league plays man on 31% of dropbacks, as real does (NGS 2025), and its holdings sit in the real seasons' range (the offense's 0.902, the defense's 0.303). Seeds 2-4 play man on 25-28%, so the defense's holding comes to 0.20-0.26 and the offense's to 0.98-1.06 (main 0.31-0.38 and 1.24-1.31). The engine's defense holds only in man coverage, while real holds come against zone and on runs too, so the count moves with the man share more than real (`GAPS.md`). The hand fight stays sized on seed 1.
- Over the four seeds, accepted penalties on scrimmage plays come to 4.95-5.05 a team game and their yards to 40.3-40.9, at the low end of the real seasons, where 2022 had 4.95 and 40.0. EG5 adds 0.64-1.10 points a team game at the NFL, 0.81 on average (0.39-0.71 over 4b7fb86, 0.63-0.76 over 590101e, 0.58-0.98 over dcdde89, 0.40-0.91 over ad17262), and takes 0.06-0.13 sacks off. Safeties on the offense's foul come to 0.0013-0.0040 a seed, 0.0028 on average (real 0.0044, from 12 such safeties in five seasons).
- FBS: accepted penalties 6.89 to 5.83 a team game (seeds 2 and 3 after: 5.80 and 5.97), their yards 56.4 to 47.7, points 25.04 to 26.25 (+1.21 to +1.52 over seeds 1-3; real 27.0), and targeting 0.035, 0.039 and 0.041 on seeds 1-3, 0.038 on average, inside its real band (0.031-0.043; main 0.040, 0.033 and 0.039).
- High school: accepted penalties 6.16 to 5.11 and their yards 49.2 to 42.6; points 19.2 to 20.9.
- The call table over EG2's rebuilt run rows: EG5 moves the run cells by -0.05 on average with a spread of 0.18, the most BuckSweep's six (-0.39, up to -0.76), and the pass cells as before, little against four rushers (a spread of 0.5-0.6) and most against blitzes (1.3-1.7 against the linebacker blitzes, 3.4 against Cover 0's), where the pass rows wait for minor bug 405. It stays. The analysts' tables are refitted again on this merge (`decide_fit -- 1500 1`).
- Speed, back to back (main, then the branch, twice at each level): the NFL 6.6 and 6.6 ms a game on main against 6.5 and 6.6 after, FBS 7.1 and 7.1 against 7.1 and 7.3, high school 4.7 and 5.0 against 4.9 and 5.1.

Tried and dropped (seed 1):

- **A flat chance to back up a punt** (0.32 a punt from the 30-50): it backed up from the 48 as often as from the 31, where real coaches do it half the time from the 30-35 and one time in twenty from the 46-50.
- **Stopping an RPO lineman by his run along the field alone:** he kept his heading, so on a slant he had to turn to stop and ran past the limit; he now slows along his own heading.
- **Football IQ in the crew's eye for ineligible downfield** (main's 0.4-1.4): the crew sees where he is, not what he knows; his Football IQ now keeps him back (`RPO_IQ`).
- **The first sizes for the fouls before a kick:** the kick unit's false starts came out 30-50% high, and one delay share for every kind of kick missed real's split (punts most, tries least).
- **The NFL's cadence at FBS:** third down's false starts came out 32% high (real FBS third down is 1.65 times first down, the NFL 1.76).

Still off, with their owners (each in `GAPS.md`):

- **Ineligible downfield** 0.051 (real 0.106; 0.053 over 4b7fb86): RPOs draw 0.042 and screens 0.020, nearly all play-action screens, whose fake (SF1) holds the throw while the line releases; dropbacks, other play action and scrambles give almost none, since a pass blocker sets behind the line, SF1's play-action line pass-sets behind it too, and nobody drifts downfield while the passer scrambles (EG7).
- **Intentional grounding** 0.036 (0.077; 0.040 over 4b7fb86): flagged at the real rate a throwaway, but throwaways are a third of real (EG7).
- **Delays on fourth down** 0.075 (0.142; 0.084 over 4b7fb86): the back-ups are 0.020 (0.066), at the real share from each spot but with fewer punts from the other side's 30-50 (EG3's long field goals, EG4's fourth-down sums).
- **Fouls on kick plays** are drawn only before the snap and on kickoffs, so all accepted penalties come to 5.18 a team game (real 6.00; 5.25 over 4b7fb86): the live-ball kick fouls and bug 403's return fouls are EG3's.
- **Roughing the passer** 0.202 (0.181), up from 0.179 before main's SF1, whose play action turns sacks into throws; the hits on the passer are SF8's.
- **Neutral zone infractions** 0.255 (0.226) and **kickoffs out of bounds** 0.081 (0.070) run 13-16% high.
- **The hit at the catch point** barely draws a flag, so college targeting comes almost all from tackles (SF5's catch point).
- **FBS:** holding high and unsportsmanlike conduct low against cfbfastR's play text, and false starts 10-20% high before fourth down.
- **Pass interference** shares the catch point with SF5: whichever merges second measures it again.
- **The defense holds only in man coverage**: real holds also come against zone (22% of the defense's holds on dropbacks, with 2023-24's labels, which call 45% of dropbacks man) and on runs (15% of all its holds; nflverse with FTN's labels, 2023-24). They belong with the coverage jobs (SF7).
## The kicking game: long kicks, blocks, returns and the weather (engine gaps lane EG3, 2026-11-19)

Engine gaps items 11-14 and minor bugs 403 and 408 (`docs/design/engine-gaps.md`; Cain agreed to the audit on 2026-11-17, and the sizes are proposed, not confirmed). Long field goals are made at the real rate and the coach's estimate is the kick's own; a kick's rush plays out against its protection and a blocked kick is a live ball under each level's kick rules; returns break long ones more often; the range reads the weather; and a return's fouls are enforced. How each part works is in `docs/reference/how-it-works/match-engine.md`, "Kicking", with its formulas.

What was wrong on main (2,000 `AFM_GAPS=1 match_check nfl` games, seed 1):

- **The coach's make estimate was its own model.** `fg_make` had a wider spread at short range, a longer leg and no weather, so the coach tried twice the real number of 55-yard kicks, which the roll made 71% of the time (real 59.7%). FBS kickers made three in four from 40-49 (real two in three).
- **The punt's value read a touchback from inside the other side's 41** (`fourth_down`), so a coach at their 40 weighed a 57-yard try against a punt to the 20, where real punts from there leave them at the 12.
- **A block was a formula** on the rush unit against the protection, and a blocked punt landed at a random spot, where the punting team fell on it 40% of the time and got a first down (bug 408). Nobody ever ran a blocked kick back.
- **Returns kept the full dive.** The scrimmage tackle's reach came down from 2.5 to 2.0 yards with minor bug 162; returns kept 2.5 (`OPEN_REACH`), so the first wave closed every crease: kickoff returns of 40+ were 1.6% of returns (real 5.0%), punt returns of 20+ 2.6% (8.0%).
- **The range read only his leg's rating**, so a coach tried 15% more long kicks in a 17 mph wind (real 13% fewer).
- **A return's flag was thrown away** (bug 403): no yards, no ejection, no fine, no spark.

What changed:

- **One model for the kick and the estimate** (items 11 and 14; `kicking::fg_spread`, `fg_reach`; `flow::fg_make_in`, `kicker_range`). The kick's miss spread grows with the distance and, once a kick needs more than 80% of his reach, with the square of the extra share (`KICK_STRAIN` 28, `KICK_EASY` 0.8); the wind still widens it 1.2% a mph. His reach is his Kick Power in the day's air, cold, rain and the wind along the kick. The staff's estimate reads the same spread and reach (and leaves out only his nerve, his season's form and a bad snap), and his range is six yards inside his reach in today's weather. High school posts are 23 feet 4 inches apart (NFHS), wider than college's and the NFL's 18 feet 6 inches.
- **Long kicks picked like real coaches pick them** (`calling::fourth_down`, `punt_start`, `LONG_KICK_CAUTION`). A punt leaves the other team where real ones do: a 41-yard net, and about 88 yards out once the punter is past midfield (nflverse 2024-25). Past 50 yards a kick must beat the punt by 0.04 points a yard, half to one and a half times that by the coach's boldness: real NFL coaches kick from their 39-41 a quarter of the time where the expected points say kick.
- **The rush on a field goal or extra point** (item 12; `kicking::place_block`; the units in `flow::kick`). The operation time comes from the snapper's Long Snapping and the kicker's Get Off; the ball rises at an angle from his Kick Trajectory, lower on a long kick and off a bad snap. The two heaviest men inside push the middle back by their power against the wall's, and block it when a hand reaches above the ball where it passes; the two fastest of the rest come off the edges, a clean beat against the end man by their rush and his blocking, then a race to the kick point against the operation. On an all-out rush (15% of extra points; field goals from 30% at 35 yards, 2.5% more a yard, 3-70%) a corner or safety overloads one side, two against one. The rush is three tackles, two edges, two linebackers, and the corners and safeties behind it.
- **The rush on a punt** (`kicking::punt_block`). The front (the snapper and the four heaviest) and the shield behind it: a rusher beats his man cleanly by rush against blocking, the shield picks up a free man by its blocking against his, and a free man blocks it if he reaches the kick point (the punter's depth, 15 yards in the NFL, 14 in college, 12 in high school, less his two steps) before the ball is off. On 15% of punts the rush comes all out; on a return call half the front only holds its man up.
- **A blocked kick is live** (item 12; `kicking::blocked_live`; `flow::blocked_kick`, `blocked_try`; bug 408). The ball comes off the blocker's hand and plays out on lane EG2's loose ball with all 22 men. Behind the line either side may pick it up and advance it; the kicking team keeps a fourth-down kick it recovers there only if it reaches the line to gain (on an earlier down it has the next down). Past the line it is a kick again: only the receiving team advances it, and the kicking team keeps it only after the receiving team touched it. On a try the defense scores two by running it back where the level's era allows (the NFL from 2015, college from 1988, high school never), and a kicking team downed in its own end zone gives one.
- **Returns read the scrimmage tackle's reach** (item 13; `kicking::kick_sim`, `SCRIMMAGE_REACH`). The kickoff coverage (two safeties and the kicker behind the first wave) is unchanged, so the average return stays near real.
- **Fouls on returns** (bug 403; `flow::return_fouls`; `kicking::run_return`, `RET_GRAB_KICKOFF` 1.2, `RET_GRAB_PUNT` 5.4, `RET_IBB` 6.5, `RET_PERSONAL` 0.6). A beaten return blocker grabs 1.2 times as often as on a scrimmage down on a kickoff and 5.4 times on a punt (the jammers on the gunners), throws a block in the back 6.5 times as often as lane EG5's share on a scrimmage down (cover men run past a return's blockers), and 60% of a scrimmage down's personal fouls stand. The receiving team's foul is marked from its spot (or where the return ended, if short of it), half the distance at most, a safety from its own end zone, and a score on the return comes off; the kicking team's from the end of the return. Ejections, fines and sparks come as on any snap.
- **Tools.** `AFM_GAPS=1 match_check` prints the field goals by distance with the block share, blocked kicks with what became of them, return yards by percentile, the accepted fouls on kicks by kind, the 55+ tries late in a half, and fourth downs from the other side's 36-44; `AFM_TEMP` sets the temperature, as `AFM_WIND` sets the wind. `tests/kick_game.rs` checks that the estimate falls with the distance and into the wind, the punt's value and the all-out share.

2,000 `AFM_GAPS=1 match_check nfl` games on seed 1, main (569e61f, the same engine as ccdb976) and the lane, against nflverse 2021-25 (fouls 2025, fourth downs 2024-25):

| NFL | main | after | real |
|---|---|---|---|
| field goals made under 30 / 30-39 / 40-49 | 99.1 / 94.4 / 83.5% | 97.9 / 91.9 / 81.3% | 98.0 / 93.4 / 79.8% |
| 50-54 / 55+ | 76.1 / 71.1% | 70.5 / 66.0% | 73.4 / 59.7% |
| tries of 55+ a team game | 0.277 | 0.184 | 0.15 |
| fourth downs from their 39-41: kick / punt / go | – | 0.37 / 0.28 / 0.34 | 0.24 / 0.33 / 0.43 |
| blocked: field goals / punts / extra points | 0.48 / 0.21 / 0.34% | 1.82 / 0.51 / 0.62% | 1.89 / 0.48 / 0.70% |
| blocked kicks a team game | 0.026 | 0.069 | 0.072 |
| blocked punts run back for a score / safeties / kept by the punting team | 0 / 0 / 37% | 19.7 / 4.5 / 0% | 33 / 6% / – |
| blocked field goals advanced / for a score | 0 / 0 | 33 / 2.9% | – / 7.9% |
| kickoff return average / 40+ | 25.6 / 1.6% | 26.9 / 2.9% | 25.9 / 5.0% |
| punt return average / 20+ | 8.2 / 2.6% | 9.4 / 4.7% | 9.45 / 8.0% |
| return touchdowns a team game | 0.013 | 0.029 | 0.024 |
| accepted fouls on kicks a team game: kickoffs / punts returned | 0 / 0 | 0.365 / 0.194 | 0.361 / 0.195 |
| 50+ tries in a 17 mph wind, against 5 mph | +15% | -3% | -13% (15+ mph) |
| made in that wind | 68.8% | 62.1% | 78.0% |
| 50+ tries at 25 F, against 60 F | +3% | -25% | -26% (32 F or colder) |
| points a team game | 26.63 | 26.36 | 22.51 |

FBS (2,000 games, against the audit's real FBS rates): field goals made under 30 97.5% to 92.6% (real 92.1%), 30-39 89.2% to 78.6% (80.7%), 40-49 78.1% to 65.0% (65.2%), 50+ 65.2% to 54.9% (50.6%); tries of 50+ 0.163 to 0.051 a team game; field goals blocked 0.98% to 1.89%, punts 0.30% to 0.81%; kickoff returns of 40+ 0.2% to 1.0% (most kickoffs are touchbacks), punt returns of 20+ 3.4% to 5.2%, the punt return average 8.8 to 9.8; points 25.04 to 24.49. High school (1,000 games): field goals made under 30 91.1% to 87.5%, 30-39 80.4% to 70.4%, 40-49 65.6% to 51.9%; field goals blocked 1.4% to 8.2%, punts 0.55% to 1.70%; points 19.22 to 19.23 (with no real high school count by distance). Real NFL kicks that are not returned draw 0.34 more fouls a team game (kickoffs out of bounds or short of the landing zone, and holding on fair catches), which the engine doesn't flag.

Measured again over main a7c9bf6, with lane EG5's rule books and flags (2,000 NFL games, seed 1). EG5's block in the back (a blocker lets a man with his back to him go unless he throws it, `IBB_THROW`) took a return's blocks in the back to a seventh of real (0.005 a team game on kickoffs, real 0.033; 0.009 on punts, real 0.053 with blindside blocks), and its lower holding share left punt returns' holding at 0.073 (real 0.088). A return's blocker now throws it 6.5 times as often as on a scrimmage down (`RET_IBB`: cover men run past a return's blockers), and a punt's beaten blocker grabs 5.4 times (`RET_GRAB_PUNT`, was 4.5). The kicking game on the two lanes together: field goals made under 30 / 30-39 / 40-49 / 50-54 / 55+ 97.7 / 93.0 / 81.5 / 70.3 / 65.6%, tries of 55+ 0.185 a team game; field goals, punts and extra points blocked 1.93, 0.42 and 0.74%, blocked kicks 0.071 a team game; kickoff returns 26.4 yards and 2.5% of 40+, punt returns 9.2 yards and 4.4% of 20+, return touchdowns 0.022 a team game; fouls on returned kicks: kickoffs' holding 0.225 (real 0.223), blocks in the back 0.034 (0.033), illegal use of hands 0.008 (0.007) and the coverage's unnecessary roughness 0.017 (0.018), punts' holding 0.084 (0.088), blocks in the back 0.059 (0.053) and the coverage's face masks 0.003 (0.012); points 27.15 (27.73 on EG5's own run over 569e61f; a game's draws part from the first snap). FBS: field goals made 91.4 / 79.6 / 62.8 / 58.3% (real 92.1 / 80.7 / 65.2 / 50.6%), blocked 2.4%, punts 0.8%, points 26.0. High school: 88.6 / 68.2 / 51.4%, blocked 8.2%, punts 1.9%, points 20.6.

The analysts' tables (`world::tally::decide`, `decide_fit 1500 1` over EG5): the kick tables are refitted on the lane, since it moves them. Field goals by distance from under 30 to 50 and more: the NFL 0.981, 0.954, 0.909, 0.834, 0.769 and 0.663 (EG5's fit 0.988 to 0.741), FBS 0.932 to 0.569 (0.974 to 0.659), high school 0.872 to 0.452 (0.943 to 0.658); extra points the NFL 0.955 (0.968), FBS 0.966 (0.989); where a punt leaves the other side moves up to 3.6 yards a band. The conversion, gain, two-point and win expectancy tables stay EG5's fit: the lane changes no scrimmage play. One FCS cell comes out uneven (45-49 yards 0.600, 40-44 0.588), from few kicks.

The coaches' call table (`call_values.csv`) is kept: the lane changes no scrimmage play, and a fourth down's call is the coach's sums, not the table.

Speed: the same. Over main 569e61f, `match_check nfl 2000` took 16.8 s against main's 17.0 s, back to back on the same machine; over EG5 the same run took 19.2 s (main a7c9bf6 not timed here).

Still off (`GAPS.md`): kickoff returns of 40+ and punt returns of 20+ at about half of real; no fouls on punts that are not returned; the cover men's face masks on punts at a fifth of real; the half's last kick reads the range alone (55+ tries in the last 30 seconds 0.030 a team game, real 0.060, lane EG4); long kicks in the wind tried 3% less (real 13%) and made 62% (78%); NFL kicks of 55+ made 66% (59.7%); blocked kicks run back for scores below real; high school field goals blocked 8.2% of tries, with no real rate to check; FBS tries few kicks of 50+ (no real count yet).

## Muffed punts as live balls (engine gaps item 20, the muff, 2026-12-08)

The target: `GAPS.md`, "A muffed punt is a roll", on the engine gaps list Cain agreed on 2026-12-08. Built over main 6ab127b. Every size is proposed, not confirmed.

The cause: the punt settled a muff with a coin flip at the spot (`game/kicking.rs`, `punt`): the kicking team's ball 45% of the time after a fair catch and 50% on a return, else the returner's, where it landed. Nobody went for the ball, the return team never ran with one, none went out of bounds or into the end zone, and the rate itself was a sixth of real (0.006 a try, doubled in rain or snow). The loose ball lane EG2 built (and EG3's blocked kicks) was already there; only the muff never used it.

The fix, where it starts:

- The muff starts the tracked return (`run_return`) with the ball loose at the returner's hands (`Sim::muff`, `FumbleHow::Muff`), the gunners where they were when the ball came down. It goes on along the punt's flight at U(0, 1.5) yd/s plus U(2, 10) yd/s in any direction, and he is after it 0.7 s on (`MUFF_CARRY`, `MUFF_POP`, `MUFF_FIND`), sized to where real muffs were recovered.
- The kick's rules (`loose_grab`, `loose_won`, `loose_end`): the kicking team only falls on it and it is dead where that team has it, a touchdown in the receiving team's end zone; the receiving team picks it up and goes, unless the returner signaled for a fair catch (`FumbleSnap::signaled`); out of bounds it is the receiving team's ball where it went out, and into its end zone a touchback, as the kick put it there.
- The rate (`muff`, `MUFF`, `MUFF_WIND`): 0.0265 × (1.2 for a left-footed punter) × (1.5 - (0.6 Ball Tracking + 0.4 Catching) / 100) × (1 + 0.085 × wind mph), once on a fair catch and twice on a return with coverage within 5 yards. Real NFL returners muffed 3.16% of the punts they fielded (nflverse 2021-25 regular seasons, 233 of 7,382), 2.2% indoors and about 4% in a wind of 8 mph or more; 3.1% in rain or snow against 3.6% dry (13 in 426), so the wet ball's doubling is gone.
- The book: the play keeps the loose ball's note and who came up with it, but a muff is no fumble in the box score (the real count of lost fumbles, 0.447 a team game, is the scrimmage's), and it is the returner's return only when his side ran with it. The line says what came of it: "Punt of 44 yards, muffed: the punting team falls on it at the 23."

`match_check` with `AFM_GAPS=1`, main's roll against the live muff on the same games (the real column nflverse 2021-25; a fielded punt is fair caught, returned or muffed; recovery spots are yards from the muff, minus toward the returner's goal):

| | NFL seed 11, main | NFL seed 11, now | NFL seed 5, main | NFL seed 5, now | real NFL |
|---|---|---|---|---|---|
| games | 6,000 | 6,000 | 6,000 | 6,000 | 1,355 |
| muffs a fielded punt | 0.0054 | 0.0312 | 0.0047 | 0.0317 | 0.0316 |
| muffs a team game | 0.012 | 0.067 | 0.010 | 0.070 | 0.086 |
| lost a team game | 0.006 | 0.025 | 0.005 | 0.029 | 0.031 |
| the punting team's share | 0.500 | 0.372 | 0.504 | 0.414 | 0.361 |
| the returner's / his teammates' | (0.500 at the spot) | 0.581 / 0.040 | (0.496) | 0.548 / 0.037 | 0.433 / 0.094 |
| out of bounds | 0 | 0.007 | 0 | 0.001 | 0.103 |
| the return side ran with it | 0 | 0.321, 4.5 yards | 0 | 0.316, 4.2 yards | 0.301, 7.2 yards |
| the punting team's recovery spot, p10 / p25 / median / p75 / p90 | all 0 | -5.0 / -3.1 / -0.8 / +1.3 / +2.8 | all 0 | -4.3 / -2.3 / -0.4 / +1.6 / +3.3 | -6.4 / -3 / 0 / +2 / +4 |
| the return side's | all 0 | -4.2 / -2.0 / -0.1 / +1.4 / +2.9 | all 0 | -4.2 / -2.0 / -0.3 / +1.5 / +3.0 | -5 / -2 / 0 / +1 / +2.8 |

The wind (NFL seed 11, 6,000 games each): 2.07% of fielded punts muffed in no wind (real indoors 2.2%), 3.12% at 5 mph and 4.98% at 15 mph. College and high school read their returners' hands against the same size, with no real count to check: FBS 3.66% (main 0.61%), lost 0.043 a team game (0.009), the punting team's share 0.37 and the return side running with 59% of its recoveries, since a college man runs onto a ball with nobody of the other side half a yard nearer it (lane EG2); high school 4.60% (0.75%), lost 0.036 (0.010), 0.29 and 70% (4,000 games each, seed 11).

The rest held on the same games: NFL points 25.76 a team game against main's 25.70, the book's punt return average 9.05 against 9.10 (real 9.5), fair catches 0.262 of punts against 0.269 (real 0.275; a muff after the signal is no fair catch now).

The changed FBS games tipped one thin row of `tests::tape_cues`: an edge's anchor on his rushes, shown on 38% of snaps and read on just under half of them. The tape had guessed a double team from two blockers within 1.6 yards of him in the frames, where the engine reads a rusher's anchor only when his block has a helper; the engine now notes who was doubled on filmed plays (`PlayRecord::doubled`, never written, no game changes) and the tape shows the anchor exactly there (`docs/reference/how-it-works/scouting.md`).

Merged with main at 5b8801e (the AI's kickoff call), the changed high school games tipped one more row: an edge's Flexibility, changing 54% of his snaps and shown on half of them. The tape showed an edge's bend only on a speed move, where the engine reads it on every rush he keeps contain on (`EDGE_GETOFF_BEND`, `sack_check`'s `bend_reach`). The kick fouls lane (engine gaps item 21, PR 896) found the same row and fixed it with an exact record of who kept contain (`PlayRecord::contain`, never written, no game changes); this lane carries its lines byte for byte, so the two merge cleanly in either order, and its how-it-works text comes with that lane.

The search: the pop at 1-6 yd/s with the returner after it at 0.35 s gave him 77% of his muffs (real 43%) and kept every recovery within a yard or two; bigger pops gave the punting team its share but scattered the ball farther than real; less carry along the flight centred the spots on the muff as real ones are. The chosen sizes were the best of 14 arms on 2,000-6,000 NFL games.

Still off (`GAPS.md`): muffs go out of bounds a fifteenth as often as real (0.7%, real 10.3%), the returner keeps more of them and his teammates fewer, and the return side's runs are short (4.5 yards, real 7.2); the test league punts 2.98 times a team game against real 3.88, so muffs a team game are short at the real rate a fielded punt; kickoffs are never muffed; returners field punts in the wet as in the dry.

## The end of halves and game management (engine gaps lane EG4, 2026-11-19)

Engine gaps items 15-22 (`docs/design/engine-gaps.md`; Cain agreed to the audit on 2026-11-17, and the sizes were picked under his proxy: every size below is proposed, not confirmed). The targets are nflverse 2021-25.

What was wrong on main (`AFM_GAPS=1 match_check nfl 2000`, seed 1):

- **A half's last snap was an ordinary call.** Out of range the last snap was the usual two-minute call, with no Hail Mary and no laterals, and a tied team never knelt.
- **The clock before halftime.** The defense never called a timeout in the second quarter (0.009 a game in its last 4:00, real 1.35), and every offense hurried in its last 2:00 whatever its spot or score. Your own timeout in a live game gave back no seconds (minor bug 407).
- **Nobody protected a late lead.** The carrier's sideline choice never read the score or the clock: catches by the side ahead in the last 5:00 went out of bounds 22.6% of the time (real 14.7%).
- **Two-point tries** were 4.9% of tries (real 9.8%), from a fourth-quarter chart and a flat lean.
- **Fourth-down sums** were the NFL's at every level: a conversion chance from the yards to go only, a 41-yard net punt and the NFL's spot for a miss.
- **AI staffs never faked a kick**, and no fake field goal existed.
- **No untimed down at 0:00** after a foul, and no 10-second runoff.

What changed (the formulas are in `docs/reference/how-it-works/play-calling.md`, "Fourth down, tries, onside kicks and the clock", and `match-engine.md`, "The half's last play"):

- **The last snap's call** (`game/flow.rs`, `last_call`; item 15). With 6 s or less, or in range with the clock stopped and no timeouts: a kick in range (or a little past it when the kick is worth more than a Hail Mary), a kneel when the half is better run out (the second quarter, and a tied side at the end of regulation, by the spot and the time), fades from inside 30 yards out, a Hail Mary as far as the passer's arm gets the ball to the end zone, and, behind at the end of the game and too far for that, the laterals. With the clock running and no timeout the kicking unit can't get on, so the offense spikes it first and then kicks.
- **The Hail Mary** (`game/scrimmage.rs`, `hail_route`, `hail_defense`, `hail_throw`, `crowd_ball`, `longest_throw`). Four verticals flood the end zone against a dime Cover 4 that drops everyone to the goal line, the passer holds it until they get there, and the ball comes down in a crowd where the best high point gets a hand on it first. A typical NFL arm throws 65 yards in the air, 60 in college and 52 at high school.
- **The laterals** (`lateral`, `Job::PitchMan`; item 16). After a short cross the other backs and receivers trail the ball, and the man with it pitches back when a tackler closes; a pitch he can't gather is a live ball (item 4).
- **The last play has no clock to save** (`run_scrimmage_call`): no routes bent to the sideline, no carrier heading out of bounds and no check at the line. Before that, the laterals lost the trailers to the sideline routes (2% of the passes had a lateral).
- **The clock before halftime** (`after_snap_clock`, `Game::half_go`; item 17). The second quarter's last 2:00 are a hurry only for a side that can get to its kicker's range in the time (its timeouts, the two-minute warning and, in college and high school, the chains' stops counted); the rest play the half out. The defense saves time for its own possession with its timeouts after in-bounds plays on later downs. Your live timeout gives back the seconds since the whistle, less 3 for the sideline to call it (minor bug 407, fixed; `user_timeout`).
- **Protecting a late lead** (`game/flow.rs`, `clock_run`; `game/sim.rs`, `ClockRun`; item 18). The side ahead in the last 5:00 keeps the clock running: its carrier doesn't step out and shies from the sideline, and when a first down wins the game he goes down short of the goal line.
- **Two-point tries** (`game/calling.rs`, `go_for_two`; `game/tables.rs`, `real_two_point_habit`; item 19). The real habit by the score after the touchdown and the time (`data/real-world/nfl_two_point_habit.csv`), moved toward the numbers by a sharper or bolder coach the way fourth downs are.
- **Fourth-down sums** (`fourth_read`, `fourth_conv`, `fourth_ev_read`; item 20). The conversion chance reads the matchup at the point of attack, the punt is the punter's own net at his level's real gross punt, and a miss goes back the level's way (`miss_back`, the NFL's spot until item 25).
- **Fakes** (`fake_punt`, `staff_fake_punt`, `fake_field_goal`, `fake_fg_play`, `scrimmage::punt_spot`, `kick_spot`; item 21). AI staffs fake punts at the NFL's rate by yards to go, score and quarter, only when the return team shows the look and they read it; thrown fakes are the punter's. Every staff has a fake field goal.
- **The rules at 0:00** (`game/rules.rs`, `PeriodEnd`; `ends_period`, `runoff`; item 22). Each level's untimed down after an accepted foul as the clock runs out, by era, and the 10-second runoff.
- **The win chance** credits the throw the engine makes on the last snap (`game/win_chance.rs`, `last_shot`): fades, the Hail Mary to the typical arm's reach, then the laterals.
- **Tools.** `AFM_GAPS=1 match_check` adds the last-snap pool by call, Hail Marys by distance, laterals on the fourth quarter's last passes, timeouts in each half's last 4:00, the sideline when ahead late, fakes and untimed snaps. `play_trace` takes `AFM_HAIL=1` (the Hail Mary against its defense) and `AFM_HAIL=2` (the laterals).

2,000 `AFM_GAPS=1 match_check nfl` games on seed 1, main (a7c9bf6, with lane EG5, and this lane's counts) and after, against nflverse 2021-25:

| NFL | main | after | real |
|---|---|---|---|
| Hail Marys (35+ air yards, a half's last snap, 30-70 out): scored / picked | none called | 6.6% / 26.9% at the real mix of distances | 6.5% / 29.0% (62 throws) |
| Q4 last-snap passes from 40+ out with a lateral (tied or down 1-8) | 0 of 162 | 27.6% of 170 | 22% of 74 |
| tied at the end of regulation: kneels, share of the pool | 0 | 4.5% | 5.0% |
| the pool's snaps a game; touchdowns on them | 0.88; 0.7% | 0.50; 1.1% | 0.74; 2.5% |
| Q2 last 4:00 timeouts a game: defense / offense; games with the defense's | 0.013 / 2.50; 1.3% | 1.25 / 1.82; 70.9% | 1.35 / 1.54; 74.8% |
| Q4 last 4:00 timeouts a game: defense / offense | 2.00 / 0.54 | 1.92 / 0.74 | 1.83 / 0.77 |
| points a team game in the last 2:00 of Q2 | 3.29 | 3.24 | 3.05 |
| ahead in the last 5:00, out of bounds: designed runs / catches | 1.7% / 24.4% | 0.6% / 13.3% | 2.3% / 14.7% |
| the first three quarters, out of bounds: designed runs / catches | 2.1% / 26.0% | 1.5% / 24.8% | 5.8% / 21.3% |
| two-point tries a team game (share of tries), made | 0.164 (5.1%), 48.9% | 0.292 (9.0%), 46.3% | 0.244 (9.8%), 47.5% |
| fake punts a team game, converted | 0 | 0.027, 53% | 0.036, 55% |
| fake field goals a team game, converted | 0 | 0.0050, 6 of 20 | 0.0044, 1 of 12 |
| untimed downs at 0:00 | 1 in 2,000 games | 1 in 143 | 1 in 68 |
| plays a team game | 63.19 | 62.23 | 61.91 |
| points a team game | 27.73 | 27.92 | 22.51 |

The pool is a half's last snap with 5 s or less: every second-quarter one, and the fourth quarter's when tied or down 1-8. Over main 569e61f, before lane EG5, the lane's numbers were the same within the seeds' noise (Hail Marys 6.2% / 28.7%, laterals 26.7% of 165, untimed downs 1 in 286: EG5's fouls doubled those).

FBS (2,000 games): plays 68.17 to 66.71 a team game (real 66.57), points 26.25 to 26.28, two-point tries 0.139 to 0.301 a team game, the defense's Q2 timeouts 0.009 to 1.34 a game, fake punts 0.037 a team game (61% converted), untimed downs 1 in 111 games, Hail Marys scored 6.3% from 30-39 out, 4.8% from 40-49 and none of 89 from 50-59, laterals on 43% of the fourth quarter's last passes from 40+ out. High school (1,000 games): plays 52.70 to 51.37, points 20.94 to 20.80, two-point tries 0.520 to 0.579, untimed downs 1 in 38 games (every quarter, either team's fouls), laterals on 55% of 49 such passes.

Over lane EG3 (the kicking game), which merged first, the same seeds give at the NFL: Hail Marys 10.5% scored and 27.4% picked at the real mix of distances (446 throws; the real 6.5% is 4 touchdowns in 62), touchdowns on 2.4% of the pool's snaps (real 2.5%), laterals on 29.2% of 144 passes, two-point tries 9.3% of tries, fake punts 0.034 a team game (55% converted), untimed downs 1 in 100 games, 62.15 plays and 27.28 points a team game (EG3 alone 27.15). FBS plays 66.72, high school 51.48. EG3's 55+ field goal tries in a half's last 30 seconds stay at 0.030 a team game (real 0.060): the last snap kicks up to 6 yards past the range when the kick beats a Hail Mary, so the shortfall is in reaching a long kick with time left, not the last call.

The analysts' tables (`world/tally/decide.rs`) stay as main has them (EG3's kick tables, the rest from lane EG5). Refitted over this lane before EG3 (`decide_fit -- 1500 1`), they move about as much as two seeds of one engine do (the NFL's 7-10-to-go conversions 0.342 to 0.349, two-point tries made 0.469 to 0.498 with twice the tries), and that flips the model's call on 4th and 9 at their 12 early in a tied game from the kick to going for it, where a test pins nfl4th's kick (`tests::decide`). The call sits on a near tie because the model scores any conversion as a touchdown once the mean gain of converted plays reaches the goal (17.1 yards for 7-10 to go), which overstates going near the goal line (`GAPS.md`); the world rebuild refits the tables after the engine lanes. The coaches' call table (`call_values.csv`) stays: the tool plays two average NFL teams' ordinary snaps, and nothing this lane changed reaches one (the last play's calls, the fakes, the carrier's clock read late in the fourth and the two-point habit never come up in it).

Speed: the same. `match_check nfl 2000` takes 12.9 and 13.2 s against 13.2 and 13.2 s on main (back to back, 4 cores, the same build settings).

Tried and dropped (NFL, seed 1):

- **The first Hail Mary:** the depth error of a long throw scaled up as on any other (up to 2.4 times), the other receivers kept their routes and a catch's chance went to nothing with three defenders near: almost none scored from 35 out in `play_trace`. Then picks at 0.5 and catches at 0.35: 2.4% scored and 35% were picked.
- **A 60-yard NFL arm** (56 college, 48 high school): 2.1% scored from 50-59 yards out, where real Hail Marys scored 3 times in 26, and the second quarter threw them from 60-69 yards out 7 to 16 times as often as real teams (6 in five seasons; a side threw it if it came down within 10 yards of the goal line).
- **Laterals with the trailers escorting ahead** of the man with the ball: no laterals at all. With the hurry-up's habits still on the last play: 2% of the passes.
- **The defense's Q2 timeout on any down:** 3.06 a game.
- **Fake punts without the look** at the real rate: 13% converted (real 55%); thrown by the up-back, 4%.
- **The half's sum without the chains' stops** in college and high school: FBS plays fell to 64.9 a team game (real 66.6).

Still off (`GAPS.md`, over lane EG3): a half's last 5 s take one snap where real teams often fit two (a quick throw at the end zone, then the kick), so of the pool's second-quarter snaps the engine kicks 35% (real 51%) and kneels 51% (18%), and the pool is 0.47 snaps a game (real 0.74); spikes are 0.9% of the pool (real 8.5%); untimed downs come one in 100 games (real one in 68), since the Hail Mary's crowd (`crowd_ball`) skips the catch point where lane EG5 reads pass interference (item 27); the fourth quarter's pool throws deep more and kicks less than real teams' (deep shots 9.7% of the pool, real 2.7%; field goals 5.1%, real 11.1%), likely from where its late drives stand when time runs out rather than the call itself (not measured); laterals come a little often at the NFL (29%, real 22%) and in college and high school (41% and 58%, unmeasured against real); and few plays reach the sideline, the rest of S6.2, which this lane left to the receivers' routes (SF4) and long runs (SF9): designed runs end out of bounds 1.2% of the time (real 5.5%).

## The clock between snaps: timeouts when real teams call them (2026-12-08)

The target: `GAPS.md`, "The clock barely runs between some in-bounds snaps": in 40 engine games 9% of in-bounds runs had the next snap 2-8 s later, where real ones leave 30-40 s outside the hurry-up. Cain agreed to trace and fix it on 2026-12-08. Every size is proposed, not confirmed. Real numbers are nflverse play-by-play, regular seasons 2021-25.

What the count missed. It took every run and the next row of the play log. Counted that way the real NFL is at 9.55% and main at 11.1% (400 games, seed 1): a touchdown run's next row is the extra point, a turnover's the other side's snap, a run out of bounds stops the clock, and the log hides the timeouts. Counted clean (a run or scramble that ends in bounds with no score, flag or turnover, before the same offense's next snap in the quarter), main had 5.1% and real teams 4.9%, and in normal time the next snap came 39.6 s later (real 39.2). The clock itself runs right.

What was wrong is when the timeouts came (`game/flow.rs`, `after_snap_clock`):

- **The hurry-up offense** called one after 75% of in-bounds plays from 1:40 left in a half (`HURRY_STOP`). Real offenses call one after 1-3% of them from 2:00 to 1:40, 8-13% to 1:00, 45-53% to 0:25 and 76-84% after (the fourth quarter's and the second's). So the offense's own timeout followed 23% of the in-bounds runs in a half's last 2:00 (real 10%), and it ran out of timeouts with time to spare.
- **The defense before halftime** called one from 3:00 left after about 45% of the plays that left a third down for a typical NFL staff (`Q2_STOP`), before the two-minute warning as readily as after it. Real defenses wait for the warning: after a run that leaves a third down, 2-7% from 3:00 to 2:00 and 50-63% after it. This was nearly all of main's 1.0% of normal-time runs followed by a snap 2-8 s later (real 0.3%).
- **The defense in the fourth quarter** behind with under 3:00 left called one after about 85% of plays for a typical NFL staff, whatever the margin and whether the offense had a new set of downs. Real defenses down 1-8 call one after 55% of the plays that leave a later down from 4:00 to 3:00 and 97-100% after the warning; tied ones far less, down 17 or more hardly ever.

What's built:

- **The real habit** (`data/real-world/nfl_timeout_habit.csv` from `scripts/nfl_timeouts.py`; `game/tables.rs`, `real_defense_timeout`, `real_offense_timeout`): after a play that leaves the clock running (a run, scramble, sack or catch that ends in bounds with no score, flag or turnover), by the time left in the half in nine bins from 7:00. The defense in Q4 behind or tied reads its deficit and whether the offense has a new set of downs; the defense in Q2 the next down and whether the play was a run; the offense in the hurry-up the time, in Q4 and Q2 each. A book without a two-minute warning reads 2:30-2:00 as 3:00-2:30.
- **The staff's game management moves it** on the odds, 0.1 a point about its level's norm (`TIMEOUT_GM`).
- **The chains** (college and high school): an offense whose first down stopped the clock to set the chains calls no timeout. The clock starts on the ready signal and the offense is at the line by then.
- **Tools.** `AFM_GAPS=1 match_check` adds "The clock after an in-bounds run": the clean count by part of the game with the seconds to the next snap and each short gap's cause, then timeouts a team game by kind, with the real NFL's beside them.

The NFL test league, 2,000 games on seed 1 (the GAPS count on 400):

| after an in-bounds run | main | built | real |
|---|---|---|---|
| normal time: next snap 2-8 s later; seconds to it | 1.0%; 39.6 | 0.3%; 39.8 | 0.3%; 39.2 |
| Q4 from 7:00 to 2:00 | 18.3%; 30.8 | 20.0%; 29.7 | 19.6%; 31.3 |
| a half's last 2:00 | 43.7%; 16.4 | 37.6%; 18.5 | 39.1%; 21.4 |
| of the last, on the offense's timeout / the defense's | 23.2% / 20.5% | 9.5% / 28.0% | 10.2% / 29.9% |
| every in-bounds run | 5.1% | 4.3% | 4.9% |
| the GAPS count: every run, the log's next row | 11.1% | 10.5% | 9.55% |

The GAPS count's rest is touchdown runs and turnovers, as in real games.

| timeouts | main | built | real |
|---|---|---|---|
| a game in Q2's last 4:00: defense / offense | 1.24 / 1.75 | 1.27 / 0.84 | 1.35 / 1.54 |
| a game in Q4's last 4:00: defense / offense | 1.94 / 0.63 | 1.55 / 0.32 | 1.83 / 0.77 |
| a team game, the defense's after a play in bounds (last 7:00): Q4 behind or tied / Q2 | | 0.81 / 0.60 | 0.78 / 0.54 |
| a team game, the offense's within 15 s of the play's snap: Q4 behind or tied / Q2 | | 0.14 / 0.39 | 0.15 / 0.58 |
| a team game, every one | | 2.34 | 3.85 |

The timeouts that stop a running clock are now at real, but for the second quarter's offense: its drill has fewer in-bounds plays (a half's last 2:00 has 5.3% of the in-bounds runs, real 6.7%). The totals in a half's last 4:00 fell, the offense's to half of real, because real teams also call timeouts that save no time (before a fourth down, against the play clock, to set up the last play, to ice a kicker): about 1.8 a team game, the engine's 0.4. Main's extra clock-stopping timeouts stood in for them.

What had to hold (2,000 games, seed 1; real in brackets):

| plays, points a team game | main | built |
|---|---|---|
| NFL (61.91, 22.51) | 61.62, 26.47 | 61.17, 26.47 |
| FBS (66.57, 26.97) | 66.66, 25.60 | 66.22, 25.52 |
| high school | 51.96, 20.79 | 51.89, 21.04 |

The NFL and FBS run 0.45 fewer plays a team game: the hurry-up offense keeps its timeouts for the last minute. Points in Q2's last 2:00 moved from 3.12 to 3.15 a team game (real 3.05). College and high school read the NFL's habit, since no count of theirs is on file. At FBS the timeouts a game in Q2's last 4:00 went from 1.35 to 1.64 for the defense and 2.21 to 0.58 for the offense, in Q4's from 1.55 to 1.54 and 0.44 to 0.16 (the offense's first downs stop the clock there); in high school 0.89 to 1.35, 1.43 to 0.31, 1.03 to 1.16 and 0.31 to 0.07.

Two tests the changed games tipped, each fixed where it starts (neither changes a result):

- **The tape** (`tests::tape_cues`, `tape_check fbs 16 11`). The long snapper's snaps away from the ball reached 41 at FBS (a job is judged from 40), and his Agility changed 24% of them, shown on none. The engine has him cover punts down the middle (`Game::punt_units`) and reads his chase on every punt, but his tape showed only the snap. It now shows his chase on a punt (`world/scouting/film/tape.rs`, `cues_of`: his speed, acceleration, agility and read of the return; his pursuit and motor when the returner gets past him), as any cover man's. After: no mismatch at any level.
- **Send him** (`tests::usage`, `free_him_up_and_send_him_move_his_rushes`). On 2,000 games the plan keeps the promise to send a linebacker in 83% of games (the floor is 75%), and blocks of 40 games read anywhere from 68% to 93%; the test's 40 read 68%. It plays 200 games now. The plan's lean is unchanged (`SEND`).

What it doesn't fix (in `GAPS.md`):

- **Timeouts that save no time** (above): 2.34 a team game, real 3.85, so the engine's teams keep timeouts real ones have spent.
- **The second quarter's drill has fewer in-bounds plays than real**, so its offense calls two thirds of the real clock-stopping timeouts.
- **Cover men on kicks who don't reach the ball** show nothing of their chase on tape, the long snapper aside.

## Kneels and the two-minute warning (engine gaps item 27, 2026-12-09)

The target: `GAPS.md`, "End-of-game kneels and the two-minute warning look off". Agreed with the engine gaps list on 2026-12-08; built under Cain's proxy. Real numbers are nflverse play-by-play, 2022-24 (854 games; `qb_kneel`).

What the review saw, traced:

- **A game over after a third-down kneel with 0:19 or 0:38 left.** That is real: after the kneel the clock runs to the next snap and the game ends before fourth down. Not a bug.
- **Four kneels from the 6 with a chip shot on.** A bug. The leader's sum (`should_kneel`) counted 39 s for every down left, the last one's included, but after a fourth-down kneel the ball goes over and the clock stops. It also never counted the two-minute warning, which stops the clock for the defense. So a leader knelt from 2:36 into the warning, and on fourth down with half a minute left: in 2,000 NFL test-league games 415 fourth-down kneels gave the ball back (real: 8 fourth-down kneels in 854 games). Item 18's carrier who goes down short of the goal line read the same sum (`clock_run`).
- **Two snaps in a row at 2:00.** Real too: 0.023 a half in real games, almost all after a pre-snap flag, and the engine had 0.022. What was wrong was a play that ran through 2:00: the engine set the clock back to 2:00, so the play's seconds came back, and the clock then ran on to the next snap as if no warning had come.

What's built (`game/flow.rs`):

- **One kneel-out sum** (`kneels_out`), played the clock's own way: each kneel takes its second and a yard (`KNEEL_PLAY`, `KNEEL_LOSS`), then the clock runs 38 s to the next snap (`RUN_DOWN`; real kneels with no timeout between are 37 s apart at the median), unless the other side's timeout stops it (not when it has given up) or the warning does. The game is out when the clock reaches zero; the last down's kneel counts only if it runs the clock out. Kneels that would back him into his own end zone aren't taken. `should_kneel` and `clock_run` both read it. `win_chance`'s `kneel_burn` already counted it this way.
- **The warning during a play** (`tick_play`, as the NFL book has it): it comes at the end of the play, with the clock where the play ended, and the clock stays stopped until the snap. With the ball dead the clock still stops at 2:00. The CFL's three-minute warning works the same.
- **Tools.** `AFM_GAPS=1 match_check` adds "Kneels and the two-minute warning" (`kneel_counts`): kneels a team game by quarter, the leader's by down, fourth-down kneels that gave the ball back, kneels in a row, the leader's first kneel, and at the NFL the first snap after the warning and two snaps in a row at 2:00.

Measured with `AFM_GAPS=1 match_check`, seed 1, old and new on the same games (2,000 NFL, 1,000 FBS and high school):

| | NFL main | NFL built | real NFL | FBS main | FBS built | HS main | HS built |
|---|---|---|---|---|---|---|---|
| kneels a team game | 1.193 | 0.876 | 0.782 | 1.499 | 1.161 | 1.487 | 1.101 |
| of them in Q4 | 0.978 | 0.660 | 0.604 | 1.194 | 0.865 | 1.214 | 0.829 |
| the leader's on 4th down | 0.110 | 0.016 | 0.005 | 0.143 | 0.027 | 0.151 | 0.005 |
| 4th-down kneels that gave the ball back | 415 | 0 | | 270 | 0 | 297 | 0 |
| kneels in a row: 4 | 14.0% | 1.5% | 0.5% | 14.9% | 2.0% | 21.8% | 0.8% |
| the leader's first kneel: median, 95th (s) | 75, 143 | 58, 113 | 57, 120 | 84, 143 | 73, 116 | 95, 151 | 68, 111 |
| first kneels before the warning | 12.5% | 0.0% | 0.2% | | | | |
| first snap after the warning at 2:00 | 87.3% | 82.3% | 83.1% | | | | |

Points barely move (NFL 26.42 to 26.45, FBS 25.34 to 25.55, high school 21.19 to 21.30): the leader now runs a play where it knelt too early, and kicks on fourth down where it gave the ball back. What is left: the second quarter's kneels (NFL 0.216 a team game, real 0.176; `kneel_time`, lane EG4's sizes) and FBS's 1.16 a team game, against a real count that writes many kneels as runs (cfbfastR's named kneels 0.43); both in `GAPS.md`.

## The QB's reads and the receivers (scheme-fit lane SF4, items 5, 6 and 25, 2026-11-19)

Design: `docs/design/scheme-fit.md`, items 5, 6 and 25, in Cain's words: Decisions makes a better passer, not just a careful one, keeping the split (Football IQ stays the pre-snap and protection read, Decisions becomes picking the right throw); route running and hands drive a receiver's results ("absolutely, that diversity is pivotal"); and the quarterback feeds his receivers by their receiving. The targets: fewer picks without losing depth, and more points; route running beats zone too; hands decide drops and contested balls at their real size; speed pays deep and after the catch, not in separation; height pays in contested catches and the red zone; who is looked at first reads hands, routes and getting open, each man against his own position's typical starter. Built on lanes SF1 and SF2 and engine gaps items 29 and 30 (main dcdde89), measured again over main 36b6367 (minor bugs 409-412, the play action leftovers, and the recentred 14-year-old habits, which redraw every synthetic roster's flaws), over main 569e61f, which brings engine gaps lane EG2 (ball security: live fumbles, fumbled snaps, strip sacks), over main a7c9bf6, which brings lane EG5 (each level's rule book and the flags), over main 0972bef, which brings lane EG3 (the kicking game), and over main b4c6206, which brings lane EG4 (the end of halves: the Hail Mary, laterals and the clock); every number below is over b4c6206. Merging EG4 in turned up minor bug 423, fixed here after the measuring; the fix moves nothing else (below). It takes SF2's hand-off: the second tight end out-drew the first in 13 personnel. How it works: `docs/reference/how-it-works/match-engine.md` (the first read, the window, the reaction to the throw, the catch point). Every size is Claude's, proposed, not confirmed.

How it was measured: `fit_check` (team 0 the typical team, one change an arm on the same games; FBS seeds 151 and 171 at 3,000 games an arm, NFL seed 161 at 2,400; "past the noise" is |z| of 1.96 or more), main b4c6206 and after, on the lane's 33 arms. The league: `match_check` with `AFM_RECDIAG=1` and `AFM_GAPS=1` on the test rosters (4,000 games at the NFL on seeds 11, 12 and 13 and at FBS on seed 11, 2,000 in high school on seed 11) and on world seed 1's NFL clubs (4,000 games on each of game seeds 1-4), and SF2's league tally for the tight ends (the test league with every team set firmly to 12 or 13, 2,000 NFL games, seed 1).

One caution on `fit_check` and the feed: on the typical team every receiver reads the same as a receiver (each at his position's typical starter), so any rating the feed reads breaks the tie for the man who changes, and his chance of the first look goes from none to 10% plus 2% a point of his edge (19% for Catching or Route Running +15, which give him 4.5 points). In a league somebody is always the best receiver, and a point of edge is worth 0.02 there. So the feed's effects in these tables are bigger than a point is in a league. Main's feed had no such tie: it read each man's overall at his spot, which differs by position, so main's typical team fed its best-rated receiver, and the base arms differ between main and the lane partly for that (`GAPS.md`, "`fit_check`'s typical team feeds nobody").

What was wrong on main:

- **A better reader was a careful one.** The misread worked both ways (minor bug 283): a passer above his level's typical starter's field read saw every window tighter than it was, each defender who saw his eyes breaking on the ball sooner than he would and each man in his lane taking more room than he did. So Decisions +15 cut picks (-0.04 to -0.26 points of throws over the 12 arms, 7 past the noise) by throwing shorter (-0.20 to -0.35 yards of air a throw, all 12) and holding the ball longer (+0.004 to +0.018 s, 10 of 12 past the noise), and scored no more (-0.33 to +0.29 points a game, -0.05 on average, none past the noise).
- **Against zone, route running only read where he sat down.** Route Running +15 drew 0.7 to 3.6 more targets a 100 routes against zone (all 21 arms) into tighter windows: his catch rate against zone moved -3.7 to -0.2 points (16 past the noise, all falls) and his separation against zone -0.14 to +0.07 yards. Against man it gave him 0.18 to 0.87 yards (all 21).
- **Hands were small.** The catch read 0.00095 a point of Catching from none, so Catching +15 took 0.31 to 1.01 drops off 100 targets (12 of 15 arms past the noise). On world seed 1's NFL clubs (four game seeds) the drops a target spread 0.62 points between wide receivers (men with 40 or more targets, the binomial noise taken out; real 0.54, FTN charting 2022-24), 0.57 between tight ends (real 1.01) and 0.59 between backs (real 1.12), and Catching alone gave only 0.34, 0.43 and 0.56 of it.
- **A contested ball barely read the receiver's own skill.** The breakup read the defender's Contested Catch, Jumping and coverage and both men's reach; the receiver's Contested Catch came in only in the fight after the ball was out. So Contested Catch +15 moved his contested catch rate -0.5 to +4.4 points (1 of the 9 arms past the noise), and on world seed 1's NFL clubs wide receivers' contested catch rate spread 5.3 points between them (men with 12 or more contested balls; real 8.9).
- **The feed read a man's spot rating.** A back's leans on his running, so any of his running ratings +15 raised his targets a route by half (+5.1 to +6.3 a 100 routes on 9.9 to 12.6, all 9 arms; +0.66 to +1.02 targets a game), and a tight end's Run Blocking +15 fed him 0.6 to 1.3 more a 100 routes (all 6 arms past the noise), as much as his Catching, Contested Catch or Route Running +15 did (0.4 to 1.3).
- **In 13 personnel the second tight end out-drew the first** (SF2's hand-off). With every team of the test league set firmly to 13, the first, second and third tight ends on the field drew 32%, 47% and 21% of the tight ends' targets (NFL, 2,000 games; real 47%, 29% and 24%): the depth chart's second takes the flanker's place, which many concepts read before the first tight end's. Set to 12, the second drew 52% (real 43%).

What changed (`game/scrimmage.rs`, `game/flow.rs`; every size proposed, not confirmed):

- **The feed reads a man as a receiver** (`run_snap`, `receiving_edge`, `FEED_READ`): 0.3 Catching, 0.3 Route Running, 0.15 Release, 0.1 Contested Catch, 0.1 Ball Tracking and 0.05 Body Control, each about his own position's typical starter at the level. The weights sum to one, so a point of edge counts as a point of his old spot rating did, and `FEED_BASE`, `FEED_PER_POINT` and `FEED_MAX` keep their sizes. Speed stays out of it: a deep threat's first looks come from the concept, and reading his forty on a deep route made his targets deeper but no better (tried, below).
- **A better reader sees the field as it is** (`window`, `READ_SHARP`, `LURK_NEAR`, `ball_break`). A passer above the typical starter's field read sees each defender who sees his eyes break on the ball as the throw will make him break (his Play Recognition and his job's coverage, the sums `throw` uses), all of it at 10 points above the typical starter, and each lane as it is. A poorer reader keeps the misread as it was. The one man a better reader still gives the old respect is a defender underneath reading his eyes, between him and the spot within 5 yards of the throw's line: the man who picks it.
- **Route running turns the zone defender near him** (`throw`, `zone_turn`, `ZONE_TURN`, `TURN_NEAR`): a zone defender within 6 yards of the target on his route breaks on the throw 0.1 s later a 10 points of the target's Route Running and route craft about his level's typical starter at his position (sooner for a poorer route runner). A better reader's window reads the same break; the typical and poorer readers' windows keep their fixed reaction, so they find the open man by the play, not by reading the turn.
- **Hands at their real size** (`catch_point`, `CATCH_HANDS`): the miss on a catchable ball falls 0.0016 a point of Catching about his level's typical starter at his position (0.00095 a point from none before), so the typical starter keeps his catch. It is sized on world seed 1's NFL clubs, where the drops' spread between men is what real data measures (below). The first size, 0.0029, came from a spread of Catching between real starters of about 6 points; the world's receivers with 40 or more targets spread about 10, and at 0.0029 their drops spread 1.49 points (real 0.54), tight ends' 1.24 (real 1.01) and backs' 2.18 (real 1.12; one game seed, on the lane's build over main dcdde89).
- **Contested balls** (`catch_point`, `contest_edge`, `CONTEST_PBU`): the receiver's Contested Catch about his level's typical starter at his position, with Highpointer and Late hands, takes 0.02 a point off the breakup's base. His jump and frame already count in the reach and his Strength in the fight after the ball, so they stay out of it.
- **The best receiving tight end where the throw reads first** (`game/flow.rs`, `lineup`; SF2's hand-off). On a throw whose reads hold a tight end past the first (12, 13 and 22 personnel, where the extra tight ends take missing receivers' places), the staff puts its best receiving tight end (by the feed's read, `receiving_edge`) in the tight ends' place the play reads first, at the feed's chance: 10% plus 2% a point of his edge over the man the depth chart puts there, at most 55% (a keyed draw, so the game's own stream is untouched). By the depth chart alone the second tight end always took the first missing receiver's place, the flanker's in 13 personnel, which many concepts read before the first tight end's. A run, an RPO and a throw whose reads hold no tight end past the first keep the depth chart's places.
- **No slide on the last play's laterals** (`run_snap`, the slide; minor bug 423, found by the quick check's depth test once lane EG4 was merged in). A quarterback slides rather than take a hit he doesn't need, and he slid on the last play's laterals too: when a lateral came back to him after a catch, the slide made the play his scramble, dead where he stood as he pitched it, so the box score counted the catch's target and the players' tally didn't. He no longer slides on the last play's laterals (`s.call.laterals`), where going down ends the game. The numbers in this section were measured just before the fix. On the same `match_check` runs it changes only those snaps: points and interceptions stay the same to the third decimal at every level, and about 0.001 a team game of scrambles become throws.
- **Tools:** `match_check` with `AFM_RECDIAG=1` prints the receivers' spreads against real (catch rate, contested catch rate and drops between men, an inch of height against contested balls, separation and its slope on Speed, drops' slope on Catching, and the forty's slopes of aDOT and of deep targets). `fit_check` reads each receiver's catch rate against man and zone, his targets and yards a route against zone, his contested balls (under a yard of separation; picks are left out, since a pick has no separation on the play record) and his touchdowns on red zone targets.

Item 5, the passer (`fit_check`: Decisions +15 in the West Coast, Air Raid, wide zone and spread option contexts, Football IQ +15 in the West Coast, on the three seeds; main b4c6206, then after; each cell is the range over the arms and seeds, with how many are past the noise):

| | main | after |
|---|---|---|
| Decisions +15: points a game | -0.33 to +0.29 (0 of 12) | -0.01 to +0.81 (4 of 12) |
| interceptions, points of throws | -0.26 to -0.04 (7 of 12) | -0.14 to +0.06 (1 of 12) |
| air yards a throw | -0.35 to -0.20 (all 12) | -0.02 to +0.19 (6 of 12) |
| completion rate, points | -0.0 to +0.9 (8 of 12) | -0.1 to +0.3 (0 of 12) |
| time to throw, s | +0.004 to +0.018 (10 of 12) | -0.030 to -0.015 (all 12) |
| sacks, points of dropbacks | -0.04 to +0.19 (3 of 12) | -0.54 to -0.20 (all 12) |
| team EPA a dropback | -0.010 to +0.013 (0 of 12) | +0.003 to +0.024 (7 of 12) |
| Football IQ +15: points a game | -0.46 to +0.74 (1 of 3) | +0.31 to +0.45 (0 of 3) |
| sacks, points of dropbacks | -0.81 to -0.41 (all 3) | -0.60 to -0.59 (all 3) |
| pressure, points of dropbacks | -2.0 to -1.9 (all 3) | -1.6 to -1.6 (all 3) |
| interceptions, points of throws | -0.06 to -0.01 (0 of 3) | -0.16 to +0.04 (1 of 3) |
| air yards a throw | -0.21 to -0.09 (all 3) | -0.17 to -0.07 (2 of 3) |

Why: on main a better reader saw every window tighter than it was, so he threw short and held the ball. Now he sees the breaks and the lanes as they are, so he keeps his depth, gets the ball out sooner and takes fewer sacks (all 12 arms). His team scores more on 11 of the 12 (+0.35 a game on average, main -0.05), and the 4 past the noise are all gains. His picks barely move (-0.03 points of throws on average; the 1 past the noise is fewer), where main's fell 0.14 by throwing short. Most of the throws a passer has picked are ones he saw open (`GAPS.md`, "Picks come from the wrong throws"), so seeing the field better can't cut them; that part of item 5 is lane SF5's, where picks and breakups come from.

Football IQ stays the pre-snap and protection read: its +15 cuts sacks and pressure about as much as on main. Its points come out +0.33, +0.31 and +0.45 a game on FBS 151, FBS 171 and NFL 161 (main +0.74, +0.30 and -0.46), the lane's none past the noise and main's first one past it: lower than main on FBS 151, the same on FBS 171 and higher at the NFL, where main's own arm lost points (inside the noise). Over main a7c9bf6 the lane's had come out 0.17 a game under main's on average, and over main dcdde89 they had fallen further (+0.25 to +0.61 a game on main, -0.11 to +0.16 on the lane). Putting main's feed back on that build (each man's overall at his spot, so the typical team feeds its best-rated receiver) brought about half of it back (+0.34, -0.13 and +0.41 a game on the three seeds): a typical team that feeds nobody moves what other arms measure too (`GAPS.md`, "`fit_check`'s typical team feeds nobody").

Item 6, the receivers (the X, Z, slot, first tight end and back in the contexts the audit gives each, on the three seeds):

| | main | after |
|---|---|---|
| Route Running +15: separation against zone, yards | -0.14 to +0.07 (4 of 21) | -0.13 to +0.27 (12 of 21) |
| catch rate against zone, points | -3.7 to -0.2 (16 of 21) | -4.5 to +1.3 (13 of 21) |
| yards a route against zone | +0.01 to +0.34 (20 of 21) | +0.19 to +0.52 (all 21) |
| separation against man, yards | +0.18 to +0.87 (all 21) | +0.33 to +0.95 (all 21) |
| team EPA a dropback | -0.005 to +0.014 (0 of 21) | -0.004 to +0.027 (5 of 21) |
| points a game | -0.26 to +0.42 (0 of 21) | -0.40 to +0.81 (3 of 21) |
| Catching +15: drops a 100 targets | -1.01 to -0.31 (12 of 15) | -1.15 to -0.74 (all 15) |
| catch rate, points | -2.1 to +3.3 (13 of 21) | -1.7 to +4.1 (14 of 21) |
| yards a route | +0.04 to +0.36 (20 of 21) | +0.14 to +0.55 (all 21) |
| points a game | -0.27 to +0.81 (3 of 21) | -0.54 to +0.46 (2 of 21) |
| Contested Catch +15: contested catch rate, points | -0.5 to +4.4 (1 of 9) | +4.3 to +9.7 (all 9) |
| contested share of his targets, points | -0.6 to +1.0 (4 of 9) | -0.1 to +1.3 (5 of 9) |
| yards a route | -0.04 to +0.23 (7 of 9) | +0.10 to +0.38 (all 9) |
| red zone touchdowns a target, points | -3.0 to +1.9 (0 of 9) | -1.8 to +2.9 (0 of 9) |
| Speed +15: air yards a target | +0.82 to +1.89 (all 6) | +0.26 to +0.86 (all 6) |
| targets 20+ yards downfield a season | +2.5 to +9.2 (all 6) | +0.8 to +3.7 (all 6) |
| yards after the catch | +0.37 to +0.87 (all 6) | +0.62 to +0.93 (all 6) |
| separation against man, yards | +0.56 to +0.96 (all 6) | +0.69 to +1.08 (all 6) |
| separation against zone, yards | -0.28 to -0.03 (5 of 6) | -0.10 to +0.01 (2 of 6) |
| catch rate, points | -4.1 to -1.5 (all 6) | -2.4 to -0.7 (4 of 6) |
| 6'4" X: contested share of his targets, points | +0.8 to +1.3 (all 3) | +1.0 to +1.3 (all 3) |
| contested catch rate, points | -2.9 to +0.3 (1 of 3) | -2.3 to -0.5 (0 of 3) |
| red zone touchdowns a target, points | -1.5 to +0.2 (0 of 3) | +0.0 to +0.3 (0 of 3) |
| 5'10" X: contested share, points | -1.1 to -0.3 (2 of 3) | -1.5 to -0.1 (1 of 3) |
| contested catch rate, points | +0.4 to +4.3 (1 of 3) | -0.9 to -0.4 (0 of 3) |

Why, by measure:

- **Route running against zone.** The yards a route against zone are the claim: +0.19 to +0.52 on all 21 arms, against +0.01 to +0.34 on main. In the slot and at tight end, where a zone defender sits close when the ball goes, Route Running +15 now gains 0.06 to 0.27 yards of separation against zone (7 of 9 arms past the noise; main -0.09 to +0.03) and loses less of his catch rate there (-0.3 points on average; main -1.1). Outside, the X and Z gain none (-0.13 to +0.18, -0.01 on average), and their catch rate against zone falls 0.8 to 4.5 points (main 0.7 to 3.7), while their yards a route against zone rise more than on main (+0.27 to +0.46, main +0.17 to +0.34) from more targets. Likely two causes, neither traced: their zone defender is mostly a deep corner more than 6 yards off (`TURN_NEAR`), so the turn rarely reaches him, and Route Running now feeds them (19% of the first looks on the typical team, the caution above), so more of their targets come by the plan, not by an open window (`GAPS.md`, "Outside receivers' route running buys no separation against zone"). Against man it gains as on main (+0.33 to +0.95 yards, main +0.18 to +0.87).
- **Hands.** Catching +15 takes 0.74 to 1.15 drops off 100 targets (all 15 arms; main 0.31 to 1.01), and since the feed reads Catching he draws more targets too (+2.0 to +9.9 a 100 routes, main +0.4 to +5.8). His team's points move -0.54 to +0.46 a game (main -0.27 to +0.81). The receivers' and tight ends' arms score about as on main (+0.12 a game on average, main +0.09; the one past the noise is a gain, the slot in the West Coast on FBS 151, +0.46). The back's arms score a little less (-0.13 a game on average, main +0.10; the one past the noise is the back in the power gap at the NFL, -0.54): on the typical team the tie hands him 19% of the first looks, and a back gains 0.63 to 1.05 yards a route where a receiver gains 1.50 to 1.95.
- **Contested balls.** Contested Catch +15 wins 4.3 to 9.7 more points of his contested balls (all 9 arms past the noise; main -0.5 to +4.4, 1 past the noise), draws a few more of them (-0.1 to +1.3 points of his targets; the 5 past the noise all more) and gains 0.10 to 0.38 yards a route (all 9; main -0.04 to +0.23).
- **Speed** still pays deep and after the catch: Speed +15 adds 0.26 to 0.86 air yards a target, 0.8 to 3.7 targets 20+ yards a season and 0.62 to 0.93 yards after the catch (all 6 arms), and buys separation against man (+0.69 to +1.08) but not against zone (-0.10 to +0.01; real: speed doesn't buy separation, `AFM_RECDIAG`). He draws fewer extra targets than on main (+1.5 to +2.2 a 100 routes, main +4.3 to +5.3): Speed fed him through his spot rating on main, so part of main's deep targets came from the feed's first looks.
- **Height** pays in the targets, not yet in the catch. A 6'4" X draws 1.0 to 1.3 points more of his targets contested (all 3 past the noise) and wins them no more often (-2.3 to -0.5 points, none past the noise; main -2.9 to +0.3), and his red zone touchdowns a target move +0.0 to +0.3 points (none past the noise; main -1.5 to +0.2). His team's points move 0.00 to +0.43 a game (1 of 3 past the noise), about as on main (+0.02 to +0.52, 1 past). A 5'10" X is the mirror: fewer of his targets contested (0.1 to 1.5 points), a catch rate 0.1 to 1.7 points higher, and his contested balls won about as often (-0.9 to -0.4 points, inside the noise). The catch point is lane SF5's (`GAPS.md`, "Height pays in contested targets").

Item 25, who is looked at first:

| | main | after |
|---|---|---|
| a back's Ball Carrier Vision, Speed or Elusiveness +15: targets a 100 routes | +5.1 to +6.3 (all 9) | -0.1 to +0.4 (0 of 9) |
| targets a game | +0.66 to +1.02 (all 9) | +0.01 to +0.14 (6 of 9) |
| a tight end's Run Blocking +15: targets a 100 routes | +0.6 to +1.3 (all 6) | -0.2 to +0.1 (0 of 6) |
| targets a game | +0.19 to +0.36 (all 6) | +0.02 to +0.08 (1 of 6) |
| the first tight end's Catching, Contested Catch or Route Running +15: targets a game | +0.17 to +0.41 (all 9) | +0.34 to +1.15 (all 9) |
| yards a route | +0.04 to +0.14 (8 of 9) | +0.10 to +0.43 (all 9) |
| points a game | -0.32 to +0.31 (0 of 9) | -0.22 to +0.12 (0 of 9) |
| a back's Catching +15: targets a game | +0.05 to +1.29 (all 6) | +0.52 to +2.17 (all 6) |
| the X's Release +15: targets a 100 routes | +2.4 to +2.9 (all 3) | +3.0 to +3.5 (all 3) |
| the X's Ball Tracking +15: targets a 100 routes | +2.2 to +2.5 (all 3) | +2.4 to +3.3 (all 3) |
| the X's Speed +15: targets a 100 routes | +4.3 to +5.3 (all 6) | +1.5 to +2.2 (all 6) |

Why: the feed reads a man as a receiver now, so a back's running and a tight end's blocking no longer feed him (targets a route inside the noise on all 15 arms). A better runner or blocker draws at most 0.14 more targets a game, because he plays more snaps (0.4 to 2.5 points more of them, 13 of the 15 arms past the noise; at FBS a back also carries 0.09 to 0.78 more a game). His receiving feeds him instead: the first tight end's Catching, Contested Catch or Route Running +15 draws 0.34 to 1.15 more targets a game (main 0.17 to 0.41), and a back's Catching 0.52 to 2.17 (main 0.05 to 1.29). Release and Ball Tracking +15 feed the X a little more than on main, and Speed less (above). These are the typical team's tie (the caution above); in a league a point of edge is worth 0.02 of the first looks.

SF2's hand-off, the tight ends (the test league with every team set firmly to 13 or 12, 2,000 NFL games, seed 1; main, then after, and the swap tried on every throw; real 2024 NFL as in lane SF2):

| | main | after | always the best (tried) | real |
|---|---|---|---|---|
| 13 personnel: the first / second / third tight end's share of the tight ends' targets | 32 / 47 / 21% | 40 / 41 / 19% | 60 / 28 / 11% | 47 / 29 / 24% |
| 13: the tight ends' share of the targets | 60% | 59% | 56% | 56% |
| 13: air yards a target, the first / second / third | 9.4 / 7.9 / 6.7 | 9.6 / 7.9 / 7.0 | 9.8 / 7.7 / 6.4 | 7.6 / 6.5 / 4.5 |
| 12 personnel: the second tight end's share of the tight ends' targets | 52% | 48% | 36% | 43% |
| 12: air yards a target, the first / second | 10.0 / 7.8 | 10.4 / 7.8 | 10.9 / 6.9 | 7.0 / 6.3 |

The swap reads the best man's edge over the one the depth chart puts in the first place, at the feed's chance. Putting the best receiving tight end there on every throw overshot (the first drew 60%, real 47%); at the feed's chance the staff leans on its best man as the passer's first look does, without always going to him. The first tight end still draws less than real and the second more: the second stands in for the flanker, whom many concepts read before the first tight end, and runs the short job the quarterback finds most often (SF2's read order; `GAPS.md`, "In 13 personnel the first tight end still draws less than real").

The receivers across a league (`match_check` with `AFM_RECDIAG=1`: the NFL test rosters, the mean of seeds 11, 12 and 13 at 4,000 games each, and world seed 1's NFL clubs, the mean of game seeds 1-4 at 4,000 games each; men with 40 or more targets, 12 or more contested balls for the contested rate, each man's binomial noise taken out; main, then after; real NFL receiver seasons, FTN charting 2022-24 with nflverse):

| | test rosters | world seed 1's clubs | real |
|---|---|---|---|
| drops a target, the spread between men, wide receivers / tight ends / backs (points) | 0.36 / 0.43 / 0.88 > 0.43 / 0.81 / 0.69 | 0.62 / 0.57 / 0.59 > 0.70 / 0.62 / 1.07 | 0.54 / 1.01 / 1.12 |
| the drops' spread Catching alone gives (its slope × its spread) | 0.11 / 0.22 / 0.27 > 0.28 / 0.44 / 0.12 | 0.34 / 0.43 / 0.56 > 0.55 / 0.66 / 0.70 |  |
| drops, % of targets | 2.82 / 2.55 / 4.27 > 2.74 / 2.59 / 4.37 | 3.05 / 2.92 / 4.72 > 3.10 / 2.99 / 4.78 | 3.45 / 3.69 / 4.87 |
| catch rate, the spread between men (points) | 4.9 / 4.3 / 3.4 > 5.4 / 4.4 / 3.1 | 5.7 / 5.2 / 3.1 > 6.5 / 5.1 / 3.7 | 5.7 / 3.3 / 3.6 |
| contested catch rate, the spread between men, wide receivers / tight ends (points) | 3.8 / 1.5 > 6.3 / 6.1 | 5.3 / 1.9 > 9.8 / 7.9 | 8.9 / 11.3 |
| an inch of a wide receiver's height: his contested catch rate (points) | +0.32 > +0.36 | +0.32 > +0.58 | +0.72 |
| an inch: his share of contested targets (points) | +0.62 > +0.52 | +0.62 > +0.57 | +1.07 |
| a wide receiver's 0.1 s slower forty: air yards a target | -0.63 > -0.62 | -0.92 > -0.79 | -0.79 |
| the same: targets 20+ yards, points of his targets | -0.72 > -0.63 | -2.35 > -2.06 | -2.85 |
| a wide receiver's separation at the catch, the spread between men (yards) | 0.48 > 0.47 | 0.45 > 0.46 | 0.42 |

The hands are sized on the world: its men are drawn as the game draws them, and its receivers spread 9 to 10 points of Catching between them at each position (the test rosters 6.7 to 8.1). There drops a target now spread 0.70, 0.62 and 1.07 points between wide receivers, tight ends and backs (main 0.62, 0.57 and 0.59), against real spreads of 0.54, 1.01 and 1.12, and Catching alone gives 0.55, 0.66 and 0.70 of it (main 0.34, 0.43 and 0.56). The backs come near real. The tight ends' spread barely moves, but it is the noisiest (0.19 to 1.37 over the four game seeds, main's 0 to 0.82, where 0 means the binomial noise alone was larger than the spread), and Catching alone now gives more of it. The wide receivers' spread was past real on main already, with little of it from their hands, and runs further past it: a miss counts as a drop only with nobody within a yard, so a more open man has more balls he can drop (`GAPS.md`, "Wide receivers' drops spread wider than real in the world"). One game seed's spread is noisy (the wide receivers' 0.54 to 0.87 over the four, main's 0.48 to 0.74; over main a7c9bf6 the lane's four gave 0.56 to 0.98), so the table reads their mean. The contested catch rate's spread between wide receivers comes to about real (9.8, real 8.9; main 5.3). Both builds' spread rose about 2 points when lanes EG3 and EG4 merged (over main a7c9bf6 main's was 3.2 and the lane's 8.1), so that rise isn't this lane's; it isn't traced further. Height's slope moves inside its noise (single seeds -0.58 to +1.08 points an inch), and the forty's slope of deep targets eases a little away from real (-2.06 points a 0.1 s on the world's clubs, main -2.35, real -2.85), since Speed no longer feeds a man (`GAPS.md`, "Fast receivers draw too few deep targets").

The league's totals hold (`match_check`; the NFL test rosters on seeds 11, 12 and 13 at 4,000 games each, FBS on seed 11 at 4,000, high school on seed 11 at 2,000, and world seed 1's NFL clubs on game seeds 1-4 at 4,000 each; main, then after, and for the NFL and the world the change's range over the seeds). Every total stays inside its band in `tests/match_engine.rs`.

| | NFL, 3 seeds | FBS | high school | world seed 1's NFL clubs | real NFL |
|---|---|---|---|---|---|
| points a team game | 27.42 > 27.53 (+0.05 to +0.19) | 25.62 > 25.71 | 21.41 > 21.28 | 29.35 > 29.04 (-0.49 to -0.12) | 22.51 |
| yards an attempt | 7.61 > 7.61 (-0.01 to +0.01) | 7.50 > 7.46 | 6.89 > 6.81 | 8.10 > 8.05 (-0.07 to -0.02) | 7.05 |
| completion rate | 65.6 > 65.3 (-0.4 to -0.2) | 60.5 > 60.0 | 57.4 > 56.8 | 67.8 > 68.1 (+0.2 to +0.5) | 64.5 |
| interceptions a team game | 0.819 > 0.848 (+0.017 to +0.041) | 0.668 > 0.690 | 0.333 > 0.350 | 0.675 > 0.666 (-0.021 to -0.002) | 0.756 |
| air yards an attempt | 9.30 > 9.36 (+0.04 to +0.09) | 8.86 > 8.94 | 7.43 > 7.65 | 9.19 > 8.91 (-0.31 to -0.24) |  |
| drops, % of attempts | 3.3 > 3.2 (-0.1 to +0.0) | 3.7 > 3.6 | 4.5 > 4.5 | 3.5 > 3.6 (+0.1 to +0.1) |  |
| broken up, % of attempts | 8.6 > 8.8 (+0.2 to +0.3) | 5.9 > 6.3 | 4.3 > 4.7 | 9.4 > 9.5 (+0.0 to +0.1) |  |
| red zone touchdowns, % of attempts | 28.2 > 27.9 (-0.4 to -0.3) | 27.9 > 27.8 | 27.7 > 27.8 | 29.9 > 29.5 (-0.7 to -0.1) | 19.0 |
| explosive pass rate | 8.7 > 8.7 (+0.0 to +0.1) | 8.9 > 8.9 | 7.6 > 7.4 | 10.1 > 10.0 (-0.1 to -0.1) | 8.8 |
| sack rate | 3.4 > 3.3 (-0.1 to +0.0) | 4.3 > 4.0 | 7.2 > 7.2 | 3.4 > 3.2 (-0.3 to -0.1) | 6.8 |
| targets to the wide receivers | 64.8 > 65.0 (+0.0 to +0.6) | 69.4 > 69.6 | 61.8 > 62.7 | 65.8 > 63.3 (-2.7 to -2.4) | 59.3 |
| targets to the tight ends | 21.0 > 21.0 (-0.1 to +0.1) | 16.1 > 15.8 | 17.9 > 18.1 | 17.5 > 17.1 (-0.5 to -0.3) | 21.9 |
| targets to the backs | 13.5 > 13.2 (-0.5 to -0.2) | 13.4 > 13.3 | 17.3 > 16.1 | 13.5 > 15.4 (+1.9 to +2.1) | 18.1 |

Why: interceptions rise 3% to 5% on the test rosters (NFL 0.819 to 0.848 a team game, real 0.756; FBS 0.668 to 0.690; high school 0.333 to 0.350) and balls broken up 0.2 to 0.4 points of attempts. A passer at or below his level's typical field read keeps the fixed reaction in his window (above), but the throw itself now reads the target: a zone defender breaks sooner on a throw to a poorer route runner (`zone_turn`), and the breakup comes easier against a poorer contested catcher (`contest_edge`). Those windows close faster than he reads, and the test rosters' receivers spread both ways about the typical starter, where the tight windows cost more than the open ones give back. On world seed 1's NFL clubs picks hold (0.675 to 0.666 a team game) and points fall 0.31 a team game toward real (29.35 to 29.04, real 22.51): their backs read as better receivers than the typical starter at their position (`GAPS.md`, "The typical starter isn't the world's"), so the feed sends them 1.9 points more of the targets (15.4%, real 18.1%), and those throws are short (air yards an attempt 9.19 to 8.91). Pass interference (lane EG5's) rises with the breakups and the depth: accepted on defenders 0.506 to 0.569 a team game over the NFL's three seeds on main and 0.520 to 0.578 after (real 0.497; flagged 0.534 to 0.601 and 0.548 to 0.609, real 0.561), 0.433 to 0.459 at FBS and 0.249 to 0.252 in high school, since `pi_contact` finds contact more often on a ball the defender broke up (1.2 against 0.7) and on a deeper throw. EG5's other flags move inside their noise (0.02 a team game or less, as much as the false starts, which this lane can't touch). The engine gaps audit's other counts (`AFM_GAPS=1` on the same runs) hold: points by quarter, injuries, kicks and returns (lane EG3's), fumbles (lane EG2's, by kind and by position) and the half's last snap (lane EG4's: its touchdowns, Hail Marys and laterals) move inside their noise, and scrambles fall a little (1.02 to 1.13 a team game at the NFL on main, 0.92 to 1.07 after; FBS 1.09 to 1.05, high school 0.70 to 0.66), since a better reader throws sooner. One count leans: a few more of the NFL's last snaps of a half end in a fourth-quarter field goal (6.5% of them, main 5.5%, up on all three seeds; FBS 4.4%, main 3.7%) and fewer in a second-quarter one (22.2%, main 23.6%), so about as many end in a field goal in all (28.7%, main 29.1%); not traced.

The coaches' table (`call_values` over main b4c6206, whose run rows lane EG2 rebuilt and whose pass rows lanes EG5, EG3 and EG4 kept; the tool's output on main is the same as over a7c9bf6, cell for cell): the lane moves the tool's pass cells by 0.23 yards a cell (the mean of |change|), with no shift on average (+0.02), and the run rows not at all. The straight pass rows already wait for minor bug 405 (the tool sits 2.4 yards a cell off the committed table on main itself), and the rows the table takes from a new run (the three play-action concepts and the fakes' changes, `tools/call_values/compose.py`) move 0.29 yards a cell with the lane, less than main's own new run moves them off the committed table (1.15, against 0.27 over main 569e61f, so most of it is lane EG5's), so the committed table stands. One cell jumped: spacing against Cover 1 robber was picked 10.1% of the time (2.2% on main), because the tool's fixed team has a first tight end 17.4 points under the typical starter's Catching and 7.8 under his Route Running, and the receiving reads now make him worse (`GAPS.md`, "The call table's fixed teams aren't typical").

Speed (`match_check`, 2,000 games at each level on seeds 1 and 2, main b4c6206 and the lane in turn on an otherwise quiet machine, two rounds with the order swapped; the games' own time): the NFL -0.6% (12.72 s to 12.65 a run; pairs -1.6% to +0.0%), FBS -1.3% (13.43 to 13.25; -3.0% to +1.5%), high school -1.4% (9.07 to 8.95; -5.2% to +1.2%). Over main 0972bef the same runs gave +0.8%, +1.1% and -0.3%, over a7c9bf6 +1.4%, +1.3% and +1.6%, over 569e61f +1.8%, +0.2% and -0.8%, over 36b6367 -0.2%, -1.4% and +1.6%, and over dcdde89 +0.6%, +2.1% and +1.1%: the lane costs at most about 2%. The feed reads six ratings about the typical starter for each man in the reads, a zone defender's break reads the target's route, and a throw that reads a second tight end works out its reads once.

Tried and dropped (`fit_check` on FBS seed 151, the West Coast and Air Raid arms, on the lane's first builds before SF2 merged, unless a line says otherwise):

- **The window as it is for a better reader, with no exception** (each defender's break and each lane as they are): +0.3 to +0.6 points a game, but he threw deeper than the typical starter (+0.4 to +0.5 yards of air a throw) at a lower completion rate (-0.2 to -0.8 points) and his picks didn't fall (-0.06 to +0.04). He stopped respecting the one man who picks a throw, the underneath defender reading his eyes, so the lurking man came back as the one exception.
- **The lurking man within 3 yards of the throw's line** in place of 5: picks +0.02 and +0.15 points of throws (the second past the noise).
- **A better reader seeing where a defender drifts as the ball goes** (his motion carried to the catch): picks up 0.11 points of throws in Air Raid.
- **More trust in tight windows for a better decider** (`DECISIONS_TRUST` at 0.03): alone, the old trade grew (0.9 to 1.0 yards shorter, 0.6 to 0.8 more sacks a 100 dropbacks, -0.3 to -1.1 points a game); on top of the final, picks -0.07 to -0.10 points of throws, but 0.3 yards shorter and no more points (-0.1 to -0.2): the trade item 5 takes out.
- **The read's noise falling past its floor** (the read noise about the typical starter, without the 0.2 floor): the same careful passer as main (picks -0.15 to -0.20, 0.4 to 0.5 yards shorter). The floor is real (`GAPS.md`) but isn't what made him careful.
- **A better decider leaning to the deeper of two open men:** no change past the noise.
- **Route running, other levers against zone:** the zone defender's read lag growing with the route (0.006 to 0.02 s a point), the deep defender's lag on the deep threat, a wider room where he sits down (0.04 a point about the typical starter), and the throw's timing on his route. None gave both separation against zone and his catch rate there; the wider room took his catch rate against zone down 2.5 to 3.0 points, the throw's timing took separation away. `ZONE_TURN` at 0.05 moved less than 0.1 (the slot's separation against zone +0.07 yards against +0.20).
- **The contested edge read with his Strength and Jumping** (0.5 Contested Catch, 0.25 Strength, 0.25 Jumping, at 0.02 to 0.05 a point): on the test rosters the same as the final, but world seed 1's NFL clubs' breakups fell 16% and their completion rate rose 1.3 points, since their receivers carry 23.6 points more Strength than the typical starter (`GAPS.md`).
- **Height:** the high reach read on every ball, not just a ball up high (its floor at 0.5 and at 1, with the edge above and the fight doubled): a 6'4" X's contested catch rate +1.6 and +3.2 points against the typical man, but it reads his jump on a chest-high ball, where nobody jumps; his frame (height and arms) read on lower balls at 0.3 a 10 inches: +1.4, inside the noise; the fight after the ball at four times its spread about the typical starter: +0.2, and it reads his Strength. None is in.
- **The feed reading his forty on a deep route** (a share k of his read, 0.15 to 0.35, from his forty about the typical starter's, on a route that goes 15 yards or more; the lane's build over main dcdde89): a fast X drew 3.6 to 4.4 more targets 20+ yards a season (1.2 without), and his targets ran 1.4 to 1.7 yards deeper (0.3 without) at a catch rate 2.4 to 3.4 points lower (0.9 without), and he scored no more (+0.12 to +0.28 a game, +0.37 without; FBS seed 151). Across the league the slope of deep targets on the forty barely moved (world seed 1's NFL clubs -1.78, -1.84 and -1.90 points a 0.1 s at 0, 0.15 and 0.25; real -2.85).
- **The best receiving tight end in the first place on every throw that reads a second one:** in 13 personnel the first tight end drew 60% of the tight ends' targets (real 47%), and in 12 the second 36% (real 43%; the table above).
- **Hands at 0.0029 a point** (sized on a spread of Catching between real starters of about 6 points): wide receivers' drops spread 1.49 points between men on world seed 1's NFL clubs (real 0.54), tight ends' 1.24 (real 1.01) and backs' 2.18 (real 1.12).

Still off (`GAPS.md`, Engine): picks come from the wrong throws (item 5's fewer picks, lane SF5); height pays in contested targets, not in the catch (item 6, lane SF5); outside receivers' route running buys no separation against zone; fast receivers draw too few deep targets (lane SF10); in 13 personnel the first tight end still draws less than real (lane SF10); wide receivers' drops spread wider than real in the world; the typical starter isn't the world's; `fit_check`'s typical team feeds nobody; and the call table's fixed teams aren't typical. The passer still throws to his second read more than his first, and the read's noise has a floor (both found in this lane, before it).

## Injuries on every collision, strains and the sideline (engine gaps lane EG1, 2026-11-18)

Engine gaps items 1-3 (`docs/design/engine-gaps.md`, Cain's yes 2026-11-17): every collision can hurt both men by its force, men get hurt with nobody touching them, and a hurt man goes to the sideline and comes back after a few snaps, a series or not at all, with the concussion rules of his level and era. The targets: each position's share of the injuries that cost a week or more near real (nflverse game-status reports 2012-2025: offensive linemen 17.7%, backs 7.4%), the total where main has it (1.081 a team game in the NFL; real about 1.10), the body parts kept at nflverse's, and about a quarter of injuries with nobody touching him (the mix's own non-contact shares).

What was wrong on main (`AFM_GAPS=1 match_check`, NFL and FBS 2,000 games, high school 1,000, the default seeds):

- **Only the tackle and the sack hurt anyone**: the man taken down, his tacklers and the sacked quarterback. Backs took 35.3% of the NFL's week-plus injuries (real 7.4%) and offensive linemen 0.1% (real 17.7%). The hit at the catch point, the hit on a throw, the sacker, a late hitter, the pile and blocks were never checked, nor a tackle that forced a fumble or an arm tackle the runner broke.
- **Nobody got hurt with nobody touching him**: hamstrings, groins and calves came only from hits, and there was no torn Achilles.
- **A hurt man played on or was out for the game**, and the world dropped every injury a man finished the game on. Concussions had one rule at every level and era.

What changed (every size proposed, not confirmed; how it works, with every size, in `docs/reference/how-it-works/injuries.md`, "In games"):

- **Every collision checks both men** (`game/sim.rs`, `injury_check`, each with a `Cause`): the tackle (before the fumble roll), an arm tackle the runner breaks at 0.6 of the force, the sack and the sacker, the hit as he throws and a late hit on a slide (flagged or not), the hit at the catch point that knocks the ball loose, the pile (every man within 1.5 yards of a man going down, either side, by the weight going down), a block as it starts and a pancake. Each kind has its share of a hit's chance (`CARRIER_SHARE` 0.18, `TACKLER_SHARE` 0.26 and the rest).
- **The block's grind** (`Agent::grind`, `Sim::wear`): each man's seconds in blocks and the weight on him, rolled at the play's end. Without it the line stayed near half its real share.
- **Strains and plants with nobody touching him** (`Agent::sprint`, `plant`, from `Agent::steer`; `Sim::wear`): seconds near top speed, and the speed braked, turned and pushed off with, by his momentum at top speed (big fast men load their legs more), tired legs (1 + 1.2 × tired) and turf (× 1.45, now on these only: contact injuries are about even on turf, Mack et al. 2019). The mix is split by each kind's real non-contact part (`non_contact_share`: hamstrings 95%, groins and calves 85%, ACLs 70%), with a torn Achilles as its own kind.
- **Each collision leans the kind** (`Cause::lean`): piles knees and ankles, blocks hands, shoulders and backs, tacklers heads, necks and shoulders, read against the average collision (`lean_norm` on `CAUSE_SHARES`), so the body parts stay at nflverse's.
- **The sideline** (`game/flow.rs`, `apply_injuries`, `sideline_returns`): he plays on hurt as before, or goes off and comes back after a few plays to a series or two by how bad it is and his toughness, or is done; a torn ACL, a torn Achilles or a broken bone never comes back. Back in, he plays hampered.
- **Concussions by level and era** (`game/rules.rs`, `Concussion::for_year`): out for the day from the NFL's 2009 rule and college's and high school's 2010; before them about half went back in and their time out was shorter (Pellman et al. 2005, Casson et al. 2010). Men pulled for a check and cleared come back after about 13 plays (high school sits them); the NFL's count is sized to 2025's 538 in-game evaluations for 168 game concussions.
- **The world** keeps every game injury after the game, one he finished the game on too (`world/pro/games.rs`, `record`, `record_preseason`; `world/pro/other.rs`; `training/seat.rs`, `game_injuries`), and a torn Achilles is always a major injury that heals worse than a torn ACL (`development.rs`, `hurt_class`, `major_heal`).
- **Tools**: `AFM_GAPS=1 match_check` prints each position's week-plus share against nflverse, a position by cause grid, injuries by cause, the body parts against nflverse, the sideline, and concussions and checks (`injury_counts`); the world log's injury rows keep `back` and `cause` (`world/wlog/games.rs`); the World Reader shows "back in after N plays"; game day's halftime line says when a man came back in.

`AFM_GAPS=1 match_check`, 2,000 NFL games on the default seed, main (fe3e2b3) and after:

| NFL, a team game | main | after | real |
|---|---|---|---|
| injuries costing a week or more | 1.081 | 1.084 | about 1.10 |
| all injuries | 2.050 | 1.994 | – |
| of the week-plus ones: offensive line | 0.1% | 17.6% | 17.7% |
| backs | 35.3% | 8.0% | 7.4% |
| receivers / tight ends | 16.9 / 4.4% | 12.2 / 5.8% | 13.2 / 7.4% |
| quarterbacks | 4.1% | 3.0% | 3.1% |
| interior line / edges | 3.0 / 4.8% | 9.9 / 11.4% | 8.9 / 8.0% |
| linebackers | 11.9% | 12.0% | 10.7% |
| corners / safeties | 9.2 / 9.6% | 11.1 / 8.5% | 13.7 / 9.1% |
| with nobody touching him, of all | 0 | 25.3% | 24.6% (the mix's shares) |
| knee / ankle / hamstring, of the week-plus | 16.1 / 13.8 / 13.6% | 17.8 / 13.9 / 13.1% | 17.2 / 14.3 / 12.9% |
| concussion / shoulder | 10.6 / 6.0% | 10.9 / 5.6% | 11.1 / 5.6% |
| of all injuries: played on / back in / out for the game | 33.4 / 0 / 66.6% | 33.8 / 11.7 / 54.5% | – |
| men back in the same game | 0 | 0.233, after 12.3 plays | – |
| concussions a game (caught) | 0.446 (92.7%) | 0.437 (92.0%) | 0.45 in 2024, 0.59 in 2025 |
| concussion evaluations a game concussion | 0.93 | 3.23 | 3.2 (2025: 538 for 168) |
| points | 24.73 | 24.84 | 22.5 |

Where the NFL's week-plus injuries come from after, a team game: blocks 0.350 (the grind most of it), plants 0.213, sprints 0.174, tackling 0.147, the man tackled 0.100, piles 0.081, the passer 0.019, the hit at the catch point under 0.001. The line's come from blocks (0.129 of its 0.190), plants (0.035) and sprints (0.015); the backs' from being tackled (0.061 of 0.087); the receivers' from sprints (0.054 of 0.133); the defensive line's from blocks (0.076 of 0.107 inside, 0.056 of 0.123 on the edge).

FBS (2,000 games) and high school (1,000), main and after:

| a team game | FBS main | FBS after | HS main | HS after |
|---|---|---|---|---|
| injuries costing a week or more | 0.956 | 0.957 | 0.558 | 0.588 |
| of them: offensive line / backs | 0.2 / 38.6% | 17.4 / 6.1% | 1.3 / 37.6% | 18.6 / 7.9% |
| with nobody touching him, of all | 0 | 24.0% | 0 | 23.1% |
| men back in the same game | 0 | 0.256 | 0 | 0.157 |
| concussion checks cleared a game | 0 | 0.336 | 0 | 0.075 (all sit the day) |
| points | 23.32 | 23.59 | 18.21 | 18.33 |

On four seeds (the default and 2-4, the same games on both builds) the default seed is the branch's best in the NFL. Week-plus injuries a team game, main (fe3e2b3) and after: NFL 1.091 and 1.061 (2.7% fewer), FBS 0.947 and 0.981 (3.6% more), high school 0.544 and 0.584 (7.3% more). The levels draw together: after, the NFL runs 1.08 times FBS (main 1.15) and FBS 1.68 times high school (main 1.74), where real college games run 2.5 times high school's (Kerr et al. 2018: 32.1 and 12.7 injuries costing a day per 1,000 players a game). On main the levels' order came from the man tackled alone, which falls with lighter, slower men (seed 2: FBS 0.85 of the NFL's week-plus injuries, high school 0.50). After, blocks and piles carry about 40% of them, and piles fall least: on the default seed FBS piles run 1.14 times the NFL's and high school's 1.09 (1.31 a play, as more men reach the ball), against 0.90 and 0.47 for blocks. No share was sized for one level, which would be a fudge (`GAPS.md`).

Re-measured after main took in SF1's play action and items 29 and 30 (main 590101e against the branch merged with it; the same four seeds and games on both builds, the mean of the four): week-plus injuries a team game 1.098 to 1.058 in the NFL, 0.953 to 1.004 at FBS and 0.542 to 0.599 in high school. Of the NFL's, offensive linemen 0.2% to 16.6% (real 17.7%) and backs 35.8% to 7.3% (real 7.4%); 25.5% of all injuries come with nobody touching him. The NFL runs 1.05 times FBS (main 1.15) and FBS 1.68 times high school (main 1.76). Points 25.81 to 25.96 (NFL), 24.44 to 24.52 (FBS) and 18.21 to 18.07 (high school). The games take 4-5% longer: 2,000 NFL games 12.6 s to 13.15 s, 2,000 FBS games 13.25 s to 13.9 s, 1,000 high school games 4.7 s to 4.9 s. Again over SF2 (main dcdde89) and over minor bugs 409-412 (main ad17262), the same seeds and games: week-plus injuries a team game 1.105 to 1.069 and 1.080 to 1.070 in the NFL, 0.954 to 0.998 and 0.957 to 1.007 at FBS, 0.558 to 0.587 and 0.544 to 0.609 in high school. Over ad17262 the NFL's offensive linemen go from 0.1% to 17.0% of its week-plus injuries and its backs from 34.6% to 7.8%, the NFL runs 1.06 times FBS (main 1.13) and FBS 1.65 times high school (main 1.76), points go 26.78 to 26.96 (NFL), 25.08 to 25.07 (FBS) and 18.39 to 18.45 (high school), and the games take 3-6% longer (NFL 13.1 s to 13.5 s, FBS 14.0 s to 14.5 s, high school 4.8 s to 5.1 s). And over EG2's ball security (main 569e61f), the same seeds and games: week-plus injuries a team game 1.103 to 1.079 in the NFL, 0.953 to 0.993 at FBS and 0.562 to 0.610 in high school; the NFL's offensive linemen 0.2% to 16.5% and its backs 34.6% to 7.5%; the NFL 1.09 times FBS (main 1.16) and FBS 1.63 times high school (main 1.70); points 26.74 to 26.97 (NFL), 25.13 to 25.38 (FBS) and 18.60 to 18.62 (high school); the games take 5-7% longer (NFL 12.6 s to 13.25 s, FBS 13.45 s to 14.35 s, high school 4.65 s to 4.95 s). The loose ball, strip sacks and fumbled snaps leave the injuries by cause where they were over ad17262 (all injuries a team game in the NFL: sprints 0.21 against 0.21, plants 0.29 against 0.30, blocks 0.76 against 0.75). And over EG5's rule books and flags (main a7c9bf6), the same seeds and games: week-plus injuries a team game 1.097 to 1.063 in the NFL, 0.963 to 1.008 at FBS and 0.554 to 0.610 in high school; the NFL's offensive linemen 0.2% to 16.8% and its backs 35.6% to 7.5%; the NFL 1.05 times FBS (main 1.14) and FBS 1.65 times high school (main 1.74); points 27.55 to 27.78 (NFL), 26.60 to 26.66 (FBS) and 20.00 to 20.06 (high school); the games take 3-6% longer (NFL 12.35 s to 12.88 s, FBS 13.23 s to 13.63 s, high school 4.53 s to 4.80 s). EG5's fouls leave the injuries by cause where they were over 569e61f (all injuries a team game in the NFL: sprints 0.20 against 0.21, plants 0.30 against 0.29, blocks 0.76 against 0.76). And over EG3's kicking game (main 0972bef), the same seeds and games: week-plus injuries a team game 1.109 to 1.063 in the NFL, 0.957 to 1.005 at FBS and 0.547 to 0.610 in high school; the NFL's offensive linemen 0.2% to 16.5% and its backs 35.4% to 7.4%; the NFL 1.06 times FBS (main 1.16) and FBS 1.65 times high school (main 1.75); points 27.33 to 27.44 (NFL), 26.06 to 25.91 (FBS) and 19.88 to 19.59 (high school: each of the four seeds 0.18 to 0.41 lower; over EG5 the same rise in injuries left two seeds higher and the mean up 0.06, so this is likely the games' own spread, not measured further); the injuries by cause again where they were (sprints 0.21, plants 0.29, blocks 0.75); the games take 3-6% longer (NFL 18.70 s to 19.30 s, FBS 19.85 s to 20.45 s, high school 6.78 s to 7.15 s; the machine ran slower that hour, not EG3: main a7c9bf6's binary took 18.5 s beside main 0972bef's 18.3 s, back to back). EG3's blocked kicks played live go through the same sideline calls, and their play's work is rolled at its end as on a return (`kicking::blocked_live`, `flow::blocked_notes`); the rush on a kick nobody blocks is worked out, not tracked, and hurts nobody (`GAPS.md`). And over EG4's end of halves and SF4's reads and receivers together (main 60baecd), the same seeds and games: week-plus injuries a team game 1.078 to 1.056 in the NFL, 0.934 to 0.983 at FBS and 0.524 to 0.578 in high school; the NFL's offensive linemen 0.3% to 16.5% and its backs 34.7% to 7.2%; the NFL 1.07 times FBS (main 1.15) and FBS 1.70 times high school (main 1.78); points 27.54 to 27.70 (NFL), 25.88 to 25.87 (FBS) and 19.61 to 19.57 (high school); the injuries by cause again where they were (sprints 0.21, plants 0.30, blocks 0.74); the games take 2-8% longer (NFL 20.20 s to 20.93 s, FBS 22.05 s to 22.48 s, high school 7.20 s to 7.80 s, one high school seed 7.1 s to 8.5 s and the other three about 5% on average; the machine ran slower after a restart). EG4's laterals and fakes are tackled and piled as any play and get the same checks, and a man who goes down on his own late (`ClockRun::Down`) ends the play with no tackle; the Hail Mary's jump ball is settled by each man's reach and hands, so the crowd going up for it is not checked (`GAPS.md`). SF4 touches no injury check, and a passer its minor bug 423 keeps from sliding on the last play's laterals is tackled and checked as anyone.

Games missed by position on a small world, seed 271 (new; scale 0.05, three years of history with the log on from 2023 and one season on; the same seed on main fe3e2b3 and after). Counted from each regular-season NFL game's injuries, 2023-2026: every game of his team inside the time he is out (his weeks × 7 days from the day after, the medical staff's work left out), for player-seasons of 4 or more games, as nflverse counts them. The real count takes in practice, illness and every other cause too, so it sits above what game injuries alone should give.

| NFL world, games missed a player-season | main | after | real (every cause) |
|---|---|---|---|
| offensive line | 0.01 | 0.86 | 1.48 |
| backs | 3.09 | 0.79 | 1.32 |
| receivers / tight ends | 1.07 / 0.59 | 0.82 / 0.69 | 1.36 / 1.38 |
| quarterbacks | 0.87 | 0.65 | 1.38 |
| interior line / edges | 0.24 / 0.27 | 0.89 / 0.92 | 0.96 / 1.16 |
| linebackers | 0.76 | 0.86 | 1.22 |
| corners / safeties | 0.81 / 1.01 | 0.98 / 1.13 | 1.50 / 1.21 |
| kickers / punters | 0.08 / 0.03 | 0.10 / 0.06 | 0.56 / 0.25 |
| all | 0.72 | 0.83 | 1.2 |
| injuries that cost a game, a player-season | 0.31 | 0.32 | about 0.42 |
| game injuries costing a week or more, a team game | 0.897 | 0.984 | about 1.10 |

Main's world put the games missed on the backs (3.09 a player-season, 2.3 times real) and almost none on the line. After, every position but the kickers and punters sits at 47-94% of its real count: quarterbacks (47%), tight ends (50%) and the line (58%) farthest under, the interior line and safeties (93%) closest. The world's NFL games run fewer injuries than the test league on both builds (0.984 a team game after, against 1.084). The world's own season rows give 0.37 games missed a player-season on main and 0.39 after: they leave out games on injured reserve, which nflverse's count keeps (minor bug 415).

The world's college and high school games rise more than the test leagues. Week-plus injuries a team game: college 0.963 to 1.103 and high school 0.664 to 0.792, where the FBS test league went 0.956 to 0.957 and the high school one 0.558 to 0.588. Measured on the college games, about 60% of the rise is on grass and 40% the turf's lean:

- **On grass**, main's world ran 5% under the FBS test league (0.910 a team game, all of it the man tackled) and the world after runs 4% over it (0.991). Its piles hurt 0.25 men a team game against the test league's 0.18, on the same 67 plays a team game; every other cause is within 4%. Why the world's piles run higher is not measured yet (`GAPS.md`).
- **On turf** (60% of the world's college games; `match_check` plays every game on grass), week-plus injuries run 1.19 times grass after, against 1.10 on main: strains and plants, about 36% of them on grass, take the whole 1.45. All injuries run 1.13 times grass after and 1.11 on main, the total the move kept.

Speed: `match_check`'s games take 2-4% longer in the NFL and FBS and 10% longer in high school. Two runs each on an idle machine (4 cores, the same build settings): 2,000 NFL games 13.75 s on main and 14.3 s after, 2,000 FBS games 14.7 s and 15.05 s, 1,000 high school games 5.05 s and 5.55 s; the whole NFL run 16.6 s and 17.1 s.

Tried and dropped:

- **The first sizes** gave 1.56 week-plus injuries a team game in the NFL: plants, summed over every cut of a play, outweighed everything, the man tackled was rolled again in his own pile, and the line still came short. The man himself left his own pile, strains and plants went on his momentum at top speed, and the block's grind came in; then the shares were sized down to main's total.
- **A hit's force on the change of speed or on the lighter man's side**: lighter, slower high school players would take more of it, where real high school rates run below college's, so a hit's force stays both men's momentum.
- **A pile at every pancake**: almost no weight goes down there, so it changed nothing worth its code.
- **Strains on speed alone**: high school legs would strain as often as the NFL's; his momentum at top speed keeps the levels in order.

Still off:

- Edges take 11.4% of the NFL's week-plus injuries (real 8.0%), corners 11.1% (13.7%) and tight ends 5.8% (7.4%). Part may be the real side: nflverse lists many edge rushers as linebackers, and the real share weighs each position's rate by an unsourced estimate of how many men a team plays there (`match_check`). A share for one position would be a fudge, so none was added.
- Knees 17.8% of the week-plus ones (real 17.2%).
- High school week-plus injuries rose 5% on the default seed (0.558 to 0.588), 7% on four and 10% on four over main 590101e, most of it piles, where more men are around the ball (0.088 a team game, against 0.081 in the NFL).
- The levels draw together on four seeds (the NFL 1.08 times FBS after, 1.15 on main; FBS 1.68 times high school, 1.74 on main; over main 590101e 1.05 and 1.68; real college games 2.5 times high school's): piles fall least from level to level.
- In the world, college and high school week-plus injuries rose 15% and 19% (above): turf, and piles that run higher than the test league's.
- The world's NFL season rows read 0.39 games missed a player-season against nflverse's 1.2, as they leave out games on injured reserve (minor bug 415).
- The hit at the catch point almost never hurts anyone (under 0.001 a team game): the engine rarely knocks a ball loose with a hit, and a catch held on to is a tackle.
- The NFL's game concussions are 0.44 a game (real 0.45 in 2024, 0.59 in 2025).
- The sideline's sizes (11.7% of injuries back in, after about 12 plays) have no real count on file to check against.
- Playing on hurt or back in costs nothing past the game, the sideline reads only the injury and his toughness, and its play count runs through halftime (`GAPS.md`).

## The sideline's call reads the staff, the day and the score (the sideline call lane, 2026-12-08)

The target: `GAPS.md`, "The sideline call reads the injury and his toughness only", one of the engine gaps agreed on 2026-12-08. Built and measured over main 6ab127b, before the re-injury lane merged ("A weak part goes again: re-injury", below), which moved injuries a team game by under 0.3% and those of a week or more by 1% to 3%. Every size is proposed, not confirmed.

What was wrong: engine gaps lane EG1 wrote the AI's call on a hurt man as one formula on the injury's true length and his toughness (`flow::apply_injuries`). Every staff read the injury exactly, the NFL's team doctors and a high school coach alike, and nothing about the game entered it: a playoff game, a close game late and a 35-point blowout got the same call, and a starter cleared in a decided game went back in to risk it again. Real sidelines decide in three steps (Creighton et al. 2010): the trainers and doctors read how bad it is as well as their skill and tools let them (no MRI on a sideline), they weigh what going back risks, and the day's stakes and the man's own wish lean the call. The day leans it less than the injury does: 67 team doctors put the injury and its risk above the game's importance and the pressure from coaches and players (Shultz et al. 2013). Then the head coach puts a cleared man back in, or keeps him out of a decided game.

What's built (`game/sideline.rs`, called from `flow::apply_injuries` and `sideline_returns`):

- **The staff reads the injury.** Its read is the truth times a log-normal draw, as likely too long as too short: a spread of 0.25 at the NFL (team doctors, the sideline tent and X-rays at the stadium), 0.3 at FBS, 0.35 at FCS, 0.4 at the small colleges and 0.6 at high school, where about a third of public schools have a full-time athletic trainer and a third none (Pryor et al. 2015). Each point of a team's medical staff over its level's typical department tightens it 6% (`READ_STAFF`). Whether he is cleared, and how long he sits first, read the staff's read, not the truth.
- **Each team's medical staff on game day** (`GameTeam::medical`), in points over its level's typical department, from the world: the head of a program's or club's medical department against the level's typical head (`departments::sideline`), and a high school's trainer work against the typical school's (`departments::hs_sideline`). The test leagues and games off the world have 0, the typical staff.
- **The day's stakes** (`talk::stakes`: the world's read of the game, else the playoffs and the season's push; plus up to 0.4 for a close game late, the moment the play callers already read). Each unit over a plain game's 0.25 adds 1.2 to the log odds of clearing him (`RISK_STAKES`), so a man read at four days goes back about half the time in a plain game and two times in three in a playoff game, and 0.2 to his own wish to play on without leaving the field (`PLAY_ON_STAKES`). Before a level's concussion rule the same lean moves the old half-the-time return.
- **The staff's eye on a man playing hurt.** Each point over the typical department makes a week he will miss count 4% more against his playing on (`EYE_STAFF`): a sharp staff sees the limp and pulls him to be looked at.
- **Concussions caught by the staff.** Each point catches 8% more of the ones the level's protocol misses (`CATCH_STAFF`).
- **The head coach's hold.** A cleared man stays out while the game is decided, on the comeback read garbage time uses (`garbage::comeback_z`): none while the game is in doubt, all once the leader fully plays to end it, and between the level's two marks (`garbage::Habits::ease`). An NFL team up 21 at halftime holds about half its cleared men and up 28 nearly all; the team behind by as much does the same. Each man draws his own bar, so the same men go back in if the game comes alive again. The game's injury list marks him (`Injury::held`) and the halftime report says he was "cleared to go back, held out with the game decided".

In a plain regular-season game with a typical staff and the game in doubt, the call is EG1's on the staff's read: the same chance to play on and the same chance to be cleared at the same read.

How it was measured: `match_check` with `AFM_GAPS=1` on the three test leagues, seed 1, main's call against the new one on one build (a temporary switch, removed before the PR): 2,000 games at the NFL and FBS and 1,000 at high school. Then the NFL in the playoffs (`AFM_PLAYOFF=1`), every NFL team's medical staff 5 points over and 5 under (`AFM_MEDICAL`), and high schools with a full-time athletic trainer (+3.5) and with none (-4). The read-out's line "the sideline's call" is new.

Plain regular-season games, typical staffs (shares of all injuries, then of the men who went off with anything but a torn ligament, a broken bone or a concussion):

| seed 1 | NFL main | NFL built | FBS main | FBS built | HS main | HS built |
|---|---|---|---|---|---|---|
| played on | 0.325 | 0.326 | 0.329 | 0.339 | 0.332 | 0.334 |
| went off and came back | 0.123 | 0.108 | 0.135 | 0.109 | 0.139 | 0.107 |
| cleared, held out with the game decided | 0 | 0.022 | 0 | 0.027 | 0 | 0.034 |
| back in after under 3 days' injury | 0.830 | 0.717 | 0.864 | 0.711 | 0.856 | 0.636 |
| back in after 3 to 6 days' injury | 0.338 | 0.280 | 0.352 | 0.284 | 0.282 | 0.217 |
| back in after a week or more | 0.009 | 0.010 | 0.009 | 0.015 | 0.005 | 0.020 |
| men back in the same game, a team game | 0.241 | 0.215 | 0.244 | 0.197 | 0.155 | 0.119 |
| points a team game | 26.47 | 26.67 | 25.60 | 25.47 | 20.67 | 20.96 |

The staffs clear about as many men as main did (back in or held: NFL 13.0% of injuries against 12.3%, FBS 13.6% against 13.5%, high school 14.1% against 13.9%). The men back in the same game drop because a man cleared in a decided game stays out, most at high school, whose scores are furthest apart. The read cuts both ways: a knock read as worse keeps a man out who main put back, and a week's injury read as a knock puts one back in who main kept out, most where the read is widest (high school 2.0% of them, NFL 1.0%). Points move by the noise of changed games (a standard error of about 0.19 at the NFL and 0.35 at high school).

The day (the NFL test league, typical staffs, 2,000 games, seed 1):

| | plain, main | plain, built | playoffs, main | playoffs, built |
|---|---|---|---|---|
| played on | 0.325 | 0.326 | 0.331 | 0.414 |
| went off and came back | 0.123 | 0.108 | 0.129 | 0.094 |
| cleared, held out | 0 | 0.022 | 0 | 0.016 |
| stayed on or came back | 0.448 | 0.434 | 0.460 | 0.508 |
| a week or more's injury played on | 0.200 | 0.198 | 0.205 | 0.277 |
| of the men who went off, back in after under 3 days | 0.830 | 0.717 | 0.841 | 0.761 |
| 3 to 6 days | 0.338 | 0.280 | 0.354 | 0.390 |
| a week or more | 0.009 | 0.010 | 0.008 | 0.016 |

In a playoff game more men play through it and more of the men who go off come back: half of all injuries stay on the field or return (main 46% in either game, since its call never read the day).

The staff (the same games; a high school's typical staff is the built column above):

| | NFL typical | NFL +5 | NFL -5 | HS full-time trainer (+3.5) | HS typical | HS none (-4) |
|---|---|---|---|---|---|---|
| played on | 0.326 | 0.304 | 0.358 | 0.312 | 0.334 | 0.363 |
| a week or more's injury played on | 0.198 | 0.165 | 0.246 | 0.186 | 0.220 | 0.259 |
| back in after a week or more, of the men who went off | 0.010 | 0.009 | 0.015 | 0.016 | 0.020 | 0.030 |
| concussions nobody caught | 0.092 | 0.057 | 0.130 | 0.280 | 0.395 | 0.543 |

A good staff pulls the hurt men who would play on, reads a bad injury as bad and catches more concussions; a high school with no athletic trainer misses more than half its concussions on this read, where the typical school misses two in five. Main's NFL concussions nobody caught were 0.073 on the same seed: the staff's catch is the protocol's at 0 points, so the gap is the noise of changed games (two standard errors of about 0.009).

What it doesn't fix (in `GAPS.md`, each proposed, not confirmed):

- **The man behind him** (medium): the call weighs a starter the same whether his backup is a big drop or about as good.
- **The head coach's sway** (low): the call never reads the head coach himself, who leans on the doctors more where they work for the club.
- **One read** (low): the staff reads the injury once, when he goes off, where real sidelines read in steps (the field, the tent, X-rays in the locker room).

## Where picks and breakups come from (scheme-fit lane SF5, items 15, 16 and 17, 2026-11-20)

Design: `docs/design/scheme-fit.md`, items 15, 16 and 17, each by the floor: a deep defender can play the ball from depth (30+ yard throws picked 6.7% of the time, safeties 39% of the picks and about 43% behind man, the league's total held), a rusher in a block doesn't pick passes through the lane, and breakups by linebackers and defensive backs come to real (8.2 a 100 throws, picks left out). Built under Cain's proxy on 2026-11-20.

How it was measured: a new read-out in `match_check` (`AFM_PICKS=1`, `pick_diag`) over every targeted throw: by air yards (share, picked, complete, broken up by the line and by the back seven) against the 2024 NFL play-by-play; picks by the interceptor's position (all, behind man coverage, on 30+ yard throws) against FTN charting; the line's picks made in a block; and breakups a 100 throws by position, picks left out. The test rosters at 2,000 games on seeds 1 and 2 at each level, main 60baecd and after, with `AFM_GAPS=1` for pass interference. `fit_check` on NFL seed 161 (2,400 games an arm) and FBS seed 151 (3,000), main and after, on 32 arms: the bases, the passer's Decisions, the corners' and the free safety's coverage, hands and jump, a 6'2" corner, and the X's Contested Catch, Catching and height.

What was wrong on main (NFL test rosters, seeds 1 and 2):

- **Rushers picked passes through the lane.** The lane check let any defender within 1.1 yards of a short ball's path touch it, and a rusher faces the passer, so he counted as a man with his eyes on the throw. The line made 14.3% and 18.1% of the picks (real 4%, plus 5% by 3-4 outside linebackers), 88% and 91% of them while in a block, and broke up 3.2 and 3.3 throws a 100 (real 2.0), on top of the batted balls at the line. At FBS the line made 17% to 19% of the picks, at high school 19% to 22%.
- **A deep defender seldom played the ball.** Only a man facing the passer at the catch read as seeing the ball. A deep defender runs to the ball's spot facing where he runs, so the man nearest a 30+ yard ball on target had it in his eyes 15% of the time, and played it at 0.45 of the pick chance with less of his jump. 30+ yard throws were picked 4.46% and 4.64% of the time (real 6.72%), 20-29 yard throws 5.05% and 4.21% (real 6.06%). Safeties made 25.9% and 26.8% of the picks (real 39%), and 18.3% and 18.0% behind man (real 43%).
- **Breakups nobody was credited with.** A ball the contest at the catch took from the receiver fell incomplete as nobody's. An off-target ball that came to a defender fell incomplete with no play for him. The second man at the ball never got a play when the first didn't end it. And a man got a hand to a ball only inside the reach he catches it in. The back seven broke up 4.89 and 4.20 throws a 100 (real 8.2).

What changed (`game/scrimmage.rs`, `catch_point`; `game/sim.rs`, `Agent::saw_throw`; every size proposed, not confirmed):

- **A rusher reads no lane** (item 16). A man still rushing the passer, one who hasn't read the screen and peeled off for the back, gets his hands to a pass only at the line, as the batter (`batter`), which is near real on its own.
- **The ball in his eyes** (item 15; `ball_in_eyes`, `FIND_BALL`). A defender who saw the ball leave the passer's hand (`throw`, `Sim::sees`) and has had 1.2 s since he broke on it has found it over his shoulder as he runs to its spot. So he plays it as a man facing it: the full pick chance and his full jump. A man who only felt the throw from his receiver's eyes and hands plays the hands. On a short throw the 1.2 s seldom come, so there he plays the hands too.
- **The second man at the ball** (item 15). After the nearest defender, the next nearest gets his own play: the man over the top of a long ball, or the second man of a bracket. Each has his own reach, pick and breakup.
- **A fingertip for a breakup** (item 17; `BREAKUP_REACH`). A man with the ball in his eyes gets a hand to it 0.3 yards past the reach he catches it in. Picks and the hit at the catch still need his catch reach.
- **The contest's share is his breakup** (item 17). What the contest at the catch takes off the catch is now the nearest defender's breakup (6% of them picked, as `PBU_PICK`). It is rolled ahead of the catch, so the catch rate is the same.
- **An off-target ball that comes to him** (item 17). If it comes within his breakup reach and under his high reach, the nearest defender knocks it away with the breakup's chance (`breakup_hands`), with no receiver to fight him for it.
- **The read-out** stays in `match_check` (`AFM_PICKS=1`) for the lanes after this one.

Where picks come from, NFL test rosters (seeds 1 and 2, main > after; the band rates are of the targeted throws in each):

| | main | after | real |
|---|---|---|---|
| picked, % of targeted throws | 2.47, 2.23 | 2.40, 2.17 | 2.3 |
| behind the line | 0.92, 0.88 | 0.57, 0.57 | 0.80 |
| 0-9 air yards | 1.91, 1.74 | 1.49, 1.29 | 1.22 |
| 10-19 | 3.80, 3.39 | 4.20, 3.77 | 3.39 |
| 20-29 | 5.05, 4.21 | 6.58, 5.89 | 6.06 |
| 30+ | 4.46, 4.64 | 5.32, 5.62 | 6.72 |
| the line's share of the picks | 14.3, 18.1 | 3.4, 4.6 | 4 (plus 5 by 3-4 outside linebackers) |
| of the line's picks, made in a block | 88, 91 | 79, 85 | |
| the safeties' share | 25.9, 26.8 | 30.5, 32.9 | 39 |
| behind man | 18.3, 18.0 | 26.5, 27.7 | 43 |
| on 30+ yard throws | 51.9, 56.0 | 54.7, 61.6 | 56-61 |
| breakups a 100 throws, the back seven | 4.89, 4.20 | 7.33, 6.39 | 8.2 |
| the line | 3.20, 3.30 | 1.72, 1.85 | 2.0 |

Breakups by air yards after (the line and the back seven, a 100 throws in each; real 2024): behind the line 4.14 and 3.70 (7.38), 0-9 7.65 and 6.79 (8.21), 10-19 13.30 and 12.41 (13.60), 20-29 15.75 and 15.07 (15.91), 30+ 12.98 and 12.22 (18.84).

FBS (seeds 1 and 2): picked 2.05% and 1.96% to 2.00% and 1.86% of targeted throws; the line's share 17.3% and 18.5% to 4.5% and 4.4%; the safeties' 25.4% and 29.6% to 33.9% and 35.9% (behind man 21.4% and 25.0% to 29.8% and 32.2%); 30+ yard throws picked 2.76% and 3.32% to 3.97% and 3.74%; breakups a 100 throws by the back seven 3.10 and 2.70 to 5.51 and 4.81, by the line 2.77 and 2.77 to 1.31 and 1.46. High school: picked 1.70% and 1.56% to 1.46% and 1.37%; the line's share 19.4% and 21.9% to 4.3% and 3.4%; the back seven's breakups 1.64 and 1.57 to 4.02 and 3.79, the line's 2.69 and 2.82 to 1.17 and 1.31.

The league (2,000 games on seeds 1 and 2 at each level, the mean, main > after, the range of the change between the seeds):

| | NFL | FBS | high school | real NFL |
|---|---|---|---|---|
| points a team game | 28.11 > 27.77 (-0.42 to -0.28) | 26.00 > 25.77 | 19.85 > 20.19 | 22.51 |
| yards an attempt | 7.72 > 7.70 (-0.02 to -0.01) | 7.74 > 7.81 | 6.99 > 7.10 | 7.05 |
| completion rate | 66.5 > 67.1 (+0.5 to +0.8) | 61.7 > 62.5 | 58.6 > 59.7 | 64.5 |
| interceptions a team game | 0.817 > 0.787 (-0.030 to -0.029) | 0.649 > 0.617 | 0.356 > 0.310 | 0.756 |
| pick sixes a team game | 0.037 > 0.036 | 0.025 > 0.022 | 0.011 > 0.006 | 0.050 |
| broken up, % of attempts | 8.7 > 9.9 (+1.0 to +1.3) | 6.2 > 7.4 | 4.8 > 5.8 | |
| third down conversion | 45.7 > 46.1 (+0.3 to +0.4) | 42.3 > 42.6 | 40.5 > 40.8 | 39.8 |
| pass interference accepted a team game | 0.557 > 0.585 (+0.016 to +0.041) | 0.498 > 0.503 | 0.296 > 0.302 | 0.497 |
| explosive pass rate | 8.8 > 8.6 | 9.2 > 9.2 | 7.5 > 7.6 | 8.8 |
| red zone touchdowns, % of attempts | 28.6 > 28.3 | 29.0 > 29.1 | 27.4 > 28.0 | 19.0 |
| sack rate | 3.2 > 3.3 | 4.1 > 4.1 | 5.8 > 5.6 | 6.8 |

Why:

- **Picks hold at the NFL** (2.35% to 2.29% of targeted throws over the two seeds, real 2.3%; 0.817 to 0.787 a team game, real 0.756). The line's picks fall from 0.35 and 0.40 points of the throws to 0.08 and 0.10, and the long balls and the second man give most of it back from the throws a defender can play: 20+ yard throws are picked about a quarter more often, throws short of 10 yards a quarter to a third less.
- **Completions rise 0.5 to 0.8 points** (66.5% to 67.1% at the NFL, real 64.5%). The rushers' touches in the lane took about 2% of the throws, and the new breakups win back more than half of what that gives the offense. The rest is the short game's own: throws short of 10 yards are still completed 3 to 4 points above real (still off, below).
- **FBS and high school picks fall** (FBS 0.649 to 0.617 a team game, real about 0.80; high school 0.356 to 0.310). The line made more of their picks than the NFL's (17% to 22%), and they throw fewer long balls. FBS was short of real before (still off, below).
- **Pass interference rises 3% to 9%** (NFL 0.557 to 0.585 accepted a team game over main 60baecd, +3% to +7% by seed; 0.559 to 0.596 over c0beb23; real 0.497). Each breakup at the catch checks the contact for interference (`pi_contact`, at 1.2 times the rate), and the fingertip and the second man add breakups there. A target it is at real: the real rates by air yards on the engine's own targets give 0.62 a team game, and the lane draws 94% to 98% of that (main 90%), 16-20 yard throws above real (0.035 a target against 0.027) and 21 yards and more below. The total is above real because the test rosters throw more passes past the line (35 attempts a team game against 33.3, 14% of targets behind the line against 18%), so the breakup's share of interference stays (still off, below).
- **Points fall 0.3 to 0.4 a team game at the NFL** and 0.2 at FBS, toward real, and rise 0.3 at high school, where picks fall most.

`fit_check` (NFL seed 161, 2,400 games an arm, main 60baecd and after, the typical team's 12 contexts; "past the noise" is |z| of 1.96 or more, marked *):

| item | measure | main | after | real |
|---|---|---|---|---|
| 15 | 30+ yard throws picked, against team 0 | 4.0 to 5.6 | 4.9 to 7.4 (11 of the 12 at 6.2 or more) | 6.7% |
| 14 | the safeties' share of team 0's picks | 21.4 to 25.1 | 25.2 to 30.3 | 39% |
| 14 | behind man | 9.5 to 19.0 | 14.5 to 25.3 | 43% |
| 16 | the linemen's share | 13.2 to 16.8 | 2.9 to 4.6 | 4% (plus 5% by 3-4 outside linebackers) |
| 16 | of theirs, made while in a block | 86.6 to 91.5 | 73.6 to 87.8 | |
| 17 | breakups by linebackers and backs, a 100 targeted throws | 4.9 to 5.5 | 7.7 to 8.8 | 8.2 |

What a man's ratings are worth (the change a season against the typical arm, main > after):

- **A free safety's Zone Coverage +15** picks +0.81*, +0.57* and +0.85* > +1.21*, +0.87* and +1.01* more (Cover 2, man pressure, West Coast) and breaks up +1.73*, +1.75* and +2.20* > +3.53*, +2.54* and +3.27* more. His Jumping +15 picks +0.27* > +0.33*, his Catching +15 +0.25* > +0.23*. The typical free safety picks 1.48 > 1.93 a season and breaks up 2.7 > 5.1 (West Coast).
- **A corner's Man Coverage +15** in man pressure picks +0.33* and +0.26 > +0.55* and +0.67* (the first and second corner) and takes 1.9* and 3.0* > 2.3* and 4.4* points off the catch rate on him. His Catching +15 picks +0.24* > +0.37*; his Jumping +15 +0.34* > +0.13. The typical corner picks 2.15 > 2.58 a season and breaks up 4.9 > 7.8 (West Coast).
- **A passer's Decisions +15** changes his picks by -0.01, +0.03, -0.12 and +0.06 > -0.10, -0.07, +0.00 and -0.18* points of throws in the four schemes: with the rushers' picks in the lane gone, more of his picks come from where he throws.
- **A receiver's Contested Catch +15** wins +7.6* and +7.7* > +11.5* and +10.7* points of his contested balls (Air Raid, West Coast): there are more breakups for his skill to beat. A 6'4" X wins them -0.5 > +0.3 points more often (neither past the noise), so height at the catch (item 6) stays open.

At FBS (seed 151, 3,000 games an arm): 30+ yard throws picked 3.1% to 4.3% > 4.0% to 5.8%, the safeties' share of the picks 21.7% to 24.5% > 26.6% to 30.2% (behind man 10.7% to 19.8% > 15.7% to 22.4%), the line's 15.3% to 18.2% > 3.3% to 4.9%, and breakups by linebackers and backs 2.8 to 3.3 > 5.3 to 5.9 a 100 throws. A free safety's Zone Coverage +15 picks +0.40*, +0.30* and +0.51* > +0.52*, +0.44* and +0.61* more and breaks up +0.94*, +0.80* and +1.05* > +2.13*, +1.64* and +2.01* more; a passer's Decisions +15 changes his picks by -0.05 points of throws on average, as on main.

Measured again over main c0beb23 (engine gaps lane EG1, injuries on every collision), the same seeds and games, with the same picture (main > the lane, seeds 1 and 2). At the NFL the league's picks 2.43% and 2.28% > 2.43% and 2.18% of targeted throws, 30+ yard throws picked 4.33% and 5.11% > 5.77% and 5.50%, the line's share of the picks 15.4% and 15.1% > 3.6% and 4.5%, the safeties' 25.2% and 27.5% > 31.6% and 32.7% (behind man 20.1% and 22.3% > 24.3% and 27.7%), the back seven's breakups 4.91 and 4.24 > 7.41 and 6.33 a 100 throws, completions 65.9% and 67.1% > 66.6% and 67.9%, pass interference 0.558 and 0.560 > 0.609 and 0.583 accepted a team game. At FBS interceptions 0.672 and 0.633 > 0.623 and 0.574 a team game, the line's share of them 17.4% and 17.3% > 3.6% and 4.1%, the back seven's breakups 3.03 and 2.62 > 5.56 and 4.79, pass interference 0.477 and 0.425 > 0.502 and 0.478. In high school interceptions 0.350 and 0.370 > 0.306 and 0.337, the line's share 20.3% and 23.3% > 3.7% and 3.3%, the back seven's breakups 1.62 and 1.54 > 3.94 and 3.81, pass interference 0.258 and 0.279 > 0.265 and 0.307. The games' time with the read-outs on moved -5% to +3% by level, inside the noise.

Speed (`match_check`, 2,000 games at each level on seeds 1 and 2, main 60baecd and the lane in turn on an otherwise quiet machine, two rounds with the order swapped; the games' own time): the NFL -2.0% (16.52 s to 16.20 a run; pairs -5.7% to +1.2%), FBS -1.3% (17.12 to 16.90; -8.3% to +7.8%), high school -2.1% (11.70 to 11.45; -13.8% to +6.2%), inside a pair's noise.

Tried and dropped (`match_check nfl 2000 1`, the lane's earlier builds):

- **A defender driving to the ball's spot** to arrive with it at full speed, where he now eases in near it (`go_to`): picks 3.06% of targeted throws (main 2.47%) and 10-19 yard throws completed 49.7% (real 54.5%).
- **Finding the ball in 0.8 s:** 10-19 yard throws picked 4.57% (real 3.39%), the league's picks 2.55%. In 1.5 s: 20-29 yard throws picked 5.13% (real 6.06%).
- **A pick for a defender level with the receiver on a long ball** (in the air 1.2 s or more and 20 yards or more: a share of the chance from 0.15 yards closer to the ball than him down to 0.15 or 0.35 yards farther): the league's picks 2.34% to 2.48% and 2.60% (at 0.3 and 0.5 yards), the 10-19 yard throws' with them, and the safeties' share fell 1.5 points: it favors the corner level with his man, not the man from depth.
- **A fingertip for every defender,** not only the one with the ball in his eyes: breakups by the back seven 7.65 a 100 on seed 1 at 0.3 yards, 7.1 and 8.0 at 0.5 and 0.8, with 10-19 yard throws completed 51.4%, 50.7% and 49.8% (real 54.5%).
- **The breakup's base at 0.50** (from 0.39): the back seven 6.22 a 100, and it moves every breakup, not the missing ones.

Also fixed: the fake field goal (lane EG4) seated its wall's guards and tackles by the depth chart, so a center you named by hand played right guard on it. It now seats them where your order names them, as on any snap (`fake_fg_play`, `pick_line`), the long snapper at center. The lane's new game stream drew one in the line-order test (`tests::line_order`). That test's share of snaps with the five named linemen on together now leaves out the snaps a named man is off hurt: since lane EG1 it swung with how many of them got hurt in its 24 games (on the lane's stream the NFL's five were on together on 76% of snaps with those snaps and 97% without, against the test's 80%), while the order's own check (a named man only ever at his spot) still reads every snap.

Still off (`GAPS.md`, Engine): long balls are off target too often (58% of 30+ yard throws; their completions 20% to 23%, real 28.9%, and their breakups 12 to 13 a 100, real 18.8), so they are picked 5.3% to 5.8% (real 6.7%); the safeties' share of picks (31% to 33%, real 39%; behind man 27% to 28%, real 43%) needs the free safety at the ball, scheme-fit items 12-14 (lane SF6); throws behind the line are broken up half as often as real (3.6 to 4.1 a 100, real 7.4) and short throws completed 3 to 4 points above real; pass interference at the NFL above real from the throws past the line (at real a target); FBS picks short of real; picks still come from throws the passer saw open (on the lane's last measured build 18% to 20% of them came from throws seen open by 2 yards or more, main 25% and 29%).

## The throw's miss and the defenders' play on it (the throw's miss lane, 2026-12-08)

Cain agreed on 2026-12-08 to one lane for the throw's error spread and the defender's play on it (gaps topic B, items 4 and 5), with man coverage's completion read again after it. Three entries in `GAPS.md` shared a cause: long balls off target too often, picks from the wrong throws, and man coverage completed too often.

The cause, in two parts. The miss along the line grew with the cube of the depth: `aim_sd` grew with the square of the yards downfield (0.0007 a yard squared) and the depth judge in `throw` multiplied it again from 12 yards downfield at 0.035 a yard without end, sized (minor bug 135) on the book's air yards, which are where the ball came down, so an overthrow meant for 15 yards counted as a 20+ yard throw. A ball off target then gave its defenders almost no play: only the nearest man, a flat 0.18 × hands / 70 pick inside 0.8 of his jump's reach whether he had reacted or seen it.

Real targets: nflverse play-by-play with FTN charting, NFL 2022-24 regular seasons, targeted throws without spikes, throwaways and two-point tries (51,424), banded by nflverse's air yards (where the target was when he caught it or didn't). The engine's are read the same way from the receiver's spot at the ball's arrival.

What changed (`game/scrimmage.rs`; sizes proposed, not confirmed):
- `aim_sd` grows with the throw's length only.
- `deep_judge`: the miss along the line grows from `DEEP_FROM` 20 yards downfield (13 to 15 air yards from a dropback) at `DEEP_JUDGE` 0.35 a yard, easing by `DEEP_EASE` 0.2: 1.9 times the miss across 5 yards on, 2.2 at 10, 2.5 at 25. Real catchable balls fall the same way, steeply through 15-25 air yards and little past 30 (FTN: 70% at 10-14, 66% at 15-19, 55% at 20-24, 46% at 25-29, 44% at 30-34, 40% from 40).
- The deep arm term reads his Arm Strength against the typical NFL starter's (86.8) at every level, since a ball's flight is the same physics wherever it is thrown: 1% of the miss along the line a point, from 20 yards of flight to fully at 30 (it was 1.1 × the gap to a 75, past 25 yards). Read against his own level's typical starter (the FBS one's 62.3, high school's 38.7) the college game lost its real gap to the pros: the FBS test league completed 2.2 points fewer passes than the NFL's and gained 0.54 yards an attempt more (real 3.9 fewer and 0.24 more); read against the pro's, 3.5 and 0.20.
- A ball off target: the nearest defender and the next nearest each get a play once they have reacted, as at the catch point without the receiver's fight: a pick with `FREE_PICK` 0.3 × closeness × hands (0.45 of it without the ball in his eyes), or a breakup within his breakup reach. FTN has 87% of picks and 70% of breakups on balls it calls uncatchable.
- In front at the catch point the pick reads the square of his closeness (`FRONT_PICK` 0.4 × closeness², it was 0.27 × closeness), so a ball at his chest is picked about half the time and one at the end of his reach seldom; a breakup that sticks `PBU_PICK` 0.03 (0.06), a ball off the receiver's hands `TIP_PICK` 0.035 (0.065).
- The expected-completion model behind CPOE (`game::stats::XCOMP`; the old weights read CPOE +2.6 to +4.5) and the after-the-catch model behind YACOE (`world::tally::expect::XYAC`; 0.03 to 0.15 yards a catch over) are refitted, the expected rush model with them (it had drifted with the run lanes since EG7). The match engine test's FBS yards an attempt edge is 8.8 (8.6) and its NFL third-down edge 49% (47%; its 160 games on seed 3 convert 47.0%, real 39.8%), both in `GAPS.md`, "NFL and FBS passing run over real".

By depth on the NFL test league (2,000 games, seed 1; complete, picked, broken up and untouched a 100 targets, real in brackets):

| Air yards | Before | After | Real |
|---|---|---|---|
| 0-9 | 74.3, 1.81, 9.7, 10.5 | 75.8, 1.47, 10.0, 9.0 | 74.2, 1.4, 8.5, 11.8 |
| 10-19 | 52.5, 3.81, 14.2, 27.5 | 57.5, 3.37, 15.4, 21.4 | 58.1, 3.8, 12.6, 21.9 |
| 20-29 | 37.9, 6.22, 18.1, 36.3 | 44.1, 6.39, 18.8, 29.1 | 41.0, 6.1, 15.1, 35.2 |
| 30+ | 22.1, 5.38, 14.7, 57.1 | 31.7, 5.84, 17.6, 43.5 | 30.4, 7.1, 16.1, 43.3 |

30+ yard throws that miss their man's reach or the field went from 57% to 39%. Picks fell from 2.60% of targets to 2.34% (real 2.34%), and the throws on which one defender had a 30% chance or more of the pick went from 0.3% of throws and 7% of the picks to 1.5% and 27% (FTN's interception-worthy throws: 4.3% of throws, 48% of them picked, 88% of the picks). By the passer's own read they barely moved: throws he saw open by 2 yards or more were picked 1.33% of the time (1.65%) and gave 28% of the picks (31%).

The league (2,000 games a run; real NFL 22.51 points, 0.756 picks; FBS 26.97 and 0.804):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | HS seed 1 |
|---|---|---|---|---|
| points a team game | 26.47 to 28.85 | 27.80 to 30.23 | 25.60 to 27.64 | 20.79 to 22.32 |
| completion | 0.658 to 0.688 | 0.675 to 0.701 | 0.618 to 0.653 | 0.584 to 0.622 |
| yards an attempt | 7.56 to 8.16 | 7.91 to 8.50 | 7.66 to 8.36 | 7.23 to 7.93 |
| picks a team game | 0.881 to 0.814 | 0.792 to 0.745 | 0.670 to 0.668 | 0.351 to 0.371 |
| 30+ yard throws complete, the book's air yards | 21.2% to 30.3% | 23.2% to (not read) | 15.4% to 24.6% | 16.7% to 21.8% |

On nflverse's air yards (where the target was) the NFL test league's 30+ yard throws went from 22.1% to 31.7% complete on seed 1 and 24.3% to 35.4% on seed 2 (real 30.4%). There is no real college or high school count by depth; the real FBS game completes 3.9 points fewer passes than the NFL's and gains 0.24 yards an attempt more (cfbfastR and nflverse, 2021-25), and the test leagues now sit 3.5 fewer and 0.20 more (2.2 and 0.54 with the arm read against each level's own starter, 4.0 and 0.10 before the lane).

The deep game is at real by depth, so the passing game's other excesses show more: the test league's throws are deeper than real (behind the line 13% of targets, real 18%; 6-10 air yards 21%, real 16%; 30+ 5.3%, real 4.5%), its passers throw the ball away a sixth as often as real and are sacked a quarter less (`GAPS.md`, "Few passers get out of the pocket"), and breakups run high at 10-29 yards. NFL scoring was already 4 to 5 points over real and is now 6 to 8; FBS scoring went from 1.4 under real to 0.7 over (`GAPS.md`, "NFL and FBS passing run over real"). Man coverage outside the 20 is completed 72.4% and 73.9% on seeds 1 and 2 (69.2% and 71.4% before; real 61.9%) and zone 69.2% and 70.5% (65.9%, 67.4%; real 72.9%): the deep miss lifted both, and man coverage itself still gives up too much (`GAPS.md`).

The tape (developer's loop lane DL11): a back in protection showed Play Recognition on every blitz, where the engine reads it only when a blitzer comes near enough to pick up (`picks_up`); on 16 high school games it read it on 49% of them, under the test's half. The tape now reads where the engine did (`Notes::eyes_on_blitz`, `PlayRecord::eyes_on_blitz`, filmed plays only). With the arm read against the pro's, FBS's edge rushers showed their Anchor on 38% of their snaps and the engine read it on 49% of those: the tape guessed a double team from two blockers within 1.6 yards in the frames, where the engine reads his anchor only when his block has a helper. The tape reads the engine's double team (`Notes::doubled`, `PlayRecord::doubled`, filmed plays only; the same record as the muffed punt lane's, which met the same row). Merged with the kickoff fair catch lane, FBS's tight ends in protection showed their Flexibility on every snap and the engine read it on 50% of those: the tape showed a pass blocker's bend against the arc and anchor against the bull rush on every snap, where the engine reads them only when a rusher's move is weighed against his block (`block_base`): every move when a rusher takes him on (`Sim::pick_move`), the move in play when he helps. A tight end kept in chips, helps or has nobody on about half his snaps, and his own recorded blocks (`PlayRecord::blocks`, a block that ends in a shed or at the whistle) miss his chips. The tape reads the engine's own record of it (`Notes::weighed`, `PlayRecord::weighed`, filmed plays only), so every pass blocker's bend and anchor now show on exactly the snaps the engine reads them, at every level. None of it changes a game.

## The ballhawk safety (scheme-fit lane SF6, items 4, 12, 13 and 14, 2026-11-20)

Design: `docs/design/scheme-fit.md`, items 4 and 12-14. Eye Manipulation moves the safety off the throw, in a duel with his read of the routes (Play Recognition, and Football IQ with item 12) and of the passer's commit (Anticipation), the eyes-on-the-QB flaw biting more (item 4). A free safety's Football IQ reads the concept (item 12); his Anticipation reads the passer, so he breaks when the passer commits, before the ball is out, and breaking early on a fake burns him (item 13); his Ball Tracking reads the ball from depth (item 14, with the fix list's "Ball tracking for corners and safeties"). Zone Coverage and Play Recognition keep their jobs. Real (2024 NFL, FTN charting): safeties make 39% of the picks, 43% behind Cover 1. Built under Cain's proxy on 2026-11-20.

How it was measured: `fit_check` on the audit's seeds, main 28c7563 and after: the free safety's arms in the four defenses (Cover 2, West Coast's Cover 3, man pressure, quarters) at the NFL (seed 161, 2,400 games an arm) and FBS (seed 151, 3,000), and the passer's Eye Manipulation +15 (West Coast); `match_check` at each level on seeds 1 and 2 (2,000 games, `AFM_PICKS=1`, which now also splits each band's picks by position).

What was wrong on main:

- **The look-off pulled the safety toward the throw.** For his first 0.6 s on his first read, the passer's look-off pulled a deep man toward where he looked, his first read, which is often the throw. It read Eye Manipulation from 60, so the NFL's typical passer had 0.73 of a full one and college and high school passers next to none, and the pull stopped at 4 yards. Eye Manipulation +15 scored -0.19 points a game at the NFL and +0.14 at FBS (neither past the noise).
- **A deep man's Football IQ, Anticipation and Ball Tracking did nothing.** Football IQ was read for a defender only on busts and in a rusher's move, a deep man's Anticipation only leaned him toward the passer's eyes, and Ball Tracking was never read for a defender. A free safety's +15 in any of them changed his picks by -0.16 to +0.11 a season at the NFL and -0.05 to +0.10 at FBS, none past the noise.
- **Safeties made 31.6% and 32.8% of the picks** on the NFL test rosters (real 39%), 24.3% and 27.7% behind man (real 43%).

What changed (`game/scrimmage.rs`; every size proposed, not confirmed):

- **The look-off moves the deep man off the throw** (item 4; `decoy`, `look_bite`, `LOOK_OFF_TYPICAL`, `LOOK_ACROSS`). While the passer's eyes are off his first read, they go to the read farthest across the field from it, 8 yards or more, and pull a deep man's spot toward that read by 0.3 × look-off × bite × the gap, as far as his feet take him while it lasts; his lean to the first read falls by the look-off. The look-off reads Eye Manipulation against the level's typical starter: the typical passer has half a full one at every level, +15 a full one, and a better one pulls harder still. The bite is the deep man's side of the duel: half Anticipation, a quarter Play Recognition and a quarter Football IQ against his typical starter's, from the bite the NFL's typical safety had (0.757), more with his eyes stuck on the passer. With every read on one side the eyes only hold him.
- **Football IQ reads the concept** (item 12; `concept_lead`, `route_read`, `CONCEPT_LEAD`). A deep man reads each route 0.15 s ahead along its points a 10 points of Football IQ over his typical starter (behind, where it was, under him): which routes are in his area, which is the deepest and how he splits two verticals.
- **Anticipation reads the passer** (item 13; `passer_read`, `motion_break`, `MOTION_ANTIC`, `Sim::triggers`). A deep man who sees the passer breaks on the throw 0.12 s sooner a 10 points of Anticipation over his typical starter (later under him). When that lead beats his read of the ball, he breaks on the throwing motion, no sooner than 0.1 s into it, for the spot the passer leads his man to: before the ball is out. If it then goes to another man, he is out of place and reads it as it comes. The passer's window reads the lead as a sharp reader does (`window`, `ball_break`). The level's typical deep man breaks where he did.
- **Ball Tracking reads the ball** (item 14; `find_ball`, `FIND_TRACK`). A defender who saw the throw finds the ball over his shoulder 0.2 s sooner a 10 points of Ball Tracking over his typical starter (from lane SF5's 1.2 s, `FIND_BALL`), and from then he plays it as a man facing it: the full pick chance and his jump.

What a free safety's ratings are worth (`fit_check`, the change a season against the typical arm, main > after, in Cover 2, West Coast, man pressure and quarters; FBS played the single ratings in the first two; * past the noise, |z| of 1.96 or more):

| arm | measure | NFL main | NFL after | FBS main | FBS after |
|---|---|---|---|---|---|
| Anticipation +15 | picks | -0.04, -0.05, -0.16, +0.11 | +0.55*, +0.48*, +0.60*, +0.96* | -0.05, +0.10 | +0.47*, +0.42* |
| | breakups | -0.1, +0.0, +0.0, -0.1 | +1.5*, +1.2*, +1.6*, +1.7* | -0.0, +0.1 | +0.7*, +0.9* |
| | catch rate on him, points | +0.7, +0.9, +0.4, -0.3 | -2.1*, -1.4, -2.7, -3.6* | +0.7, -0.6 | +0.5, -1.9 |
| Ball Tracking +15 | picks | -0.01, +0.01 | +0.07, +0.14* | +0.00, +0.00 | +0.05*, +0.03 |
| | catch rate on him, points | +0.1, -0.0 | -0.8*, -0.8* | +0.1, +0.1 | -0.4*, -0.4 |
| Football IQ +15 | picks | -0.01, +0.01, -0.02, +0.00 | -0.15, -0.12, +0.01, +0.11 | +0.00, +0.01 | +0.05, +0.18* |
| Football IQ -15 | picks | +0.00 (West Coast) | -0.07 | -0.01 | +0.11 |
| Zone Coverage, Play Recognition, Football IQ and Anticipation +15 | picks | +1.05*, +1.23*, +0.84*, +1.12* | +1.50*, +1.62*, +1.49*, +1.86* | +0.82*, +0.83*, +0.73*, +0.78* | +1.03*, +1.30*, +0.96*, +1.45* |
| | points allowed a game | -0.73*, -0.83*, -0.24, -0.47 | -1.20*, -1.17*, -1.00*, -1.70* | -0.81*, -0.53*, -0.81*, -0.65* | -1.18*, -1.12*, -0.80*, -1.37* |
| the same four -15 (West Coast) | picks | -0.80* | -1.36* | -0.47* | -0.46* |
| | points allowed a game | +0.17 | +1.08* | +0.57* | +0.36 |
| Zone Coverage +15 | picks | +0.92*, +1.04*, +0.60*, +0.93* | +0.76*, +0.48*, +0.63*, +0.88* | +0.59*, +0.73* | +0.52*, +0.65* |

A passer's Eye Manipulation +15 (West Coast): at the NFL -0.19 > +0.41* points a game and +0.00 > +0.09* yards of separation on his targets; at FBS +0.14 > +0.60* points, -0.003 > +0.014* EPA a dropback and +0.02 > +0.11* yards.

The typical team (team 0 at its level's typical starter everywhere): its offense scores 27.87 > 28.40 a game at the NFL (West Coast) and 31.41 > 32.05 at FBS. Its defense allows 22.42, 23.35, 21.68 and 23.42 > 22.98, 23.20, 22.39 and 23.99 at the NFL, and 22.02, 21.86, 20.92 and 22.16 > 22.25, 22.80, 21.25 and 22.96 at FBS. Its safeties make 28.7%, 28.5%, 27.7% and 28.3% > 27.8%, 27.6%, 25.3% and 26.5% of its picks at the NFL (behind man 16.9%, 21.2%, 22.8% and 18.1% > 21.8%, 17.2%, 19.1% and 21.5%), and 29.4%, 28.4%, 26.9% and 29.3% > 28.6%, 27.0%, 25.6% and 25.5% at FBS.

The league (2,000 games on seeds 1 and 2 at each level, the mean, main > after, the change's range between the seeds):

| | NFL | FBS | high school | real NFL |
|---|---|---|---|---|
| points a team game | 28.00 > 28.64 (+0.47 to +0.81) | 25.96 > 26.48 (+0.39 to +0.65) | 20.22 > 20.54 (+0.27 to +0.36) | 22.51 |
| yards an attempt | 7.73 > 7.85 | 7.80 > 7.92 | 7.09 > 7.20 | 7.05 |
| completion rate | 67.2 > 67.3 | 62.5 > 62.7 | 59.8 > 59.8 | 64.5 |
| interceptions a team game | 0.796 > 0.790 | 0.599 > 0.605 | 0.322 > 0.330 | 0.756 |
| picked, % of targeted throws | 2.31 > 2.29 | 1.87 > 1.88 | 1.46 > 1.50 | 2.3 |
| 30+ yard throws picked | 5.64 > 6.02 | 3.84 > 3.97 | 3.27 > 3.29 | 6.72 |
| the safeties' share of the picks | 32.2 > 32.3 | 34.8 > 34.5 | 31.9 > 31.1 | 39 |
| behind man | 26.0 > 23.9 | 32.4 > 30.7 | 29.3 > 31.1 | 43 |
| third down conversion | 46.1 > 46.6 | 42.8 > 43.3 | 41.3 > 41.2 | 39.8 |
| explosive pass rate | 8.7 > 9.0 | 9.2 > 9.6 | 7.4 > 7.9 | 8.8 |
| pass interference accepted a team game | 0.596 > 0.584 | 0.489 > 0.470 | 0.286 > 0.281 | 0.497 |

Why:

- **Anticipation and Ball Tracking now make picks** (items 13 and 14). A free safety with Anticipation +15 breaks on the throw 0.18 s sooner, and on the throwing motion when that beats his read of the ball, so he gets to more balls: 0.48 to 0.96 more picks and 1.2 to 1.7 more breakups a season at the NFL, and up to 3.6 points off the catch rate on him. Ball Tracking +15 finds the ball 0.3 s sooner, so more of the balls he reaches he plays as a man facing them: 0.07 and 0.14 more picks and 0.8 points off the catch rate on him. His four reading ratings together are worth 1.5 to 1.9 picks a season and 1.0 to 1.7 points a game at the NFL (main 0.8 to 1.2 and 0.2 to 0.8), and as much the other way at -15.
- **Football IQ still moves nothing** (item 12, still off). At +15 and at -15, in every defense at both levels, his picks, the catches on him and the points allowed stay inside the noise. So where a deep man reads the routes before the throw is not what decides the deep ball at this size; his break on the throw (Anticipation, Zone Coverage) and the catch point (Ball Tracking) are, and both pay. The typical deep man already reads every route where it is now (underneath men read where it was, `ZONE_LAG`), and a route 0.2 s ahead is about 2 yards on at a receiver's speed.
- **Eye Manipulation pays** (item 4): 0.41 more points a game at the NFL and 0.60 at FBS, with 0.09 and 0.11 yards more separation. With the 4-yard stop kept (the lane's first build) it paid nothing (+0.12 and -0.22): a +15 passer's pull reached the stop on any read 18 yards across, the typical passer's only past 35.
- **Points rise 0.3 to 0.6 a team game** (NFL 28.00 to 28.64, real 22.51; FBS 25.96 to 26.48; high school 20.22 to 20.54). The typical passer's look-off now moves the deep man off the throw, where on main it pulled him toward it at the NFL and was next to none below, so the typical offense scores 0.53 more a game at the NFL and 0.64 at FBS. Every total stays inside its test band. The points were already high from elsewhere: sacks at half the real rate (3.2% of dropbacks, real 6.8%) and red zone touchdowns well above it (28.9% of attempts, real 19.0%), lanes SF8 and EG6.
- **The league's picks hold** (NFL 2.31% to 2.29% of targeted throws, real 2.3%): the typical deep man breaks where he did, and only better and worse readers than the level's typical starter break sooner or later. 30+ yard throws are picked a little more (5.64% to 6.02%, real 6.72%).
- **The safeties' share stays where it was** (NFL 32.2% to 32.3%, real 39%; behind man 26.0% to 23.9%, real 43%; the typical team's 25% to 28%). Two things hold it there (still off, below). Throws short of 20 yards are picked 13% to 15% above real (0-9 yards 1.38%, real 1.22%; 10-19 3.89%, real 3.39%), and linebackers and corners make 82% and 63% of those picks. And the typical deep man breaks on the ball, not on the throwing motion. Every deep man reading the motion (tried, below) lifted the safeties' share to 34% but put the league's picks at 2.7% of targeted throws, so the short picks come first. On the typical team the look-off takes a point or two off the safeties' share, as it moves them off the throws it opens.
- **Pass interference falls 2% to 4%** (NFL 0.596 to 0.584 accepted a team game, real 0.497), with the breakups a little down (10.0% to 9.8% of attempts at the NFL): each breakup checks the contact for interference (lane SF5).

The coaches' table (`call_values 2000` on main and after; its run rows don't move): the lane moves the tool's straight pass cells by 1.14 yards a cell (the mean of |change|; +0.47 on average), most of all fades against two-high safeties (against Cover 2 -0.65 to 11.19 yards a snap, against Cover 6 1.38 to 11.17: the look-off no longer pulls the half safety onto the throw) and the shallow cross against Cover 4 (24.28 to 12.12). Those rows already wait for minor bug 405. The rows the table takes from a new run (the three play-action concepts and the fakes' changes, `tools/call_values/compose.py`) move 1.12 yards a cell with the lane, less than main's own new run moves them off the committed table (1.37), so the committed table stands, as at lane SF4.

Speed (`match_check`, 2,000 games at each level on seeds 1 and 2, main 28c7563 and the lane in turn on an otherwise quiet machine, two rounds with the order swapped; the whole run's time): the NFL +1.3% (20.20 s to 20.46 a run; pairs -0.4% to +4.9%), FBS -0.4% (21.53 to 21.44; -2.9% to +1.4%), high school +2.2% (14.96 to 15.29; -2.9% to +6.9%), inside a pair's noise.

Tried and dropped (`match_check nfl 2000 1`, the lane's earlier builds):

- **Every deep man reading the throwing motion**, the level's typical one too: the league's picks 2.67% to 2.70% of targeted throws (main 2.43%, real 2.3%) and the safeties' share 34%; with passers whose window knew it, the throws went short instead (0-9 yards 57.7% of them, real 49.7%; 20 and over 8.7%, real 11.4%).
- **The look-off's 4-yard stop kept:** Eye Manipulation +15 +0.12 points a game at the NFL and -0.22 at FBS, neither past the noise.

Still off (`GAPS.md`, Engine): the safeties' share of picks (the short throws' picks and the typical deep man's break), a deep man's Football IQ moving nothing (item 12) and Ball Tracking at the catch point (a defender runs to where the ball comes down as if he knew it, whatever his tracking).

## Coverage jobs (scheme-fit lane SF7, items 18, 19 and 20, 2026-11-20)

Design: `docs/design/scheme-fit.md`, items 18-20. Man Coverage keeps paying at the top, by the floor and by Cain's rule never to cap freaks (item 18). A blown coverage leaves a man free (item 19). The strong safety's depth and fits are the coordinator's call, and his skills decide how well he plays them, by Cain's rule that the coach picks the job and the engine reflects the player (item 20).

How it was measured: `fit_check` on the audit's seeds, main ffa2cfd and after: the first and second corners' Man Coverage in man pressure and West Coast (+15 and -15 for the first), the strong safety's Man Coverage +15 in both and his Tackling +15 (West Coast), and the Mike's Football IQ -15 (West Coast), at the NFL (seed 161, 2,400 games an arm) and FBS (seed 151, 3,000), with the tool's new item 19 rows (dropbacks with a bust in team 0's coverage, the EPA of those and of the rest); `match_check` at the NFL and FBS on seeds 1 and 2 and at high school on seeds 1 and 2 (2,000 games, `AFM_GAPS=1`); `ab_check s_weight nfl` (a safety's weight, the box read).

What was wrong on main:

- **Man Coverage stopped paying at the top.** A man defender trailed his man's break by a lag that fell 0.03 s a point of Man Coverage and stopped at 0, which a corner reached 3 to 5 points above his level's typical starter against a typical starting receiver. In man pressure the first corner's Man Coverage +15 saved 0.021 EPA a dropback at the NFL where -15 cost 0.037.
- **A bust in a zone cost nothing.** A busted zone defender played his own area 5 yards shallower and 40% narrower, so a dropback with a bust in West Coast's zones went for no more than the rest (NFL 0.075 EPA against 0.090, FBS 0.105 against 0.142). A busted man defender played a hook zone, so his man was free there (man pressure: NFL 0.139 against 0.069, FBS 0.146 against 0.111). A Mike with Football IQ -15 busted 2.2 more times a season at the NFL and 8.0 more at FBS, and his defense allowed no more points.
- **A safety's ratings set his depth and fit.** The rotated-down safety's depth and both safeties' run fits read his hitter read (weight, Tackling, Strength and Play Recognition against Speed, Zone and Man Coverage), so a better cover man stood deeper and fit later: his Man Coverage +15 cost 0.82 run stops a season at the NFL in man pressure and 0.41 and 0.54 at FBS.

What changed (`game/scrimmage.rs`; every size proposed, not confirmed):

- **No floor on the trail** (item 18; `man_job`, `cover_inner`, `route_ahead`). Below a lag of 0 a man defender reads his man's break before it comes, as the trail's mirror: he plays where the route has his man -lag s ahead along its points at his speed now, less the route's heading there times -lag, so on a straight stem he runs even with his man and at a break he turns onto the break's line -lag s early. The lag's top (0.75 s) stays.
- **A bust leaves his man or his area free** (item 19; `assign_defense`). A coverage man who busts takes the job of the nearest coverage man who didn't: the same man, with his own matchup's lag (`man_job`), or the same zone, so two play one and his man or area is nobody's. With nobody to copy he plays a short zone where he stands. Busts are drawn as before.
- **A safety's depth and fit are his job's** (item 20; `ss_depth`, the read loop, `synthetic::typical_hitter`). The rotated-down safety stands 8.1 + 0.9 × j yards deep whoever plays it, and each safety fits the run with his slot's lean (the level's typical free or strong safety's hitter read). The hitter read is his staff's read of him, and only the call reads it (the shell lean).

What the ratings are worth (`fit_check`, the change against the typical arm, main > after; * past the noise, |z| of 1.96 or more):

| arm | measure | NFL main | NFL after | FBS main | FBS after |
|---|---|---|---|---|---|
| CB1 Man Coverage +15, man pressure | EPA a dropback allowed | -0.021* | -0.030* | -0.015* | -0.021* |
| | points allowed a game | -0.40 | -0.59* | -0.47 | -0.29 |
| | catch rate on him, points | -3.2* | -5.7* | -3.3* | -6.1* |
| | yards a target on him | -0.47* | -1.03* | -0.61* | -0.91* |
| CB1 Man Coverage -15, man pressure | EPA a dropback allowed | +0.037* | +0.029* | +0.013 | +0.033* |
| | points allowed a game | +0.55 | +0.77* | +0.06 | +0.74* |
| CB2 Man Coverage +15, man pressure | EPA a dropback allowed | -0.009 | -0.028* | -0.024* | -0.028* |
| | points allowed a game | -0.20 | -0.68* | -0.69* | -0.71* |
| CB1 Man Coverage +15, West Coast | EPA a dropback allowed | -0.001 | -0.007 | -0.012* | -0.018* |
| | catch rate on him, points | -0.7 | -1.8* | -1.3 | -1.6* |
| SS Man Coverage +15 (man pressure, West Coast) | run stops a season | -0.82*, -0.11 | -0.41, -0.10 | -0.41, -0.54 | -0.24, +0.16 |
| | first tackles on runs a season | -1.49, -0.41 | -0.56, +0.49 | -0.48, -1.66* | -0.45, -0.08 |
| SS Tackling +15, West Coast | run stops a season | +2.07* | +1.98* | +2.19* | +2.11* |
| | first tackles on runs a season | +4.22* | +4.19* | +3.12* | +3.08* |
| Mike Football IQ -15, West Coast | busts a season | +2.24* | +2.71* | +7.96* | +8.36* |
| | points allowed a game | +0.24 | -0.25 | +0.10 | -0.25 |

Dropbacks with a bust in the typical team's coverage (West Coast, man pressure): at the NFL 3.5% and 3.5% > 3.3% and 3.4% of dropbacks, going for 0.075 and 0.139 > 0.193 and 0.128 EPA, the rest 0.090 and 0.069 > 0.088 and 0.067; at FBS 7.3% and 7.4% (both), 0.105 and 0.146 > 0.198 and 0.161, the rest 0.142 and 0.111 > 0.139 and 0.096.

The league (2,000 games a seed, main > after):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | FBS seed 2 | high school seed 1 | high school seed 2 | real NFL |
|---|---|---|---|---|---|---|---|
| points a team game | 28.32 > 27.63 | 28.97 > 28.71 | 26.48 > 26.29 | 26.48 > 26.51 | 21.07 > 20.85 | 20.02 > 20.13 | 22.51 |
| completion rate | 66.7 > 66.3 | 67.9 > 67.8 | 62.3 > 62.3 | 63.0 > 62.8 | 59.4 > 59.3 | 60.2 > 60.3 | 64.5 |
| yards an attempt | 7.70 > 7.61 | 7.99 > 8.00 | 7.78 > 7.81 | 8.07 > 8.03 | 7.12 > 7.19 | 7.27 > 7.36 | 7.05 |
| interceptions a team game | 0.838 > 0.836 | 0.741 > 0.738 | 0.626 > 0.669 | 0.583 > 0.590 | 0.317 > 0.321 | 0.343 > 0.325 | 0.756 |
| third down conversion | 45.8 > 45.8 | 47.3 > 46.9 | 43.2 > 43.2 | 43.4 > 43.4 | 41.0 > 41.3 | 41.3 > 41.5 | 39.8 |
| yards a carry | 4.41 > 4.43 | 4.28 > 4.24 | 4.78 > 4.79 | 4.68 > 4.66 | 5.63 > 5.62 | 5.25 > 5.26 | 4.50 |
| defensive holding a team game | 0.284 > 0.279 | 0.179 > 0.188 | 0.317 > 0.318 | 0.221 > 0.213 | 0.203 > 0.215 | 0.197 > 0.202 | 0.322 |
| EPA a target against Cover 1 | 0.266 > 0.236 | 0.322 > 0.285 | 0.285 > 0.275 | 0.310 > 0.286 | 0.196 > 0.228 | 0.271 > 0.273 | 0.179 |
| against Cover 0 | 0.583 > 0.537 | 0.609 > 0.564 | 0.606 > 0.550 | 0.628 > 0.544 | 0.490 > 0.529 | 0.572 > 0.559 | 0.171 |

Why:

- **Man Coverage pays at the top** (item 18). Past the old floor a better man defender reads his man's break early, so the first corner's Man Coverage +15 in man pressure takes 5.7 to 6.1 points off the catch rate on him (main 3.2 and 3.3) and 0.030 EPA a dropback off his defense at the NFL (main 0.021), about what -15 costs (0.029). The second corner's +15 gains as much. Behind West Coast's zones he plays man less, so it moves less. A typical corner sits above the floor and plays as he did.
- **A bust costs the dropback** (item 19). In a zone the busted man doubles a mate's area and leaves his own, so a dropback with a bust in West Coast's zones goes for 0.06 to 0.10 more EPA than the rest (on main 0.015 to 0.037 less). In man it costs about what it did (0.06 at both levels, main 0.07 and 0.04), since on main he left his man for a hook zone. The Mike's extra busts still don't show in points: 2.7 more a season at the NFL and 8.4 at FBS, at about 0.08 EPA each on a dropback, are under a point a season, inside the noise, and the passer finds the free man only when his reads come to him (still off).
- **A safety's coverage no longer costs his run fits** (item 20). He stands and fits where his job says, so his Man Coverage +15 moves his run stops and first tackles inside the noise at both levels, and his Tackling +15 pays what it did. His weight now places him only through the call (below: the box slope falls short of real).
- **The league holds.** Points fall up to 0.7 a team game at the NFL and move within 0.2 at FBS and high school, every total inside its test band. Man coverage allows less at the NFL and FBS, toward real (a target against Cover 1 0.01 to 0.04 less EPA, against Cover 0 0.05 to 0.08 less): the test rosters' better corners now read their men's breaks. Defensive holding stays at main's. At high school the coverages move up to 0.05 EPA a dropback either way, the other way on the other seed.

A safety's weight (`ab_check s_weight nfl`: every safety at 193 against 221 lb, the same ratings, up to 16,000 games an arm; each slope a 10 lb, main > after, real from nflverse in `scripts/ab_real.py` and the play by play in the project folder's `afm/ab-tests/proposal-4-safeties.md`): his weight now places him only through the call's shell lean, so men in the box on runs move +0.024 > +0.005 (real +0.08) and the yards a carry allowed -0.080 > -0.035 (real -0.11). His run tackles after 10+ yards come into the real band (-0.043 > -0.011 of his run tackles, real -0.024), his run tackles at 3 yards or less fall out of it (+0.0009 > +0.0003 a defense snap, real +0.0018), and his run tackles a snap now go the wrong way (+0.0002 > -0.0006, real +0.0029), as his tackles a snap did on main (-0.0005 > -0.0014, real +0.0032). The pass rows hold (catch rate allowed +0.0096 > +0.0090, in the real band). Real staffs walk a heavy safety down into the box; by Cain's rule that is now the call's to do, and the call has no job that puts its rotated-down safety inside the box count (still off).

The coaches' call table (`call_values 2000` on main and after): the lane moves its run cells 0.04 yards a cell (the mean of |change|; at most 0.29) and its straight pass cells 0.12 (at most 9.0), nearly all against man: Cover 0 -0.33 yards a snap on average, Cover 1 +0.48 with four rushers and +0.18 with the linebacker blitz, every other look within 0.04. The rows the table takes from a new run (the three play-action concepts, the fakes' changes and the run rows, `tools/call_values/compose.py`) move 0.21 yards a cell with the lane, less than main's own new run moves them off the committed table (1.49), so the committed table stands, as at lanes SF4 and SF6; the straight pass rows wait for minor bug 405.

Speed (`match_check`, 2,000 games at each level on seeds 1 and 2, main ffa2cfd and the lane in turn on an otherwise quiet machine, two rounds with the order swapped; the tool's own time): the NFL -0.4% (18.82 s to 18.75 a run; pairs -4.9% to +7.9%), FBS -1.9% (19.77 to 19.40; -4.9% to +1.0%), high school -0.9% (13.35 to 13.22; -5.2% to +3.0%), inside a pair's noise.

Tried and dropped (the lane's first build, the same seeds):

- **Running for the point ahead.** A man defender below 0 ran for where the route had his man -lag s ahead, so on a straight stem the best corners ran in front of their men: defensive holding fell by about a quarter (NFL 0.284 to 0.209 and 0.179 to 0.153, FBS 0.317 to 0.254 and 0.221 to 0.184, high school 0.203 to 0.161), and at FBS the first corner's Man Coverage +15 in man pressure saved 1.38 points a game, about three times what -15 cost.

Still off (`GAPS.md`, Engine): the passer finds a bust's free man only on his normal reads, so busts still barely move points; a heavy safety is no longer walked into the box, since the call has no job for it; the defense's holds against zone and on runs (from lane EG5) are not built, and the hand fight is still sized on seed 1.

## Blitzing and the quick 3-technique (scheme-fit lane SF8, items 21 and 22, 2026-11-20)

Design: `docs/design/scheme-fit.md`, items 21 and 22. Blitzing decides how fast a blitzer gets home and whether he beats the back's pickup: real off-ball linebackers get 0.140 pressures a blitz with a true spread of 0.051 (PFR 2018-24), so a good blitzer gets about a third more (item 21). A quick 3-technique's wins become pressure (item 22).

How it was measured: `fit_check` on the audit's seeds, main 78f55db and after: Blitzing +15 for the Mike, Will, Sam, strong safety and nickel in West Coast and man pressure, and Power Rush and Finesse Rush +15 for the first edge and the first tackle (West Coast), at the NFL (seed 161, 2,400 games an arm) and FBS (seed 151, 3,000), with the tool's new item 21 and 22 rows (a man's blitzes and his own pressures on them, from the play record's new `rushed` bits, and the share of a rusher's won reps that became his pressure); `match_check` at the NFL, FBS and high school on seeds 1 and 2 (2,000 games, `AFM_GAPS=1`); and a scratch read-out on the NFL test league (300 and 1,000 games, not committed): each move's wins and stalled reps and what became of them, the yards to the passer at the shed, and each blitz by slot and by who picked him up.

What was wrong on main:

- **Blitzing didn't decide the blitz.** It was read for who goes (`lb_blitzer`) and for the back's pickup (`picks_up`) only. Once sent, a blitzer rushed on his own Finesse Rush and Power Rush and left at the snap like every other. The Mike's Blitzing +15 sent him 2.3 and 8.8 more times a season at the NFL (West Coast, man pressure) and moved his pressures a blitz by -0.007 and -0.000; the Will's and the Sam's moved within 0.004 at both levels.
- **A won finesse rep came off in front of the blocker.** Every pass rep stood where the two men met, so a speed or finesse win was shed with the blocker still between the rusher and the passer, and came off at the bull rush's pace. On the NFL test league (300 games) a tackle's finesse win came off 5.6 yards from the passer (a bull rush win 4.5), and 16% of them became pressure (bull rush wins 48%); an edge's finesse and speed wins 14% and 18% (his bull rush wins 23%).
- **A stalled speed or finesse rep gave half the ground.** The pocket's drive was scaled whole by the move (1.4 on a bull rush, 0.7 otherwise), so a rep nobody was winning pushed the pocket at 0.18 yards a second on a speed or finesse move and 0.35 on a bull rush: a tackle's stalled bull rush became pressure on 3.2% of his reps, his stalled finesse move on 0.9%. Given Finesse Rush +15, a tackle went to the move more, won 3.8 more reps a hundred and got 4.0 fewer pressures a season at the NFL (2.3 and 2.7 at FBS).

What changed (`game/sim.rs` and `game/scrimmage.rs`; every size proposed, not confirmed):

- **A blitzer's moves read his Blitzing** (item 21; `blitzer`, `rush_moves`). A man rushing from off the line (a linebacker, corner, nickel or safety by the spot he lines up in) reads his Finesse Rush and Power Rush in every move as his level's typical man's at his position plus his Blitzing over the typical man's, against a lineman or a back alike, and his snap read in the get-off is the typical man's Anticipation plus the same. The typical man rushes as before, and the back's pickup still reads it (`picks_up`).
- **He times the snap** (item 21; `blitz_timing`, `BLITZ_JUMP` 0.1 s). A blitzer above the typical man is already moving at the snap, 0.1 s of his sprint for each 10 points over, toward his lane at the line; one below leaves as late, creeping until then (`hold_until`).
- **A speed or finesse win works round the blocker** (item 22; `around`, `HIP_TURN` 1.5, `HIP_EASE` 0.25 s). The rusher stands 0.9 yards from his blocker, square in front while the rep is even or lost, and works round his shoulder toward his own side as he wins it: at the blocker's hip two thirds of the way to the shed, past it toward the blocker's back at the shed. A bull rush stays in front, driving through the man, and a rusher fooled by a fake or doubled stays where they meet. A speed or finesse win comes off toward the passer at the speed win's pace (0.6 × 0.4 × his top speed, a bull rush 0.3).
- **The set gives ground whatever the move** (item 22; `POCKET_GIVE` 0.35 yd/s). An engaged pass block gives 0.35 yards a second toward the passer on any move, and what the rusher wins on top of it, up to 0.65 at the shed, is driven at 1.4 on a bull rush and 0.7 otherwise. The bull rush's drive is the same as before.
- **Who rushed** (`PlayRecord::rushed`). Each dropback keeps a bit for each defender who rushed, so a blitz counts whether or not he was blocked; it changes nothing in the play.

What the ratings are worth (`fit_check`, the change against the typical arm, main > after; * past the noise, |z| of 1.96 or more; two numbers are West Coast and man pressure):

| arm | measure | NFL main | NFL after | FBS main | FBS after |
|---|---|---|---|---|---|
| DT1 Finesse Rush +15 | pressures a season | -4.0* | +3.5* | -2.7* | +0.5 |
| | sacks a season | -0.65* | +2.18* | -0.43* | +0.84* |
| | rush wins a 100 reps | +3.8* | +3.2* | +2.3* | +2.1* |
| DT1 Power Rush +15 | pressures a season | +13.7* | +10.9* | +10.1* | +9.1* |
| | sacks a season | +2.68* | +1.77* | +2.15* | +1.81* |
| EDGE1 Finesse Rush +15 | pressures a season | +2.4* | +6.3* | +3.0* | +5.2* |
| | sacks a season | +0.68* | +1.70* | +0.72* | +1.31* |
| EDGE1 Power Rush +15 | pressures a season | +1.0* | +0.5 | +1.3* | +0.7* |
| | sacks a season | +0.45* | -0.10 | +0.26* | +0.23* |
| Mike Blitzing +15 | pressures a blitz | -0.007, -0.000 | +0.040*, +0.067* | +0.000, -0.001 | +0.044*, +0.042* |
| | pressures a season | -0.1, +0.9* | +2.4*, +9.2* | +0.1, +0.3* | +1.7*, +3.8* |
| | sacks a season | -0.18, +0.47* | +0.85*, +3.52* | +0.03, +0.09 | +0.43*, +1.08* |
| Will Blitzing +15 | pressures a blitz | +0.001, -0.002 | +0.023*, +0.027* | -0.003*, +0.001 | +0.024*, +0.034* |
| Sam Blitzing +15 | pressures a blitz | -0.003, +0.001 | +0.051*, +0.055* | +0.004, +0.002 | +0.036*, +0.031* |
| SS Blitzing +15 | pressures a blitz | -0.001, -0.002 | +0.006, +0.004 | +0.001, +0.001 | +0.005, +0.013* |
| Nickel Blitzing +15 | pressures a blitz | +0.002, +0.000 | +0.011*, +0.012* | +0.003*, +0.002* | +0.013*, +0.014* |

No arm moves points allowed past the noise at either level (the largest -0.31 and +0.25 a game); the first tackle's Power Rush +15 at FBS saved 0.57 points a game on main (past it) and 0.26 after.

The typical team (main > after; two numbers are West Coast and man pressure): its first tackle's pressures a season NFL 14.6 > 17.4 and FBS 12.7 > 13.5, its first edge's 7.8 > 10.2 and 6.6 > 8.1 (West Coast); a rush win that became the rusher's own pressure, tackles NFL 38.9 and 42.3% > 50.4 and 53.2%, FBS 44.0 and 47.6% > 50.8 and 53.0%, edges NFL 14.5 and 16.5% > 26.7 and 31.2%, FBS 20.3 and 23.2% > 30.6 and 34.1%; the Mike's pressures a blitz NFL 0.086 and 0.096 > 0.097 and 0.109, FBS 0.057 and 0.067 > 0.063 and 0.077, the linebackers' together NFL 0.052 and 0.059 > 0.058 and 0.068, FBS 0.048 and 0.054 > 0.054 and 0.066 (real 0.140); the team's pressure rate NFL 15.9 and 21.5% > 19.6 and 25.6% (real 22.2%), its sack rate 3.1 and 5.0% > 4.5 and 6.7% (real 6.8%).

The league (2,000 games a seed, main > after):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | FBS seed 2 | high school seed 1 | high school seed 2 | real NFL |
|---|---|---|---|---|---|---|---|
| points a team game | 27.63 > 26.95 | 28.71 > 28.05 | 26.29 > 25.62 | 26.51 > 25.81 | 20.85 > 20.61 | 20.13 > 19.82 | 22.51 |
| sacks a team game | 1.28 > 1.59 | 1.15 > 1.57 | 1.51 > 1.90 | 1.37 > 1.81 | 1.46 > 1.84 | 1.30 > 1.74 | 2.41 (FBS 2.00) |
| pressure rate | 17.6 > 20.3 | 17.3 > 20.2 | 21.3 > 24.2 | 21.2 > 24.2 | 26.1 > 30.1 | 24.4 > 28.4 | 22.2 |
| sacks a pressure | 0.194 > 0.211 | 0.176 > 0.208 | 0.195 > 0.221 | 0.182 > 0.214 | 0.233 > 0.256 | 0.207 > 0.240 | 0.283 |
| time to throw, s | 2.47 > 2.44 | 2.40 > 2.38 | 2.50 > 2.48 | 2.47 > 2.45 | 2.60 > 2.57 | 2.55 > 2.53 | 2.71 |
| completion rate | 66.3 > 66.5 | 67.8 > 67.9 | 62.3 > 62.1 | 62.8 > 63.0 | 59.3 > 59.2 | 60.3 > 60.8 | 64.5 |
| yards an attempt | 7.61 > 7.59 | 8.00 > 7.99 | 7.81 > 7.75 | 8.03 > 8.12 | 7.19 > 7.16 | 7.36 > 7.42 | 7.05 |
| interceptions a team game | 0.836 > 0.811 | 0.738 > 0.747 | 0.669 > 0.619 | 0.590 > 0.560 | 0.321 > 0.294 | 0.325 > 0.298 | 0.756 (FBS 0.804) |
| third down conversion | 45.8 > 45.2 | 46.9 > 46.1 | 43.2 > 42.1 | 43.4 > 42.5 | 41.3 > 40.2 | 41.5 > 40.9 | 39.8 |

Why:

- **Blitzing decides the blitz** (item 21). A Mike 15 points over the typical man (about two standard deviations of the test league's starting linebackers, 6.8 points) gets 41% and 61% more pressures a blitz at the NFL and 70% and 55% at FBS: 19% to 28% more a standard deviation of Blitzing alone at the NFL, inside real's 36% a standard deviation of everything that makes a blitzer (0.051 of 0.140). His start alone gives +0.021 a blitz and his moves alone +0.019 (the Mike in man pressure at the NFL), and the two together +0.067, more than apart. The Sam gains about as much a blitz at the NFL (+0.051 and +0.055) and the Will about half (+0.023 and +0.027), from lower bases; at FBS all three gain 0.024 to 0.044. A nickel's or a safety's +15 moves little (+0.004 to +0.014): three in four of their rushes are never blocked and still get home only 1.7% of the time on the NFL test league, which Blitzing doesn't reach (below). The typical man's moves and start are as before; the typical team's linebackers' own pressures a blitz rise 0.006 to 0.012 with item 22's changes, which reach every blocked rusher (a lineman picks up 77% of linebackers' blitzes on the NFL test league, 1,000 games).
- **A quick 3-technique's wins become pressure** (item 22). A tackle's finesse win now comes off at his blocker's hip or past it, 4.8 yards from the passer (main 5.6), and 52% of them become pressure (main 16%; a bull rush win 46%, main 48%); his stalled finesse move becomes pressure on 1.4% of reps (main 0.9%; his stalled bull rush 3.0%, main 3.2%; NFL test league, 300 games). So the first tackle's Finesse Rush +15 adds 3.5 pressures and 2.2 sacks a season at the NFL (main -4.0 and -0.65) and 0.84 sacks at FBS (main -0.43). His Power Rush +15 still adds more pressures (10.9 and 9.1), since the bull rush wins more reps (4.2 more a hundred against 3.2 at the NFL), and he now gets his pressures from the wins themselves, not from a better mix of moves (his share of wins that became pressure moves +0.3 and +1.5 points, main +10.9 and +5.6). An edge's speed and finesse wins become pressure 34% of the time (main 18% and 14%; his bull rush wins 23%), so his Finesse Rush +15 adds 6.3 and 5.2 pressures a season (main 2.4 and 3.0) and his Power Rush +15 less than on main (0.5 and 0.7, main 1.0 and 1.3): going to the bull rush no longer gets him wins that convert better.
- **The league's rush comes closer to real.** Pressure rises 2.7 to 4.0 points of dropbacks at every level and sacks 0.31 to 0.44 a team game: NFL sacks 1.59 and 1.57 (main 1.28 and 1.15, real 2.41), FBS 1.90 and 1.81 (real 2.00), NFL pressure 20.3% and 20.2% (real 22.2%), sacks a pressure 0.21 (real 0.283). Points fall 0.66 to 0.70 a team game at the NFL and FBS and 0.24 and 0.30 at high school, every total inside its test band. The passer throws 0.02 s sooner, third down falls 0.6 to 1.1 points toward real at the NFL and FBS, and picks fall 0.03 to 0.05 a team game at FBS and high school (FBS seed 1 2.02% of attempts to 1.94%; further below real at FBS, not looked into).

The coaches' call table (`call_values 2000` on main and after): the lane leaves its run cells as they were (the pass rush doesn't reach a run) and moves its straight pass cells 0.48 yards a cell (the mean of |change|; at most 11.7): against four rushers 0.02 to 0.31 yards a snap less, against Cover 0's double A gap blitz 0.41 less, against the linebacker blitz from 0.16 less to 0.24 more by coverage. The rows the table takes from a new run (the three play-action concepts, the fakes' changes and the run rows, `tools/call_values/compose.py`) move 0.35 yards a cell with the lane, less than main's own new run moves them off the committed table (0.84), so the committed table stands, as at lanes SF4, SF6 and SF7; the straight pass rows wait for minor bug 405.

Speed (`match_check`, 2,000 games at each level on seed 1, main 78f55db and the lane in turn on an otherwise quiet machine, two rounds with the order swapped; the tool's own time): the NFL -4.8% (17.70 s to 16.85 a run; pairs -9.6% and +0.6%, main's first run slow), FBS +0.3% (18.15 to 18.20; +1.1% and -0.6%), high school +0.8% (11.90 to 12.00; +0.8% both), inside a pair's noise.

Tried and dropped (the same seeds):

- **The rusher at the hip at the shed** (`HIP_TURN` 1): 39% of a tackle's finesse wins became pressure (bull rush wins 47%), and his Finesse Rush +15 still cost 1.4 pressures a season at the NFL.
- **Further round** (`HIP_TURN` 2 and 3): 44% of his finesse wins became pressure, but 43% to 47% of those were sacks (of the whole league's pressures about 21% are sacks, real 28%).
- **A faster exit off a finesse win** (1.0 and 1.5 × the speed win's pace) and a quicker turn (`HIP_EASE` 0.1 s): no more of his wins became pressure, as the passer let it go sooner.
- **The set's give at main's 0.25 on every move**: the bull rush gave 0.1 yards a second less ground, and the typical tackle's pressures fell to 12.5 and 12.8 a season at the NFL (main 14.6).

Still off (`GAPS.md`, Engine): linebackers' blitzes get home half as often as real (the typical team's 0.058 and 0.068 pressures a blitz, real 0.140), with a lineman on 77% of them; the Will's blitz gets home a quarter as often as the Mike's; a defensive back's rush almost never gets home when nobody blocks him; edges get fewer pressures than tackles; at FBS the first tackle's Finesse Rush +15 adds sacks but no pressures past the noise; NFL sacks are still a third short of real, now mostly the passer's quick clock (67% and 72% of throws inside 2.5 s, real 50%), lane EG7's. The Data section counts a blitz only when he was blocked or got pressure (`GAPS.md`, Logic).

## Short yardage and long runs (scheme-fit lane SF9, items 8 and 9, 2026-11-21)

Design: `docs/design/scheme-fit.md`, items 8 and 9. On third and fourth down with 2 or less to go, real NFL backs convert 66.9% of their designed runs and quarterbacks 82.7% (nflverse 2024; quarterbacks 78.9% over 2022-24, the spec's 79%) (item 8). Backs' designed runs of 20+ yards are 2.2 to 2.4% of real carries and runs of 10+ 10.6%, and a burner's speed should then be worth what it really is (item 9). Item 8 is built. Item 9 is traced and stopped: its fix is the open-field tackle, which reaches the catch and the returns too, past the lane's spec (below).

How it was measured: `match_check` with `AFM_RUNDIAG=1` and the lane's new SF9 read-out (backs' designed runs: the share gaining k yards or more, wide of the tackles and inside, who ends them by length, missed tackles, short yardage by distance, box and field, and quarterbacks' short yardage, each beside nflverse 2024, with FTN's 2024 charting for sneaks), 4,000 games at the NFL and FBS on seed 11, main 3a04dae and after, and every variant below on the same NFL games; `match_check` at the NFL, FBS and high school on seeds 1 and 2 (2,000 games, `AFM_GAPS=1`); `fit_check`'s typical arms in all 12 contexts on the audit's seeds, main and after.

What was wrong on main:

- **A linebacker filled past the sticks** (item 8). He fills to 2.6 yards past the line on a run and holds at 2.1 once he is nearly on the runner (minor bug 164, bug 305), whatever the distance. On third and 1 he met the back past the line to gain, so his stop there was a first down. NFL backs converted 74.7% of their designed runs on third and fourth down and 2 or less (real 66.9%): to go 1 78.1% (69.1%), to go 2 65.5% (60.8%), against a 6-, 7- and 8-man box 75.9%, 75.8% and 76.5% (68.2%, 69.4% and 62.0%). Linebackers ended 20.0% of those runs, 2.95 yards past the line (real 24.5% at 2.17), and on third and 1 9.6% of the backs' runs gained nothing (real 21.0%). FBS backs converted 76.5%.
- **Long runs half of real** (item 9). Backs' designed runs of 10+ are 8.85% of carries (real 10.4% in 2024) and of 20+ 1.02% (2.26%), while runs of 5 to 9 yards are 32.3% (24.5%): the middle is fat and the tail thin. Of the runs that reach 10, 11.5% go on to 20 (real 21.8%). Safeties end 49.2% of the 5-9 yard runs (real 23.3%) and 73.6% of the 10-19 (46.8%). Inside the tackles backs gain 3.92 a carry (real 4.26), 6.8% go 10+ (9.6%) and 0.81% 20+ (1.93%); wide of them 5.25 (4.72), 13.3% (13.5%) and 1.47% (3.69%).

What changed (`game/scrimmage.rs`, `lb_fill`; the size proposed, not confirmed):

- **A linebacker plays the sticks** (item 8; `lb_fill`, `LB_FILL` 2.6, `LB_HOLD` 2.1, `LB_STICKS` 0.25). On third and fourth down his fill, his hold and the depth of his flow over the top stop a quarter yard short of the line to gain when that is nearer: on third and 1 he fills to 0.75 yards past the line, on third and 2 to 1.75. Every other down is as before.

Short yardage, 4,000 games on seed 11 (main > after; real nflverse 2024):

| | NFL | FBS | real NFL |
|---|---|---|---|
| backs, 3rd and 4th and 2 or less | 74.7% > 66.9% | 76.5% > 70.9% | 66.9% |
| to go 1 | 78.1% > 69.9% | 81.9% > 75.0% | 69.1% |
| to go 2 | 65.5% > 58.7% | 65.0% > 62.2% | 60.8% |
| 6-, 7- and 8-man box | 75.9, 75.8, 76.5% > 69.7, 68.0, 68.2% | | 68.2, 69.4, 62.0% |
| linebackers' stops, share and yards | 20.0% at 2.95 > 29.3% at 1.85 | | 24.5% at 2.17 |
| to go 1, no gain | 9.6% > 15.6% | | 21.0% |
| quarterbacks | 85.1% > 84.7% | 84.1% > 83.0% | 82.7% (2022-24 78.9%) |
| sneaks | 88.8% > 88.2% | 89.1% > 88.7% | 85.2% (FTN) |
| fourth down conversion, all plays | 53.3% > 52.0% | 51.1% > 50.9% | 53.7% |
| third down conversion | 44.6% > 43.7% | 41.7% > 41.0% | 39.8% (FBS 40.3%) |

The league (2,000 games a seed, main > after):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | FBS seed 2 | high school seed 1 | high school seed 2 | real NFL |
|---|---|---|---|---|---|---|---|
| points a team game | 26.95 > 26.77 | 28.05 > 28.04 | 25.62 > 25.51 | 25.81 > 25.72 | 20.61 > 20.42 | 19.82 > 19.53 | 22.51 (FBS 26.97) |
| yards a carry | 4.40 > 4.36 | 4.25 > 4.24 | 4.80 > 4.78 | 4.66 > 4.63 | 5.60 > 5.60 | 5.23 > 5.25 | 4.50 (FBS 5.12) |
| third down conversion | 45.2 > 44.4 | 46.1 > 45.4 | 42.1 > 41.6 | 42.5 > 41.5 | 40.2 > 39.7 | 40.9 > 40.3 | 39.8 |
| fourth down conversion | 54.7 > 52.4 | 55.0 > 53.5 | 51.9 > 50.6 | 52.2 > 50.9 | 49.3 > 47.7 | 50.8 > 49.5 | 53.7 |
| fourth down tries a team game | 1.52 > 1.54 | 1.49 > 1.52 | 1.88 > 1.92 | 1.87 > 1.93 | 1.45 > 1.44 | 1.46 > 1.52 | 1.46 |

The typical team (`fit_check`'s typical arm in each of the 12 contexts, team 0 of the league; FBS seeds 151 and 171 at 3,000 games an arm, NFL 161 at 2,400; main > after, the range over the contexts): on third and fourth down and 2 or less its backs' and other runners' runs convert NFL 77.2-79.4% > 66.5-69.2% (real 67% for backs), FBS 81.3-83.6% and 81.3-82.9% > 74.7-76.1% and 72.5-74.8%; against its defense NFL 73.1-78.8% > 64.3-70.2%, FBS 75.4-80.7% and 76.7-81.4% > 69.8-72.2% and 69.6-73.0%. Its quarterbacks' runs stay (NFL 83.8-90.0% > 83.6-90.8%, FBS 81.5-89.7% and 85.3-92.4% > 81.3-89.6% and 82.8-92.4%; real 79%), and so do its backs' long runs (NFL 20+ 0.97-1.17% > 0.95-1.17%, 10+ 6.8-8.2% > 6.7-8.3%; FBS 20+ 1.29-1.65% > 1.25-1.68%).

Why:

- **Backs convert at the real rate** (item 8). A linebacker who meets the back short of the sticks makes a stop, so linebackers end 29.3% of short-yardage runs at 1.85 yards (real 24.5% at 2.17) and the line's share falls toward real (tackles 20.7% to 15.3%, real 16.8%). Each distance and box comes to its real rate, the 8-man box still 6 points high. The no-gain share on third and 1 rises from 9.6% to 15.6% (real 21.0%), and runs of 6+ on it fall from 28.0% to 24.3% (16.7%): the back still breaks past the sticks more often than real, item 9's open field.
- **The quarterback's sneak barely moves.** His sneak is over the line before a linebacker's fill reaches it: 88.2% (real 85.2%). Linebackers lined up at 3 yards on these downs (4.5 to 4.8 today) stopped sneaks at the real rate (84.9%), but backs then converted 75.8% (main 74.7%), so it was dropped; why a linebacker nearer the line stops fewer backs was not looked into (`GAPS.md`). Quarterbacks' other short-yardage runs are 6% of theirs (real 27%) and convert 33% (real 74-76%): designed quarterback runs, lane SF10.
- **The league moves a little toward real.** Third down falls 0.5 to 1.0 points at every level (NFL 44.4% and 45.4%, real 39.8%), fourth down 1.3 to 2.3 points (NFL 52.4% and 53.5%, real 53.7%), and points 0.0 to 0.3 a team game; every total stays inside its test band. Long runs don't move (backs' 10+ 8.81%, 20+ 1.03% on seed 11).

Item 9, traced and stopped. Each variant on the same 4,000 NFL games (seed 11; main 10+ 8.85%, 20+ 1.02%, 20+ of 10+ 11.5%, safeties end 16.5% of the 20+ runs, yards after the catch 5.24, points 26.27; real 10.4%, 2.26%, 21.8%, 39.8%, 5.20 and 22.51):

- **Why.** Two things hold the back inside 10 yards. Every deep back fits the run at 9.75 yards and attacks once the runner is 4.75 past the line (`defend`, the deep back's fit), whatever the coverage or where the run goes, so both safeties come down to the same depth on every run. And once a tackler is squared up 0.4 to 5 yards in front of the carrier, he shuffles to the carrier's line at 4 times the gap a second, up to his top speed (`game/sim.rs`, `pursue_cap`, the breakdown), so the carrier can't get round him: deep safeties' head-on tackles miss 6.7% of the time (33,029 on 191,770 runs), and safeties miss 4% of their tries on 5-9 yard runs.
- **The fit moved, the wall moved with it.** The deep fit at 12 yards: 10+ 15.4%, 20+ 1.07% (the runs reach 10 and stop there). Attacking at 7: 11.9% and 1.29%. A one-high safety as the last man and two-high safeties split by the run's side: 12.3% and 1.07%. The rotated-down safety his own fit (2.5 and 6.5 yards): 8.72% and 1.30%, at 4.26 yards a carry (main 4.44, real 4.50). The box count out to 9.5 yards: 9.04% and 1.33% at 4.28. The deep back coming down at full speed before the runner is through (0.6 of it today): 10.2% and 2.66%, but 42% of the 20+ runs went 40+ (real 25%) at 4.88 a carry and 130 rushing yards a team game (real 118).
- **A later read did nothing.** The tackler reading the carrier's cut 0.15 to 0.35 s late, or his spot 0.25 s late: 20+ 1.01% to 1.05%; the late read in the chase too, 1.30%. Head-on tackles missed more (their angle term -0.3 to +0.3): 1.25%.
- **Only the open field opens it.** A squared-up tackler shuffling at 55% of his top speed: 10+ 9.99%, 20+ 1.88%, 20+ of 10+ 18.8%. At 1.5 times the gap a second: 10.1%, 2.17% and 21.6%. But the same tackle meets receivers after the catch: yards after the catch rose to 5.75 and 5.73 a catch (real 5.20), pass yards 237 to 248 and 247 a team game, rushing yards to 127 and 131 (real 118), points to 28.62 and 29.04, and safeties ended 10% of the 20+ runs (real 40%).
- **What it needs** (Cain chose this as its own lane on 2026-11-21, lane SF9b, straight after SF10; its sizes proposed, not confirmed; built the same day, "The open-field tackle" below). The open-field tackle as one piece for runs, the catch and returns (the return breakaways are short too, `GAPS.md`): a squared-up tackler gives ground to the carrier's cut by his own and the carrier's ratings rather than a near-perfect shuffle, sized so the backs' tail, yards after the catch and returns land on real together, with the deep safeties' fit read by the coverage and the wide run's stuffs and sideline (below). The burner arms (`fit_check`'s `RB1-pg-fast` and the rest) were not run, since the tail did not move.

Also seen on the way (`GAPS.md`): wide runs are 32% of the backs' runs (real end-gap runs 20%) and are stuffed for no gain or a loss 11.6% of the time (real 23.2%), linebackers making 2.4% of those stuffs (27.7%); wide runs of 1-4 yards end out of bounds 0.1% of the time (real 12.8%) and of 5-9 3.7% (19.4%).

The coaches' call table (`call_values.csv`) is kept: its snaps are first and 10 (`flow::bare_game`), where nothing changed. The analysts' tables wait for SF10 with the other refits (`docs/design/scheme-fit.md`, every game lane).

Speed (`match_check`, 2,000 games on seeds 1 and 2 at each level, main and the lane in turn on an otherwise quiet machine, the order swapped between seeds; the tool's own time): the NFL +3.9% (pairs +4.1% and +3.7%), FBS -5.3% (-5.6% and -5.0%), high school -2.9% (+1.8% and -7.4%), inside a pair's noise. The change is one comparison a tick for each linebacker.

Still off (`GAPS.md`, Engine): long runs half of real (item 9, above); quarterbacks' sneaks 3 points high and the linebacker's alignment trade-off; short-yardage runs of 6+ still 7.6 points high on third and 1; wide runs short of real stuffs and the sideline.

## The roster shapes the call (scheme-fit lane SF10, items 10, 11 and 23, 2026-11-21)

Design: `docs/design/scheme-fit.md`, items 10, 11 and 23, and engine gaps item 10. Cain: "the roster should always determine playcall": every call, run or pass, leans to what the caller's own players win, as the engine pays them, a sharper caller harder, with the situation, the scheme, the looks and today's results still counting (item 10). AI staffs put on a short-yardage back and a third-down back where the roster has one (item 11). Personnel, the man and pressure lean, the blitz lean and the quarterback's runs read the roster, and a good free safety opens up the playbook (item 23, Cain's addition). Designed quarterback runs (engine gaps item 10: 0.54 a team game on the test rosters, real 1.69) are measured on the world's rosters. The lane also rebuilds the coaches' call table on typical teams (minor bug 405) and refits the analysts' four models now that the physics lanes are in.

How it was measured: `fit_check` on the audit's NFL seed 161 at 2,400 games an arm, main bbaa51c and after, on 26 of the audit's arms (one man's rating +15, the free safety's four coverage reads +15 together, a back's weight at 235 or 195 pounds, three corners built for man), with six new counts in the tool (the backs' gap runs and wide runs, the quarterback's designed runs, who is on the field on third and fourth down with 2 or less and with 4 or more to go, and the defense's single-high calls); `match_check` at the NFL, FBS and high school (2,000 games, seed 1, `AFM_GAPS=1`) and on world seed 1's 32 NFL clubs (`AFM_AB_WORLD`), main and after; and a variant of the branch with the roster's lean and the situational backs turned off, on the same games, to split the rebuilt call table's share from the lean's.

What was wrong on main:

- **The call read nothing of the roster but a burner and the passer's legs** (items 10 and 23). The run call read the scheme, the short-yardage cuts, the promises, the what-beats-what table and today's results; the pass call a burner (deep concepts × 1 + 0.3 × burner) and how much the passer runs; personnel the scheme's table; the coverage the head coach's background; the blitz the linebackers' and corners' weight. On `fit_check` a man's +15 moved the call's shape only by its noise: three corners built for man (Man Coverage +12, Zone Coverage -12) +0.06 points of man coverage, the passer's Arm Strength +15 +0.25 air yards a throw (his own reads), the second and third tight ends' Run Blocking +15 -0.15 and +0.03 points of 12 and 13 personnel.
- **No situational backs** (item 11). AI backs rotated on fatigue only (`flow.rs`, the back's 0.60 threshold); who the second back was didn't decide when he came on.
- **The call table's teams weren't typical** (minor bug 405). `call_values` played its cells with one fixed team whose first tight end sat 17.4 points under the typical starter's Catching, and the committed table's faked rows were each straight row plus a fake's change from another run (`tools/call_values/compose.py`).

What changed (`game/roster_fit.rs`, new; `game/calling.rs`; `game/flow.rs`; `game/synthetic.rs`; `data/roster_values.csv`, new; `data/call_values.csv`; `afm-tools`'s `call_values`; every size proposed, not confirmed):

- **What each call gains from his own men, measured** (item 10's "how fit is measured"). `call_values roster 100000` plays the call table's two typical NFL teams with every watched man at the typical man's numbers, then on each of 100,000 draws moves every watched rating of one side's men by U(-18, +18) points and each man's weight by U(-8%, +8%), and plays one snap of every cell: each pass concept straight and off the fake, each run, each personnel group's runs and throws, the back on third and short and on third and long (how often the snap converts), each look of the call table and base or nickel against three receivers. A weight is the least-squares slope of the cell's value (the call table's yards: capped at 40, less 45 for a turnover) on a rating's deviation at a slot; each kind of cell shares a pair's weight unless they differ past their noise (DerSimonian-Laird pooling, a chi-square test at 5%), and a weight is kept only past 2.5 times its noise, so a rating the engine doesn't pay reads nothing. 2,840 weights in 107 cells on 179 slot-and-rating pairs (`data/roster_values.csv`, about 13 minutes on 4 cores).
- **The typical man at each place on the depth chart** (`synthetic::typical_at`, `typical_fb`). A team's men are read about the level's typical man at their place (its first, second and third tight end about the typical first, second and third, the fullback about the typical fullback), the k-th man on each of the 64 synthetic teams' charts, so a team like its level's typical one leans nowhere (`tests::roster_fit`).
- **The caller leans by his creativity** (topic 6.2, "calls that fit his players"; `trust`, 0 at 1, 0.12 at 10, 0.55 at 20, the look table's curve). On every snap the men who can go and the back his staff puts on for the down (`Game::off_fit`, `def_fit`): a concept × exp(trust × what it gains with his men), a play-action concept by its faked play; a run × exp(trust × 1.5 × its gain), the look table's run size; a personnel group × exp(trust × its gain on the call's runs or throws); a coverage × exp(-trust × what it gives up with his men); the nickel and the linebacker blitz on their odds by what they save (`lean_odds`; Cover 0's blitz as before). What every option shares cancels, and the scheme, the situation, the looks and today's results weigh as before.
- **Situational backs** (item 11; `Game::situational_back`, `roster_fit::back_value`, `SIT_EDGE` 0.01). On third or fourth and 2 or less (or inside the 3) and on a passing down, an AI staff puts on the back with whom the snap converts most often by the table, among the backs fresh enough to go in, when he converts more often than the depth chart's back by a point of the chance; your own team plays your depth chart and packages (since lane EG7, only on the snaps you call yourself: on the snaps your staff calls for you it puts its back on as any staff does).
- **The call table on typical teams** (minor bug 405; `call_values 2000`). Both teams of the tool are the NFL's typical team (`fit::base_team`, the West Coast and a 4-3 and 3-4 defense), every man at the typical man's numbers, and every row, straight, faked and run, comes from the same run, so `compose.py` is gone. Against main's table the cells move 2.66 yards on average (straight throws 2.46, faked 3.21, runs 1.10; 2.14 within a row once each row's own level is taken out). Spacing against Cover 1 robber, the cell bug 405 named, gives 0.59 yards (main's table 1.11).
- **The analysts' models refitted** on the branch (none feeds play): expected completions (`xcomp_fit 600`; the old weights read CPOE +1.5 to +3.0 on today's engine), expected rush and YAC (`xyards_fit 600`), expected pass rate (`xpass_fit 600 7`) and the fourth-down, punt, kick and win expectancy tables (`decide_fit 1500 1`).

The audit's arms (`fit_check`, NFL seed 161, 2,400 games an arm on the same games as its context's typical arm; each change on team 0 against its typical arm, main > after, the after side ± its standard error over the 40 blocks):

| arm | what the call should do | main | after |
|---|---|---|---|
| three corners built for man (Man Coverage +12, Zone Coverage -12; West Coast) | lean to man | man +0.06 points of calls, single-high +0.33, points against +0.71 a game | man +7.31 ±0.16, single-high +3.50 ±0.24, points against -0.13 ±0.30 |
| the nickel corner's Man Coverage +15 | lean to man | man -0.05 | +2.60 ±0.16 |
| the first corner's Man Coverage +15 | lean to man | man +0.23, points against -0.06 | +1.70 ±0.15, -0.75 ±0.23 |
| the passer's Arm Strength +15 (West Coast) | throw deeper | air yards a throw +0.25, the X's targets 20+ yards out +0.39 points, points +0.34 | +0.46 ±0.05, +0.92 ±0.40, +1.27 ±0.26 |
| the passer's Deep Accuracy +15 | throw deeper | air -0.02, points +0.60 | +0.10 ±0.05, +1.32 ±0.28 |
| the X receiver's Speed +15 | throw deep to him | his targets 20+ out +1.10 points, points -0.17 | +1.38 ±0.39, +0.39 ±0.27 |
| the left tackle's Pass Blocking +15 | throw more, deeper | points -0.14 | +0.41 ±0.26 |
| the second tight end's Run Blocking +15 (a 12 personnel scheme) | more 12 | 12 personnel -0.15 points of snaps | +0.22 ±0.23 |
| the third tight end's Run Blocking +15 (a 13 personnel scheme) | more 13 | 13 personnel +0.03 | +0.29 ±0.21 |
| the first back at 195 pounds (power gap) | the second back on in short yardage | the second back on -0.80 points of short-yardage snaps | +36.0 ±0.9 |
| the first back at 235 pounds | the first back stays on | -0.53 | +1.07 ±0.83 |
| the second back's Pass Blocking +15 | a third-down back | the second back on third and long +1.35 points | +0.56 ±0.59 |
| the first back's Leg Drive +15 (power gap) | more gap runs | gap runs -0.12 points of his carries, points +0.12 | +0.21 ±0.12, +0.53 ±0.21 |
| the passer's Speed +15 (West Coast; spread option) | more designed runs | +0.01 and +0.64 designed runs a team game | +0.01 ±0.02 and +0.62 ±0.05 |
| the free safety's Zone Coverage, Play Recognition, Football IQ and Anticipation +15 (West Coast; man pressure) | open the playbook (Cain's addition) | single-high +0.24 and +0.17, blitz -0.26 and +0.10, points against -1.34 and -0.56 | -0.34 ±0.27 and +0.25 ±0.29, -0.19 and -0.31, -1.21 ±0.21 and -1.02 ±0.23 |

The league (`match_check`, 2,000 games on seed 1; main > the variant with the lean off > after, high school main > after; real NFL 2024, nflverse or FTN):

| | NFL test rosters | FBS test rosters | high school | world seed 1's NFL clubs | real NFL |
|---|---|---|---|---|---|
| points a team game | 26.77 > 26.77 > 26.75 | 25.51 > 25.47 > 25.68 | 20.42 > 20.56 | 28.58 > 28.03 > 28.33 | 22.51 (FBS 26.97) |
| yards a carry | 4.36 > 4.41 > 4.37 | 4.78 > 4.76 > 4.76 | 5.60 > 5.59 | 4.52 > 4.48 > 4.51 | 4.50 (FBS 5.12) |
| third down conversion | 44.4 > 44.0 > 44.3% | 41.6 > 41.8 > 41.7% | 39.7 > 40.3% | 45.3 > 45.3 > 45.3% | 39.8% |
| play action, of dropbacks without screens | 21.1 > 23.2 > 23.2% | 22.1 > 24.1 > 24.0% | 21.8 > 22.2% | 18.3 > 21.1 > 20.9% | 21.2% |
| screens off a fake, of screens | 34.6 > 21.0 > 21.4% | 32.2 > 20.7 > 21.4% | 25.4 > 21.4% | 35.8 > 19.3 > 19.9% | 27.3% |
| man coverage, of the home side's calls | 32.6 > 35.4 > 35.3% | 32.4 > 34.6 > 34.7% | 33.2 > 34.2% | 28.0 > 31.4 > 31.4% | 31% of dropbacks (NGS 2025; teams 18-45%) |
| throws 20+ yards downfield | 11.0 > 11.4 > 11.1% | 9.9 > 10.2 > 10.0% | | 11.0 > 11.3 > 12.3% | 11.5% |
| designed quarterback runs a team game | 0.74 > 0.72 > 0.75 | 1.20 > 1.23 > 1.21 | 1.46 > 1.43 | 1.70 > 1.63 > 1.66 | 1.69 |

Why:

- **The call now uses what its men win** (items 10 and 23). With three corners built for man the call is in man 7.3 points more often and single-high 3.5 points more (main +0.06 and +0.33), and what those corners cost on main, where the call stayed in zone (+0.71 points against a game), is gone (-0.13). One man's +15 pays more where the call can use it: a man corner's points against -0.06 > -0.75 a game, the passer's Arm Strength +0.34 > +1.27 points, his Deep Accuracy +0.60 > +1.32, a fast X receiver -0.17 > +0.39, the left tackle's Pass Blocking -0.14 > +0.41, a power back's Leg Drive +0.12 > +0.53. The big arm throws deeper (+0.46 air yards a throw, main +0.25), and the fast X draws more of his targets 20+ yards out (+1.38 points, main +1.10).
- **What the engine pays little leans little.** The table pays the second tight end's Run Blocking 0.016 yards a point on 12 personnel's runs and the third's 0.013 on 13's, about 0.2 yards a run at +15, and their hands nothing past the noise on those groups' throws, so two blocking tight ends lean 12 and 13 by about a standard error (+0.22 and +0.29 points of snaps). A passer's Speed pays 0.017 yards a point on the speed option, 0.008 on QB power and nothing on the zone read, so a fast passer runs no more in the West Coast (+0.01 designed runs a team game), and in the spread option its reads already give him his runs (+0.62, main +0.64). A back's Leg Drive and weight pay on no run in particular, and his Speed 0.010 on the toss and 0.008 on duo, so a back's build barely changes which run is called (the fast back's arms move the gap and wide shares by their noise).
- **A smart free safety leans to quarters** (Cain's addition). The table pays a free safety's Zone Coverage, Play Recognition, Football IQ and Anticipation most in quarters with four rushing (0.28 yards a snap less for +15 on all four), then in Cover 1 and Cover 3 match with a linebacker's blitz (0.17 and 0.15) and the robber (0.14), and nothing in the two-high looks; with the lean only as strong as that, his single-high share doesn't move past its noise (-0.34 ±0.27 in the West Coast, +0.25 ±0.29 in man pressure). "A good FS should open up the playbook" needs the engine to pay him more as the single-high man (`GAPS.md`).
- **Situational backs where the table pays them** (item 11). On third and short the table pays a back's weight 0.04 points of the conversion chance a pound and his Balance 0.03 a point, so a 195-pound first back gives way to the typical second back on 36 points more of the short-yardage snaps, and a 235-pound one stays on. On third and long it pays a back's hands and protection nothing past the noise (only his Leg Drive, 0.004 points a point), so no third-down back comes on (the second back's Pass Blocking +15: +0.56 ±0.59 points of those snaps).
- **The league's call mix moves with the rebuilt call table, not the lean.** The variant with the lean and the situational backs off moves as much as after (main > the variant here): on the test rosters play action rises 2.1 points of the dropbacks without screens (21.1% > 23.2%, real 21.2%), screens off a fake fall 13.6 points of the screens (34.6% > 21.0%, real 27.3%) and man coverage rises 2.8 points (32.6% > 35.4%, real 31%); on world seed 1's clubs the same three go 18.3% > 21.1%, 35.8% > 19.3% and 28.0% > 31.4%. The rebuilt table's faked rows come from the same run on the same typical team as its straight rows, where main's were each straight row plus another run's change from the fake, so a fake off a run pays what the engine gives it and a screen off a fake less. On the world's clubs play action and man come to real and screens off a fake go from 8.5 points over real to 7.4 under (`GAPS.md`); on the test rosters play action and man go 2 and 4 points past real, which no test band reads. Points, yards a carry and third down don't move past a seed's noise at any level.
- **The lean adds about 0.3 points on the world's clubs** (28.03 > 28.33 a team game, the test rosters about nothing) and deep throws 11.3% > 12.3% of throws (real 11.5%): the world's starting passers carry 9.1 points more Deep Accuracy than the test rosters', read about the typical man, so every club leans to the deep crossers, smash and the faked fades (`GAPS.md`, the typical starter isn't the world's).
- **Designed quarterback runs are at real on the world's clubs** (engine gaps item 10): 1.66 a team game on world seed 1's 32 clubs (main 1.70, real 1.69), whose passers' legs run like real ones; the test rosters' typical passers run 0.75 (main 0.74), so the gap the audit saw was the test rosters', and nothing more is built for it. On third and fourth down and 2 or less (`AFM_RUNDIAG=1`, 4,000 NFL games on seed 11) quarterbacks convert 85.2% of their runs (main 84.7%, real 82.7%) and backs 67.7% (66.9%, real 66.9%); 6% of the quarterbacks' runs there are not sneaks (real 27%) and those convert 21% (main 33%, on 109 and 125 runs; real 76%), the engine's play of those keepers, not the call (`GAPS.md`).

Speed: `match_check`, 2,000 games on seeds 1 and 2 at each level, main and the lane in turn on an otherwise quiet machine, the order swapped between seeds; the tool's own time. Working the fit out on every snap cost the NFL +4.9% (pairs +8.8% and +1.1%), FBS +5.5% (+8.4% and +2.7%) and high school +2.5% (+5.0% and 0.0%), so each side keeps the fit and the men it read (`Side::off_memo`, `def_memo`) and works it out again only when its men change, since a game's players never change. With it every game plays the same (`match_check`'s output is the same line for line at every level on both seeds), and the lane against main is the NFL -2.7% (+1.1% and -6.5%), FBS +1.2% (-2.5% and +4.9%) and high school +2.4% (+2.5% and +2.2%), inside a pair's noise.

Still off (`GAPS.md`): no third-down back, since third and long pays no back's hands or protection; a back's build barely changes which run is called (Leg Drive and weight pay on no run in particular, the burner's edge waits for item 9's open-field tackle); a smart free safety leans to quarters, not to single-high man and pressure (Cain's addition); the second and third tight ends' hands pay nothing on 12 and 13 throws; fast receivers on deep routes (the table pays a receiver's Speed on the shallow cross, smash and the bubble, not four verticals); screens off a fake 6 points under real on the rebuilt call table; quarterbacks' other short-yardage runs (6% of theirs, converting 21%); the world's passers lean deep (the typical starter isn't the world's); one table, measured at the NFL, serves every level; the run or pass split doesn't read the roster (proposed, not confirmed: item 10's bullets name which run and which throw, not how often each).

## The open-field tackle (scheme-fit lane SF9b, item 9, 2026-11-21)

Design: `docs/design/scheme-fit.md`, item 9, and lane SF9's trace ("Short yardage and long runs", above). Backs' designed runs of 20+ yards are 2.26% of real NFL carries, of 10+ 10.4%, and 21.8% of the runs that reach 10 go on to 20 (nflverse 2024); then a burner's speed should be worth what it really is (item 9's second half). Cain chose the open-field tackle as its own lane on 2026-11-21 ("Open-field lane before SF10", then "okay" to SF10 merging first): one piece for runs, the catch and returns, with the deep safeties' fit and the wide run's stuffs and sideline, measured against all three, and SF10's tables rebuilt on its engine. Every size below is proposed, not confirmed.

How it was measured: `match_check` with `AFM_RUNDIAG=1 AFM_GAPS=1`, the SF9 read-out and the lane's new rows for yards after the catch by length (beside nflverse 2024), 4,000 NFL games on seed 11, main 371fb53 and after, every variant on the same games; the league at the NFL, FBS and high school on seeds 1 and 2 (2,000 games, `AFM_GAPS=1`) and on world seed 1's 32 NFL clubs (`AFM_AB_WORLD`), main and after; `fit_check` on the audit's NFL seed 161 (2,400 games an arm): the first back's Speed +15 (0.14 s in the forty, every other rating held) and the drawn fast and slow backs (four men a band, 4.42 against 4.64 s) in power gap and wide zone, and SF10's 17 arms, main and after; real backs' 20+ runs against the forty with the draft slot held (nflverse play-by-play 2018-25, players and the combine, as `data/real-world/scripts/ab_real.py`), with and without where they carry held.

What was wrong on main:

- **A squared-up tackler mirrored the carrier** (lane SF9's trace). Once a tackler was 0.4 to 5 yards in front of the carrier and within 6, he shuffled to where the carrier's line met his at 4 times the gap a second, up to his full top speed (`game/sim.rs`, `pursue_cap`), so the carrier could seldom get round him: deep safeties' head-on tackles on backs' runs missed 6.7% of the time.
- **He squared up to every runner in front.** Whichever way the runner was going, a man in front broke down and shuffled, so the meeting at the safeties' depth was a duel of moves and the runner's speed never decided it: speed got a back to 10 yards, never from 10 to 20.
- **Every deep back fitted the run the same way.** At 9.75 yards, attacking once the runner was 4.75 past the line, coming down at 0.6 of his speed, whatever the coverage, his job or the run's side (`game/scrimmage.rs`, `defend`), so both safeties met the runner at the same depth on every run.
- **The rotated-down safety backed up.** At 8.1 yards (`ss_depth`), just outside the box count, he took the deep fit and dropped toward 9.75 before he came forward.
- **The carrier ran at 95% of his top speed** (`run_carrier`). One arm on the ball costs a sprinter 1-2% (Barr et al. 2015, international rugby players over 40 m with the ball in one hand). At 95% linebackers, who run about 2.5% under the typical back without a ball, ran backs down from behind: they ended 16.5% of the 20+ runs (real 7.2%).

What changed (`game/sim.rs`, `pursue_cap`, `run_carrier`; `game/scrimmage.rs`, `defend`, `deep_fit`):

- **He squares up only to a runner coming at him** (`SQUARE_UP` 0.7): the cosine between the runner's line and the line from the runner to him over 0.7, about 45 degrees, or the runner nearly still. A runner crossing his face or going away from him he races on his angle at full speed (the pursuit intercept, with the last man's deeper angle), so a faster runner beats it and a slower one is run down or pushed to the sideline.
- **Squared up, he shuffles by his feet and the carrier's cut** (`SHUFFLE` 0.65, `SHUFFLE_FEET` 0.01, `SHUFFLE_CUT` 0.005): sideways at most 0.65 of his top speed for a tackler with feet 60 (half Agility, 0.3 Tackling, 0.2 Pursuit) against a carrier with a cut of 70 (half Agility, half Elusiveness), 0.01 more a point of his feet and 0.005 less a point of the carrier's cut, held to 0.4-1.0 (his full top speed before).
- **The deep backs fit by their job in the call** (`deep_fit`; each as the runner's depth when he attacks, his depth until then and the share of his top speed he comes down at). A safety with the deep zone in a single-high shell (Cover 1, Cover 3, Cover 1 robber, Cover 3 match) is the last line: 7, 13 and 0.3 (`FIT_LAST`). A safety on the far side of the run (the runner a yard or more past the ball the other way) plays the cutback from depth: 6.5, 12 and 0.4 (`FIT_AWAY`). The rest fill the alley: 4.75, 9.75 and 0.85 (`FIT_ALLEY`). A safety's share moves 0.1 a step of his Downhill lean (`FIT_DOWNHILL`), and a back rolled into the box keeps 0.6 (`BOX_SHARE`).
- **A deep back already nearer the line than his fit holds his depth** there, so the rotated-down safety plays the run from 7.2 to 9 yards.
- **The ball carrier runs at 98.5% of his top speed** (`CARRY_PACE`; backs, receivers after the catch, returners and quarterbacks alike).
- **The tables on the new engine:** the coaches' call table (`call_values 2000`), the roster table (`call_values roster 100000`) and the analysts' four models (`xcomp_fit 600`, `xyards_fit 600`, `xpass_fit 600 7`, `decide_fit 1500 1`).

Backs' designed runs, the catch and returns (`match_check`, 4,000 NFL games on seed 11, main > after; real nflverse 2024):

| | main | after | real |
|---|---|---|---|
| 10+ yards, of carries | 8.71% | 10.56% | 10.4% |
| 20+ | 0.98% | 2.26% | 2.26% |
| 40+ | 0.30% | 0.51% | 0.56% |
| of the runs that reach 10, on to 20 | 11.2% | 21.4% | 21.8% |
| of the runs past 20, on to 40 | 30.3% | 22.5% | 24.6% |
| 5-9 yards, of carries | 31.8% | 28.2% | 24.5% |
| safeties end the 5-9, 10-19 and 20+ | 49.3, 74.1, 17.1% | 43.3, 56.4, 34.7% | 23.3, 46.8, 39.8% |
| linebackers end the 20+ | 16.5% | 12.2% | 7.2% |
| corners end the 20+, touchdowns of them | 28.1, 24.4% | 20.7, 21.5% | 24.2, 22.3% |
| inside the tackles: a carry, 10+, 20+ | 3.84, 6.5%, 0.76% | 3.99, 8.4%, 1.72% | 4.26, 9.6%, 1.93% |
| wide of them | 5.24, 13.4%, 1.44% | 5.63, 15.1%, 3.40% | 4.72, 13.5%, 3.69% |
| rushing yards a team game | 116.3 | 121.9 | 118.0 |
| yards after the catch | 5.14 | 5.17 | 5.20 |
| catches going 1-4, 10-19 and 20+ after the catch | 46.6, 9.8, 4.1% | 45.8, 10.4, 3.9% | 34.3, 14.3, 3.9% |
| kickoff returns of 40+, punt returns of 20+ | 2.5, 4.2% | 2.7, 4.8% | 5.0, 8.0% |
| points a team game | 25.93 | 26.61 | 22.51 |

The burner (`fit_check`, NFL seed 161, 2,400 games an arm; points of carries for the first back; real backs from nflverse 2018-25 at the same draft slot, per the same gap in the forty):

| | main | after | real |
|---|---|---|---|
| Speed +15 (0.14 s), power gap and wide zone: 20+ | +0.3, +0.3 | +0.5, +0.4 | +0.67, with where they carry held +0.51 |
| the same: 10+ | +1.0, +0.9 | +0.8, +0.8 | +1.09 |
| the same: yards a carry | +0.25, +0.17 | +0.32, +0.30 | |
| the same: points a game | +0.41, +0.03 | +0.47, +0.58 | |
| drawn 0.22 s faster (4.42 against 4.64 s, 206 against 239 pounds), as recruited: 20+ | +0.1 ±0.3, +0.0 ±0.4 | +0.6 ±0.4, +0.8 ±0.3 | +1.06 (0.52 to 1.61), held +0.80 (0.22 to 1.39) |
| the same: 10+ | -0.3, -0.4 | +0.5, +1.1 | +1.71 |
| the same: of the runs that reach 10, on to 20 | +2.1, +1.1 | +4.1, +5.0 | +6.3 |
| the same: yards a carry, before contact | -0.06, -0.09; +0.26, +0.24 | +0.14, +0.32; +0.44, +0.61 | +0.28 over expected (the spec) |

SF10's arms on the new engine (`fit_check`, NFL seed 161, 2,400 games an arm, each change on team 0 against its typical arm on the same games; main 371fb53 > after, the after side ± its standard error over the 40 blocks; main's side is SF10's own "after" column within a few hundredths):

| arm | measure | main | after |
|---|---|---|---|
| three corners built for man (West Coast) | man, single-high (points of calls), points against a game | +7.32, +3.51, -0.13 | +7.39 ±0.19, +3.33 ±0.30, -0.52 ±0.21 |
| the nickel corner's Man Coverage +15 | man | +2.59 | +2.57 ±0.18 |
| the first corner's Man Coverage +15 | man, points against | +1.70, -0.75 | +1.92 ±0.17, -0.96 ±0.22 |
| the passer's Arm Strength +15 | air yards a throw, the X's targets 20+ out (points of his targets), points | +0.46, +0.88, +1.27 | +0.42 ±0.05, +0.89 ±0.46, +0.87 ±0.28 |
| the passer's Deep Accuracy +15 | air yards, points | +0.10, +1.32 | +0.18 ±0.05, +0.66 ±0.25 |
| the X receiver's Speed +15 | his targets 20+ out, points | +1.34, +0.39 | +1.24 ±0.43, -0.11 ±0.29 |
| the left tackle's Pass Blocking +15 | points | +0.41 | -0.28 ±0.22 |
| the second tight end's Run Blocking +15 (a 12 personnel scheme) | 12 personnel, points of snaps | +0.22 | +0.07 ±0.23 |
| the third tight end's Run Blocking +15 (a 13 personnel scheme) | 13 personnel | +0.29 | +0.21 ±0.28 |
| the first back at 195 pounds (power gap) | the second back on, points of the short-yardage snaps | +36.0 | +33.5 ±0.7 |
| the first back at 235 pounds | the same | +1.1 | +3.4 ±0.9 |
| the second back's Pass Blocking +15 | the second back on, points of the third and long snaps | +0.57 | +0.75 ±0.48 |
| the first back's Leg Drive +15 (power gap) | gap runs, points of the backs' runs; points | +0.27, +0.53 | +0.29 ±0.17, -0.31 ±0.19 |
| the passer's Speed +15 (West Coast; spread option) | designed runs a team game | +0.01 and +0.62 | -0.00 ±0.02 and +0.57 ±0.04 |
| the free safety's Zone Coverage, Play Recognition, Football IQ and Anticipation +15 (West Coast; man pressure) | single-high, blitz (points of snaps), points against | -0.34 and +0.24, -0.19 and -0.31, -1.21 and -1.02 | -0.13 ±0.26 and -0.18 ±0.26, +0.06 and +0.06, -1.09 ±0.21 and -0.93 ±0.22 |
| the first back's Speed +15 (power gap; wide zone) | wide runs, points of the backs' runs; his carries a game | -0.04 and +0.40, +0.28 and +0.32 | +0.03 ±0.08 and +0.56 ±0.24, +0.44 ±0.11 and +0.26 ±0.11 |

The league (`match_check`, 2,000 games a seed, main > after; real NFL 2024, nflverse):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | FBS seed 2 | high school seed 1 | high school seed 2 | real NFL |
|---|---|---|---|---|---|---|---|
| points a team game | 26.75 > 27.46 | 27.89 > 28.74 | 25.68 > 26.34 | 25.44 > 26.67 | 20.56 > 21.50 | 19.45 > 20.33 | 22.51 (FBS 26.97) |
| yards a carry | 4.37 > 4.60 | 4.29 > 4.38 | 4.76 > 4.96 | 4.63 > 4.83 | 5.59 > 5.89 | 5.24 > 5.48 | 4.50 (FBS 5.12) |
| runs of 10+, of carries | 7.2 > 9.6% | 6.9 > 8.7% | 11.7 > 12.2% | 11.3 > 11.5% | 18.9 > 17.6% | 16.6 > 15.1% | 11.6% (FBS 14.5%) |
| runs of 10-19 yards | 8.1 > 8.7% | 7.8 > 8.0% | 12.6 > 11.0% | 12.3 > 10.5% | 19.2 > 15.5% | 17.1 > 13.5% | 8.2% |
| runs of 20+ yards | 1.1 > 2.2% | 1.1 > 2.0% | 1.3 > 2.5% | 1.1 > 2.4% | 1.7 > 3.7% | 1.5 > 3.1% | 2.3% |
| yards after the catch | 5.03 > 5.02 | 5.30 > 5.30 | 6.55 > 6.61 | 6.81 > 6.95 | 7.03 > 7.20 | 7.06 > 7.22 | 5.20 |
| third down conversion | 44.3 > 44.0% | 45.5 > 45.2% | 41.7 > 41.4% | 42.0 > 41.4% | 40.3 > 39.1% | 40.8 > 40.1% | 39.8% |
| kickoff returns of 40+ | 2.7 > 2.9% | 2.5 > 2.6% | 0.8 > 0.9% | 1.0 > 1.0% | 0.5 > 0.7% | 0.6 > 1.0% | 5.0% |
| punt returns of 20+ | 4.5 > 5.1% | 4.0 > 4.9% | 4.6 > 5.4% | 4.9 > 5.6% | 4.8 > 6.3% | 4.6 > 5.3% | 8.0% |

World seed 1's 32 NFL clubs (`AFM_AB_WORLD`, 2,000 games on seed 1, main > after; real nflverse 2024): backs' designed runs of 10+ 9.49% > 10.82% (real 10.4%), of 20+ 1.12% > 2.49% (2.26%), of the runs that reach 10 on to 20 11.8% > 23.0% (21.8%), of those past 20 on to 40 27.2% > 22.5% (24.6%), safeties ending the 20+ 16.6% > 31.7% (39.8%); yards a carry 4.51 > 4.75 (4.50), inside the tackles 3.96 > 4.08 (4.26) and wide of them 5.84 > 6.35 (4.72); rushing yards 130.9 > 137.2 a team game (118.0), yards after the catch 5.59 > 5.60 (5.20), points 28.33 > 29.53 (22.51), third down 45.3% > 45.1% (39.8%); kickoff returns of 40+ 4.4% > 4.5% (5.0%), punt returns of 20+ 5.1% > 6.7% (8.0%); backs' yards a carry over 204-carry blocks spread 0.53 > 0.69 (real 0.57).

Why:

- **Speed now decides the meeting in the open.** A tackler squares up only to a runner coming at him (`SQUARE_UP`); one crossing his face or past him he races on his angle, so a faster back beats the angle and a slower one is caught. Of the runs that reach 10, 21.4% go on to 20 (main 11.2%, real 21.8%), and the drawn fast backs take 4.1 and 5.0 points more of theirs on to 20 than the slow (main 2.1 and 1.1, real 6.3). The first back's Speed +15 adds 0.5 and 0.4 points of 20+ runs (main 0.3 and 0.3; real 0.51 with where they carry held, 0.67 raw), and backs drawn 0.22 s faster as recruited +0.6 and +0.8 (main +0.1 and +0.0), inside the real band (+1.06, 0.52 to 1.61) and at its usage-held +0.80.
- **The tail at real with the right man at the end of it.** The deep middle safety stays deep and comes down slowly as the last line (`FIT_LAST`), so of the runs past 20 he ends 34.7% (main 17.1%, real 39.8%) and 22.5% go on to 40 (main 30.3%, real 24.6%); a deep back coming down at full speed made 42% of them go 40+ (lane SF9). The alley player still fills at 0.85 of his speed, so 5-9 yard runs fall from 31.8% to 28.2% of carries (real 24.5%) and safeties end 43.3% of them (main 49.3%, real 23.3%).
- **Yards after the catch stay at real**, since the same rule meets receivers: a defender coming at the catch from in front squares up, one chasing from the side or behind races his angle. 5.14 > 5.17 a catch (real 5.20); loosening the shuffle alone, as lane SF9 tried, gave 5.75.
- **The carrier's pace.** At 98.5% of his top speed linebackers end 12.2% of the 20+ runs (main 16.5%, real 7.2%) and corners 20.7% (28.1%, 24.2%).
- **Returns move little** (kickoff returns of 40+ 2.5% > 2.7%, real 5.0%; punt returns of 20+ 4.2% > 4.8%, real 8.0%): every lever in this lane moved them by a few tenths, so the return's own wall (the cover men at the catch on punts, the kicker and two safeties on kickoffs, lane EG3's trace) holds them, not the open-field shuffle (`GAPS.md`).
- **The roster table pays the back's speed.** Rebuilt on the new engine, it pays the first back's Speed 0.091 yards a point summed over its 12 runs (main 0.055): outside zone 0.0103 a point (0.0028), the toss 0.0163 (0.0100), inside zone 0.0097 (0.0051), counter 0.0090 (0.0020). Every run pays it more, so a burner leans the call to runs (his carries +0.44 and +0.26 a game, main +0.28 and +0.32) but barely to the wide ones (+0.56 ±0.24 points of the backs' runs in wide zone, +0.03 in power gap).
- **Inside the tackles the tail is real; wide of them it runs past real.** On world seed 1's clubs 1.92% of the inside runs go 20+ (real 1.93%) and 4.27% of the wide ones (3.69%), at 6.35 yards a carry wide (main 5.84, real 4.72), since only 8.0% of the wide runs are stuffed (real 23.2%): the wide run's stuffs and sideline are what the open field doesn't reach (below, `GAPS.md`). Yards a carry go 4.51 > 4.75 there (real 4.50), and on the test rosters 4.37 > 4.60 and 4.29 > 4.38.
- **The league: the runs past 20 double at every level and points rise 0.7 to 1.2 a team game.** The NFL test rosters 26.75 > 27.46 and 27.89 > 28.74 (real 22.51), FBS 25.68 > 26.34 and 25.44 > 26.67 (real 26.97), high school 20.56 > 21.50 and 19.45 > 20.33, the world's clubs 28.33 > 29.53. At FBS and high school the 10-19 yard runs fall 1.6 to 3.7 points, since the alley player comes down sooner and the last man stays deep. Every total stays inside its test band.
- **SF10's arms keep their shape.** Every call's lean moves within its noise: three corners built for man still lean 7.4 points to man and 3.3 to single-high, the big arm still throws 0.42 yards deeper, a 195-pound first back still gives way on 33.5 points more of the short-yardage snaps. Points move by up to 0.8 on single arms (the passer's Deep Accuracy +1.32 > +0.66, the first back's Leg Drive +0.53 > -0.31), but the typical arm's own games move a context's arms together: in the West Coast the six arms that change nothing on its offense (the corners, the free safety, the second back's Pass Blocking, the passer's Speed) score 0.27 a game under it here and 0.12 over on main, and in power gap the eight drawn backs 0.37 under (main 0.18 over). With that taken out the passer's Arm Strength, his Deep Accuracy, the X's Speed, the left tackle's Pass Blocking and the back's Leg Drive move -0.01, -0.27, -0.11, -0.30 and -0.29 against main, inside the noise.

Tried and dropped, each on the same 4,000 NFL games: the carrier's pace alone at 0.97, 0.985 and full speed, before the square-up rule (the 40+ share of the runs past 20 38%, 41% and 42.5%, real 24.6%; points up to 27.8); the square-up cone at 0.5 and 0.85 (20+ 1.81% and 1.71%, against 1.77% at 0.7 in the same build: the cone's width barely matters); the last man's lead at 1.2 and 1.6 (`LAST_MAN_LEAD`, 1.4 kept: 20+ 1.59%, and 2.04% with yards after the catch 5.30); the alley filling at 0.7 of his speed (20+ 1.38%); the alley later, at 5.5 and 10.5 yards (10+ 11.7%); the last line and the far safety deeper, at 14 and 13 yards (20+ 1.78%, the tail unchanged); the last line's and the far safety's shares at 0.4 and 0.4 (20+ 2.10%) and at 0.35 and 0.35 (2.29%, within the noise of the 0.3 and 0.4 kept, 2.25% on the old tables).

Speed (`match_check`, 2,000 games on seeds 1 and 2 at each level, main and the lane in turn on an otherwise quiet machine, the order swapped between seeds; the tool's own time): the NFL +0.1% (pairs +3.3% and -3.1%), FBS -2.6% (-1.5% and -3.6%), high school -1.9% (0.0% and -3.7%), inside a pair's noise.

Still off (`GAPS.md`): the wide run's stuffs and sideline (wide runs stuffed 11.6% of the time, real 23.2%, linebackers making 2.3% of those stuffs, real 27.7%; wide runs of 1-4 yards out of bounds 0.1%, real 12.8%): the open-field tackle doesn't reach them, since those runs end inside the tackle box before the open field, so they need the wide run's path and the defense's force and flow; returns' breakaways; safeties still end 43% of the 5-9 yard runs (real 23%) and 56% of the 10-19 (47%), linebackers 12% of the 20+ (7%); catches going 1-4 yards after the catch 45.8% (real 34.3%) and 10-19 10.4% (14.3%); backs' yards a carry spread over 204-carry blocks 0.84 on the test rosters (main 0.69, real 0.57) and 0.69 on world seed 1's clubs (main 0.53): the luck in it is at real (0.43 within one back, real about 0.42) and the lasting part wider (0.52 on the world's clubs, real about 0.39), so who the back is decides too much of his yards a carry; points.

## Fit scores from what wins in the engine (scheme-fit lane SF11, item 24, 2026-11-21)

Design: `docs/design/scheme-fit.md`, item 24: refit the world's fit scores from measured value per scheme and job, so installs and recruiting chase what wins, with the free and strong safety, the Mike, Will and Sam and the outside and slot corner apart (Cain: yes, job by job). The lane changes no game code, so `match_check` plays the same games in the same time; it changes what the world's staffs and recruits read (how it works in `docs/reference/how-it-works/staff-and-coaches.md`, systems and fit).

How it was measured: `fit_check values fbs 200000 151` (`afm-tools`, `fit/values.rs`; 39 minutes on 4 cores). Team 0 of the FBS test league is set to the level's typical team and plays the other 31 in turn under the typical staff; game k runs offense k mod 5, front (k/5) mod 2 and coverage family (k/10) mod 4. In each game 24 of its men (the passer, the first back, the fullback, the three receivers, the first tight end, the five linemen, both edges and inside men, the three linebackers, the three corners and both safeties) have each watched rating moved by a uniform draw of up to 18 points either way and their weight by up to 8%: 157 ratings and weights on offense, 159 on defense (each job's ratings the engine reads for his work there, the ones the old mixes weighed, Football IQ, and Communication for the passer, the center, the linebackers and the safeties). Each game is played twice on the same seed with every move turned the other way, so the opponent, the field and the game's own luck drop out of the pair (its two halves' points correlate 0.32). A rating's worth in a system is the least-squares slope of half the pair's difference in points scored (offense) or kept off the board (defense, read by the front and by the coverage family) on half the moves' difference, over 20,000 pairs in each offense, 50,000 in each front and 25,000 in each coverage family (a slope's noise about 0.005 points a game a rating point). A rating's systems share one weight unless they differ past the noise (chi-square at 5%, then each pulled toward the shared one as far as the noise says, DerSimonian-Laird); a shared weight is kept only past 2.5 of its noise. A job reads its men's weights: the three receivers' as one, the two guards', the two edges', the two inside men's and the two outside corners'.

What it found, in points a game for a rating point on the typical FBS team (`crates/afm-engine/data/fit_values.csv`):

- **Corners.** Outside: Man Coverage 0.037 in man pressure and 0.010 in Cover 2, Zone Coverage 0.045 in Cover 2 and 0.020 in man pressure, Speed 0.024 in man pressure and 0.012 in Cover 2. The slot: Man Coverage 0.051 in man pressure and 0.018 in Cover 2, Zone Coverage 0.044 in quarters, and his weight costs most in man pressure (0.013 a pound).
- **Linebackers.** The Mike's Zone Coverage 0.032 in Cover 2 and 0.017 in man pressure; the Will's Tackling 0.032 in Cover 2 and 0.022 in Cover 3. The Sam is worth 0.010 a point in the front and almost nothing in the coverage, since the typical team's nickel takes his snaps.
- **Safeties.** The free safety's Tackling 0.037 in Cover 3 and 0.027 in man pressure, his Zone Coverage 0.021 and Anticipation 0.014 in every family (his Speed and Ball Tracking pay nothing past the noise); the strong safety's Zone Coverage 0.038 in Cover 3 and 0.024 in man pressure.
- **The passer.** Arm Strength 0.103 in power gap and 0.072 in spread option, Short Accuracy 0.055 in the air raid and 0.039 in power gap, Eye Manipulation 0.046 in the West Coast and 0.029 in wide zone, Pocket Presence 0.033 in power gap and 0.010 in spread option; his Speed costs points in every offense (`GAPS.md`).
- **Backs, receivers and tight ends.** The back's Elusiveness 0.023 in the West Coast and 0.001 in power gap; receivers' Speed 0.021 in spread option and 0.019 in the air raid, 0.013 in the West Coast; the tight end's Run Blocking 0.055 in wide zone and 0.043 in the West Coast, 0.007 in spread option, his Route Running 0.013 in the air raid.
- **The lines.** Linemen read the same in every offense but a guard's Run Blocking (0.026 in wide zone to 0.031 in spread option) and the left tackle's Flexibility (0.011 in spread option) (`GAPS.md`); the 4-3 pays an edge's Anchor 0.011 (the 3-4 0.005) and an inside man's Strength 0.009 (0.005).
- **The systems themselves.** The typical team scores 31.9 a game in the air raid and the West Coast, 31.0 in wide zone and spread option and 30.6 in power gap, and allows 19.7 in man pressure, 20.8 in Cover 3, 21.1 in Cover 2 and 21.4 in quarters. Fit is read against each kind's average, so this doesn't enter it (`GAPS.md`).

Of the old hand-set mixes' weight, 17% sat on ratings the table now pays nothing at the position's jobs (tight ends 47%, backs 29%, edges 26%; the audit's 74% was measured before lanes SF1-SF10 made many of those ratings count, on a +15 test at 3,000 games an arm).

## The red zone (engine gaps lane EG6, item 8, 2026-11-22)

Design: `docs/design/engine-gaps.md`, item 8: the red zone plays tight like real, measured again after SF7's coverage jobs and fixed at the root where it was still loose: the short field, the end line, tight windows and the defense's red zone calls. The spec's targets of 53.0% completion and 19.0% touchdowns a throw were an older reading: nflverse 2021-25 gives 56.7% and 23.2% on every red zone throw, and 60.4% and 24.6% with FTN's throwaways taken out (2022-25), which is what the engine's throws compare with, since it throws few away (lane EG7). Cain was away, so every choice below is the most realistic option under his proxy, and every size is proposed, not confirmed.

How it was measured: `match_check` with `AFM_GAPS=1`, which now prints the red zone by yards to the goal (1-5, 6-10, 11-15, 16-20 and 21+) beside real: throws a team game, completion, touchdowns and picks a throw, air yards and the share caught at or past the goal line; throws under a yard of separation (against FTN's contested share), their catch rate and breakups; sacks, scrambles, throwaways, man, Cover 0, rushers, time to throw and pressure on dropbacks; designed runs' yards and touchdowns, dropbacks of snaps, on first down, and Cover 0's rushers and sacks; man and zone completion and touchdowns inside the 10, from 11 to 20 and outside; targets by route inside the 10 and from 11 to 20; and the goal line: third and fourth and goal from the 1 and from the 2 and two-point tries, each with its scores, dropbacks and runs, Cover 0 and man, and the runs against Cover 0 and against man. Real: nflverse play-by-play 2021-25 (regular seasons, no two-point tries or spikes on downs), FTN charting 2022-25 (throwaways, contested balls) and nflverse participation data 2023-25 (man or zone, the coverage, rushers, time to throw, pressure, routes). The NFL and FBS on seeds 1 and 2 at 2,000 games and high school at 1,000, main 64f0f00 and after; `fit_check` on the coverage jobs, NFL seed 161 at 2,400 games an arm and FBS seed 151 at 3,000.

What was wrong on main (the NFL test league, both seeds; real in brackets):

- **A man defender played the goal line like midfield.** He kept his cushion and stayed over the top of his man for the deep ball (`cover_inner`), though with the end line a few yards behind the receiver there is little deep ball left. Man coverage was completed 68.0% of the time inside the 10 (54.0%) and 70.8% from 11 to 20 (60.2%), against 71.4% outside the 20 (61.9%): the red zone took away only what it took away everywhere.
- **The passer waited for open grass.** The window he needed was the same at the goal line as at midfield, so he threw under a yard of separation on 12.4% of throws inside the 5 (FTN's contested share 22.7%) and 12.5% from 6 to 10 (20.0%), against 12.1% outside the 20 (13.4%).
- **The defense seldom called man near its goal.** Man on 42.5% of dropbacks inside the 5 (75.1%), 30.4% from 6 to 10 (55.4%) and 28.2% from 11 to 15 (47.3%); Cover 0 on 10.2% inside the 5 (40.2%). Its only red zone call was one step: Cover 0 two and a half times as often inside the 10 (`call_defense_memo`).
- **Cover 0 sent seven.** The double-A pair, the Mike again and the free safety (`assign_defense`): 7.05 rushers on Cover 0 inside the 5 (5.26), with man on every receiver and nobody left, and a sack on 16.4% of its dropbacks there (4.2%).
- **Offenses threw on first down near the goal as at midfield.** The pass table reads down, distance, score and clock, not the field (`tables::real_pass_rate`): first downs inside the 5 were thrown 43.0% of the time (31.1%), from 6 to 10 54.4% (38.4%) and from 11 to 15 56.5% (43.6%).
- **A try was called as first and goal from the 2.** The pass table has no row for a try, so it read one as a first down: tries were dropbacks about 30% of the time (29.5% measured on this lane's defense before the fix; real 71.6%), and the box score had them made 45.0% of the time (real 47.5%) only while runs at the goal line were easy.
- So red zone completion was 65.5% (60.4%), a touchdown came on 28.9% of red zone throws (24.6%) and on 68.5% of trips (59.8%), points a drive were 2.75 (2.00) and pass touchdowns 2.24 a team game (1.46).

What changed (`game/scrimmage.rs`, `cover_inner`, `quarterback`, `assign_defense`; `game/calling.rs`, `call_offense_memo`, `call_defense_memo`, `cover0_rush`, `Situation::trying`; `game/sheet.rs`, `def_call`):

- **The end line takes the deep ball away** (`END_LINE_ROOM` 20, `END_LINE_UNDER` 1.5, `END_LINE_INSIDE` 2.0, `END_LINE_SIT` 0.4). With shut = how much of the deep ball the end line has taken from his man (0 with 21 or more yards to the end line, 0.55 at the goal line, 1 at the end line), a man defender's cushion is × (1 - shut), he plays 1.5 × shut yards underneath his man, shades him inside by 0.6 × (1 + 2 × shut) yards and reads his break 0.4 × shut seconds sooner. Over the top has nowhere to land, so he takes away the quick throws inside that the end line leaves.
- **Tighter windows near the goal** (`END_ZONE_TRUST` 0.8, `RED_ZONE_TRUST` 0.8). The open space the passer needs falls 0.8 yards for a catch point in the end zone and 0.8 × clamp((20 - yards to the goal) / 20, 0, 1) for any throw: a catch there is a touchdown and a miss only a down, and the short field leaves no open grass to wait for.
- **The defense's red zone calls** (`RED_ZONE_MAN` 1.15, `RED_ZONE_ZERO` 3.0). Man coverages (Cover 0, Cover 1, Cover 1 robber and 2-man) lean in on the log-odds from nothing at the 20 to 1.15 at the goal line, and Cover 0 another 3.0, in place of the step at the 10. Cover 0's step on 2 or less to go fades as the goal nears (`COVER0_SHORT` 2.5, × 2.5^(1 - near)): stacked on the red zone lean it put Cover 0 on 62% to 75% of third and fourth and goal's dropbacks from the 1 or 2, where real is 50.0%, the same as every snap inside the 3 (50.5%).
- **Cover 0 brings its own rush** (`cover0_pressure`, `COVER0_SIX` 0.45, `COVER0_FIVE` 0.30): six (the double-A pair) on 45% of its snaps, five on 30% (a linebacker two times in three, else a defensive back) and four on the rest (real Cover 0 inside the 5 44%, 28% and 28%, 5.26 rushers; 5.2 to 5.6 at every distance). The free safety and the Mike no longer rush on top; a man left over takes a tight end or the back, or robs the middle. The call sheets' Cover 0 draws the same rush (`def_call`).
- **The short field** (`RED_ZONE_PASS`): inside the 20 the pass table's rate moves on the log-odds by yards to the goal (1-5, 6-10, 11-15, 16-20) and down (first, second, and third and fourth), read on nflverse 2021-25 against the same down, distance and score outside the 20, outside the last two minutes of a half and close late games: first and goal from the 8 is thrown 30% of the time and first and 10 from the 15 36%, against 46% at midfield. The same at every level.
- **Tries from the real tries' mix** (`TRY_PASS` 0.716, `Situation::trying`). A try from scrimmage is no down, so it calls from real two-point tries' own mix, a dropback 71.6% of the time (nflverse 2021-25, 663 tries; 44.0% of the dropbacks made and 56.4% of the runs), in place of first and goal from the 2, and the short field's lean by down passes it by. The same at every level, the call sheets' two-point box too.
- **The tables on the new engine.** The coaches' call table (`call_values 2000`) and the roster table (`call_values roster 100000`) measure Cover 0 on its own rush now (each cell's snaps walk the mix; the column keeps its name, `Cover0/DoubleA`), so what a coach knows of Cover 0 is what he calls; on main they measured the seven-man Cover 0. The other columns don't move. The analysts' four models are refitted on the lane: completion (`xcomp_fit 600`), rush and catch yards (`xyards_fit 600`) and the pass rate (`xpass_fit 600 7`) before the try's mix and Cover 0's fading step, which change only third and fourth and goal and tries, and the fourth-down, try and win expectancy tables (`decide_fit 1500 1`) on the final engine.

The red zone at the NFL (`match_check`, the test league, 2,000 games on each of seeds 1 and 2, their mean, main > after; real nflverse 2021-25, FTN charting 2022-25 and nflverse participation data 2023-25 as above):

| | main | after | real |
|---|---|---|---|
| red zone completion | 65.5% | 62.4% | 60.4% |
| a touchdown a red zone throw | 28.9% | 27.5% | 24.6% |
| touchdowns a trip | 68.5% | 63.9% | 59.8% |
| trips a team game | 3.63 | 3.56 | 3.98 |
| points a drive | 2.75 | 2.64 | 2.00 |
| pass and rush touchdowns a team game | 2.24, 0.97 | 2.12, 0.85 | 1.46, 0.91 |
| field goal tries a team game | 1.85 | 1.94 | 1.85 |
| points a team game | 28.10 | 26.61 | 22.51 |
| completion 1-5, 6-10, 11-15, 16-20 yards out | 62.9, 65.9, 68.0, 69.1% | 57.5, 61.5, 65.9, 68.2% | 56.1, 56.4, 61.4, 65.9% |
| the same outside the 20 | 68.6% | 68.7% | 68.6% |
| a touchdown a throw 1-5, 6-10 | 56.6, 41.0% | 51.6, 38.1% | 48.0, 29.5% |
| an interception a throw 1-5, 6-10 | 2.1, 2.1% | 3.5, 2.6% | 2.6, 2.4% |
| man coverage completed inside the 10, 11-20, outside | 68.0, 70.8, 71.4% | 60.2, 66.7, 71.5% | 54.0, 60.2, 61.9% |
| zone the same | 62.9, 67.8, 67.6% | 59.1, 67.3, 67.7% | 61.3, 68.2, 72.9% |
| man, of dropbacks 1-5, 6-10, 11-15, 16-20, outside | 42.5, 30.4, 28.2, 27.9, 28.5% | 71.8, 52.5, 40.4, 32.6, 29.0% | 75.1, 55.4, 47.3, 43.5, 37.9% |
| Cover 0 the same | 10.2, 6.8, 3.0, 2.9, 2.9% | 44.0, 22.5, 10.3, 5.7, 3.5% | 40.2, 14.2, 7.3, 4.1, 1.9% |
| Cover 0 inside the 5: rushers, a sack of its dropbacks | 7.05, 16.4% | 5.81, 10.3% | 5.26, 4.2% |
| throws under a yard of separation 1-5, 6-10, 11-15 (real: FTN's contested balls) | 12.4, 12.5, 11.5% | 15.2, 14.2, 13.1% | 22.7, 20.0, 17.1% |
| a sack of dropbacks 1-5, 6-10 | 6.0, 3.9% | 6.4, 3.9% | 5.2, 6.6% |
| first downs thrown 1-5, 6-10, 11-15, 16-20 | 43.0, 54.4, 56.5, 56.1% | 35.2, 47.5, 49.7, 51.8% | 31.1, 38.4, 43.6, 45.5% |
| designed runs inside the 5: yards a carry, a touchdown a carry | 1.04, 47.9% | 0.70, 39.6% | 1.06, 41.0% |
| the same from 6 to 10 | 3.24, 20.9% | 2.80, 17.4% | 2.85, 11.7% |
| throws a team game 1-5, 6-10, 11-15, 16-20 | 1.02, 1.34, 1.46, 1.54 | 1.02, 1.35, 1.41, 1.46 | 0.87, 0.96, 1.11, 1.17 |
| inside the 10: slants caught, a touchdown | 74.5, 66.5% | 73.0, 66.9% | 58.3, 45.2% |
| fades (real: go routes), corners caught | 18.8, 34.8% | 21.1, 28.7% | 31.5, 41.5% |
| third and fourth and goal from the 1, from the 2: scored | | 51.8, 45.9% | 55.6, 44.5% |
| the same, Cover 0 of the dropbacks | | 59.7, 59.2% | 50.0% |
| two-point tries: dropbacks, made (the box score's way) | | 73.0%, 44.6% (main 45.0%) | 71.6%, 47.5% |

Every level (`match_check`, 2,000 games at the NFL and FBS and 1,000 at high school on seeds 1 and 2, main > after; real NFL as above, FBS cfbfastR as `match_check` has it):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | FBS seed 2 | high school seed 1 | high school seed 2 | real NFL |
|---|---|---|---|---|---|---|---|
| points a team game | 27.45 > 26.03 | 28.74 > 27.20 | 26.34 > 25.27 | 26.67 > 25.45 | 21.39 > 20.65 | 20.18 > 19.50 | 22.51 (FBS 26.97) |
| touchdowns a red zone trip | 67.3 > 62.3% | 69.7 > 65.4% | 68.7 > 63.8% | 68.7 > 65.7% | 74.9 > 71.3% | 71.3 > 67.6% | 59.8% |
| red zone completion | 64.7 > 61.4% | 66.2 > 63.4% | 62.2 > 59.8% | 62.5 > 60.5% | 59.6 > 58.5% | 60.3 > 59.1% | 60.4% |
| a touchdown a red zone throw | 28.2 > 26.6% | 29.7 > 28.5% | 29.8 > 27.3% | 29.8 > 28.6% | 28.0 > 27.9% | 28.8 > 27.4% | 24.6% |
| points a drive | 2.68 > 2.56 | 2.83 > 2.71 | 2.39 > 2.33 | 2.44 > 2.36 | 2.42 > 2.37 | 2.32 > 2.25 | 2.00 |
| pass touchdowns a team game | 2.13 > 2.00 | 2.35 > 2.24 | 1.97 > 1.84 | 2.04 > 1.95 | 1.13 > 1.13 | 1.30 > 1.21 | 1.46 |
| rush touchdowns | 0.98 > 0.86 | 0.97 > 0.84 | 1.24 > 1.16 | 1.23 > 1.12 | 1.61 > 1.47 | 1.26 > 1.22 | 0.91 |
| yards an attempt | 7.56 > 7.51 | 8.02 > 7.95 | 7.77 > 7.72 | 8.14 > 8.02 | 7.19 > 7.22 | 7.39 > 7.41 | 7.05 (FBS 7.29) |
| yards a carry | 4.60 > 4.48 | 4.38 > 4.26 | 4.96 > 4.84 | 4.83 > 4.71 | 5.88 > 5.78 | 5.49 > 5.39 | 4.50 (FBS 5.12) |
| third down conversion | 44.0 > 43.3% | 45.2 > 45.0% | 41.4 > 41.1% | 41.4 > 41.7% | 39.0 > 39.6% | 39.8 > 39.6% | 39.8% |
| two-point tries made (the box score's way) | 43.2 > 43.0% | 46.8 > 46.2% | 35.2 > 40.6% | 35.3 > 38.3% | 40.8 > 43.3% | 42.6 > 41.2% | 47.5% |

At FBS man coverage inside the 10 goes from 64.5% to 58.9% (both seeds), man inside the 5 from 41.3% to 71.8% of dropbacks and Cover 0 from 9.5% to 43.9%, with 5.72 rushers (7.04), and tries are dropbacks 69.6% of the time; at high school man inside the 10 63.3% > 58.5%, man inside the 5 42.5% > 74.4% and Cover 0 9.5% > 48.1%, tries dropbacks 69.1%.

Why:

- **Man coverage near the goal is tighter, and only there.** Man inside the 10 is completed 60.2% of the time (main 68.0%, real 54.0%) and from 11 to 20 66.7% (70.8%, 60.2%), while outside the 20 it doesn't move (71.4% > 71.5%, real 61.9%): the end line rule acts only as the end line nears. What is left inside the 10 is the gap man coverage has everywhere (about 10 points over real outside the 20, `GAPS.md`); zone sits near real inside the 20 (59.1% and 67.3%, real 61.3% and 68.2%) and short of it outside (67.7%, real 72.9%).
- **Throws into tight windows.** Inside the 5 the passer throws under a yard of separation on 15.2% of throws (main 12.4%, real contested 22.7%), so more of his throws are broken up or picked: an interception on 3.5% of throws inside the 5 (main 2.1%, real 2.6%), and touchdowns a throw there 51.6% (56.6%, real 48.0%).
- **The defense's calls near the goal near real.** Man on 71.8% of dropbacks inside the 5 (real 75.1%) and 52.5% from 6 to 10 (55.4%), Cover 0 on 44.0% and 22.5% (40.2% and 14.2%), with Cover 0's rush at 5.81 men (real 5.26). The red zone's lean over the mix outside it is about real's: inside the 5 Cover 0's odds are 22 times those outside the 20 (real 35), from 6 to 10 8.0 times (8.5). Cover 0 runs over real at every distance because the mix outside the 20 does (3.5% of dropbacks, real 1.9%, main 2.9%), and man runs short outside the red zone (29.0%, real 37.9%, main 28.5%): the base mix (`shell_mix`) was held in place on main by a call table that read Cover 0 as seven rushers and badly exploitable (`GAPS.md`).
- **Cover 0's sacks fall but stay high.** A sack on 10.3% of its dropbacks inside the 5 (main 16.4%, real 4.2%): the passer's hot read against the free man and the protection's pick-up of the fifth and sixth rusher are the rest (`GAPS.md`).
- **Offenses run more near the goal.** First downs inside the 5 are thrown 35.2% of the time (main 43.0%, real 31.1%) and from 6 to 10 47.5% (54.4%, 38.4%). The table's lean is real's, but the engine passes more on first down everywhere (54.2% outside the 20, real 51.9%) and the call's other leans stack on it in the red zone.
- **The goal line and tries.** On third and fourth and goal from the 1 the offense scores 51.8% of the time (real 55.6%; the analysts' fit on the synthetic leagues reads 47.7%, main's 62.0%) and from the 2 45.9% (44.5%). Cover 0 meets 59% to 60% of those dropbacks (real 50.0%; 62% to 75% before the step faded). Tries are dropbacks 73.0% of the time (real 71.6%) and are made 46.8% with a try played again after a flag left out (real 47.5%; the box score's way 44.6%, main 45.0%, and 39.8% on the lane before the try's own mix).
- **Goal-line runs score at real inside the 5 and fail too often at the goal line.** Inside the 5 a designed run scores 39.6% of the time (main 47.9%, real 41.0%) but gains 0.70 a carry (1.04, real 1.06). On third and fourth and goal runs score 50.4% from the 1 (real 56.7%) and 37.5% from the 2 (52.5%), and on tries 32.1% (56.4%), least against Cover 0 (22% to 52%), which meets 53% to 70% of them: man defenders playing closer and Cover 0's extra rushers and free man stop more runs behind the line (on seed 1, before the tables were rebuilt, the calls' lean to man and Cover 0 alone took the runs inside the 5 from 1.03 a carry to 0.89, and the end line's cushion with it to 0.68). The throws there are at or over real (54.5% from the 1, real 53.3%; 49.6% from the 2, 41.8%; 52.3% on tries, 44.0%), so the goal line as a whole sits near real. From 6 to 10 runs gain 2.80 a carry (real 2.85) and score 17.4% (20.9%, real 11.7%).
- **The quick throws inside are the old gap that is left.** Inside the 10 slants are still caught 73.0% of the time with a touchdown on 66.9% (real 58.3% and 45.2%), and fades and corners too seldom (21.1% and 28.7%, real 31.5% and 41.5%): the underneath and inside leverage takes some of the quick game, but the throws to the end line don't come off as often as real (`GAPS.md`).
- **The league: points fall 1.4 to 1.5 a team game at the NFL, 1.1 to 1.2 at FBS and 0.7 at high school,** touchdowns a red zone trip 3.0 to 5.0 points, and field goal tries rise 0.09 a team game at the NFL. Every total stays inside its test band; FBS points move further under cfbfastR's 26.97 (25.27 and 25.45), since FBS rush touchdowns were already short (`GAPS.md`). Tries are made more often at FBS (35.2% and 35.3% > 40.6% and 38.3%) now that they pass like real.

The coverage jobs (`fit_check run`, the audit's own measure: NFL seed 161 at 2,400 games an arm and FBS seed 151 at 3,000, the arms of lane SF7's coverage jobs and SF6's safety, main > after, measured before the try's mix and Cover 0's fading step; * past the noise of the paired blocks):

| | NFL main | NFL after | FBS main | FBS after |
|---|---|---|---|---|
| the typical team's points allowed, the base (West Coast against the Cover 3 4-3, `wc`) | 22.91 | 21.33 | 22.17 | 21.22 |
| the same against man press (`mp`) | 21.51 | 20.10 | 20.77 | 19.27 |
| CB1 Man Coverage +15 in man press: catch rate on him, yards a target, breakups a season | -6.2*, -1.02*, +2.2* | -5.9*, -1.20*, +2.7* | | |
| CB2 Man Coverage +15 in man press: catch rate on him | -7.7* | -7.4* | | |
| SS Tackling +15 in the base: run stops a season, points allowed | +2.8*, -0.56* | +3.1*, -0.55* | -0.66* points | -0.31 points |
| Mike Football IQ -15 in the base: busts a season | +2.4* | +2.8* | +8.6* | +8.5* |
| points allowed: CB1 Man Coverage +15, base and man press | -0.96*, -0.90* | -0.39, -0.70* | -0.53*, -0.68* | -0.26, -0.67* |
| CB2 Man Coverage +15 | -0.54*, -1.02* | -0.23, -0.56* | -0.56*, -0.66* | -0.41, -0.54* |
| SS Man Coverage +15 | -0.24, -0.61* | +0.48*, -0.16 | -0.33, -0.56* | +0.06, -0.26 |
| CB1 Man Coverage -15 | +0.16, +0.47* | +0.61*, +0.85* | +0.15, +0.34 | -0.13, +0.57* |

What a cover man does on his own keeps its size: the catch rate, yards and breakups on him move as much as on main, and so do the safety's run stops and the Mike's busts. The red zone takes 1.0 to 1.6 points a game off every typical team. In the NFL's base context all four coverage arms' points move up by 0.4 to 0.7 against its typical arm, the better men saving less and the worse man costing more alike, so the shift belongs to that context's typical arm, not to the jobs: the same arms in the repeat set's 21-personnel context (`wc21`, typical 22.57 > 21.55) move CB1 +15 -0.62 > -0.61, CB2 +15 -0.20 > -0.45, SS Man +15 +0.10 > +0.26, CB1 -15 +0.50 > +0.39 and SS Tackling +15 -0.22 > -0.77, inside the noise. In man press, where the arms' men play the coverage on every snap, the better corners still save 0.56 to 0.70 points a game at the NFL (main 0.90 to 1.02) and 0.54 to 0.67 at FBS (0.66 to 0.68).

Tried and dropped, each on NFL seed 1 before the tables were rebuilt: the end line's reach at 30 yards (`END_LINE_ROOM`; 20 kept), with the inside shade at 1 (2 kept) or the step underneath at 1.0 (1.5 kept): red zone completion within a point of the kept sizes and touchdowns a throw up to 0.7 points higher, with goal-line runs at 0.65 a carry (0.74 kept); the deep safeties and the deep zones held shallower near the goal (nothing past the noise); the passer giving up on a covered play sooner near the goal (the path seldom fires); the deep backs fitting the run sooner at the goal line (goal-line runs fell further under real); Cover 0 without the free safety's rush, six rushers on every snap (the real mix kept). On the final tables, the try with only the short field's lean taken off (the table's first and goal kept): tries stayed dropbacks 29.5% of the time and were made 39.8%.

Speed: `match_check` against main, the two run in turn on the same seeds and the order swapped between the seeds: the NFL 2.2% faster (the two pairs 0.5% and 3.8%), FBS 0.7% slower (1.4% and 0.0%) and high school 0.6% faster (5.3% faster and 4.2% slower), all inside the noise of one run. The try's mix and the fading step add a branch a call.

Still off (`GAPS.md`): man coverage completed too often at every distance (inside the 10 60.2%, real 54.0%; outside the 20 71.5%, real 61.9%) and zone too seldom outside the 20; the quick throws inside the 10 too easy and the end zone throws too hard (slants 73.0% caught, real 58.3%; fades 21.1%, real 31.5%; corners 28.7%, real 41.5%); too few contested throws (15.2% inside the 5, real 22.7%) and few throwaways (1.6%, real 7.8%; lane EG7); Cover 0 over real at every distance, on the goal line's downs and on tries, and man short outside the red zone (the base mix); Cover 0's sacks (10.3% inside the 5, real 4.2%); goal-line runs that fail too often, most against Cover 0 (from the 2 37.5%, real 52.5%; on tries 32.1%, real 56.4%), and runs from 6 to 10 that score too often (17.4%, real 11.7%); first downs thrown more than real near the goal; more snaps a trip than real; FBS rush touchdowns (1.16 and 1.12, real 1.58); points.

## The quarterback off script (engine gaps lane EG7, item 9, 2026-11-22)

The target (`docs/design/engine-gaps.md`, item 9): 10% of throws after 3.94 s (engine 2.5%), time to throw 2.71 s (2.48), scrambles 1.97 a team game (1.60), sacks a pressure 0.283 (0.24), sack rate 6.8% (5.5%), and 18% of dropbacks out of the pocket (FTN charting). Built over main 278ae30; every size is proposed, not confirmed, each choice the most realistic option under Cain's proxy.

What was wrong:

- **He felt every rusher he couldn't see.** A free man outside his eyes within 7 yards was felt at 0.15 + 0.005 × Pocket Presence a tenth of a second, about 0.5 for the NFL's typical starter, so he felt nearly every blind-side rusher within two tenths of a second and got rid of it (`urgent`) or slid away. NFL passers were sacked on 3.7% of their dropbacks in the pocket (real 6.1%, FTN charting) and 0.209 times a pressure (PFR 0.283): the "quick clock" of `GAPS.md` was this sense, not the clock itself, which already let in-pocket throws go at about real times (2.31 s, real 2.40).
- **He had no hot.** The same sense was all he had for the man his protection left free, the blitzer real passers count before the snap; at 0.5 a tenth it hid that.
- **The drill waited for the run.** Receivers broke off their routes only once he took off or at 4.6 s, and only those who may freelance, so a passer who broke out to throw threw to men still running the play's routes.
- **He broke out only when nothing at all was there**, the checkdown and the forced ball included, and out of the pocket the checkdown, the forced ball and the throwaway came on the pocket's clock.
- **Zone defenders kept to their zones** while the receivers worked the drill.

What's built (`game/scrimmage.rs`):

- **The feel** (`quarterback`, `FEEL_UNSEEN`, `FEEL_SLOPE`): 0.18 a tenth of a second for his level's typical starter and 10% more a 10 points of Pocket Presence over his (read against the typical starter, the lane's rule; it read the raw rating). He feels a blind-side rusher within 0.4 s about half the time, within a second 86% of the time.
- **His hot** (`hot_men`, `KNOW_HOT`, `KNOW_READ`, `KNOW_LOOK`): a rusher the protection leaves free at the snap is the man the protection call gives the passer, and he knows he is coming, whether he is in his eyes or not: 85% of the time for his level's typical starter, 10 points more a 10 of his Football IQ and Play Recognition over his (0.6 and 0.4, as `BLITZ_ID` weighs them), 8 less a 10 of the blitzer's Blitzing over his position's typical starter's (his timing and disguise; a man on the line is read on the passer's side alone), between 40% and 98%, the sizes of the back's own read of a blitzer (`picks_up`). A disguise that fooled him or a busted blocker leaves him knowing none. With the feel alone at its new size he knew his hot no better than any blind-side man: 44% of the sacks against Cover 0 and 31% of the rest came from the man the protection left free, and Cover 0's sacks went back to 15.8% of its dropbacks (lane EG6 had brought them to about 10%; real 7.6% outside the 20).
- **The call at the end of his reads** (`BAIL`, `Pass::bail`): the first time his reads or his clock run out with nobody open, after 1.6 s and with a way out, he breaks out of the pocket with chance clamp(0.8 × (1 + lean(Scramble)), 0, 1), or stays for the checkdown. Once a play: a passer who stays has made his call.
- **The drill from the break-out** (`run_route`, `DRILL_DRIFT`): every receiver works it from the moment he breaks out to throw, since scramble rules are coached, not a freelance, each 3 yards toward the side he broke to; past 4.6 s or once he runs, the freelancers break off as before.
- **The drill's own clock** (`DRILL_CLOCK`, `DRILL_AWAY`): out of the pocket the checkdown and the forced ball wait until 1.5 s after he broke out (or his clock, if later), and he can throw it away from 1.0 s after it.
- **Plaster** (`defend`, `PLASTER_READ`): once he breaks out, a zone defender takes the nearest receiver nobody has in man, 0.4 s after (0.1 s sooner a 10 points of Play Recognition over his level's typical starter's), as zone defenders are coached to when the play breaks down.
- **The read-out.** Each play record carries FTN's out-of-the-pocket flag (`PlayRecord::out_of_pocket`: outside the tackle box at the throw or the sack, on the drill, or scrambling; `game/stats.rs`), and `match_check` with `AFM_GAPS=1` prints the passer off script against FTN charting and nflverse participation data 2023-25: dropbacks in and out of the pocket, pressured or not, each with its sacks, scrambles, throws, throwaways, completion, yards an attempt, air yards, yards and EPA a dropback and time to throw, and when pressure and sacks come.
- **Your staff's back on the snaps it calls for you** (`game/flow.rs`, `situational_back`, `lineup`). Lane SF10's situational back was never put on for your own team, so once this lane's roster table made a heavier back worth it on third and short, a live game you hand to your staff left the one-loop game there (`a_delegated_live_game_matches_the_one_loop_game`, NFL seed 14: a different back carried on the 15th snap). Your staff now reads him as any staff does on the snaps it calls for you, as it already did in a game of yours played without your week's plan (a game with your plan plays as a live game nobody stops, `live_seat.rs`); on a snap you call yourself your depth chart and packages play. Games without you play the same as before.

The league (`match_check` with `AFM_GAPS=1`, seed 1, 2,000 games at the NFL and FBS and 1,000 in high school, main > after, on the rebuilt tables; real nflverse 2021-25, PFR's pressures, FTN charting and participation data 2023-25 at the NFL, cfbfastR 2022-24 at FBS):

| | NFL | real | FBS | real | high school |
|---|---|---|---|---|---|
| sacks a team game | 1.60 > 1.89 | 2.41 | 1.82 > 1.92 | 2.00 | 1.77 > 1.78 |
| sack rate | 4.4% > 5.2% | 6.8% | 5.2% > 5.5% | 6.05% | 7.7% > 7.7% |
| sacks a pressure | 0.209 > 0.257 | 0.283 | 0.212 > 0.236 | | 0.253 > 0.269 |
| pressure on dropbacks | 20.4% > 19.7% | 22.2% | 24.1% > 22.8% | | 29.7% > 28.0% |
| sacked in the pocket, of its dropbacks | 3.7% > 4.6% | 6.1% | 4.3% > 4.8% | | 6.7% > 6.8% |
| out of the pocket, of dropbacks | 6.3% > 5.3% | 18.8% | 6.7% > 5.7% | | 6.9% > 6.2% |
| out of it: thrown, scrambled, sacked | 31%, 55%, 14% > 40%, 45%, 14% | 66%, 26%, 9% | 30%, 53%, 18% > 38%, 45%, 17% | | 36%, 43%, 21% > 43%, 35%, 22% |
| out of it: time to throw, EPA a dropback | 3.56 s, -0.049 > 3.78 s, -0.013 | 4.18 s, +0.016 | 3.87 s, -0.278 > 4.07 s, -0.248 | | 4.06 s, -0.389 > 4.27 s, -0.335 |
| time to throw | 2.47 > 2.49 | 2.71 | 2.51 > 2.53 | | 2.58 > 2.57 |
| thrown after 3.94 s | 2.5% > 2.7% | 10.0% | 4.1% > 4.2% | | 6.2% > 5.9% |
| scrambles a team game | 1.31 > 0.91 | 1.97 | 1.31 > 0.95 | | 0.71 > 0.53 |
| throwaways, of throws | 1.2% > 0.7% | 4.1% | 1.6% > 1.4% | | 1.7% > 1.4% |
| points a team game | 26.03 > 26.15 | 22.51 | 25.27 > 25.20 | 26.97 | 20.65 > 21.04 |
| yards an attempt | 7.51 > 7.58 | 7.05 | 7.72 > 7.68 | 7.29 | 7.22 > 7.26 |
| EPA a play | 0.069 > 0.061 | -0.004 | 0.073 > 0.068 | | 0.076 > 0.086 |
| fumbles lost a team game | 0.357 > 0.384 | 0.447 | 0.429 > 0.401 | | 0.279 > 0.307 |

Why it moved: blind-side rushers who beat their blocks get home, so NFL sacks rise by a fifth and sacks a pressure come near real; the strip sacks that come with them lift lost fumbles toward real at the NFL (engine gaps item 6). With the feel alone (before his hot) NFL sacks were at real, 2.41 a team game, but 31% of them came from the man the protection left free and Cover 0's went back to 15.8% of its dropbacks; knowing his hot he throws hot or slides away from him, as real passers do, and Cover 0's sacks fall back to about lane EG6's (outside the 20 11.0%, main 8.9%, real 7.6%; inside the 5 11.5%, main 10.2%, real 4.2%), a little above main with the rest of the sacks. FBS sacks come to 1.92 a team game against cfbfastR's 2.00. Scrambles fall at every level: on main a third of them came from passers fleeing a free man they found late (with his hot known the NFL's fell from 1.24 to 0.91), and real scrambles come from coverage that holds and pockets that cave, which the engine has too few of (below). A passer who breaks out now has his receivers on the drill and the drill's time, so out of the pocket he throws more and later and runs less, with EPA a dropback out of it near real at the NFL, but fewer passers get out than before, so the targets that ride on it stay short: the share out of the pocket, throws after 3.94 s and time to throw. Every total stays inside its test band. Throwaways fall further under real: a passer who doesn't feel the man coming doesn't throw it away to beat him either.

The coaches' call table (`call_values 2000`): its pass cells fall 0.10 yards a snap against four rushers (the mean of |change| 0.17) and move 0.42 a cell against blitzes (Cover 1's linebacker blitz +0.20 on average, as the passer reads his hot, Cover 3's -0.20); its run cells don't move. The roster table (`call_values roster 100000`): pass blocking pays more, about twice main's at tackle and guard (the first tackle's Pass Blocking 0.32 a point summed over the cells, main 0.13), as a beaten blocker's man now gets home; 3,275 weights (main 3,044). The analysts' four models are refitted on the rebuilt tables: completion (`xcomp_fit 600`), rush and catch yards (`xyards_fit 600`), the pass rate (`xpass_fit 600 7`) and the fourth-down, try and win expectancy tables (`decide_fit 1500 1`).

`fit_check` on the quarterback's reads and the pass rush (`run nfl 2400 161` and `run fbs 3000 151`, 14 arms, the audit's typical teams; main > after on the final engine, * past the noise):

- **The typical team.** NFL sack rate 4.72% > 5.51%, scrambles 0.91 > 0.56 a game; FBS 4.11% > 4.46% and 1.10 > 0.76.
- **The passer's mind reads his hot.** Football IQ +15 takes 0.72* > 0.87* points off the NFL sack rate and 0.58* > 0.90* at FBS (pressure -1.4* > -1.5* and -1.5* > -2.3*); Decisions +15 0.53* > 0.70* and 0.36* > 0.51*. Anticipation and Eye Manipulation keep their sizes (Eye Manipulation's picks -0.00 > -0.13* at the NFL, its FBS points +0.76* > +0.72*).
- **Pocket Presence pays less.** +15 takes 0.53* > 0.36* points off the NFL sack rate (FBS 0.51* > 0.38*), and its points fall from +0.34 to +0.06 a game: it reads the feel for a rusher he can't see, and on main it also found his hot, which his Football IQ and Play Recognition read now (`GAPS.md`).
- **Throw on the Move** pays nothing past the noise either way (NFL points -0.04 > +0.04), with few passers out of the pocket. **Speed** +15 adds scrambles (+0.28* > +0.34* a game at the NFL, +0.85* > +0.51* at FBS) and costs points as on main (NFL +0.15 > -0.24, FBS -0.36 > -0.20, both inside the noise).
- **The rush gets home.** The first edge's sacks a season 3.21 > 4.24 on fewer pressures (12.0 > 10.5), the first tackle's 4.21 > 5.21; the edge's Finesse Rush +15 adds 1.26* > 1.77* sacks (FBS 1.57* > 1.90*), the tackle's 2.25* > 2.32* (FBS 0.74* > 1.04*), Power Rush still nothing.
- **Blitzing pays.** The Mike's Blitzing +15 takes 0.005 > 0.022* EPA a dropback off his defense at the NFL (FBS 0.002 > 0.002), as his timing and disguise beat the passer's read of his hot; the strong safety's from +0.013* (worse) to -0.016*.

Tried and left out, each on NFL seed 1:

- **The escape from a caving pocket.** Three triggers (a winning rusher's pressure over 0.02 to 0.5, a free rusher he knows of within 0.8 to 1.2 s of him, any pressure over 0.3), at 0.15 to 0.6 a tenth of a second, away from the rush and at full speed with a rusher within 3 yards. Up to 4.3 escapes a team game took the share out of the pocket to 14%, but the passers who escaped were sacked on 20% to 34% of those dropbacks (real 15% of pressured passers out of the pocket), and in-pocket sacks fell to 3.4%. A rusher bearing down catches a passer who starts from a standstill; real escapes come from a step-up or a spin against the first man, which the sack check reads only at the tackle (`GAPS.md`).
- **Breaking out after his first read.** 15% of dropbacks out of the pocket, but the throws out there went short and easy: 73.5% complete at 6.3 air yards (real 61% at 9.5).
- **Eyes downfield on the move** (no throw under 5 or 8 yards for 0.6 to 1.0 s, and a wider window on the move): throws on the move went deeper than real, 13.6 to 14.9 air yards against 9.5, and no later.
- **The run held back on the move**: scrambles fell to 0.9 a team game.

Speed: the same inside the noise. `match_check` against main, the two run in turn on seeds 1 and 2 and the order swapped between the seeds, the tool's own time on an otherwise quiet machine (4 cores, the same build settings): the NFL 2.1% faster (the two pairs 6.6% faster and 2.8% slower; 2,000 games 21.2 and 21.8 s against 22.7 and 21.2 s on main), FBS 3.7% slower (the pairs 8.3% slower and 0.4% faster) and high school 2.0% slower (4.0% slower and the same). His hot is read once a dropback; the feel, the drill and plaster add a check a tick.

What is left is in `GAPS.md`: few passers out of the pocket (the escape, the boot's share) and few scrambles, with throws after 3.94 s and time to throw short (a passer still out inside 2.5 s on 68% of throws, real 50%, as receivers come open early, which also keeps NFL sacks a fifth short), throwaways, Cover 0's sacks, and the passer's throws on the move still easier than real.

## The even run block (realism audit item 1, 2026-11-24)

The target (`docs/trials/realism-audit-seed321.md`, item 1): FBS backs gain 5.79 yards a carry in the seed 321 world (real 5.12, cfbfastR 2022-24), 90 a year reach 1,000 yards (real 45 to 51). Built over main bbd4a30. The weights are proposed, not confirmed.

How it was measured. `match_check fbs` with `AFM_AB_WORLD=<world file>` now plays a world's own FBS teams, as its season's games played them, on its own schedule's games between two FBS programs (cfbfastR's real numbers are FBS against FBS, sacks as passes; the book's 5.79 counts games against FCS teams too). World seed 321's FBS teams gain 5.71 a carry there, its NFL clubs 4.62 (real 4.50), the FBS test league 4.85.

What was wrong:

- **All of it is in the ratings.** With every position's starters moved to the test league's typical starter (`AFM_TYPICAL=ALL`) the world's teams gain 4.85, the test league's number. A world draws its men as athletes first, so its FBS starters carry 5 to 21 points more Speed, Acceleration, Balance, Strength and Lower Body than the FBS test league's typical men, who are the NFL's scaled down in every rating, and its linemen 1 to 9 points less of their technique (Run Blocking, Block Shedding, Hand Use, Anchor; `AFM_STARTERS`).
- **A run block read the blocker's body and not the defender's.** Block power is 0.6 technique (Run Blocking, Hand Use) and 0.4 body (0.14 Lower Body, 0.06 Strength, 0.1 Balance, 0.1 Acceleration; `block_base`). Shed power was 0.4 Block Shedding, 0.2 Hand Use, 0.15 Anchor, 0.15 Play Recognition and 0.1 Strength: a tenth of it body. Two men who were each other's equals were even only on rosters whose bodies and technique rate alike, as the test leagues' do. On the world's FBS teams the typical lineman's block stood 5.5 points ahead (the test league's typical men 1.0 behind), on its NFL clubs 3.5 ahead (even).
- **Lane SF3 made that tilt count double.** Since SF3 the shed to make the play is scaled by e^(edge / 9) (`SHED_EDGE`), measured on the test league and on a world's NFL clubs only. A 6.5-point tilt is half the sheds: the world's FBS defenders came off 0.84 run blocks a run (the FBS test league 1.75), linemen off linemen 0.44 times.
- **The same on the edge.** The world's receivers block corners 21 points ahead on that shed (the test league's typical men 1), so its wide runs gained 7.19 a carry.

What's built (`game/sim.rs`, `shed_power`): the defender's body counts as the blocker's does. Shed power = 0.27 Block Shedding + 0.13 Hand Use + 0.1 Anchor + 0.1 Play Recognition (his technique and read, 0.6, in the old mix) + 0.14 Lower Body + 0.06 Strength + 0.1 Balance + 0.1 Acceleration (his body, 0.4, the blocker's own terms) + 0.08 × (weight - 280). Nothing else changed: no level was retuned.

Measured (seed 1; the world's FBS teams 3,000 games, 12,000 for the season lines; 2,000 games elsewhere):

| | main | built | real |
|---|---|---|---|
| World 321 FBS, yards a carry | 5.71 | 5.36 | 5.12 |
| rushing yards a team game | 192.9 | 178.0 | 171.8 |
| points a team game | 27.9 | 26.6 | 27.0 |
| explosive run rate (cfbfastR's) | 0.164 | 0.147 | 0.145 |
| rushing touchdowns a team game | 1.58 | 1.37 | 1.58 |
| run blocks shed a run | 0.84 | 1.25 | |
| a lineman starts the tackle | 33.7% | 37.3% | |
| inside the tackles / outside | 4.73 / 7.19 | 4.36 / 6.80 | |
| World 321 NFL clubs, yards a carry | 4.62 | 4.47 | 4.50 |
| inside the tackles / outside | 3.72 / 6.45 | 3.55 / 6.34 | 4.05 / 5.06 |
| NFL test league | 4.48 | 4.48 | 4.50 |
| FBS test league | 4.85 | 4.87 | 5.12 |
| high school test league | 5.82 | 5.83 | |

Season lines on the world's FBS teams (`AFM_SEASONS=13`: seasons of 13 games, the same starters every week, 11 seasons):

| a year | main | built | real |
|---|---|---|---|
| thousand-yard backs | 106.5 | 85.1 | 45 to 51 |
| 2,000-yard backs | 1.09 | 0.18 | about 0.5 |
| the rushing leader | 2,091 | 1,926 | 1,809 |
| backs with 100+ carries, median a carry | 5.61 | 5.28 | 4.9 |
| 10th percentile | 4.61 | 4.26 | 3.5 |
| thousand-yard receivers (audit item 8) | 29.7 | 30.7 | 28 to 33 |
| receivers with 25+ catches, 90th / 99th percentile | 922 / 1,211 | 917 / 1,215 | 922 / 1,353 |
| the Heisman voters' top read: QB / back / defender (item 5) | 55 / 18 / 27% | 55 / 9 / 36% | |
| their top five reads: QB / back / defender | 67 / 18 / 15% | 71 / 15 / 15% | |

The thousand-yard counts are above the book's (90 a year on main) because nobody is hurt or rested here. The voters' read is `production` weighed by `heisman_kind` alone, without the team, the hype or the region.

What is left in the line. The typical world lineman's block now stands 1.3 points ahead at FBS (the typical men 0.4 behind) and 1.6 at the NFL (0.7 ahead): what is left is the defenders' lower technique. Moving the world's FBS linemen to the typical starter changes 0.14 a carry (0.41 on main).

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **0.24 a carry is left at FBS.** It sits outside the line: the world's backs are worth +0.46 a carry over the typical back and its receivers and tight ends +0.47, its back seven -0.53.
- **The roster's run lean.** The play callers read each man against the test league's typical man (`roster_fit::reference`), so every world staff leans to wide runs: 32% of backs' runs are called outside (26% with the lean off, the FBS test league 18%). With the lean off the world's FBS teams gain 0.20 less a carry and its NFL clubs 0.09 less. It needs the league's own typical men.
- **Receivers' blocks on corners.** They still stand 8 points ahead at FBS and 16 on the NFL clubs, where the test leagues' typical men now stand 5 behind, so wide runs pay 2.4 yards more than inside ones at FBS and 2.8 on the NFL clubs (real NFL 1.0).
- **Thousand-yard backs.** Near real yards a carry the count would still be high in these seasons (two test arms at 5.07 and 5.11 a carry gave 64 and 77 a year over two seasons each): the lead back takes 54% of his team's backs' carries every week.
- **The tables.** The roster lean's weights, the fit scores, the call table and the analysts' models were measured before this; the test leagues' totals did not move.

## Defenders' season lines (realism audit item 3, 2026-11-25)

The target (`docs/trials/realism-audit-seed321.md`, item 3): in the seed 321 world the FBS sack leader averages 29.9 a year (real leaders 14 to 17), 3.4 men a year reach 20 sacks, one tackle had 84.5 in 12 games, the tackles-for-loss leader averages 52.7 and the tackle leader 196, with 15.9 men a year over 150. Measured over main 6ec2e07 (main's commits since, up to 93345a0, leave the match engine alone). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_DEFENDERS=<games a season>` reads the games as seasons and prints the defenders' lines: the nth best sack, tackle-for-loss and tackle season a year, the men over each mark, each team leader's share, the top men with their rush lines, the rush and the run defense by how far a man stands over the league's typical blocker, a team's tackles by rank, snap shares by rank and who covers kicks. The real side is new: `data/real-world/defenders.json` (`scripts/defenders.py`), FBS 2024-25 from ESPN's boxes and the NFL 2021-24 from nflverse. It was played on world seed 321's own FBS teams and schedule (12,000 games, 11 seasons of 13) and its NFL clubs (2,720 games, 9 seasons of 17), seed 1. The same starters play every week and nobody is hurt, so counts run a little above a world's book.

What was wrong, six things:

- **A block read a rating gap in a straight line.** Each tick a block moved by 0.032 × edge on a pass rush and 0.035 × edge on a run, and the shed to make the play by e^(edge / 9). That fits the middle and runs away at the top. The 19 FBS edges who stand 10 to 20 points over the typical blocker won 52% to 65% of their rushes inside 2.5 seconds and had 11.8 to 15.4 sacks a season each. The whole line ran over real, rung by rung: the 10th best sack season a year was 15.8 (real 10.8) and the 100th best 6.5 (real 5.5). The team total still read 2.04 sacks a game (real 2.09), because linebackers and backs got a quarter of theirs.
- **A tackle's weight read with no floor.** A defensive tackle's get-off reads his weight against his level's typical tackle (`TWO_GAP`, fitted on real tackles of 270 to 350 lb). Nothing stopped it below them. A 5-9, 167 lb man at tackle (Buffalo) started every rush most of the way to a shed, won 70% of them and had 42.2 sacks a season; a 6-2, 176 lb man at Boise State had 19.4.
- **Those men should never have been tackles.** A boy out of another sport starts at his sport's spot, a thrower at tackle whatever his body (`World::add_athlete`). It wrote his position alone, so his card still named the spot he was made at, and `athlete::set_position` left a man alone when his card already named the spot. Every move back to where his body fits changed nothing: he played out of position for life.
- **Every man in the pile got the tackle, and the first man a solo.** Three or more men were credited on 7% of FBS tackles, and a shared tackle was a solo for the first man: 69.0 tackles a team game with 49.4 solo (real 65.9 and 35.4).
- **Starters and linemen covered kickoffs.** The kickoff unit picked on 0.4 Speed, 0.35 Tackling and 0.25 Block Shedding, a starter 10 points down. On the NFL clubs men who play half the defense's snaps or more made 31% of the tackles on kicks and edges 24%; the best edges added 13 tackles a season there.
- **A loss of an inch was a tackle for loss.** The stat book credited one for any play that ended behind where it started. Box scores keep whole yards. Three in ten of the engine's lost runs lose less than half a yard: 3.24 runs a team game with any loss, 2.26 with half a yard or more.

What's built:

- **The block's bend** (`game/sim.rs`, `BLOCK_BEND`, `bend`). The pass rush, the run block and the shed's pull read the edge on a log curve: sign × 20 × ln(1 + |edge| / 20). Its slope is 1 on an even block and it never goes flat, so every point still helps the better man, each a little less than the last: 5 points count 4.5, 10 count 8.1, 20 count 13.9 and 30 count 18.3. Nothing is capped. `SHED_RUNNER` goes from 0.9 back to 1.0 to hold yards a carry (0.9 gave 5.45 at FBS and 4.57 on the NFL clubs on the bent edge).
- **The two-gap read stops at the typical edge's weight** (`Sim::engage`). Below the lightest men the fit saw, only the body's own first step counts.
- **A move takes when the card and the position disagree** (`athlete::set_position`), and an athlete's first spot goes on his card with its job and weight (`World::add_athlete`). A save's men like him move at their staff's next look.
- **A tackle is one man's or two men's** (`Sim::tackled`, `TACKLE_CREDIT`; `game/stats.rs`, `book`): one man has a solo, two have an assist each, the way the NCAA's and the NFL's scorers keep it.
- **Kickoffs are covered by the bench** (`game/flow.rs`, `KICK_COVER`, `KICK_UNIT_STARTER`): 0.6 Speed, 0.3 Tackling and 0.1 Block Shedding, and a starter 30 points down on both kickoff units, so he covers only when the bench runs out of men who can. The punt team is unchanged.
- **A tackle for loss is a loss of half a yard or more** (`PlayRecord::lost`), in the stat book and in the Data section's havoc.

Measured on world seed 321's FBS teams (the nth best season a year, averaged over the years):

| FBS, a year | main | built | real |
|---|---|---|---|
| sacks: the best, 2nd, 3rd, 5th, 10th | 42.2, 25.6, 22.8, 19.5, 15.8 | 19.2, 15.5, 14.2, 13.3, 11.4 | 15.8, 15.5, 14.2, 12.2, 10.8 |
| sacks: the 25th, 50th, 100th, 200th | 11.7, 8.8, 6.5, 4.5 | 8.7, 7.2, 5.4, 4.0 | 8.5, 7.0, 5.5, 4.0 |
| men with 10, 12, 15, 20 sacks | 38.5, 24.6, 12.4, 3.9 | 18.9, 8.1, 2.2, 0.4 | 15.5, 6.5, 1.5, 0 |
| the best sack season in 11 years | 49.0 | 23.5 | record 24 |
| tackles for loss: the best, 2nd, 3rd, 5th, 10th | 49.2, 44.1, 39.3, 35.7, 28.8 | 27.8, 24.4, 23.5, 21.2, 18.3 | 22.2, 20.5, 20.0, 18.2, 17.0 |
| tackles for loss: the 25th, 50th, 100th, 200th | 21.2, 16.8, 13.1, 9.9 | 14.3, 11.8, 9.5, 7.4 | 14.8, 12.8, 10.5, 8.5 |
| men with 20, 25, 30 tackles for loss | 30.5, 16.1, 8.5 | 6.6, 1.7, 0.3 | 2.5, 0, 0 |
| tackles: the best, 2nd, 3rd, 5th, 10th | 205.7, 191.5, 186.6, 180.8, 166.6 | 185.0, 177.3, 171.1, 164.6, 155.5 | 159.5, 149.5, 139.0, 133.5, 126.0 |
| men with 120, 130, 150 tackles | 106.9, 64.6, 23.6 | 71.5, 41.7, 13.2 | 14.5, 6.5, 1.5 |
| a team game: tackles (solo) | 68.99 (49.39) | 64.62 (33.67) | 65.9 (35.4) |
| a team game: sacks | 2.04 | 1.78 | 2.09 |
| a team game: tackles for loss | 5.83 | 4.35 | 5.64 |
| a team's sack leader: his count, his share | 7.9, 29% | 6.2, 27% | 6.2, 24% |
| men in on a tackle: one, two, three or more | 69%, 24%, 7% | 69%, 31%, 0 | |

The same on its NFL clubs:

| NFL, a year | main | built | real |
|---|---|---|---|
| sacks: the best, 2nd, 3rd, 5th, 10th | 29.7, 24.4, 21.9, 18.1, 13.3 | 20.4, 17.7, 16.6, 14.3, 11.4 | 19.4, 16.5, 15.8, 14.5, 12.0 |
| sacks: the 25th, 50th, 100th, 200th | 8.8, 6.3, 3.8, 1.3 | 7.9, 5.8, 3.7, 1.3 | 9.0, 6.6, 4.2, 2.0 |
| men with 15, 20 sacks | 7.8, 3.6 | 4.3, 0.6 | 3.8, 0.2 |
| tackles for loss: the best, 2nd, 3rd, 5th, 10th | 44.4, 38.4, 36.3, 32.2, 26.9 | 31.1, 25.8, 24.4, 22.2, 19.4 | 22.0, 20.5, 19.8, 18.5, 15.8 |
| tackles: the best, 2nd, 3rd, 5th, 10th | 198.6, 191.0, 186.1, 171.9, 160.6 | 195.1, 181.9, 177.1, 164.0, 151.0 | 183.0, 176.2, 168.0, 160.2, 145.2 |
| a team game: tackles (solo) | 61.03 (48.22) | 58.59 (36.73) | 62.0 (33.8) |
| a team game: sacks | 1.99 | 1.82 | 2.40 |
| a team game: tackles for loss | 6.44 | 4.88 | 4.64 |
| tackles on kicks by men with half the snaps | 31% | 17% | |
| edges' and tackles' tackles on kicks a team game | 1.61, 0.48 | 0.93, 0.20 | |

The real NFL tackles in this table were corrected in the next lane ("Who is on the field and who gets the tackle"): they had been read as solo plus assists (56.5 a team game; 167.0, 155.5, 150.8, 144.5 and 129.5 for the ladder), and the league's combined tackles also count a tackle with an assist.

Why the leaders read as they do now. The FBS edges 10 to 20 points over the typical blocker win 38% to 48% of their rushes (52% to 65% before) and have 7.5 to 9.7 sacks a season (11.8 to 15.4); the best man's average season is 13.3 (Ohio State's edge, 18 points over; 21.4 before). The 167 lb man at tackle has 12.4 (42.2): he is still out of position in this world file, which was built before the fix, and a new world's staff moves him. An NFL club's best rushers average 14 to 18 sacks a season (21 to 28 before). The best NFL edges' tackles on kicks went from 13 a season to none.

Awards move with it (audit item 5). The Heisman voters' read alone (`AFM_SEASONS`: production weighed by the kind of candidate, without the team, the hype or the region) had a defender on top in 36% of the 11 seasons on main and in 15% of the top fives. Now no defender is in a top five: a quarterback is the top read in 82% of the seasons and a back in 18%.

What had to hold, and did (seed 1; real in brackets):

| | main | built |
|---|---|---|
| World 321 FBS, yards a carry (5.12) | 5.359 | 5.359 |
| points a team game (27.0) | 26.65 | 27.16 |
| World 321 NFL clubs, yards a carry (4.50) | 4.463 | 4.493 |
| points a team game (22.5) | 25.05 | 25.69 |
| NFL test league, yards a carry, sacks, points | 4.485, 1.92, 26.03 | 4.479, 1.80, 26.74 |
| FBS test league | 4.865, 1.87, 25.12 | 4.876, 1.76, 25.34 |
| high school test league | 5.833, 1.74, 21.38 | 5.819, 1.55, 21.02 |

The freak check (`freak_check 10 86-95`: ten NFL test leagues of ten seasons each, with a 6-0, 240 lb edge of top Strength, Agility and Finesse Rush on one team). He still rushes with the league's best, so nothing is capped: his best season is in the top 0.1% to 4.8% of edge seasons in every league (0.4% to 13.9% on main) and his median season in the top 2.2% to 23.3% (1.8% to 23.8%), on 9 to 14 sacks in a median year (8 to 22). Around him the edges' sack seasons at the top 1%, 5%, 10% and 50% are 17.0, 12.0, 9.5 and 4.0 (main 20.0, 14.0, 11.0 and 4.5; real 17.5, 12.5, 10.5 and 4.0), seasons of 20 sacks or more 3.8 a thousand (10.1; real 2.0), and the best season in 100 league seasons 32.5 (41.0; the real best is 23).

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **Sacks and tackles for loss a team game are now short.** FBS 1.78 sacks (real 2.09) and 4.35 tackles for loss (5.64); the NFL clubs 1.82 sacks (2.40). The line's own ladder reads real at FBS from the 2nd man to the 200th, so the missing plays are other men's: FBS linebackers get 0.16 sacks and 0.66 tackles for loss a team game (real 0.63 and 1.86 by roster label, some edges among them) and backs 0.05 and 0.87 (0.18 and 1.16). A linebacker's blitz gets home on 1.7% of rushes, and a back who comes free gets home 1% to 2.6% of the time. On main the stars' extra sacks hid it. On the NFL clubs the middle of the line's ladder is a tenth short too (the 25th, 50th and 100th best seasons 7.9, 5.8 and 3.7; real 9.0, 6.6 and 4.2), with the passer's short time to throw. On the NFL test league edges' pressures went from 3.45% of defense snaps to 3.10% (real 3.44%) and their sacks from 0.75% to 0.67% (real 0.94%). No rusher was lifted to cover for it.
- **NFL scoring rises 0.6 points** with the stars' sacks gone (25.69, real 22.5). It is the same gap as NFL sacks, now a quarter short: the passer gets the ball out too soon. Audit item 16.
- **The tackle leaders are still 15% to 25% over real** at FBS (2% to 7% on the NFL clubs against the corrected real count). The top two linebackers and the top backs take too much of a team's tackles: its leader has 14.3% of them (real 11.1%), linebackers' tackles go to 3.7 men a game (real 5.1) and backs' to 6.2 (real 7.9), and the first two linebackers play 93% and 83% of the snaps.
- **The best tackles-for-loss seasons are still over real** (27.8 a year at FBS, real 22.2; 31.1 on the NFL clubs, real 22.0), on edges' stops on runs and, on the NFL clubs, a corner's stuffs of wide runs.
- **A man far lighter than a tackle still rushes too well from tackle** (6.5 sacks a 100 rushes at 167 lb, the best edges 2.3 to 3.4): only the bull rush reads mass.
- **The very top is still a little heavy.** The best sack season a year averages 19.2 at FBS (real 15.8) and 20.4 on the NFL clubs (19.4), and one test-league edge had 32.5 in 100 league seasons, a 6-6, 293 lb man who wins by power.
- **Kickoff coverage's leftovers**: the third linebacker, the nickel and the third edge are bench men to the depth chart, so they still cover kicks, and kickers make 0.45 tackles a team game on the NFL clubs' kicks.
- **High school sacks fell a tenth** (1.74 to 1.55 a team game on the test league), with no real rate to hold them to.
- **A back's stuffs and the Data section's stuffed rate still read any loss**, not whole yards.
- **The tables** (the roster lean, the fit scores, the call table, the analysts' models) were measured before the bend.

## The blitz gets home: big on big, the creep and the hot throw (realism audit item 3, the pass rush, 2026-11-25)

The target: what item 3 left (`GAPS.md`). Sacks a team game fell short once the stars' were real, because linebackers and backs rarely got home: a linebacker's blitz got home half as often as real, the Will's a quarter as often as the Mike's, a defensive back's almost never, and the Data section counted a blitz only when he was blocked or got pressure. Measured over main b00e1f6 (item 3). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_BLITZ=1` prints the blitz: dropbacks by how many rushed against real NFL 2021-25, a blitz called or not, each rush call, who picked up each call's blitzers, and who came and who picked him up (edges, tackles, linebackers by spot, corners and safeties), with pressures a rush, hits, sacks a 100 rushes, first contact and time to throw. The real side is new: `data/real-world/blitz.json` (`scripts/blitz.py`), Pro Football Reference's advanced defense for 2018-24, 3,712 team games: blitzes, pressures a blitz and sacks a 100 blitzes for linebackers, corners and safeties. It was played on world seed 321's NFL clubs (2,720 games) and FBS teams (3,000 and 12,000 games) and the three test leagues, seed 1.

What was wrong, five things:

- **The protection took the nearest man from one sideline to the other.** Each lineman in turn took the nearest rusher not yet taken, within 3.2 yards across. Against an over front the left tackle took the 3-technique, the guard beside him was sent out to the end, and a wide end was nobody's. On the NFL clubs no blocker was given the edge on 13.8% of his rushes, and those rushes held 0.35 of the edges' 0.81 sacks a team game.
- **A blitzer started from his coverage spot, flat-footed.** A linebacker stood 4.5 to 6 yards off the ball, a nickel 8 yards wide, a safety 10 to 12.5 yards deep, and a back ran straight up the field in his own lane before he turned in. A free linebacker reached the passer about 2.0 s after the snap and a free nickel about 2.4 s, when the ball was gone. Linebackers got 0.086 pressures a rush as PFR counts them (real 0.172 a blitz) and 1.55 sacks a 100 (real 4.99); corners 0.094 and 1.18 (0.181 and 5.22); safeties 0.026 and 0.67 (0.159 and 4.17).
- **The check-release back waited.** He read only a man already near him and the passer (`blitz_threat`), so a linebacker the line left him came free on one blitz in nine.
- **The passer never threw hot before his set.** With a man he knew was free closing on him, he still finished his drop: on five- and seven-step drops a free linebacker got home eight or nine times in ten.
- **The book kept a pressure and a rush snap its own way.** Only the men first near the passer had a pressure, so a man who hit him or sacked him after another got there had none: on the NFL clubs four in ten of the edges' pressures were missing. A rush snap was one a pass block, so a blitzer nobody blocked had none and a man two blockers took in turn had two. The Data section's pass rush read only blocked men and pressures, so a blitz nobody blocked that didn't get there was never counted and pressures a blitz read high.

What's built:

- **Big on big** (`pass_protection`, `pair_in_order`). The linemen take the men rushing from the line of scrimmage in order across the formation, no two crossing, the pairing that leaves the least ground to cover. The widest rusher is the tackle's however wide he lines up, and a guard is never sent outside his tackle. A lineman left without a man takes a blitzer coming through his reach (`PRO_REACH`); backs and tight ends kept in take what is left; a man left after that is free, the passer's hot.
- **The creep** (`blitz_launch`, `LAUNCH_LB`, `LAUNCH_BACK`, `LAUNCH_SAFETY`, `LAUNCH_WIDE`, `BACK_LANE`). Every blitzer walks up through the cadence, as every blitz is coached: a linebacker to 3 yards off the ball in his own gap (the double-A too), a nickel or a corner to 2.5 yards and a safety to 3. A back who stands wider than the end on his side comes in to 3 yards outside him, and his lane is 0.8 yards outside the end, so he turns the corner as an end does. Sized on PFR's pressures a blitz.
- **The check-release back checks at the snap** (`protect_rest`). He takes the nearest man still free when he reads him coming (`picks_up`) and runs his route when nobody is left or he misses it. A back whose route is in the call runs it, and the passer throws hot.
- **The hot throw before the set** (`quarterback`, `hot_snap`, `HOT_FROM`). When a man he knows is free (`hot_men`) will be on him before he can wait, the passer throws from 0.85 s after the snap, 0.2 s later under center, before his set. A free man he doesn't know of is his urgent throw, as before.
- **The book** (`GameStats::book`; the Data section's `blocks_and_rush`). A pressure on a man's line is a hurry, a hit or a sack, as PFR counts them; the play's own flag and the team's count are unchanged. A rush snap is once a dropback he rushed (`PlayRecord::rushed`), blocked or not, and a rush win once a dropback. A man who rushed has no coverage snap.

The blitz on world seed 321's NFL clubs (a team game; pressures as PFR counts them):

| NFL clubs | before | built | real (PFR 2018-24) |
|---|---|---|---|
| linebackers: rushes, pressures a rush, sacks a 100 rushes, sacks | 8.44, 0.086, 1.55, 0.13 | 8.46, 0.168, 3.30, 0.28 | 7.17, 0.172, 4.99, 0.36 |
| corners | 0.90, 0.094, 1.18, 0.011 | 0.90, 0.188, 3.59, 0.032 | 0.88, 0.181, 5.22, 0.046 |
| safeties | 0.90, 0.026, 0.67, 0.006 | 0.87, 0.155, 2.83, 0.025 | 2.39, 0.159, 4.17, 0.100 |
| pressures a rush: the Sam, the Mike, the Will | 0.127, 0.115, 0.051 | 0.170, 0.186, 0.148 | about the same each |
| an edge no blocker was given: share of his rushes, his sacks | 13.8%, 0.35 | 0.2%, 0.04 | |
| sacks: edges, tackles, linebackers, backs | 0.81, 0.81, 0.13, 0.02 | 0.54, 0.82, 0.28, 0.06 | ends 0.75, tackles 0.52, edges listed as linebackers 0.51, off-ball linebackers 0.36, backs 0.19 |

Dropbacks by how many rushed (NFL clubs; real NFL 2021-25):

| pressured, sacked | before | built | real |
|---|---|---|---|
| 4 rushers (two thirds of dropbacks) | 17.1%, 4.3% | 13.8%, 3.5% | 27.2%, 6.0% |
| 5 | 24.6%, 6.4% | 24.9%, 6.6% | 36.7%, 8.1% |
| 6 | 34.2%, 11.0% | 43.0%, 13.8% | 44.5%, 9.0% |
| 7 or more | 52.0%, 14.7% | 63.2%, 22.2% | 47.7%, 7.4% |
| sacked with a blitz called, without | 8.1%, 4.6% | 9.6%, 3.8% | 8.3%, 5.9% |

The nth best sack season a year (1, 2, 3, 5, 10, 25, 50, 100, 200):

| | before | built | real |
|---|---|---|---|
| world 321 FBS (12,000 games) | 19.2 15.5 14.2 13.3 11.4 8.7 7.2 5.4 4.0 | 19.0 16.6 14.8 13.9 11.9 9.1 7.4 5.6 4.0 | 15.8 15.5 14.2 12.2 10.8 8.5 7.0 5.5 4.0 |
| world 321 NFL clubs | 20.4 17.7 16.6 14.3 11.4 7.9 5.8 3.7 1.3 | 24.7 21.0 19.7 16.3 11.2 7.8 5.4 3.1 1.0 | 19.4 16.5 15.8 14.5 12.0 9.0 6.6 4.2 2.0 |
| NFL test league | 18.2 16.4 14.8 13.1 11.8 8.7 6.2 3.7 1.0 | 19.4 17.1 15.6 13.7 11.7 8.6 6.1 3.4 1.0 | the same real |

Why the NFL clubs' best seasons rose. The parts were switched on one at a time on the same games. With the old protection and the rest built, the best seasons a year are 20.1, 18.6 and 16.3; with big on big, 24.7, 21.0 and 19.7. The creep and the hot throw leave the top alone. With each lineman on his own man, the one lineman left over helps on one tackle (the plan's star, `help_on`, or the man nearest him) and the other tackle is single-blocked by a guard on every four-man rush. The tackles' sacks hold (0.83 to 0.82 a team game) but go to the best men: Philadelphia's two tackles (7.7 and 6.6 points over the typical blocker) went from 16.0 and 13.9 sacks a season to 20.0 and 19.7, winning 44% and 42% of their rushes inside 2.5 s. The old protection hid it: on an over front a tackle, not a guard, often took the 3-technique, and the end came free. On the NFL test league and the world's FBS teams the top is near where it was.

What had to hold, and did (seed 1; real in brackets):

| yards a carry, sacks, points a team game | before | built |
|---|---|---|
| world 321 NFL clubs (4.50, 2.41, 22.5) | 4.493, 1.81, 25.69 | 4.475, 1.74, 25.73 |
| world 321 FBS, 12,000 games (5.12, 2.09, 27.0) | 5.359, 1.79, 27.16 | 5.334, 1.93, 26.92 |
| NFL test league | 4.479, 1.80, 26.74 | 4.468, 1.76, 26.42 |
| FBS test league | 4.876, 1.76, 25.34 | 4.868, 1.85, 25.75 |
| high school test league | 5.819, 1.55, 21.02 | 5.835, 1.58, 21.23 |

The freak check (`freak_check 10 86-95`: ten NFL test leagues of ten seasons each, with a 6-0, 240 lb edge of top Strength, Agility and Finesse Rush on one team). He still rushes with the best, so nothing is capped: his best season is in the top 0.2% to 3.3% of edge seasons in nine leagues and the top 13.1% in the tenth (0.1% to 4.8% before), his median season in the top 2.2% to 23.3% (the same before), on 6 to 15 sacks in a median year (9 to 14). Around him the edges' pressures fell from 3.10% of defense snaps to 2.60% (real 3.44%) and their sacks from 0.67% to 0.55% (0.94%), the free edges' gone. Their sack seasons at the top 1%, 5%, 10% and 50% are 17.0, 11.5, 9.0 and 3.0 (17.0, 12.0, 9.5 and 4.0 before; real 17.5, 12.5, 10.5 and 4.0), and 6.4% of their sacks are shared (10.2% before; real 10.8%).

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **The four-man rush gets half the real pressure.** Two thirds of dropbacks are four-man rushes; on the NFL clubs 13.8% are pressured and 3.5% sacked (real 27.2% and 6.0%), and the edges have 0.54 sacks a team game where real ends and edges listed as linebackers have about 1.0 of their 1.27. With the free edges gone this is most of the missing sacks. The next lane.
- **A pressure becomes a sack two thirds as often as real**, for every rusher: linebackers, corners and safeties get home at PFR's pressures a blitz but sack 3.30, 3.59 and 2.83 times a 100 (real 4.99, 5.22, 4.17).
- **A team's second-best tackle is single-blocked on every four-man rush**, and the world's best tackles win too many of those reps: the NFL clubs' best three sack seasons a year run 24.7, 21.0 and 19.7 (real 19.4, 16.5, 15.8).
- **Six or more rushers are sacked half again as often as real** (13.8% and 22.2% of those dropbacks, real 9.0% and 7.4%), and Cover 0's sacks rose with them (12.9% of its dropbacks, 11.1% before): the protection doesn't slide to the blitz and the receivers have no sight adjustments.
- **The call mix.** Linebackers rush 8.46 times a team game (PFR 7.17 blitzes) and safeties 0.87 (2.39); there are no real counts for college.
- **Nobody rushes three**, real on 5.2% of NFL dropbacks.
- **FBS corners' blitzes get home two and a half times as often as the NFL's** (a pressure on 34% of their rushes and 8.8 sacks a 100, the NFL clubs' 19% and 3.6), with no real college count to read it against.
- **Sacks are still short**: 1.74 a team game on the NFL clubs (real 2.41) and 1.93 on the FBS teams (2.09).

## The calls read each league's own men (realism audit, the run lean, 2026-11-25)

The target (`GAPS.md`, "The roster's run lean reads a world's men against the test league's", from the even run block lane): world seed 321's FBS backs and receivers are 12 to 17 points faster than the FBS test league's typical men, so every staff leaned to the wide runs, 32% of its backs' runs called outside (26% with the lean off, the FBS test league 18%). Built over main b3992d4 (with the pass rush lane). The coordinator took Cain's yes on the fix; the choices in it were taken for him while he slept (the audit doc's list). Every size is proposed, not confirmed.

What was wrong:

- **A lean cancels inside a team, not across a league.** Lane SF10's roster lean pays each call by how far the side's men stand from the typical man at their place on a depth chart (`roster_fit::reference`), and that man was the test league's: the mean of 64 synthetic teams (`synthetic::typical_at`). What every option of one team shares cancels (a great passer adds to every throw), but what every team of a league shares doesn't. When every back in a league is 15 points faster than the test league's typical back, every staff reads its back as a burner and leans to the toss and outside zone, though he is only as fast as his league's backs, and the defenders he runs at are his league's too.
- **Two of the defense's body reads had the same fault.** The blitz lean reads the weight of a staff's named linebackers and corners over the level's typical men at those positions (`Side::blitz_lean`, L1 and C1), and the shell lean its safeties' hitter read over the level's typical pair (`Side::safety_hitter`, S-A).

What's built:

- **Each league's own typical men** (`game/roster_fit.rs`, `LeagueMen`, `LeagueSum`; `game/flow.rs`, `league_men`, `kickoff_men`): for every team the men the engine seats at kickoff with everyone dressed at the lean's 26 places (`Side::off_men`, `def_men`), averaged over the league rating by rating and weight; a place no team fills keeps the level's typical man. With them the mean weight of every man on the league's rosters at each position and the mean hitter read of the men listed at free and at strong safety, measured as the level's are (`synthetic::typical_body`, `typical_hitter`).
- **Which league:** each college division on its own (FBS, FCS, Division II, NAIA, Division III, junior college; `college::division_men`), each state's high schools (a batch of 64 schools at a time, `hs_year::state_men`), the NFL, and each other league.
- **When:** college at fall camp from the season's rosters (`college::start`), a state the day before its season (`hs_year::start_state`), the NFL and each other league at dawn the day before its first game (`pro::games::ensure_league`, `pro::other::ensure_men`). A world saved before this works them out at its next dawn (`clock::league_men`).
- **Carried with the team** (`GameTeam::league`): every game team the world builds carries its league's table, so your call sheet's draft (`world/plans.rs`), a live game, a save and a replay read the same men (`ReplaySetup`). A table from before a new rating reads as none.
- **The reads:** every lean reads about the league's typical man when the team has one (`roster_fit::reference_in`, `deviation_in`; `OffFit::of`, `DefFit::of` and `back_value` take the league), and so do the blitz lean and the shell lean (`LeagueMen::weight_at`, `hitter_at`). A team with none (the test leagues and the tools' synthetic teams) reads the level's typical men as before, so the test leagues play the same games. `AFM_LEAGUE=off` turns a world's tables off in `match_check` and `ab_check`. Nothing was retuned and no table rebuilt: the roster lean's weights are slopes, now read about the league's middle.

Measured (seed 1; `match_check` on world seed 321's FBS teams on their own schedule, 12,000 games, and its NFL clubs, 2,720 games; before is the same build with `AFM_LEAGUE=off`, which plays main's games; real FBS from cfbfastR 2022-24, real NFL 2021-25):

| | before | built | real |
|---|---|---|---|
| World 321 FBS, yards a carry | 5.334 | 5.224 | 5.122 |
| rushing yards a team game | 176.7 | 171.2 | 171.8 |
| points a team game | 26.92 | 26.41 | 26.97 |
| explosive run rate (cfbfastR's) | 0.145 | 0.137 | 0.145 |
| rushing touchdowns a team game | 1.40 | 1.32 | 1.58 |
| backs' runs called outside | 32.0% | 26.6% | |
| runs that end outside the tackles | 36.7% | 32.3% | NFL 23.1% |
| a carry inside the tackles / outside | 4.39 / 6.68 | 4.41 / 6.60 | NFL 4.05 / 5.06 |
| throws 20+ yards downfield | 12.6% | 11.8% | NFL 11.5% |
| man coverage / a blitz, of dropbacks | 35.1% / 25.7% | 32.8% / 24.4% | |
| World 321 NFL clubs, yards a carry | 4.475 | 4.489 | 4.503 |
| throws 20+ yards downfield | 12.7% | 11.7% | 11.5% |
| backs' runs called outside | 19.6% | 19.9% | |
| a blitz called, of dropbacks | 22.5% | 22.3% | 27.3% |
| NFL, FBS and high school test leagues | | the same games | |

The FBS staffs leaned to the wide runs and the deep throws on the test league's men, and both are gone. The NFL clubs' men sit near the NFL test league's at the back, so their runs barely moved, but their passers lean deep no more: lane SF10's deep lean on a world's passers (`GAPS.md`, "The typical starter isn't the world's") was this. The defense's two body reads add little: the FBS blitz rate fell 1.1 points of dropbacks (its linebackers and corners weigh more than the test league's) and the NFL clubs' 0.3.

Season lines on the world's FBS teams (`AFM_SEASONS=13`: seasons of 13 games, the same starters every week, 11 seasons):

| a year | before | built | real |
|---|---|---|---|
| thousand-yard backs | 89.3 | 84.6 | 45 to 51 |
| 2,000-yard backs | 0.36 | 0.27 | about 0.5 |
| the rushing leader | 1,942 | 1,933 | 1,809 |
| backs with 100+ carries, median a carry | 5.29 | 5.19 | 4.9 |
| 10th percentile | 4.26 | 4.23 | 3.5 |
| thousand-yard receivers | 32.2 | 34.4 | 28 to 33 |
| receivers with 25+ catches, 90th / 99th percentile | 931 / 1,231 | 934 / 1,249 | 922 / 1,353 |

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **FBS backs still gain 0.10 a carry over real**, almost all of it on the wide runs: 32% of FBS runs end outside the tackles and pay 2.2 yards more a carry than inside ones (real NFL 23% and 1.0 more; no FBS split in the repo). Receivers' blocks on corners (`GAPS.md`, "Receivers block corners too well on a world's rosters").
- **FBS rushing touchdowns** fell with the wide runs, to 1.32 a team game (real 1.58), and points to 26.41 (26.97): the red zone's runs (`GAPS.md`, "FBS rush touchdowns short of real").
- **Thousand-yard backs**, 85 a year in seasons with the same starters every week (real 45 to 51).
- **One roster table for every level**: a college call still leans by what the NFL game pays its men, now about its own league's men.
- **High school states and the lower divisions were not measured**: `match_check` plays no world's high schools or lower divisions. Each reads its own men now, so none leans the way its men differ from the test league's.

## The four-man rush: the tackle's set and the spare man's eyes (realism audit item 3, the four-man rush, 2026-11-25)

The target: what the pass rush lane left (`GAPS.md`). Two thirds of dropbacks are four-man rushes, and the edges did less than the tackles: on world seed 321's NFL clubs an edge's rush was a pressure as PFR counts them 3.7% of the time and a sack 0.75 times a 100, a tackle's 6.4% and 1.24, where real edges get more of both. A team's second tackle had a guard alone on every four-man rush. Built over main e36512a (with the run lean). The choices were taken for Cain while he slept (the audit doc's list). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_BLITZ=1` (who came, first contact and two blockers on him by rusher group, dropbacks by how many rushed) and `AFM_DEFENDERS=17` (the sack ladder and the top men), on world seed 321's NFL clubs (2,720 games), its FBS teams (3,000 games) and the NFL test league (2,720 games), seed 1. A read-out kept off main gave each block by rusher group: when and where it began, who won it, and each credited pressure and sack by how the rusher got there (free, winning his block, held). Real figures are PFR's advanced defense for 2018-24 as a team game (ends and edges listed as linebackers 4.74 pressures and 1.27 sacks, tackles 2.10 and 0.52, linebackers 1.23 and 0.36) and NFL 2021-25 by rushers.

What was wrong, two things:

- **The tackle met the end at the line.** A pass blocker mirrored his man from the snap a yard in front of him toward the passer, and he did the same against a man coming round the edge. On the NFL clubs the two met 0.79 s after the snap, the end 0.65 yards past the line and 6.8 yards from the passer (an inside man met his blocker at 0.40 s). An end who won came off far out in front of the passer's eyes, and the ball was gone before he got there. Real tackles kick back against a wide rusher and meet him two or three yards behind the line, so a win there is a pressure.
- **The spare man helped the block nearest him.** Big on big leaves one lineman without a man against four rushers. He helped the nearest block all play, usually the guard's on the 3-technique or the nose, or went to the nearest rusher nobody had engaged. The other tackle had a guard alone on every rush, and the best of them ran up the sack ladder: Philadelphia's two tackles had 20.4 and 17.3 sacks a season.

What's built:

- **The vertical set** (`scrimmage.rs`, `set_spot`, `SET_DEPTH`, `SET_PACE`). Against a man coming round the edge (a rusher with an outside contain lane) a lineman kicks back to a set point 0.3 of the way from the line to the passer's launch point, on the line from the rusher to the launch point, at 0.4 of his top speed, and takes the rusher when he is within 1.5 yards. Once the rusher is within half a yard of the set depth he mirrors him as before. A man over him and a blitzer through his gap are mirrored as before. The ends now meet their blockers 1.17 s after the snap, 2.04 yards past the line and 6.30 from the passer.
- **The spare man's eyes** (`run_snap`, the free pass blocker's search). A free blocker looking for a rusher passes over a man a teammate is on his way to and hasn't been beaten by. Without it the spare guard went after the end while his tackle set back for him, and left the inside. The plan's star (A8) is the exception, so the slide to him holds.
- **Help where the trouble is** (`late_help`, `LATE_HELP`, `LATE_MARGIN`, `LATE_REACH`, `HELP_REACH`). A free blocker helps the plan's star first, then a block whose rusher is winning it (w over 0.2), then the nearest, inside 3.5 yards of him (2.5 before). A man doubling a rusher who is not the plan's star comes off for a block inside 2.5 yards whose rusher is winning by half a point more than his own man.

The pass rush on world seed 321's NFL clubs (a team game; pressures as PFR counts them):

| NFL clubs | before | built | real (PFR 2018-24) |
|---|---|---|---|
| edges: pressures a rush, sacks a 100 rushes, pressures, sacks | 0.037, 0.75, 2.65, 0.53 | 0.052, 0.97, 3.76, 0.70 | 0.066, 1.77, 4.74, 1.27 |
| tackles | 0.064, 1.24, 4.28, 0.83 | 0.052, 0.96, 3.47, 0.64 | 0.031, 0.78, 2.10, 0.52 |
| linebackers | 0.168, 3.21, 1.41, 0.27 | 0.175, 3.48, 1.48, 0.30 | 0.172, 4.99, 1.23, 0.36 |
| first contact, s: edges, tackles | 0.54, 0.22 | 0.92, 0.25 | |
| two blockers on him, of his rushes: edges, tackles | 20.6%, 35.0% | 18.9%, 36.8% | |
| dropbacks pressured (the book), sacks a pressure | 18.3%, 0.261 | 20.2%, 0.241 | 22.2%, 0.283 |
| sacks, time to throw | 1.72, 2.42 s | 1.76, 2.43 s | 2.41, 2.71 s |

The real per rush is PFR's count over the engine's rushes (72 for the edges, 67 for the tackles a team game).

Dropbacks by how many rushed (pressured, sacked; real NFL 2021-25):

| | before | built | real |
|---|---|---|---|
| NFL clubs, 4 rushers (two thirds of dropbacks) | 13.6%, 3.5% | 15.5%, 3.4% | 27.2%, 6.0% |
| NFL clubs, 5 | 24.8%, 6.3% | 27.0%, 6.7% | 36.7%, 8.1% |
| NFL clubs, 6 | 43.0%, 14.5% | 45.4%, 14.6% | 44.5%, 9.0% |
| NFL test league, 4 rushers | 13.6%, 3.5% | 15.4%, 3.6% | 27.2%, 6.0% |
| world 321 FBS, 4 rushers | 16.0%, 4.0% | 18.1%, 3.9% | |

The nth best sack season a year (1, 2, 3, 5, 10, 25, 50, 100, 200) on the NFL clubs: 23.8 20.1 18.7 14.7 12.1 7.9 5.3 3.0 1.0 before, 23.9 20.2 17.1 13.8 10.9 7.7 5.4 3.2 1.2 built (real 19.4 16.5 15.8 14.5 12.0 9.0 6.6 4.2 2.0). The top changed hands. Philadelphia's two tackles fell from 20.4 and 17.3 sacks a season to 18.3 and 12.8, since the man left over now comes to them when they win. The Giants' long-armed power edge (Strength 119, Lower Body Strength 125, 34.6-inch arms, 9.2 points over the typical blocker) rose from 19.2 to 22.7, a third of them through a block (12% of all edges' sacks are): his power drives his man back toward the passer, and a sack through a block reads his arms (E2). He set the depth. At 0.35 of the way he had 23.6 a season and at 0.4 29.7, with the best season a year at 25.8 and 30.1; at 0.3 the best season a year stays where it was (23.9, main 23.8). Nothing is capped.

Why the edges' sacks lag their pressures. An edge's pressures went up by 42% and his sacks by 32%. A win two yards behind the line is a pressure, but it comes later in the down and the passer gets the ball out: of the pressures the engine credits to an edge, 0.25 became his sack (0.33 before). The tackles' pressure fell with their single blocks, but each of their rushes is still a pressure 1.7 times as often as real, since an inside man wins his block about as often as an end does.

On the NFL test league the edges went from 0.044 pressures a rush and 0.71 sacks a team game to 0.056 and 0.91, the tackles from 0.055 and 0.71 to 0.046 and 0.54. On the FBS teams the edges went from 0.061 and 0.87 to 0.067 and 0.96, the tackles from 0.056 and 0.52 to 0.049 and 0.42.

What had to hold (seed 1; real in brackets):

| yards a carry, yards an attempt, sacks, points a team game | before | built |
|---|---|---|
| world 321 NFL clubs (4.50, 7.05, 2.41, 22.5) | 4.489, 7.82, 1.72, 25.70 | 4.456, 7.85, 1.76, 25.64 |
| world 321 FBS, 3,000 games (5.12, 7.29, 2.00, 26.97) | 5.199, 7.80, 1.86, 26.19 | 5.208, 7.85, 1.90, 26.51 |
| NFL test league | 4.468, 7.54, 1.76, 26.42 | 4.507, 7.60, 1.86, 26.81 |

The NFL test league's points rose 0.39: 0.09 more drives a team game (more strips and picks off pressure; 10.14 to 10.23) and 2.62 points a drive (2.61). Yards an attempt rose 0.03 to 0.07 everywhere, inside the noise.

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **The four-man rush's sacks.** Its pressure went up two points and its sacks didn't move (3.4% of four-man rushes, real 6.0%). The missing sacks now sit in what turns a pressure into a sack: the edges' 0.70 a team game against PFR's 1.27, at 79% of the real pressures a rush.
- **Tackles still pressure 1.7 times as often as real a rush.** A single block inside is won about as often as one on the edge. A penalty on an inside move with a blocker beside him (no room inside) was tried and dropped: 3 points did little and 6 took sacks to 1.57 a team game. The guard's set and anchor against an inside move were not traced.
- **The ladder's top.** The Giants' long-armed power edge has 22.7 sacks a season, a third of them through a block, and the best season a year is 23.9 (real 19.4). Whether a sack through a block reads his arms too strongly (E2) was not traced.
- **NFL points** sit at 25.6 on the NFL clubs and 26.8 on the test league (real 22.5).

## Who is on the field and who gets the tackle (realism audit item 3, who makes the tackle, 2026-11-25)

The target: what the defenders' lines lane left (`GAPS.md`, "The tackle leaders are still 15% to 25% over real"). A team's tackles go to too few men, and the first question was whether the right men are on the field and whether the book credits them as real scorers do. Built over main 14fb042 (with the four-man rush). The choices were taken for Cain while he slept (the audit doc's list). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_DEFENDERS` has new lines: tackle credits by play (runs, scrambles, sacks, catches) and by how far the play went, plays that end out of bounds and who is credited, credits a 100 snaps by position on runs and on dropbacks, a team game's tackles by the final margin, the kick units' men and their tackles, and the defense's backs on the field: by the offense's receivers and the down, by the call and by the men's listed positions, by team, with the pass rush by the call's backs, who fills each back's slot and each receiver's place, and the staffs' own habits. The real side grew with them (`data/real-world/defenders.json`, `scripts/defenders.py`): nflverse's play-by-play and participation for 2023-24 (the tacklers on every play, the 22 men on the field, both sides' personnel, the rushers and FTN's pressure flag) and the FBS boxes by final margin. Played on world seed 321's NFL clubs (2,720 games, 9 seasons of 17), its FBS teams (12,000 games, 11 seasons of 13) and the three test leagues, seed 1.

One real number was wrong before. The NFL's tackles were read as solo plus assists. The league's combined tackles also count the first man of a shared tackle (a "tackle with an assist": Foyesade Oluokun's 184 in 2022 are 97 solo, 31 with an assist and 56 assists). Real NFL teams make 62.0 tackles a game (56.5 was written here) and the best tackle seasons a year are 183.0, 176.2, 168.0, 160.2 and 145.2 (not 167.0, 155.5, 150.8, 144.5 and 129.5). "Defenders' season lines" above is corrected.

What was wrong, six things:

- **A man run out of bounds was nobody's tackle.** A carrier who steps out went into the book with no tackler unless a man already had hold of him. On the NFL clubs 5.87 runs and catches a team game ended out of bounds and 44% of them credited nobody (real NFL 2023-24: 5.80 a team game, 10% with nobody). Real scorers credit the man who forced him out.
- **The backs on the field followed a rule, not what real staffs do.** Two receivers or fewer got the base defense, three got the nickel by the coordinator's habit (88% of the time), four always got six backs, and third and long against three got six half the time. Real NFL defenses (2023-24) answer two receivers with five backs on 44% of early downs and one receiver on 15%, play six backs on only 10% of early downs against four receivers, and six on 45% of third and longs against three.
- **Every fifth and sixth back was a corner.** A team's third safety played 9% of the NFL clubs' snaps (real 29%). Real fifth backs are a third safety on 45% of five-back snaps against one receiver, 38% against two and 20% against three (the big nickel), and three in four six-back groups carry three safeties.
- **Staffs differed in one habit.** A coordinator had a nickel habit and nothing for the dime. Real defenses differ most in their dime: the share of six backs on third and long against three receivers runs from 4% (the 10th percentile of 64 team seasons) to 91% (the 90th), it goes with the club's nickel habit only 0.37, and a club's own share is 0.19 alike a season later.
- **The kicker made a tenth of the kickoff tackles** (0.44 a team game on the NFL clubs, real 0.03). He came up as soon as the returner was inside his depth, with cover men still free in front of him.
- **The punt team carried two guards and no safety behind the gunners.** Real NFL punt teams carry 3.3 linebackers, 1.3 tight ends, 1.5 safeties, 0.9 backs, 0.3 ends and no offensive linemen.

What's built:

- **Forced out is a tackle** (`game/sim.rs`, `Sim::check_carrier`, `OOB_CREDIT_REACH`). When a carrier goes out of bounds with nobody on him, the nearest free defender within 6 yards has the tackle, as a scorer gives it. With 5 yards 87.7% of these plays credited a man when it was sized, and with 6 yards 90.0% do on the finished build (real 89.9%).
- **The real table of backs** (`game/calling.rs`, `PACKAGES`, `package_down`, `call_defense_memo`). The call draws four, five or six backs from the real NFL's shares by the offense's receivers (one or none, two, three, four or more) and the down (first and second; third and fourth with 1-2, 3-6 and 7 or more to go). A snap inside the 3 against two receivers or fewer is still the goal-line group's, and your answer to a personnel group (G16) still decides it for you.
- **Two habits, around the table** (`PACKAGE_HABIT`, `PACKAGE_DIME_WITH`, `PACKAGE_DIME_OWN`, `package_centers`, `lean_center`; `game/roster.rs`, `Staff::nickel`, `Staff::dime`, `nickel_habit`). A coordinator's nickel habit moves the odds of five or more backs by 1.2 for each standard deviation he sits from the typical coordinator. The odds of a sixth back move by 0.6 with that habit and by 1.2 with a dime habit of his own, new on every coordinator and kept for his career. The typical staff's chance in each cell is set so that all staffs together average the table: a rare choice gains more from the staffs who like it than it loses from those who don't. NFL coordinators' nickel habits are drawn like college ones now (0.88 with a spread of 0.08; it was 0.9 and 0.06).
- **The head coach's front still leans it** (`PACKAGE_FRONT_NICKEL`, `PACKAGE_FRONT_BASE`). A head coach who asks for a nickel base front (4-2-5, 3-3-5) keeps the fifth back on far more often, and one who asks for a 4-3 or 3-4 less often. The pull is the old rule's (it took an 88% chance to 98% or 77%), now on every cell of the table: at full pull the typical staff's 45% against two receivers on early downs becomes 85% for a nickel base and 28% for a 4-3 or 3-4, and its 98% against three receivers becomes nearly always and 96%. The roster's own lean (lane SF10) reads each receiver count's real run share (`PACKAGE_RUNS`).
- **The fifth and sixth backs can be safeties** (`game/flow.rs`, `Game::lineup`, `FLEX_COVER`, `FLEX_DIME`, `flex_cover`; `spots.rs`, `sub_safeties`). A staff teaches its third and fourth safeties the nickel when it sets its spots (each spring in college, at camp in the NFL). On a five- or six-back call the next safety takes the slot from the corner when he plays the job better against these receivers: the job is 0.6 the slot corner's and 0.4 the strong safety's against one or two receivers, 0.8 against three, 0.85 against four, and 0.75 for the sixth back, who plays underneath in the Will's place. The corner he displaces is the sixth back ahead of the next corner. Your own package or your order at corner or safety decides it for you.
- **The kicker holds** (`game/kicking.rs`, `run_return`). On a kickoff he stays the last man while a cover man is still free in front of the returner, and comes up only inside 5 yards.
- **The punt team** (`Game::punt_units`, `Side::cover_best`): the punter and the snapper, two gunners, three linebackers, a tight end, a safety as the personal protector, a back, and one more of a tight end, an edge or a safety, whoever covers best (`KICK_COVER`). A thin or pulled bench fills the last spot with the next man up, so the unit is never short.
- **The Identity tab's base front expectation** (`lane_gameplan/identity.rs`, `typical_base`) follows the new lean, and its usual base share is the measured one by the call: 16% on the world's NFL clubs, 21% on its FBS teams and 25% in the high school test league (it was 25%, 35% and a half). So the screen's expected share matches what the call does.

Who is on the field (world seed 321's NFL clubs; real NFL 2021-24 snap counts and 2023-24 participation):

| NFL clubs | main | built | real |
|---|---|---|---|
| safeties on the field a snap | 1.98 | 2.20 | 2.21 |
| corners | 2.57 | 2.61 | 2.65 |
| linebackers (real: off the ball) | 2.16 | 1.97 | about 2.0 |
| the third safety's share of the snaps | 0.09 | 0.30 | 0.29 |
| the second and third linebackers' shares | 0.91, 0.26 | 0.83, 0.16 | |
| backs a snap by listed position: 3, 4, 5, 6 | | 0.042, 0.204, 0.646, 0.108 | 0.009, 0.220, 0.660, 0.103 |
| safeties a snap by listed position: 1, 2, 3, 4 | | 0.052, 0.694, 0.246, 0.007 | 0.041, 0.713, 0.215, 0.026 |
| a third safety among five backs, against 1, 2, 3, 4 receivers | | 0.48, 0.36, 0.24, 0.18 | 0.45, 0.38, 0.20, 0.21 |
| three safeties among six backs, against 2, 3, 4 | | 0.73, 0.69, 0.68 | 0.74, 0.73, 0.77 |
| dropbacks with five or more rushers | 0.318 | 0.260 | 0.258 |

Real linebackers are 2.93 a snap by listed position with the 3-4 edges among them; with as many men on the line as the engine plays, about 2.0 of them are off the ball. Three backs by listed position are a receiver at corner (below).

The backs by the call (four, five, six; `match_check` reads the backs' slots on the field, whoever plays them):

| | NFL clubs | world 321 FBS | real NFL 2023-24 |
|---|---|---|---|
| 1 receiver, early downs | 0.885, 0.109, 0.006 | 0.843, 0.149, 0.008 | 0.839, 0.154, 0.007 |
| 2 receivers, early downs | 0.534, 0.432, 0.034 | 0.568, 0.415, 0.017 | 0.544, 0.436, 0.019 |
| 2 receivers, third and 7 or more | 0.070, 0.500, 0.430 | 0.081, 0.521, 0.397 | 0.074, 0.537, 0.389 |
| 3 receivers, early downs | 0.033, 0.856, 0.111 | 0.043, 0.881, 0.076 | 0.039, 0.882, 0.079 |
| 3 receivers, third and 3 to 6 | 0.011, 0.650, 0.339 | 0.014, 0.706, 0.280 | 0.012, 0.707, 0.281 |
| 3 receivers, third and 7 or more | 0.005, 0.489, 0.506 | 0.007, 0.536, 0.457 | 0.007, 0.546, 0.448 |
| 4 receivers, early downs | 0.065, 0.766, 0.168 | 0.031, 0.857, 0.112 | 0.016, 0.880, 0.103 |

The 136 FBS staffs sit on the table. The 32 NFL clubs play a little more base against heavy sets and a little more dime than it: eight of their head coaches ask for a 4-3 or 3-4 base, and their coordinators happen to average +0.23 in the dime habit.

How far staffs differ (the 10th percentile, the median and the 90th of a team's share, and the spread on the log odds):

| by team, by the call | five or more backs | six backs |
|---|---|---|
| NFL clubs | 0.693, 0.883, 0.939 (0.82) | 0.034, 0.123, 0.331 (1.16) |
| world 321 FBS | 0.662, 0.805, 0.910 (0.62) | 0.024, 0.080, 0.256 (1.04) |
| NFL test league | 0.637, 0.797, 0.925 (0.85) | 0.027, 0.073, 0.177 (0.89) |
| real NFL 2023-24, 64 team seasons | 0.693, 0.765, 0.887 (0.64) | 0.010, 0.080, 0.232 (1.33) |

The NFL clubs' median is over the real one because the world's offenses line up with three receivers more often than real ones (69% of snaps, real 64%), not because their staffs answer differently.

Who gets the credit (a team game; real NFL 2021-24 lines and 2023-24 plays, real FBS 2024-25 boxes):

| | main | built | real |
|---|---|---|---|
| NFL clubs: tackles (solo) | 55.89 (35.09) | 58.10 (37.12) | 62.0 (33.8) |
| runs and catches that end out of bounds | 5.87 | 5.81 | 5.80 |
| of them, credits to nobody, one man, two | 0.44, 0.46, 0.11 | 0.10, 0.79, 0.11 | 0.10, 0.84, 0.06 |
| tackles by the line, linebackers, backs | 14.4, 15.6, 25.2 | 14.3, 14.4, 28.5 | 14.4, 20.7, 26.0 |
| men with a tackle in a game | 14.7 | 14.9 | 16.8 |
| the first three men's shares of a game's tackles | 0.178, 0.139, 0.116 | 0.177, 0.139, 0.116 | 0.160, 0.126, 0.106 |
| the kicker's tackles | 0.44 | 0.07 | 0.03 |
| kickoff returns of 40 yards or more | 0.037 | 0.057 | 0.050 |
| world 321 FBS: tackles (solo) | 64.68 (33.49) | 67.27 (35.81) | 65.9 (35.4) |
| of out of bounds, credits to nobody, one man, two | 0.48, 0.37, 0.15 | 0.10, 0.76, 0.15 | |
| tackles by the line, linebackers, backs | 16.6, 19.3, 27.8 | 16.5, 18.6, 31.0 | 16.2, 21.2, 27.0 |

The real line, linebackers and backs are by roster label: real 3-4 edges are listed as linebackers, the engine's edges are its line.

The nth best tackle season a year (1, 2, 3, 5, 10, 25, 50, 100, 200):

| | main | built | real |
|---|---|---|---|
| NFL clubs | 191.4 178.3 172.6 164.8 150.7 132.0 115.9 94.2 66.3 | 197.9 186.3 178.1 168.9 156.7 136.1 121.0 97.7 70.7 | 183.0 176.2 168.0 160.2 145.2 120.5 101.8 78.8 57.2 |
| world 321 FBS | 190.9 183.1 178.1 167.5 155.7 138.9 125.4 113.2 98.5 | 202.8 185.9 179.2 171.2 158.5 143.4 130.8 118.9 104.5 | 159.5 149.5 139.0 133.5 126.0 113.5 102.0 89.0 76.5 |

Why the leaders rose. This lane makes the men on the field and the book's credits real. It does not spread a team's tackles over more men: the sideline credits add about 2 tackles a team game at both levels, and they go to the same men, mostly corners and safeties. So the rungs rose 2% to 7% on the NFL clubs and 1% to 6% at FBS, and the first three men's shares of a game's tackles are where they were. With the right men on the field, what is left shows plainly. The front seven is short: the NFL clubs' line and linebackers have 28.7 tackles a team game against the real 35.1, and a linebacker is in on 12.8 tackles a 100 run snaps against the real 18.9. The backs are over: 28.5 against 26.0, a corner 10.6 credits a 100 dropbacks against 8.75. And two men share a run's tackle half as often as real (22% against 43%), least of all on the short runs where real piles are: a run of 0 to 3 yards has two men in on it 18% of the time (real 48%). That is the next lane.

Tackle credits a 100 defense snaps on scrimmage plays (all, runs, dropbacks) on the NFL clubs: edges 4.87, 9.23, 1.38; tackles 6.52, 13.44, 0.97; linebackers 11.83, 12.80, 11.02; corners 8.70, 6.26, 10.57; safeties 10.51, 13.14, 8.49. Real NFL 2023-24 by listed position: ends 6.79, 12.62, 3.05; outside linebackers (3-4 edges and some 4-3 linebackers) 8.90, 14.24, 5.56; tackles 7.28, 13.97, 2.15; linebackers 13.77, 18.92, 10.19; corners 7.86, 6.36, 8.75; safeties 9.86, 11.95, 8.58.

The sacks fell, and why. The NFL clubs' sacks went from 1.76 a team game to 1.59 (real 2.41). Base defenses blitz about twice as often as nickel and dime ones, in real football too, and main played base against every two-receiver set: five or more men rushed on 31.8% of dropbacks. With the real table it is 26.0% (real 25.8%). The pass rush by the backs the call put on the field:

| dropbacks with four, five, six backs | share | rushers | five or more rush | pressured | sacked |
|---|---|---|---|---|---|
| NFL clubs, four backs | 0.130 | 4.69 | 0.542 | 0.268 | 0.062 |
| five | 0.684 | 4.26 | 0.220 | 0.183 | 0.043 |
| six | 0.186 | 4.21 | 0.213 | 0.178 | 0.045 |
| real NFL 2023-24, four backs | 0.151 | 4.47 | 0.417 | 0.282 | 0.056 |
| five | 0.690 | 4.23 | 0.231 | 0.296 | 0.065 |
| six | 0.159 | 4.15 | 0.226 | 0.345 | 0.086 |

The real pressures are FTN's flag, a wider count than the book's. A base defense's rush is at real (6.2% of its dropbacks sacked, real 5.6%), though it sends five or more too often (54%, real 42%). The missing sacks sit where most dropbacks are: with five and six backs the passer is sacked on 4.3% and 4.5% of dropbacks (real 6.5% and 8.6%). No rusher was lifted to cover for it.

The kicking units (NFL clubs, a team game; real NFL 2023-24):

| | main | built | real |
|---|---|---|---|
| the kicker's tackles | 0.44 | 0.07 | 0.03 |
| kickoff return average | 27.90 | 28.36 | 25.9 |
| kickoff returns of 40 yards or more | 0.037 | 0.057 | 0.050 |
| kickoff return touchdowns | 0.017 | 0.022 | 0.012 |
| punt return average | 9.10 | 8.80 | 9.5 |
| punt returns of 20 yards or more | 0.049 | 0.047 | 0.080 |
| the punt team a punt: linebackers, tight ends, safeties, backs, ends, defensive tackles, offensive linemen | | 2.99, 1.09, 1.11, 1.00, 0.72, 0.09, 0 | 3.31, 1.28, 1.53, 0.94, 0.26, 0.02, 0 |

What had to hold (seed 1; real in brackets):

| yards a carry, yards an attempt, sacks, points a team game | main | built |
|---|---|---|
| world 321 NFL clubs (4.50, 7.05, 2.41, 22.5) | 4.456, 7.85, 1.76, 25.64 | 4.456, 7.80, 1.59, 25.65 |
| world 321 FBS, 12,000 games (5.12, 7.29, 2.09, 26.97) | 5.211, 7.87, 1.90, 26.52 | 5.213, 7.77, 1.81, 26.45 |
| NFL test league | 4.507, 7.60, 1.86, 26.81 | 4.507, 7.54, 1.73, 26.73 |
| FBS test league | 4.869, 7.80, 1.84, 25.54 | 4.847, 7.73, 1.76, 25.65 |
| high school test league | 5.871, 7.33, 1.68, 21.64 | 5.792, 7.26, 1.57, 21.38 |

Rushing holds on the world's teams and the NFL test league. The high school test league gives up 0.08 a carry less (the FBS one 0.02). Its defenses now carry 4.57 backs a snap where they carried 4.39, and at that level the fifth back gets to a run sooner than the linebacker he replaces: against seven in the box a back's tackles come after 9.6 yards, 10.2 before. Yards an attempt fell 0.04 to 0.10 with more backs on the field against two receivers, and sacks 0.08 to 0.17 with fewer base snaps.

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **The tackle leaders are still over real**: the best ten seasons a year by 5% to 8% on the NFL clubs and the 25th to the 200th by 13% to 24%, every rung by a quarter to a third at FBS. The front seven's share, the pile on short runs and the backs' share: the next lane.
- **FBS teams make too many tackles in close games** (72.6 for the winner and 74.1 for the loser of a one-score game, real 66.7 and 68.0; the top man 12.0 and 12.3, real 9.9 and 10.1). Blowouts read real.
- **Sacks are 0.17 lower on the NFL clubs** (1.59, real 2.41). The sacks still missing sit in nickel and dime.
- **Receivers listed at corner.** The staff's two-way rule puts a receiver at corner when he rates 3 points over a starter there. On the world's NFL clubs receivers play 4.4% of the outside corners' snaps and 5.8% of the nickel's, at FBS 6.0% and 7.6% (the test leagues none). The same rule sends corners to receiver: a man listed at corner is in an outside receiver's place on 3.4% of the NFL clubs' snaps and 10.6% of the FBS teams' (the slot 2.0% and 2.8%). Real two-way men are one in a decade. Built 2026-12-07: "Men in their own places in the secondary" below.
- **A safety taught the nickel is listed among the corners at no cost.** 4 of the 32 NFL clubs and 31 of the 136 FBS staffs name a safety their nickel on every five-back snap whatever the offense plays, and five of the 272 FBS outside corner jobs go to one. A team's third safety plays the nickel nearly always or nearly never (spread 3.41 on the log odds, real 2.40), and at FBS his share barely moves with the receivers (0.34, 0.33, 0.32, 0.35). The free listing built 2026-12-07 ("Men in their own places in the secondary" below); the spread by team is left.
- **The world's NFL offenses line up in 11 personnel too often** (three receivers on 69% of snaps, real 64%; one receiver or none 2.3%, real 6.3%; four 2.9%, real 0.9%), run 27.4 designed runs a team game (real 24.2) and scramble 0.42 times (real 1.93).
- **Punt gunners rarely make the tackle.** Receivers and corners have 0.08 of the punt team's 1.36 tackles a team game on the NFL clubs (real 0.44 of 2.0), linebackers half of them.
- **One table for every level.** There is no real college or high school count of the backs on the field, so each level's staffs answer by the NFL's.

## The helper in the pile (realism audit item 3, the front seven's share, 2026-11-26)

The target: what "Who is on the field and who gets the tackle" left (`GAPS.md`, "The tackle leaders are still over real, and the front seven is short"). On world seed 321's NFL clubs the front seven made 28.7 tackles a team game (real 35.1), and two men shared a run's tackle half as often as real, least on the short runs where real piles are. Built over main 527f2d2 (with who is on the field). The choices were taken for Cain under his proxy (the audit doc's list). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_DEFENDERS` has new lines: on designed runs by their yards and on catches by the yards after them, who makes a tackle alone and who shares one by listed position, how the book writes the tackled plays (one man, a tackle with an assist, an assist each), credits a 100 runs and the pairs on a shared run tackle, each with the real line under it; and two debug counts (`TACKLE_DIAG`): the candidate rules for a second man on every one-man tackle (`PILE_WHO`, `PILE_MASK`, `PILE_N`) and where the front is at a run's first contact (`FRONT_AT_CONTACT`). The real side is new in `data/real-world/defenders.json` (`pbp.tacklers`, from nflverse's 2023-24 play by play and participation; `per_team_game.with_an_assist`, from the weekly lines). Played on world seed 321's NFL clubs (2,720 games, 9 seasons of 17), its FBS teams (12,000 games, 11 seasons of 13) and the three test leagues, seed 1.

What real scorers do. The NFL's book writes a shared tackle two ways: "(A; B)", an assist each, and "(A, B)", a tackle for A with an assist from B. In 2023-24 it writes 38.5% of the shared tackles on runs and 38.9% on catches the second way. On a run for a loss it is nearly always the second (394 of 406 in 2023), and A has the whole tackle for loss: no play names two men for one. A gamebook's solo column is the tackles one man made alone and the first men of the tackles with an assist, 33.8 and 5.5 a team game (2021-24). The NCAA's and the high school books have one form, one man's solo or two men's assists, and a shared tackle for loss is half each.

What was wrong. A tackle had the men in its fight, one or two, and nobody else. Half of the one-man tackles on runs end within 0.1 s of the hit (50.4%; catches 58.7%): an NFL tackler's pull in the fight reads his Tackling against a fixed 60, the typical pro linebacker sits near 80, and the fight is over before a second man can join. The men around the runner at the line were in blocks, and a man in a block was never in on a tackle. Real scorers name the blocked man the runner falls into. So two men shared 21.9% of the NFL clubs' tackled runs (real 43.1%): 9.3% of the runs for a loss (31.1%), 17.8% of 0-3 yards (47.9%) and 26.7% of 3-6 (46.9%).

What's built:

- **The helper in the pile** (`game/sim.rs`, `Sim::pile_credit`, `HELPER_REACH` 1.6). When one man brings a runner down, the nearest defender in a run block or a block on a return, not sealed or driven out of it and not rushing the passer, whose closest approach over the 0.3 s of the fall is within 1.6 yards (the runner falling, the man moving on), is in on the tackle. 1.6 yards is the standing tackle's reach (`Sim::tackles`), not a new size. He doesn't stop the runner (a blocked man is out of the play, lane SF3), and nothing draws from the play's random stream, so every snap ends where it did and every game plays the same.
- **The NFL's two forms** (`game/rules.rs`, `helper_form`; `game/stats.rs`, `book`, `PlayRecord::helped`). The pro book writes the helper "(A, B)": a solo tackle for the first man and an assist for the helper. It writes every shared loss that isn't a sack the same way, the first man with the whole tackle for loss. College and high school keep their one form, and the helper isn't credited there yet (below).
- **The man's own work** (`PlayRecord::tackled_by`). The helper has an assist and a tackling grade of 0.1, no stop. Growth from results (the run stop's Recognition trial and the Tackle trials, `results/mod.rs`), the tape's tags (`world/scouting/film/tape.rs`), the Data section's stops (`world/tally/depth.rs`) and the film page's "Made the tackle" read only the men who made it; the film page says "In on the tackle" for the helper. The box score, the Data section's tackles and splits and the play text count both men.

Sizing (the NFL clubs; tackles a team game, one-man tackles, two men on a tackled run in all and on runs for a loss, of 0-3 yards and of 3-6, two men on a tackled catch):

| | tackles | alone | two men on runs | <0 | 0-3 | 3-6 | catches |
|---|---|---|---|---|---|---|---|
| main | 58.10 | 37.12 | 0.219 | 0.093 | 0.178 | 0.267 | 0.234 |
| a blocked man within 1.6 yards (built) | 61.73 | 33.49 | 0.353 | 0.126 | 0.352 | 0.477 | 0.239 |
| the same with sealed and driven men | 62.02 | 33.20 | 0.363 | 0.129 | 0.363 | 0.493 | 0.240 |
| a blocked man within 2.0 yards | 63.38 | 31.83 | 0.413 | 0.153 | 0.438 | 0.554 | 0.242 |
| and free men within 1.2 yards near the line | 62.84 | 32.38 | 0.386 | 0.168 | 0.410 | 0.507 | 0.250 |
| and free men within 1.6 yards near the line | 63.57 | 31.65 | 0.410 | 0.195 | 0.452 | 0.527 | 0.256 |
| real NFL | 62.02 | 33.82 | 0.431 | 0.311 | 0.479 | 0.469 | 0.197 |

A sealed or driven man adds 0.3 a team game and isn't at the tackle; 2.0 yards and free men take the total over real, and free men add most on catches, where two men are already in the fight too often (below). So the helper is a blocked man within the standing reach.

How the book writes the tackled plays (the NFL clubs; one man, a tackle with an assist, an assist each):

| | main | built | real NFL 2023-24 |
|---|---|---|---|
| runs for a loss (under 0 yards) | 0.907, 0, 0.093 | 0.874, 0.097, 0.029 | 0.689, 0.303, 0.006 |
| runs of 0-3 yards | 0.822, 0, 0.178 | 0.648, 0.174, 0.178 | 0.521, 0.162, 0.317 |
| 3-6 | 0.733, 0, 0.267 | 0.523, 0.209, 0.267 | 0.531, 0.154, 0.314 |
| 6-10 | 0.700, 0, 0.300 | 0.633, 0.067, 0.300 | 0.597, 0.141, 0.262 |
| 10-20 | 0.734, 0, 0.266 | 0.708, 0.025, 0.266 | 0.648, 0.129, 0.222 |
| 20 or more | 0.751, 0, 0.249 | 0.750, 0, 0.249 | 0.818, 0.077, 0.103 |
| catches | 0.766, 0, 0.234 | 0.761, 0.007, 0.233 | 0.803, 0.077, 0.119 |

The helper is at real from the line to 6 yards. Behind the line two men are in on too few tackles (12.6%, real 30.9%): the runner is down in a tenth of a second and a blocked man is rarely beside him back there. Past 6 yards the helpers real scorers name are free men arriving as he goes down, and the engine has none; on runs of 20 or more the pursuit arrives together, so two men are in the fight too often. All three are in `GAPS.md`.

Who it names (designed runs, credits a 100 runs alone and shared; real by listed position, its ends and outside linebackers both edges): edges 12.79 and 10.46 (real ends 7.46 and 11.57, outside linebackers 6.98 and 10.80), tackles 15.41 and 15.79 (9.19 and 16.77), linebackers 9.92 and 19.63 (12.33 and 20.40), corners 8.23 and 8.42 (7.32 and 8.53), safeties 15.62 and 13.25 (11.27 and 14.44). The most common pairs on a shared run tackle: a tackle and a linebacker 22.0% (real 11.0%), an edge and a linebacker 11.3% (an end and a linebacker 7.8%, an outside linebacker and a linebacker 6.8%), a linebacker and a safety 9.8% (9.5%).

What it moved (a team game; real NFL 2021-24 lines, 2023-24 plays):

| NFL clubs | main | built | real |
|---|---|---|---|
| tackles | 58.10 | 61.73 | 62.02 |
| solo as a gamebook writes it (alone, with an assist) | 37.12 | 37.37 | 39.31 (33.82, 5.49) |
| tackles by the line, linebackers, backs | 14.3, 14.4, 28.5 | 16.6, 15.4, 28.8 | 14.4, 20.7, 26.0 |
| men with a tackle in a game | 14.9 | 15.3 | 16.8 |
| the first three men's shares of a game's tackles | 0.177, 0.139, 0.116 | 0.172, 0.135, 0.113 | 0.160, 0.126, 0.106 |
| a team leader's share of a season's tackles | 0.149 | 0.145 | 0.122 |
| the nth best tackle season a year (1, 2, 3, 5, 10) | 197.9 186.3 178.1 168.9 156.7 | 208.7 193.6 187.8 174.9 160.8 | 183.0 176.2 168.0 160.2 145.2 |
| the 25th, 50th, 100th and 200th | 136.1 121.0 97.7 70.7 | 142.0 124.7 101.3 73.0 | 120.5 101.8 78.8 57.2 |
| tackles for loss (the best season a year) | 4.54 (32.6) | 4.54 (32.6) | 4.64 (22.0) |
| NFL test league: tackles | 57.87 | 61.10 | 62.02 |
| its line, linebackers, backs | 12.3, 15.9, 29.7 | 14.4, 16.7, 30.0 | 14.4, 20.7, 26.0 |

The real line and linebackers are by listed group, its 3-4 edges among the linebackers: the front seven together make 32.0 tackles a team game on the NFL clubs (real 35.1; 28.7 before).

Why the leaders rose. The helper's tackles went to the men already making them, in about the same shares, so the rungs rose 3% to 6% with the total, and the first three men's shares of a game fell only a little. The total is at real now and the spread of a team's tackles over its men is not: 15.3 men have a tackle in a game (real 16.8) and the leader has 14.5% of his team's season (12.2%). Where the front seven is still short: on runs it has 84.0 credits a 100 runs (real 95.5), at real a team game (23.05 against 23.14) only because the world's offenses call 27.4 designed runs a team game (real 24.2), with linebackers 9.9 alone a 100 runs (real 12.3) and safeties 15.6 (11.3); on dropbacks its sack plays (1.59 a team game, real 2.50) and the scrambles it runs down (0.42, real 1.93) are short. On runs of 6-10 yards safeties make 59.7% of the one-man tackles (real 30.3%) and linebackers 12.2% (25.2%): the front's pursuit on longer runs is the next lane.

The college side. Credited at FBS too, the helper takes the world's FBS teams from 67.3 tackles a team game to 71.1 (real 65.9) and their solo from 35.8 to 31.9 (35.4). Their fights already run long: the fight reads a tackler against the pros' mark at every level, so the typical FBS linebacker's pull is 0.81 where a pro's is 1.76, and two men already share 30.5% of the FBS teams' tackles (real 30.1%, from the boxes; the NFL's 29.4%). Read against the level's typical men instead (measured with a temporary switch), the FBS teams make 63.4 tackles a team game with two men on 21.7% of runs, the NFL's pattern before the helper, and with the helper credited 67.6 with solo 36.2: the right shape. But that read takes FBS rushing from 5.21 a carry to 4.75 (real 5.12) and points from 26.5 to 24.1 (27.0), because it shortens the fights after contact, where the world's college backs get their extra yards (FBS backs 2.68 before contact and 2.50 after, the NFL clubs' 2.55 and 1.88; real NFL backs 2.30 and 2.08, PFR 2018-25). The data has no real college split of yards before and after contact to say which part of real college rushing is short. So the level's read is its own lane, with the yards before contact at FBS and in high school, and the helper waits for it there (`rules::helper_form`).

What had to hold. Every game plays the same at every level, so the averages are main's (seed 1; yards a carry, yards an attempt, sacks, points a team game): the NFL clubs 4.456, 7.80, 1.59, 25.65; the FBS teams 5.213, 7.77, 1.81, 26.45. The world's FBS teams and the FBS and high school test leagues print the same tackles and lines as main.

What it doesn't fix (all in `GAPS.md`, each proposed, not confirmed):

- **The tackle leaders are still over real**, by the spread of a team's tackles over its men: the best season a year 208.7 on the NFL clubs (real 183.0) and 202.8 at FBS (159.5).
- **Piles at and behind the line are short**: two men on 12.6% of the tackled runs for a loss (real 30.9%), with no free helper past 6 yards and too many men in the fight on runs of 20 or more.
- **The tackle fight reads every level against the pros' mark**, and the college side waits on it.
- **Two men in the fight at the catch**: 22.3% of the tackled catches under 3 yards after the catch are written as an assist each (real 6.0%), and there is no helper there.
- **The front's pursuit on longer runs**: safeties make twice the real share of the one-man tackles on 6-10 yard runs.
- **The NFL's book on a sack's tackle for loss**: no real half sack carries one; the engine gives each man half.

## Yards before contact as the charting keeps it, and why linebackers make too few first tackles (realism audit item 3, the front's pursuit, 2026-11-26)

The target: the front seven's pursuit on longer runs and the linebackers' first tackles (`GAPS.md`, "Safeties and linebackers end the wrong runs"). On world seed 321's NFL clubs linebackers were the first tackler on 20.4% of the backs' designed runs (real 27.8%, the first listed tackler, nflverse 2021-24), the backs on 37.1% (29.1%), and on runs of 6-10 yards safeties made 59.7% of the one-man tackles (30.3%). Built over main 19324b4. The choices were taken for Cain under his proxy (the audit doc's list). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_RUNDIAG=1` and `AFM_DEFENDERS=17` on world seed 321's 32 NFL clubs (2,720 games, seed 1), each try behind a temporary switch that is not kept; the switches and their read-outs are saved in the project folder at `afm/item3-linebackers/linebacker-trials.patch`. The real side: the first listed tackler by listed group and the play's yards, nflverse 2021-24; yards before and after contact, PFR 2018-25 (charted by SIS).

What was wrong in the book. Yards before contact ran to the first hit that held (`Notes::first_contact`), so a missed tackle wasn't contact. PFR's count runs to the first touch, a broken tackle's included. Counting no miss, the NFL clubs' backs gained 2.55 yards a carry before contact and 1.88 after; counting every miss, 2.10 and 2.33; PFR 2.30 and 2.08. A dive at his legs from the side or behind gets a hand on him as it misses (it trips him or knocks him off stride, `first_hit`), and a head-on miss is his move, with nobody touching him.

What's built: **yards before contact as the charting keeps it** (`game/sim.rs`, `Notes::touched`, `first_hit`; `game/scrimmage.rs`, `run_snap`). First contact in the book is the first hit that held or, sooner, a missed dive at his legs from the side or behind (the tackler more than about 73 degrees off his path, `head_on` under 0.3). Only the book reads it: the box score's and the Data section's yards before and after contact, the elusive rating, the film page, the game day page and the play text. The replay's spot for a fumble it rules down by contact still reads the first hit that held (`SnapResult::before_hit`; `game/flow.rs`, `officiate`), so every game plays the same.

| backs' designed runs, yards a carry before / after contact | main (the first hit that held) | every miss counted | built (a miss from the side or behind) | real |
|---|---|---|---|---|
| world seed 321's NFL clubs (2,720 games) | 2.55 / 1.88 | 2.10 / 2.33 | 2.32 / 2.11 | 2.30 / 2.08 (PFR 2018-25) |
| its FBS teams (12,000 games) | 2.68 / 2.50 | | 2.43 / 2.75 | no real split |
| NFL test league (400 games) | 2.47 / 1.96 | | 2.20 / 2.23 | |
| FBS test league | 2.47 / 2.35 | | 2.15 / 2.67 | |
| high school test league | 3.06 / 2.72 | | 2.67 / 3.11 | |

So the NFL's run game was at real on the split all along, and a college back's extra yards are after contact (2.75 a carry at FBS, the NFL clubs' 2.11). The backs' lasting spread before contact over 204-carry blocks reads 0.50 on the NFL clubs on the charting's count (0.55 on the old; real true spread 0.36, PFR). The longer tackle fight below was sized on the old count and is dropped.

Why linebackers make too few first tackles (traced, not built). Two causes, both measured:

- **A climber's whiff costs him nothing.** A lineman climbing to a linebacker who slips him (`lands_block`) tries again 0.15 or 0.3 s later, and a block that lets its man go to chase (the runner past him) leaves him for the next climber: of the men let go on designed runs, 41.3% of the linebackers were in a block again within 0.5 s (172,135 let go), corners 77.4%, safeties 65.6%, edges 0.1%. That is the stalk block's mirror (one less the whiff chance), and real enough for a corner. But a real climber a linebacker beat is out of the play.
- **The linebackers wait at one depth.** While the runner is behind the line a linebacker fills to 2.6 yards past it and holds at 2.1, mirroring the runner (`scrimmage.rs`, the linebacker's run fit, `lb_fill`; minor bug 164 and bug 305 sized it for his stops' yards). So their first contacts pile up a yard past the line: 7.9% of all runs meet a linebacker there, against 1.7% at the yards either side. And the back's hole read counts a free man coming to the hole in full (`run_carrier`), so a free linebacker sends him to the cutback or the edge.

What freeing them did. A climber who whiffs on a linebacker past the phone booth needs his feet back (0.35 to 1.3 s by his Agility and Blocking In Space) and has to be between the backer and the ball before he can land on him again:

| NFL clubs | main | the beaten climber | with the slip at 0.3, the fight 1.43 times as long and the line's sheds 0.7 | real |
|---|---|---|---|---|
| linebackers first tackler (yards when they are) | 0.204 (4.05) | 0.286 (3.82) | 0.277 (4.28) | 0.278 (3.69) |
| the line | 0.425 (2.21) | 0.402 (1.82) | 0.378 (2.26) | 0.431 (2.50) |
| the backs | 0.371 (6.48) | 0.312 (5.75) | 0.345 (6.32) | 0.291 (6.96) |
| safeties' share of one-man tackles on 6-10 yard runs | 0.597 | 0.552 | 0.552 | 0.303 |
| yards a carry, inside / wide of the tackles | 4.46, 3.92 / 5.93 | 3.83, 3.16 / 5.21 | 4.45, 3.89 / 5.70 | 4.50, 4.26 / 4.72 |
| runs outside the tackles | 0.266 | 0.299 | 0.290 | 0.231 |
| yards before contact, as built | 2.32 | about 1.8 | about 2.0 | 2.30 |
| two men on a tackled catch | 0.239 | | 0.304 | 0.197 |
| tackles, points a team game | 61.7, 25.6 | 62.6, 24.2 | 65.1, 26.2 | 62.0, 22.5 |

The beaten climber puts linebackers at the real share, but the back meets the waiting linebacker a yard past the line and bounces off him into the line, which catches him behind it (the line's first contact is behind the line on 38.6% of its tackles, 33.3% before, on the old count): 0.62 yards a carry lost, most of it inside. Getting it back with a longer fight and slower line sheds broke the catch (two men on 30% of tackled catches), points, tackles and the line's first tackles, and the fight's length rested on the old count. So nothing of it is built. What it needs, in order, as its own lane: linebackers who fill downhill from their read and meet the runner where real ones do, a back who presses the hole at a free linebacker (he makes him commit), then the climber's whiff. In `GAPS.md`.

What had to hold. Every game plays the same at every level: on the NFL clubs (seed 1) 4.456 yards a carry, 7.80 an attempt, 5.20 after the catch, 61.73 tackles and 25.65 points a team game, as main.

## The second level: the climber a linebacker beat, the shed that reads the block and the misread fit (realism audit item 3, the second level, 2026-11-27)

The target: the lane the section above asked for, linebackers' first tackles on runs with yards a carry held at real and no longer tackle fight. Built over main 5941f9c. The choices were taken for Cain under his proxy (the audit doc's list). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_RUNDIAG=1` and `AFM_DEFENDERS=17` on world seed 321's 32 NFL clubs (2,720 games, seed 1), and the pick on its FBS teams (12,000 games), each try behind a temporary switch that is not kept; the switches and their read-outs are saved in the project folder at `afm/item3-second-level/`. The real side: the first listed tackler on the backs' designed runs by listed group (interior linemen, edges, linebackers, corners, safeties) and the run's yards, nflverse 2024, inside or outside the tackles by nflverse's run gap.

What was wrong. Three things, each measured on the NFL clubs:

- **A climber's whiff cost him nothing** (the section above): a lineman a linebacker slipped tried again 0.15 or 0.3 s later.
- **A man losing his block came off it at full strength.** The shed's pull reads the block, 2 × (0.5 + w) a second, but it was never less than 2 a second (minor bug 164: any block not sealed), so it read the block only past a half-won one, and a tackle driven two yards off the ball came off for the runner as hard as one halfway to shedding his man. Interior linemen were the first tackler on 23.2% of the runs (real 18.5%) and on 39.3% of the 1-4 yard runs inside the tackles (real 25.6%), 41% of those right off a shed. The second level's own pull already read the block down to 0.2.
- **A misread fit cost nothing.** A misfit linebacker slid 2.5 yards for 0.8 s with his eyes on the runner and his fill kept, so the gap he left closed behind him: a run against one gained 4.36 a carry, a clean one 4.36.

What's built:

- **The climber a linebacker beat** (`game/sim.rs`, `lands_block`, `CLIMB_RECOVER`, `LB_SLIP`). A climber who whiffs on a linebacker 1.5 or more yards past the line can't land on him again until he has his feet back, clamp(0.8 - 0.010 × (Agility - 60) - 0.006 × (Blocking in Space - 60), 0.35, 1.3) seconds, and is half a yard nearer the ball than him: the check a beaten pass blocker already has (`can_square`). The linebacker's extra slip goes from 0.4 to 0.2, since a slip now counts.
- **The shed that reads the block** (`SHED_FLOOR` 0.5). The runner's pull on a man in a block is at least 2 × 0.5 a second, so it reads the block from an even one up: a man even or losing in his block comes off it at half the pull he had, one winning it by less than half at between half and all of it, and past that nothing changes. It reads the block for every man, with no rule by position.
- **The misread fit** (`game/scrimmage.rs`, `misfit_gap`, `MISFIT_GAP` 2.5). A misfit linebacker fills the wrong gap: half a yard past the line, 2.5 yards past where the runner was on his first look at the run (the false way on misdirection), and he stays in it until the runner is through the line. A misfit deep back is still 2 yards late to his fit.

| NFL clubs (2,720 games) | main | the beaten climber | the shed's floor | both | built (both and the misfit) | real |
|---|---|---|---|---|---|---|
| yards a carry, backs' designed runs | 4.46 | 4.21 | 4.80 | 4.51 | 4.53 | 4.50 |
| inside / outside the tackles | 3.92 / 5.93 | 3.65 / 5.57 | 4.31 / 6.17 | 3.98 / 5.83 | 4.01 / 5.86 | 4.26 / 4.72 |
| runs outside the tackles | 0.250 | 0.259 | 0.252 | 0.261 | 0.259 | 0.231 |
| first tackler: interior linemen | 0.232 | 0.224 | 0.209 | 0.202 | 0.200 | 0.185 |
| edges | 0.177 | 0.176 | 0.159 | 0.159 | 0.159 | 0.252 |
| linebackers | 0.192 | 0.228 | 0.192 | 0.234 | 0.233 | 0.233 |
| corners | 0.130 | 0.125 | 0.139 | 0.132 | 0.134 | 0.116 |
| safeties | 0.225 | 0.205 | 0.252 | 0.229 | 0.229 | 0.178 |
| two men on a tackled run / catch | 0.353 / 0.239 | 0.366 / 0.243 | 0.348 / 0.240 | 0.361 / 0.240 | 0.363 / 0.240 | 0.431 / 0.197 |
| tackles, points a team game | 61.7, 25.6 | 62.2, 25.0 | 61.7, 26.5 | 62.1, 25.7 | 62.0, 25.8 | 62.0, 22.5 |

The beaten climber alone takes 0.25 yards a carry, as in the section above (the back meets the linebacker who got free and bounces into the line); the shed's floor alone gives 0.34 back; together they hold yards a carry at real with linebackers at the real share and interior linemen nearer it. Interior linemen make 33.7% of the first tackles on the 1-4 yard runs inside the tackles (39.3% on main, real 25.6%). A misread fit now costs the defense: a run against a misfit linebacker gains 4.50 a carry and goes 10 yards or more 10.7% of the time, a clean one 4.40 and 9.5%.

Where the linebackers' first tackles land:

| NFL clubs, linebackers' share of the first tackles by the run's yards | a loss or none | 1-4 | 5-9 | 10-19 | 20+ |
|---|---|---|---|---|---|
| main | 0.107 | 0.251 | 0.187 | 0.084 | 0.126 |
| built | 0.114 | 0.312 | 0.227 | 0.104 | 0.152 |
| real | 0.233 | 0.239 | 0.262 | 0.158 | 0.072 |

So the share is real but the runs are not: a linebacker still meets the runner a yard or two past the line, where he fills (2.6 yards past it), and rarely in the backfield. In `GAPS.md` ("Safeties and linebackers end the wrong runs").

On world seed 321's FBS teams (12,000 games) the pick holds the run game: 5.21 yards a carry to 5.23 (real 5.12), 26.4 points a team game to 26.7, linebackers the first tackler on 23.2% of the backs' runs to 27.5%, interior linemen 16.1% to 13.9% and edges 20.9% to 19.0% (no real split by group at FBS). A run against a misfit linebacker gains 5.19 a carry, a clean one 5.03 (5.09 and 5.07 on main), and the backs' runs of 20 or more stay at 2.4% (real 3.9%).

On the test leagues (each level's typical men, 1,000 games, seed 1) linebackers go past real: the NFL's from 21.4% of the first tackles to 27.1%, FBS 22.2% to 28.2% and high school 22.1% to 28.8%, with the NFL's interior linemen 18.7% to 16.4% (real 18.5%). The NFL test league's backs gain 4.38 a carry (main 4.49, real 4.50), FBS 4.85 (4.86) and high school 5.65 (5.77). There the beaten climber alone costs 0.35 a carry (the world's clubs 0.25) and lifts linebackers 5.0 points (3.6), and the floor alone gives back the same 0.33. The likely why is the gap between the typical men and the world's (`GAPS.md`, "The typical starter isn't the world's"): the world's NFL offensive linemen carry 15 to 18 more Agility than the typical starter and 3 to 6 more Blocking in Space, so its climbers whiff less and get their feet back sooner. The sizes are set on the world's clubs, the men the game plays.

What it costs. The linebackers' new tackles go to the same men, so the tackle leaders go further over real: the NFL clubs' 1st, 10th and 50th tackle seasons a year 208.7, 160.8 and 124.7 to 214.1, 168.3 and 130.9 (real 183.0 and 145.2 for the 1st and 10th), FBS 202.8, 158.5 and 130.8 to 212.2, 165.4 and 137.7 (real 159.5, 126.0 and 102.0). And the edges, already short, lose a little more with the shed's floor (17.7% to 15.9%, real 25.2%): on inside runs they are in a block with a tight end, a back or a receiver most of the time, and the free ones are behind the runner. Both are in `GAPS.md` ("The tackle leaders are still over real, and the front seven is short"; "Edges make too few tackles on inside runs").

Tried and not built (NFL clubs, each with the climber beaten and the shed's floor):

| | yards a carry (inside) | linebackers first | of the stuffs | of the 1-4 yard runs |
|---|---|---|---|---|
| built | 4.53 (4.01) | 0.233 | 0.114 | 0.312 |
| the fill 2.0 yards past the line, the hold 1.5 | 4.33 (3.69) | 0.279 | 0.120 | 0.402 |
| the fill 1.5, the hold 1.0 | 4.19 (3.46) | 0.309 | 0.198 | 0.453 |
| the fill 1.0, the hold 0.5, no extra slip | 4.47 (3.78) | 0.270 | 0.277 | 0.388 |
| the fill timed by his read (the sooner he read the run, the nearer he fills) | 4.38 (3.72) | 0.271 | 0.167 | 0.386 |
| real | 4.50 (4.26) | 0.233 | 0.233 | 0.239 |

A nearer fill gives linebackers the real stuffs only with far too many of the 1-4 yard runs and the inside run game short by half a yard a carry or more, and why a nearer linebacker costs the inside runs that much is not traced yet. A back who presses the hole at a free linebacker to make him commit (his hole read counting a free man past the line at a quarter or half of his weight) moved nothing (4.64 against 4.65 a carry, linebackers 23.6% against 23.8%, on the floor at 0.25). The double team's length before the climb and the linebackers' hold and scrape depths moved nothing either. The floor at 0.25 gave 4.65 a carry and interior linemen 19.0%; at 1.0 (main's) with the climber beaten 4.21 and 22.4%. A flat cut to the interior linemen's sheds alone was dropped for the floor, which reads the block for every man.

What had to hold. Passing barely moves: 7.79 yards an attempt on the NFL clubs (main 7.80), 7.78 at FBS (7.77). The backs' runs on the charting's count: 2.39 yards before contact and 2.10 after on the NFL clubs (main 2.32 and 2.11, real 2.30 and 2.08).

The real column above, corrected (2026-12-07, thread "Fix linebacker fill and edges"). It grouped the real tacklers by the depth chart's listing, every DE and OLB at edge. By PFF role (`players.parquet`, `pff_position`, nflverse 2024) linebackers end 27.3% of the backs' designed runs (not 23.3%) and make 27.9% of the stuffs (not 23.3%), and edges end 17.1% (not 25.2%), so the built lane left linebackers 4.4 points short and edges at real. `match_check`'s SF9 tables read by role now, with inside and wide runs by length. Why a nearer linebacker cost the inside runs is traced: a defensive back within 5 yards of the line plays the run with plain pursuit, so corners crash and make 23.0% of the stuffs (real 8.6%), and with linebackers at the line too the inside run is overloaded. With the backs on their run fit a nearer, gap-taking linebacker holds the inside runs (4.06 a carry, main 3.85, real 4.27), but the back bounces wide more and the wide run pays a yard over real, so it waits for the wide run (`GAPS.md`, "Safeties and linebackers end the wrong runs"; the trials in the project folder at `afm/item3-lb-fill-edges/`).

## College quarterback runs and the zone read (realism audit item 3, college quarterback runs, 2026-11-27)

The target: `GAPS.md`'s "College quarterbacks run too little". World seed 321's FBS backs carried 29.8 times a team game and its quarterbacks 1.9 with their scrambles, where real FBS backs carry 23.7 and quarterbacks 7.0 (cfbfastR 2024, regular-season games between FBS teams; a college book counts scrambles as runs). Built over main 9615232. The choices were taken for Cain under his proxy (the audit doc's list). Every size is proposed, not confirmed.

How it was measured. `match_check` with `AFM_QBRUN=1`, a new read-out kept on main (who carries the ball, the quarterbacks' designed runs, sneaks, scrambles and kneels apart, by down and distance, by team, by scheme, by the starter's legs, and each run call with the quarterback's share of its carries, his yards and everyone's), on world seed 321's FBS teams on their own schedule (12,000 games) and its 32 NFL clubs (2,720 games), and on the three test leagues (4,000 games), all seed 1; each try behind a temporary switch that is not kept, the switches and their read-outs in the project folder at `afm/item3-qb-runs/`. The real side: cfbfastR 2024 by the carrier's position (quarterbacks 7.03 a team game at 5.82 a carry, 19.3% of them 10 or more, 4.5% 20 or more, 7.5% for a loss; backs 23.67, receivers 1.13), and nflverse 2024 (designed quarterback runs 1.62 a team game at 3.56 a carry with the sneaks, scrambles 1.95 at 7.85, kneels 0.74). cfbfastR doesn't mark scrambles, so the FBS designed runs are an estimate: split by the yards each kind gains (designed runs about 4.6 a carry with the sneaks, scrambles the NFL's 7.85), about 4.3 a team game are designed (3.6 to 4.7 on other splits) and 2.7 scrambles.

What was wrong. Three things:

- **His legs were read on the pros' scale.** The call table's quarterback runs ride on his running threat (`flow::qb_run`): his moves (0.6 Speed and 0.4 Elusiveness, less his size's cost) from 68, no threat, to 88. Most college starters sit near the bottom of that scale, so a man as quick as his league's typical starter read as no runner, and his staff called his power as if he couldn't run.
- **Only two systems had his runs in the book.** The spread option (from the gun, the zone read 5 and his power 2.5 times his threat) and the air raid (1.5 and 1). A West Coast, wide zone, power gap or wing-T staff called none whoever played quarterback: on main the world's 64 West Coast teams' quarterbacks ran 0.72 designed times a game, the sneaks and the broken meshes.
- **The zone read was broken.** The line blocked whoever stood on the backside, so the end the quarterback should read was most often blocked, and he read the nearest free man, often one who wasn't playing it; nobody played a plan at the mesh, and a keep ran at the back's press to the line (4.1 yards a second). On main the world's FBS zone reads gained 4.63 a call (3.68 a keep) against inside zone's 4.55, and the NFL clubs' 3.86 (2.57) against 4.12.

What's built:

- **His legs against his own league** (`game/flow.rs`, `qb_legs`): the same moves less those of the typical quarterback starter in his league (`roster_fit::reference_in`, each college division's own typical men, or the level's). On world seed 321's FBS teams the starters' legs run from -14.7 at the 10th team to 17.7 at the 90th.
- **His runs in every college system's book** (`game/calling.rs`, `run_weights`, `QB_LEGS_LEAN`, `ZONE_READ_SHARE`, `QB_POWER_SPREAD`, `QB_POWER_BOOK`). Below the NFL the staff leans to the runs he can keep by e^(0.12 × legs): 3.3 times the calls for a man 10 points quicker than the typical starter, 0.3 times for one 10 points slower. The zone read, the speed option and the triple option take the lean; his power from the gun is 3.5 times it in the spread option and 1.5 times it everywhere else; and from the gun a share min(0.35 × lean, 1) of the inside zone is read at the mesh as a zone read, all of it for a man about 9 points quicker than the typical starter. The NFL keeps its own book.
- **The read key** (`game/scrimmage.rs`, `read_key`): on a zone read or a triple option the line leaves the first man on the line outside its last backside blocker alone, and the quarterback reads him while nobody has blocked him (`read_option`).
- **His plan** (`READ_CRASH`, `READ_CRASH_LEGS`, `READ_SHOW`, `READ_CRASH_DEPTH`, `MESH_HOLD`): at the snap he means to crash on the back with chance clamp(0.3 - 0.008 × the quarterback's legs, 0.05, 0.95), else to sit, as a staff tells its end to play the quarterback when he can hurt them. From his first step (0.1 s) he shows it: a crash goes flat down the line at full pace to half a yard behind it on the back's path, a sit squeezes toward the quarterback. The ride holds him on his plan 0.35 s after the ball goes (longer the better the quarterback's ball handling), then a man who crashed takes the back and a man who sat the quarterback.
- **The keep at his own speed** (`KEEP_OUTSIDE`): the press is off once he keeps, and he aims 2.5 yards outside the read key when the key is wider than his old aim, 6 yards to the backside.

| World seed 321's FBS teams (12,000 games) | main | the zone read alone (trial) | built | real |
|---|---|---|---|---|
| designed quarterback runs a team game, sneaks in (a carry) | 1.20 (3.38) | 1.28 (3.93) | 4.45 (4.96) | about 4.3 (about 4.6) |
| of them for a loss | 20.9% | 21.0% | 8.5% | |
| his runs and scrambles a team game (a carry) | 1.91 (3.70) | 1.99 (4.03) | 5.13 (4.84) | 7.03 (5.82) |
| of them 10+, 20+, for a loss | .118 .021 .133 | .136 .023 .137 | .137 .019 .074 | .193 .045 .075 |
| by team, the 10th, 50th and 90th a game | 1.02 1.41 3.35 | 1.00 1.44 3.34 | 1.36 3.24 11.78 | 2.85 6.48 12.31 |
| scrambles a team game (a carry) | 0.71 (4.24) | 0.71 (4.21) | 0.69 (4.09) | about 2.7 (the NFL's 7.85) |
| the backs' carries a team game (a carry) | 29.84 (5.17) | 29.82 (5.16) | 27.05 (5.17) | 23.67 (5.11) |
| zone reads a team game, his share of them | 1.05, .28 | 1.08, .34 | 2.44, .30 | |
| a zone read's yards a call (his a keep) | 4.63 (3.68) | 5.05 (5.43) | 5.04 (5.18) | |
| inside zone's yards a call | 4.55 | 4.53 | 4.51 | |
| his power a team game (a carry) | 0.06 (4.97) | 0.06 (4.98) | 2.91 (5.43) | |
| yards a carry, every run; points a team game | 5.23; 26.7 | 5.24; 26.7 | 5.25; 26.4 | 5.12; 27.0 |

By system, the designed runs a game go from 5.54 to 12.50 in the spread option (9 teams), 1.93 to 7.41 in the air raid (16), 0.72 to 3.62 in the West Coast (64), 0.79 to 3.21 in power gap (18) and 0.76 to 2.90 in wide zone (29). By the starter's legs: 1.02 to 1.33 for the 33 teams 10 points or more under the typical starter, 0.92 to 2.74 for the 25 within 3 of him, 1.35 to 8.81 for the 30 teams 10 or more over him. The share at 0.5 gave 4.56 designed runs a team game, 0.35 gave 4.45; 0.35 was taken, nearer the estimate and with more plain inside zone for staffs whose man can't run.

On the NFL clubs (2,720 games) only the zone read changed: 1.50 zone reads a team game gain 5.18 a call (main 3.86), his 33% of them 6.32 a keep (2.57), against inside zone's 4.10; the designed quarterback runs are 1.35 a team game at 3.65 a carry with the sneaks (main 1.37 at 2.30; real 1.62 at 3.56); points 25.8 to 26.2 a team game (real 22.5), the backs' carries 4.49 a carry to 4.46. Real read options gained 6.2 a carry in the NFL's 2012 season and 4.7 in 2013 (Grantland, Bill Barnwell, 2013), against about 4.2 for every run. On the test leagues (each level's typical men): FBS designed runs with the sneaks 1.20 to 3.62 a team game (3.11 to 4.49 a carry), points 25.8 to 25.6; high school 1.48 to 2.91 (4.29 to 5.27), points 20.8 to 21.1, yards a carry 5.63 to 5.66; the NFL's zone read 3.62 to 4.77 a call (inside zone 3.83), points 26.4 to 26.5.

What is left, in `GAPS.md`: the scrambles (a third of the real ones at FBS and a fifth at the NFL, and about half the real yards when they come; "Few passers get out of the pocket, and few scramble"), which likely hold the backs' extra carries too ("FBS backs still carry too often, and the quarterbacks' long runs are short"); the NFL's book, which calls his runs by the system, not the man ("NFL staffs call the quarterback's runs by their scheme, not by the man"); the college spy on the pros' scale ("College defenses read a running quarterback on the pros' scale"); and the kneels, 1.42 a team game at FBS and 1.33 on the NFL clubs (real about 0.7; "End-of-game kneels").

## A lineman's feet, his drive and his eyes, and the snapper's nerve (lineman footwork lane, 2026-12-06)

Found by developer's loop lane DL11's `tape_check`: no block read an offensive lineman's Footwork or Leg Drive, a blocker's pickup of a stunt or a back's of a blitz read only his Football IQ, and a long snapper's snap read only his Long Snapping. All four count toward his overall and his film questions asked about them. Real line coaches teach the pass set from the feet up, gap schemes and double teams are won by the legs, passing off a twist is seeing it after the snap, and snappers miss more in the big moment. Cain gave his proxy for result-changing fixes that mirror real life (2026-12-06); every size here is proposed, not confirmed.

- The pass set (`game/sim.rs`, `block_base`, `FEET_SPEED`, `FEET_FINESSE`, `FEET_POWER`): against speed 0.12 of the set moves from Pass Blocking and 0.03 from Agility to Footwork, against hands 0.08 and 0.02, against the bull rush 0.05 from Pass Blocking.
- The run block (`DRIVE_GAP_*`, `DRIVE_ZONE_*`): on a gap scheme or short yardage 0.12 of Run Blocking moves to Leg Drive and 0.03 to Footwork; on a zone scheme 0.1 to Footwork and 0.05 to Leg Drive. Only designed runs: returns, screens and blocks after a catch keep the old mix.
- The eyes (`game/scrimmage.rs`, `protect_eyes`, `PRO_EYES`): half Football IQ and half Play Recognition in `stunt_pickup` and `picks_up`.
- The snapper's nerve (`game/kicking.rs`, `snap_nerve`, `SNAP_NERVE`): a bad snap's chance × max(1 + pressure × 0.06 × (10 - Composure20), 0.3), the field goal's own pressure; a punt now has one too (0.4 late in a one-score game, 0.1 otherwise, + 0.15 in the playoffs).

Every new read is his rating less the typical man's at his position and level (`synthetic::typical`), in place of the same share of the old rating less its typical value, so the typical man plays exactly as before and only the spread between men changes. The league totals hold: `match_check` at 2,000 games a level, old reads against new on the same seeds (11 and 5 at the NFL and high school, 11 at FBS), moved by no more than the two seeds differ from each other.

| 2,000 games, seed 11 | NFL old | NFL new | FBS old | FBS new | HS old | HS new |
|---|---|---|---|---|---|---|
| points a team game | 26.46 | 26.47 | 25.69 | 25.61 | 21.18 | 20.88 |
| sacks | 1.75 | 1.79 | 1.80 | 1.83 | 1.64 | 1.60 |
| pressure rate | 0.191 | 0.194 | 0.230 | 0.232 | 0.277 | 0.281 |
| rush yards | 115.8 | 117.6 | 155.1 | 154.4 | 163.9 | 163.4 |

On seed 5 the moves turn round (NFL points 26.76 to 26.62, rush yards 109.3 to 108.7, pressure 0.193 to 0.192; high school points 21.14 to 21.33), so they are the noise of changed games. What changed is who wins: on `tape_check`'s 48 NFL games a lineman's Footwork, moved 10 points, changes 59% of a tackle's and 67% of a guard's or center's pass-protection snaps, and Leg Drive 58% and 63% of their run blocks (none before). Play Recognition changes under 1% of protection snaps: a pickup's chance moves 2 points for 10 of recognition, so it shows over a season, not a snap.

## Men in their own places in the secondary (realism audit item 3, men out of position, 2026-12-07)

The target: `GAPS.md`, "Men play out of position in the secondary", the small lane the item's order named after the tackle's lanes. Built over main 3c29750 on Cain's "okay start building". Every size is proposed, not confirmed.

How it was measured: `match_check` with `AFM_DEFENDERS` on world seed 321's NFL clubs (2,720 games, seed 1) and FBS teams (12,000 games on their own schedule), with the read-outs "Who is on the field" added: each back's and each receiver's place by the listed position of the man in it, the men named to the corner jobs at kickoff, and the third safety's share of five-back snaps by the offense's receivers and by team. Then the three test leagues, 2,000 games each, seed 11.

What was wrong, and where each starts:

- **Corners and receivers played both ways far more than real.** The staff's two-way rule (`game/roster.rs`, `staff_depth_chart`) listed a corner at receiver, or a receiver at corner, when his rating there beat the worst starter by 3 points (`CROSS_LIST`), at every level. Its own note said "after what playing a spot he doesn't practice costs him", but the cost was never taken, and athletes-first rosters give many men both sets of skills. So 9 of the NFL clubs' and 87 of the FBS teams' corners and receivers started both ways: a receiver in an outside corner's place on 4.3% of the NFL clubs' snaps and 6.0% of FBS's, a corner in an outside receiver's place on 3.4% and 10.8%. Real full-time two-way starters are about one a decade in FBS (Champ Bailey in 1998; Travis Hunter in 2023 and 2024, 713 snaps on offense and 748 on defense in 2024) and none in the NFL since Chuck Bednarik in 1962.
- **A safety taught the nickel was free at outside corner.** A man listed among another position's men pays the fill-in cost of a spot he hasn't played (`GamePlayer::cross_cost`), but it was the least over every spot of the position. A safety his staff taught the nickel (`spots::sub_safeties`) has the nickel as a spot he has played, so his cost among the corners was 0 and the list could start him at outside corner too, or name him its nickel against every offense.
- **The nickel corner was taken onto the safeties' list.** A man starting at his own spot stays there, but "starting" at corner was two men (`roster::starters`), so the third corner, the nickel, was free for the safeties' list when he out-rated a safety there after the cost. He then started at safety and the next corner played the nickel: corners in the strong safety's place on 4.0% of the NFL clubs' snaps and the free safety's on 6.3% of FBS's.

What's built:

- **A star at both, after the spot's cost** (`game/roster.rs`, `staff_depth_chart`, `CROSS_LIST` 15). In college and the NFL a corner is listed at receiver, or a receiver at corner, only when his rating there less the cost of the spot he doesn't practice still beats the worst starter by 15 points: the extra snaps tire him on both sides, he loses reps at his own spot and his staff risks a starter twice. High school keeps its own rule for everyone: its best athletes play both ways when they beat a starter by 4 (corners and receivers had 3).
- **The cost reads the spot he would play** (`spots::base_spots`, `GamePlayer::cross_cost`). Among the corners that is the outside spot: the nickel comes on with a package, and the package picks between a corner and a safety his staff taught it (below). Among the backs it is the back's spot, as before (a fullback is listed among the backs only when he is one); every other position reads its spots as before.
- **The nickel corner stays at corner** (`staff_depth_chart`, `starting`): every job the staff names keeps its man at his own spot, so the nickel corner and the third linebacker are never taken onto another position's list. Five or more backs are on the field on 78% of the NFL's snaps (nflverse 2023-24).
- **The package picks either way** (`game/flow.rs`, `Game::lineup`): when a safety the corners' list names holds the nickel, the next corner takes it from him when he plays the job better against these receivers, as the next safety takes it from a corner.
- **The fifth and sixth backs' weights, sized again** (`FLEX_COVER`, `FLEX_DIME`). With the free listing gone the old sizes put a third safety among five backs too seldom (0.42, 0.26, 0.17 and 0.11 of the snaps against one to four receivers, real 0.45, 0.38, 0.20 and 0.21), since the listing had named safeties to the nickel and the dime. The job now reads the nickel 0.3 against one receiver, 0.35 against two and 0.72 against three or four, the rest the strong safety's, and the sixth back 0.42 (they were 0.6, 0.6, 0.8, 0.85 and 0.75).

Who plays where (world seed 321, a share of the snaps in each place by the listed position of the man in it):

| | NFL clubs main | built | FBS teams main | built |
|---|---|---|---|---|
| receivers at outside corner | 4.3% | 0 | 6.0% | 0 |
| receivers at the nickel | 5.8% | 0 | 7.6% | 0 |
| corners at outside receiver | 3.4% | 0 | 10.8% | 0.2% |
| corners in the slot | 2.0% | 0 | 2.9% | 0 |
| safeties at outside corner | 0.5% | 0.3% | 3.1% | 2.6% |
| safeties at the nickel | 22.4% | 20.4% | 26.3% | 24.0% |
| safeties as the dime | 49.1% | 70.2% | 56.1% | 65.2% |
| corners at free safety | 0.5% | 0.3% | 6.3% | 2.8% |
| corners at strong safety | 4.0% | 3.2% | 1.1% | 1.9% |
| named to the outside corner jobs at kickoff: corners, safeties, receivers | 60, 0, 3 | 64, 0, 0 | 237, 5, 20 | 266, 6, 0 |
| named the nickel at kickoff: corners, safeties, receivers | 25, 4, 2 | 30, 2, 0 | 90, 31, 12 | 116, 20, 0 |

The one corner left at receiver is an FBS former receiver, 16.7 points over his school's third receiver: a star at both. The safeties left at outside corner start at FBS schools whose corners are thin, after the outside corner's cost. The corners left at safety are clubs short of safeties (Tennessee) and corners who have played safety before (Miami's), as real staffs move them.

The third safety among the backs (a share of the snaps with five and with six backs; real NFL 2023-24, nflverse participation):

| against 1, 2, 3, 4 receivers | five backs | six backs carry three safeties |
|---|---|---|
| real NFL | 0.45, 0.38, 0.20, 0.21 | 0.92, 0.74, 0.73, 0.77 |
| NFL clubs main | 0.49, 0.36, 0.25, 0.18 | 0.91, 0.72, 0.69, 0.71 |
| NFL clubs built | 0.45, 0.35, 0.21, 0.17 | 0.85, 0.73, 0.77, 0.79 |
| FBS teams main | 0.33, 0.33, 0.32, 0.34 | 0.71, 0.64, 0.66, 0.69 |
| FBS teams built | 0.31, 0.29, 0.24, 0.26 | 0.77, 0.74, 0.74, 0.75 |

By team it is still all or nothing: with five backs on the field a club's third safety is one of them on 0.4%, 3.5% and 93% of the snaps for the 10th, 50th and 90th club in a hundred (real 0%, 12.6% and 67%; spread on the log odds 3.03, real 2.40; main 0.2%, 5.4% and 95%, 3.35), at FBS 0.2%, 4.8% and 98% (3.35; main 3.48). The package reads the two men's ratings with the same weights for every staff, and most clubs' nickel corner out-rates their third safety at both, so the same man wins every snap. Letting the pick go either way and sizing the weights again moved the league's shares, not the spread; it is left in `GAPS.md` with a proposal (a coordinator's big nickel habit).

What had to hold (seed 1 on the world, seed 11 on the test leagues; real in brackets):

| yards a carry, yards an attempt, sacks, points a team game | main | built |
|---|---|---|
| world 321 NFL clubs (4.50, 7.05, 2.41, 22.5) | 4.464, 7.79, 1.74, 25.30 | 4.440, 7.85, 1.70, 25.74 |
| world 321 FBS, 12,000 games (5.12, 7.29, 2.09, 26.97) | 5.230, 7.70, 1.89, 26.21 | 5.209, 7.76, 1.87, 26.34 |
| NFL test league | 4.471, 7.41, 1.75, 25.68 | 4.470, 7.42, 1.79, 25.85 |
| FBS test league | 4.816, 7.54, 1.74, 25.27 | 4.815, 7.51, 1.76, 25.30 |
| high school test league | 5.778, 7.23, 1.85, 21.91 | 5.769, 7.29, 1.90, 21.86 |

The NFL clubs score 0.44 more a team game and the FBS teams 0.13 more. Nearly all of it comes with the two-way men gone (the cost and the nickel corner alone moved the NFL clubs' points 0.04): the receivers who started at corner out-rated the corners who play there now, and nobody plays tired on both sides. The test leagues have no two-way men, so they move by the noise of changed games. NFL scoring is its own entry (`GAPS.md`, "NFL scoring runs 4 to 7 points over real").

The tape, measured again (`world/scouting/film/tape.rs`; `tests::tape_cues`, `tape_check <level> 16 11`). Any change to results can tip the tape check's thin rows, and this lane tipped two on the NFL test league. Each had its own cause in the tape, fixed there, not in the check's lines; neither changes a result, since both records only watch the play:

- **A man's man coverage showed whenever the call was man.** In a man call the free safety, a robber and a back with no receiver left play a zone (`scrimmage::assign_defense`), and only a man with a man reads his man coverage and his hips (`man_job`). A safety the ball came to showed his flexibility on 39% of his snaps, and the engine had read it on 47% of those. The record now keeps who had a man at the snap (`PlayRecord::in_man`, in the order of `rushed`; plays kept before guess as before), the tape shows man coverage from it (`man_on`) and the job's words say zone for a man who played one: shown on 21% of his snaps, read on all but a bracket's deep man (`GAPS.md`).
- **A man's tackling showed only on a tackle he made or missed.** The engine reads it in his feet each time he breaks down or squares up in front of the man he takes for the ball carrier (`Sim::pursue_cap`), a play fake's back included, so an edge dropping into a zone changed the play by his tackling on 24% of his snaps and showed it on a fifth of them. Filmed plays now keep who broke down (`PlayRecord::broke_down`, never written), and the tape shows his tackling on every snap it changed.

After: no mismatch at any level (two at the NFL before).

What it doesn't fix (in `GAPS.md`, each proposed, not confirmed):

- **The third safety's share by team** (above): all or nothing, where real staffs differ by scheme.
- **A staff's position moves don't read its own rooms.** A program with a thin corner room and a receiver who would start there never moves him to corner for good; the old two-way rule covered it by starting him both ways (Iowa, Rutgers and Texas on this world).
- **A receiver named to a corner job knows it after a week; a corner at receiver never does.** The week's practice makes a starter familiar with his spot only at positions with more than one starting spot, and receiver has one.

## A weak part goes again: re-injury (engine gaps item 17, 2026-12-08)

The cause: every injury check read the man's proneness, his fatigue and the hit, never a part he was hurt in. A man who played on hurt or came back in from the sideline lost ratings and nothing more, and a man back from a hamstring strain was as safe as a sound one, while real players risk making it worse (a sprain into a tear, a hamstring strained again).

- The weak part (`game/sim.rs`, `Weak`, `weakness`, `Weak::healing`): how many times as likely as a sound part to go again, fresh (the game he plays on it or comes back in) and on the day he is cleared: a muscle strain 12 and 6 (`STRAIN_CLEARED`), a sprain or other soft part 6 and 3 (`SPRAIN_CLEARED`), bone and a bruise 2 and sound, a concussion 20 and 1.5. Between them the part heals by the days to his due day; after it, the excess falls by e every 21 days (`AGAIN_DAYS`).
- In the engine (`injury_check`, `wear`, `again_chance`, `again_strain`): a band for the weak kind comes first in each collision's check and each block, strain and plant draw, its own share of the check times rr − 1, so a sound man draws exactly as he did and a weak man's other kinds keep their odds.
- In the world: every game and practice injury at every level is kept as it heals (`training/seat.rs`, `SeatTraining.healing`, `log_hurt`, `weak`, `mark_weak`), so the next game's teams and every practice roll (`world/pro/games.rs`, `practice_injuries`, `weak_mix`; `training/seat.rs`, `practice_weak`; `training/week.rs`) read the part he is coming back on.
- A re-injury keeps what the part still had to heal and runs 1.5 times a new one (`again_weeks`, `AGAIN_LONGER`); in the game, it joins the injury he was playing on, and the sideline decides again (`game/flow.rs`, `apply_injuries`). A concussion played on lasts longer by its snaps, about 1.5 times at 3 and 2.3 at 20 (`concussion_dose`; Charek et al. 2020).
- Sized on the engine's own rates so a regular back from an NFL hamstring strain has another the same season about 11.9% of the time (real 11.9%, NFL 2009-2020; a sound man 6%) and an ankle sprain about 10% (real 9% to 17%). Proposed, not confirmed. How it works and every source: `docs/reference/how-it-works/injuries.md`, "A weak part: re-injury".

`AFM_GAPS=1 match_check`, main against this on main's seeds:

| per team game | NFL main | NFL now | FBS main | FBS now | HS main | HS now |
|---|---|---|---|---|---|---|
| points | 26.47 | 26.46 | 25.60 | 25.58 | 20.67 | 20.68 |
| rush yards | 115.9 | 116.0 | 154.9 | 154.9 | 162.1 | 162.2 |
| sacks | 1.756 | 1.750 | 1.825 | 1.826 | 1.603 | 1.599 |
| injuries | 1.958 | 1.961 | 1.807 | 1.805 | 1.120 | 1.117 |
| a week or more | 1.076 | 1.093 | 0.980 | 0.991 | 0.599 | 0.616 |
| made worse in the game | 0 | 0.014 | 0 | 0.013 | 0 | 0.009 |

NFL and FBS 2,000 games, high school 1,000. The game plays the same; injuries a week or more rise 1% to 3% because about one man in sixty who plays snaps on a hurt part (0.83 a team game in the NFL, 25 snaps on it) makes it worse, from 1.0 weeks to 3.1. Concussions played on run 3.1 weeks against 1.4 for those taken out at once (2.2 times; real 2.3). The read-out's "re-injury (engine gaps item 17)" lines give each kind's rate a thousand men's snaps, the rate the weak part multiplies (`crates/afm-tools/src/bin/match_check.rs`, `again_counts`). What a world shows (men back from a strain hurt again in the same season) needs a world run (`GAPS.md`).

## Double teams on the pass rush and the star's pull (the double-team tally, 2026-12-08)

The target: `GAPS.md`, "A star rusher's pull on his partners is unmeasured" (gap test `docs/trials/gap-test-scouting-eye-unit-identity.md`). Each staff's plan slides its help to the other team's best rusher (`game/calling.rs`, `make_plan`, `help_on`), but nothing counted double teams and no A/B arm read a teammate's pressures. Cain agreed to the tally and the arm on 2026-12-08 ("Agree on all"). It measures only: no game changes. `engine_hash 200 1` prints the same fingerprints at high school, FBS and the NFL as main 6ab127b, and `match_check nfl 400 1` prints the same averages with the line chart kept as without it.

What's built:

- **The double team's length.** Each block adds up the seconds a second blocker is on the rusher (`game/sim.rs`, `Engagement::doubled`, in `update_blocks`; nothing reads it). The line chart keeps it in tenths of a second (`game/chart.rs`, `Rep::dbl`), and `Rep::double_team` is ESPN's double team from NFL Next Gen Stats: two blockers on a pass rusher for 0.4 s or more, a back or tight end counting (`Rep::DOUBLE_TEAM`). The old `DOUBLE` flag marks only a helper there when the block ended, so it missed a helper who came off for another block and counted one who arrived at the end.
- **The protection's star on the chart** (`Rusher::STAR`): the rusher `slide_to` sent the help to, the plan's star or the man your word to a lineman named.
- **`match_check`'s `AFM_DOUBLES=1`**: double teams by group, the protection's star and his line mates, how often the star was the defense's best rusher, and the most doubled men with a starter's rushes against ESPN's leaders.
- **`ab_check edge_star`**: each team's first edge on its depth chart gets 15 points of Power Rush and Finesse Rush, against the league as drawn, on the same games; the rows read his line mates first, then him.
- **The real figures** (`data/real-world/double_teams.json`): ESPN publishes leaders and named men, never a league average. Myles Garrett had the NFL's highest edge rate in 2022, 31.1%, and Aidan Hutchinson about 30%; the eighth edge was at 22.6%. Aaron Donald was doubled on 70% of his rushes in 2018, far above anyone; Quinnen Williams was fourth inside in 2023 at 51%. Leonard Floyd, the edge beside Donald, was doubled on under 15% of his rushes in 2020.

The NFL test league, 400 games, seed 1, measured over main 6ab127b (800 team games, 28,139 dropbacks). A rush is a dropback he rushed on; a pressure is a hurry, a hit or a sack:

| | rushes a team game | doubled (0.4 s+) | two blockers at all | chipped | the protection's star | pressures a rush, single | when doubled | sacks a 100 rushes |
|---|---|---|---|---|---|---|---|---|
| edges | 74.5 | 23.0% | 24.2% | 1.7% | 14.7% | 5.9% | 5.3% | 1.23 |
| inside linemen | 67.0 | 48.0% | 49.9% | 1.1% | 10.2% | 5.1% | 3.6% | 0.72 |
| linebackers | 8.3 | 13.6% | 14.9% | 0 | 0 | 16.3% | 19.8% | 2.73 |
| defensive backs | 1.9 | 5.4% | 6.2% | 0 | 0 | 12.6% | 8.4% | 2.23 |

About 1.4 rushers a dropback are doubled for 0.4 s or more. A double team that comes late goes to a rusher already winning his block (the spare man helps a block whose rusher is over `LATE_HELP` before the nearest), so the "when doubled" column reads high; the planned double on the star halves his pressures (8.0% a rush single, 3.8% doubled, below).

**The most doubled men are doubled more than real.** Among men with 294 rushes or more (ESPN's 200 a 17-game season over these 25 games a team):

| doubled, by rank | 1st | 2nd | 4th | 8th | 16th | middle | real (ESPN) |
|---|---|---|---|---|---|---|---|
| edges (99 men) | 40.9% | 40.8% | 39.9% | 36.1% | 31.5% | 23.6% | 1st 31.1% (Garrett 2022), 8th 22.6% |
| inside linemen (101 men) | 75.5% | 72.6% | 65.8% | 61.4% | 56.1% | 47.9% | 1st 70% (Donald 2018), 4th 51% (Q. Williams 2023) |

The engine's 16th edge is doubled as often as the NFL's most doubled edge, and its 4th inside man 15 points more than the real fourth. Not traced. The likely cause is the spare man: with nobody free, a pass blocker helps the plan's star, then a block whose rusher is winning it, then the nearest block within 3.5 yards (`game/scrimmage.rs`, `run_snap`, `HELP_REACH`; "The four-man rush" above), so a free center doubles one of the two inside men on nearly every four-man rush. No real league average sizes the middle, so only the top can be checked (`GAPS.md`).

**The protection's star is mostly film noise.** The protection slid to a star on 50.4% of dropbacks, and he was the defense's best rusher (its two best edges and inside men against the offense's two best tackles, by their true ratings) on 51.0% of those; 61.6% were edges. The plan reads each rusher with an error of sd 0.8 × (20 − film study), 8 points at the test league's film study of 10, larger than its 3-point bar and most gaps between rushers (`make_plan`, `HELP_GAP`):

| the best rusher's edge over the offense's tackles | share of dropbacks | slid to a star | slid to the best rusher |
|---|---|---|---|
| under 0 points | 28.1% | 30.1% | 13.6% |
| 0 to 3 | 23.1% | 49.3% | 21.4% |
| 3 to 6 | 25.2% | 60.3% | 30.0% |
| 6 or more | 23.5% | 65.1% | 39.8% |

The star and his line mates on the same games (rows mix teams, so they show where the help went, not what it caused):

| | rushes a team game | doubled | chipped | pressures a rush, single | when doubled | sacks a 100 rushes |
|---|---|---|---|---|---|---|
| the star, an edge | 10.9 | 49.7% | 11.3% | 8.0% | 3.8% | 1.32 |
| his line mates, edges | 27.6 | 14.9% | 0 | 6.7% | 6.8% | 1.62 |
| no star named, edges | 36.0 | 21.2% | 0 | 4.9% | 5.6% | 0.90 |
| the star, an inside man | 6.8 | 85.6% | 10.8% | 7.4% | 1.9% | 0.47 |
| his line mates, inside men | 26.3 | 30.7% | 0 | 6.5% | 4.8% | 1.06 |
| no star named, inside men | 33.9 | 53.9% | 0 | 3.3% | 3.5% | 0.50 |

When the help goes to a star, the edges beside him are doubled on 14.9% of their rushes, Leonard Floyd's real figure beside Donald.

**The star's pull, A/B** (`ab_check edge_star nfl 4000 1`, 4,000 games an arm; 95% bands):

| | as drawn | a star, +15 | change |
|---|---|---|---|
| the protection slid to him, a rush | 32.2% | 40.2% | +7.97 points [+7.23, +8.70] |
| he was doubled | 28.9% | 31.6% | +2.73 [+2.41, +3.05] |
| he was chipped | 3.4% | 4.3% | +0.92 [+0.78, +1.06] |
| his pressures a rush | 7.5% | 8.7% | +1.23 [+1.01, +1.45] |
| his line mates doubled | 36.3% | 35.3% | −1.03 [−1.24, −0.82] |
| the inside men beside him doubled | 45.7% | 44.4% | −1.35 [−1.64, −1.07] |
| the other edge's pressures a rush | 4.8% | 4.6% | −0.13 [−0.27, +0.00] |
| the inside men's pressures a rush | 4.7% | 4.7% | +0.02 [−0.08, +0.13] |
| his line mates' sacks a rush | 0.85% | 0.89% | +0.03 [+0.00, +0.06] |
| the defense's pressure, sacks a dropback | 20.6%, 5.4% | 21.3%, 5.8% | +0.62, +0.41 |

A star draws the help only 8 points more often, since the film error hides him, and his line mates lose 1.0 to 1.35 points of their doubles. A double takes 0.6 to 1.5 points off a rusher's pressures a rush in the group table and 4.2 off the star's planned one, so their expected gain is 0.01 to 0.06 points a rush, inside the noise (about ±0.1): in the engine a star barely frees his partners because the help rarely follows him, not because a freed man can't win. Nothing real sizes a partner's gain, so only its direction can be checked.

The FBS test league (400 games, seed 1) reads the same: edges doubled on 21.1% of their rushes and inside men on 47.1%, a star named on 54.8% of dropbacks and the best rusher on 46.2% of those. ESPN's figures are NFL only.

What it doesn't fix (`GAPS.md`, both not traced, each its own lane since a fix changes results):

- **The protection's star is mostly film noise**, so a star's pull on his partners is small and random.
- **Rushers are doubled more than real at the top of the list**, most likely through the spare man's help.

## The kickoff fair catch as the returner's call (engine gaps item 19, 2026-12-08)

Found by the sanity check's small-bug lane (2026-12-03): under the fair-catch touchback rule (college from 2018, the NFL in 2023) a kick that came down inside the 25 was fair caught by a flat 30% roll, whatever the returner's Decisions and Return risk, the plan's return rule, the coverage or the score, and under every other rule a kickoff was never fair caught. A punt's fair catch reads all of them. The cause: `kickoff` had no returner's call for a kick in the field of play, only the kneel call in the end zone. It is built the way real returners make the call (Cain, 2026-12-08: logic answers what logic can); every size here is proposed, not confirmed.

- The call (`game/kicking.rs`, `fair_catch_call`): on a kick he can catch in the air in the field of play, where the book has a fair catch on a kickoff (college, high school and the NFL before 2024; not under the XFL's kickoff, which the UFL and the NFL from 2024 took, nor in arena football, the CFL or the 2001 XFL), he reads where the first cover man will be as the ball comes down: the kick line less 0.9 of each cover man's top speed through the hang, as `run_return` sets them going. The room in front of him is the return he expects, 36 × (1 - e^(-room / 20)) yards (`KO_RET_MAX`, `KO_RET_ROOM`), with a tenth of his Speed over 70 and 0.9 of his Return risk over the middle as the kneel call reads them, less 3.6 yards for each yard the cover man is closer than 8 (`KO_HIT`, `KO_HIT_ROOM`: the hit he takes). Against it the fair catch gives the 25 from inside it where the rule makes it a touchback, else the spot of the catch. His Decisions sharpen the call (the kneel call's width). Return risk carries the score and the stakes, the plan's return rule (bring it out +2.5, touchback and fair catch -4) and a followed kneel order's setting, so your rule, your order and his makeup all reach it.
- A mis-hit comes off low (`kickoff`): it hangs the share of the kick's hang that it carries (0.45 to 0.7 of his leg), a line drive. Before, it hung as long as a full kick, a pop-up with the cover team on top of it, so the call fair-caught it and its returns went 2 to 6 yards. Real short kicks say which: none of the 74 NFL kicks from the 35 that came down past the 15 in 2022 and 2023 was fair caught, under either rule, and FBS returns of kicks that come down past the 15 go 6 to 13 yards. The draws are the same as before, so the NFL's games today change only on a mis-hit returned from the landing zone.

The sizes come from real kicks by where they came down (cfbfastR's 2025 play text, the feed that names a kickoff's fair catch; nflverse 2022 and 2023). FBS returners fair-catch 28% of the kicks they catch in the field inside the 25, about the same at every spot from the goal line to the 25; the NFL's did 19% in 2023 and none in 2022, when the fair catch was the spot. Real returns of kicks caught at the goal line end about the 24 (FBS 2025) and three in four still come out, so a returner expects 3 to 5 yards more than he gets; the engine's college returners who bring one out from inside the 10 expect 3.5 more.

| `match_check`, 2,000 games, seed 1 | main | lane | real |
|---|---|---|---|
| FBS: kicks caught inside the 25 fair caught | 0.290 | 0.252 (0.279 without mis-hits) | 0.279 |
| FBS: kickoffs fair caught | 0.055 | 0.043 | 0.128 |
| FBS: returns of kicks down past the 15 (15-25, 25-35) | 5.9, 1.8 | 12.8, 7.3 | 11.2, 6.2 |
| NFL 2023: kicks caught inside the 25 fair caught | 0.311 | 0.141 (0.23 without mis-hits) | 0.185 |
| NFL 2023: kickoffs fair caught | 0.014 | 0.006 | 0.034 |
| NFL 2023: returns of kicks down past the 15 (15-25, 25-35) | 2.3, 1.3 | 9.5, 6.4 | 10.5, 3.7 |
| NFL 2022 (fair catch at the spot): kickoffs fair caught | 0 | 1 in 19,000 | 0 of 2,698 |
| FBS 2017 (the same): kicks caught inside the 25 fair caught | 0 | 0.002 | rare (the old feed hides them) |
| high school (the same, 1,000 games): kickoffs fair caught | 0 | 0.002 | no count |
| NFL today: kickoffs fair caught | 0 | 0 | 0.0007 (free kicks after a safety) |

By where the kick came down, FBS (lane against real, of the kicks caught there): 0.32 against 0.26 inside the 3, 0.20 against 0.30 from the 3 to the 6, 0.16 against 0.28 to the 10, 0.04 against 0.30 to the 15 and 0.01 against 0.23 from there to the 25. The engine's kicks that come down short of the goal line are deep kicks from short legs at their usual hang, or mis-hits, so the cover team is further off and the call says bring it out; real kickers drop many there on purpose with hang (sky and pooch kicks), which bring the coverage onto the catch. No AI staff kicks those (`GAPS.md`). On the deep kicks both kinds share, the call matches real; the share of every kickoff stays short of real because the engine's FBS kickers put 70% in the end zone (real 52%, also in `GAPS.md`).

Points a team game move up a little, FBS 25.60 to 25.72 and 25.69 to 25.84 (seeds 1 and 2), high school 20.67 to 20.88 and 20.29 to 20.67, the NFL in 2023 24.36 to 24.50, the NFL today 26.47 unchanged: fewer fair catches at the 25 and longer returns of short kicks start the receiving team a little further up the field. `match_check` prints the share of kicks caught inside the 25 that were fair caught under the kickoff fair catch's row, against the book the run plays (`AFM_YEAR`).

The changed FBS games tipped one row of `tape_check fbs 16 11` (`tests::tape_cues`): a long snapper away from the ball on a punt, whose Agility changed 24% of 41 snaps with the tape showing only his snap. The engine reads it where he breaks down on the returner (`Sim::pursue_cap`, half Agility), so the tape now shows a man's Agility with his Tackling where he broke down away from the ball, and the long snapper's chase after his snap (`world/scouting/film/tape.rs`, `cues_of`).

## A better passer or back never costs points: the free man's wait, the feed and the zone read's throw (value model gaps, 2026-12-08)

The target: three entries in `GAPS.md` from the value tables (lane VM1, `docs/value-tables.md`). 10 points of a passer's Speed paid -0.03 to -0.24 points a game, his Composure -0.03 to -0.08, a back's Catching -0.04 to -0.09 and his Route Running -0.02 to -0.07. A better rating must never lose games (engine gaps item 11; real football settles it, so it needed no question). Built over main d7fa2b9. Every size is proposed, not confirmed.

How it was measured: twin games on the level's typical team, one man's rating 15 points under and 15 over, the same games in both twins (NFL seed 161 and FBS seed 151 at 10,000 pairs, high school seed 141 at 6,000), each kind of play counted with its expected points (a scratch tool, not kept). 30 points of Speed is about 0.28 s on the forty.

What was wrong, and where each starts:

- **The free man's wait bought only sacks.** How close a passer let an unblocked rusher come before he threw hot or ran (`game/scrimmage.rs`, `quarterback`) read his own Composure and his Speed (`LEGS_WAIT`, 0.07 s a 10 points): a poised or fast passer waited longer. Nothing paid for the wait. The escape when the rusher gets there reads his Elusiveness, Agility and Strength, not his Speed, and a run can't start that early. At the NFL 30 points of Composure took 0.20 more sacks a team game and 30 of Speed 0.36, for 0.30 and 0.74 expected points.
- **The feed promoted a back who wasn't out.** The feed (`run_snap`) moves the read who reads best as a receiver to the first look. It took every back in the reads, so a back on a check-release (he blocks and leaves only if nobody comes) or carrying out a play fake was fed as if he ran a route. 30 points of a back's Catching drew him 2.1 more targets a team game at the NFL, check-downs worth less than the throws they replaced.
- **The zone read lost its throw.** College staffs call designed runs by their passer's legs (`game/calling.rs`, `QB_LEGS_LEAN`), and the zone read takes inside zone's place. Only inside zone, duo, power and counter carried an RPO (`rpo_chance`), so a faster passer's offense lost its RPO throws: 0.6 throws and 0.4 expected points a game at FBS for 30 points of Speed.

What's built:

- **The wait is his level's** (`quarterback`): 0.85 s less 0.004 a point of the level's typical starter's Composure over 60, plus what his read of the blitz gains (`BLITZ_ID`), for every passer. `LEGS_WAIT` is gone. His Composure still reads in his panic with the rush on him, and his Speed in his clock (`LEGS_HOLD`), his choice to run (`LEGS_RUN`) and the run.
- **Only a man the call sends out is fed** (`run_snap`, `sent_out`): a man on a route, and the faking back only when his route after the fake (`Fake::route`) takes him out. A back's designed routes (the flat, the angle, the swing) are fed as before.
- **The zone read carries the RPO** inside zone does (`rpo_chance`): it is inside zone with the backside end read, the three-way option of real college offenses, with the throw read at the mesh and the end after.

The roster table (`data/roster_values.csv`) was not measured again. It still prices the passer's Speed -0.124 summed over its cells, but measured again on main's own engine it halves what the line's pass block is worth, from the lanes since it was last measured, and three engine tests read the old sizes; it waits for its own item (`GAPS.md`, "Tables measured before the even run block and the block's bend").

Points a team game for 30 points of the rating (one man, the twins above), main against this lane, with expected points beside them (steadier than points; about ±0.25 points and ±0.3 expected points is noise):

| 30 points of | NFL main | NFL now | FBS main | FBS now | HS main | HS now |
|---|---|---|---|---|---|---|
| a passer's Speed | -0.27 (EP -0.43) | +0.19 (EP +0.49) | -0.78 (-0.73) | -0.23 (-0.10) | -0.12 (-0.08) | +0.28 (+0.16) |
| a passer's Composure | -0.20 (-0.44) | +0.08 (+0.13) | -0.13 (-0.16) | +0.10 (+0.06) | -0.27 (-0.28) | +0.08 (+0.04) |
| a back's Catching | -0.89 (-0.67) | -0.12 (-0.06) | -0.27 (0.00) | +0.24 (-0.02) | -0.06 (-0.05) | -0.16 (-0.11) |
| a back's Route Running | -0.57 (-0.30) | -0.23 (+0.02) | | | | |

What a faster passer does now (the same twins, a team game): at the NFL sacks +0.31 to -0.05, scrambles +0.55 to +0.44; at FBS sacks +0.35 to +0.03, scrambles +0.36 to +0.26; in high school sacks +0.21 to +0.01, scrambles +0.23 to +0.16. A more poised passer's sacks: NFL +0.20 to -0.02, FBS +0.21 to 0.00, high school +0.13 to +0.04. A back's targets for 30 points of Catching: NFL +2.13 to +0.23, FBS +1.52 to +0.12, high school +0.91 to +0.06, the routes the call gives him. `ab_check qb_speed nfl 4000 161` against real NFL passers held equal on the rest, each 0.1 s faster on the forty:

| | main | now | real |
|---|---|---|---|
| scrambles a dropback | +0.50 pts | +0.39 pts (0.5× real) | +0.82 pts |
| yards a scramble | +0.04 (no clear effect) | +0.23 | +0.22 |
| sacks a dropback | +0.38 pts | 0.00 (no clear effect) | +0.43 pts |
| expected points a dropback | -0.002 | +0.005 | |

League totals (`match_check`, 2,000 games a level, seed 11, main against this lane): NFL points 25.85 to 25.86, sacks 1.79 to 1.76, scrambles 0.66 to 0.63, the backs' share of targets 0.126 to 0.118 (real 0.181); FBS points 25.30 to 25.94, sacks 1.76 to 1.86, RPO share of snaps 0.085 to 0.101, the backs' share 0.122 to 0.111; high school points 21.86 to 21.92, RPO share 0.073 to 0.082, the backs' share 0.129 to 0.120.

The tape: this lane merged with main c000c8f (the throw's miss, the goal-line runs, high school rosters) tipped one row of `tape_check hs 16 11` (`tests::tape_cues`): an edge's Flexibility changed 55% of his snaps and the tape showed it on 49% of them. The engine reads an edge's bend on every rush he keeps contain on, whatever his move (`Sim::engage`'s `EDGE_GETOFF_BEND`, `sack_check`'s `bend_reach`), and the tape showed it only on his speed moves. The kick fouls lane (engine gaps item 21) records who kept contain for the same row (`PlayRecord::contain`), so this lane takes that record and the tape's read of it byte for byte (`game/scrimmage.rs`, `game/stats.rs`, `game/flow.rs`; `world/scouting/film/tape.rs`, `cues_of`). Only the tape reads it, so no game changes.

What is left (`GAPS.md`):

- A faster college passer's offense still gives back part of what his runs gain: at FBS 30 points of Speed add 4.1 designed runs a game for +0.48 expected points, but his dropbacks lose 0.41: 0.15 fewer RPO throws (-0.17; the QB power his lean calls carries no RPO), and scrambles that take the place of throws and gain little at FBS (-0.10 expected points a scramble on the typical team, the NFL's +0.15).
- A faster passer's sacks no longer rise, and his scrambles rise at half of real's slope. Real fast passers take more sacks because they extend plays, so the sacks come back with an escape that reads his legs (the pocket movement lane's).
- RPO throws are worth 0.91 expected points a throw at the NFL and 0.82 at FBS on the typical team, against 0.20 and 0.22 for every dropback; real NFL pass RPOs are worth +0.07 a play (`docs/research/engine-and-tactics.md`). So every call that gains or loses an RPO swings the points, the zone read's included (most of the FBS points above).
- A back's hands and routes now pay about nothing; real pays a good receiving back 0.22 points a game a step (lane VM2).

## Goal-line runs: the goal line is every fit's last line (engine gaps item 12, 2026-12-08)

The target: `GAPS.md`, "Goal-line runs fail too often, most against Cover 0, and runs from 6 to 10 score too often", item 12 of the engine gaps list Cain agreed on 2026-12-08. Built over main 6ab127b under Cain's rule of the same day (logic and realism answer it, so no question). Every size is proposed, not confirmed.

How it was measured: `match_check` with `AFM_GAPS=1`, which now prints "Goal-line runs": designed runs (kneels out) by yards to the goal, from the 1 to the 10, with carries a team game, yards a carry, touchdowns, losses and no gains a carry beside real, and inside the 5 the same by carrier, call (Cover 0, other man, zone), box, package, run, personnel and the man who made the first tackle. Real: nflverse play-by-play 2021-25 (regular seasons, designed runs, no two-point tries) for the NFL, and its participation data 2023-25 for who made the tackle; cfbfastR 2022-24 FBS against FBS for every other level. The NFL and FBS test leagues on seeds 1 and 2 at 2,000 games, high school on seeds 1 and 2 at 1,000, main 6ab127b and after.

The yardstick first. nflverse writes the spot in whole yards, but lane EG6's red zone table cut the engine's spot at 5.0, so its inside-the-5 row left out the runs from 5.0 to 5.5 out (nflverse's 5) and read main's runs at 0.71 and 0.75 a carry. Read in whole yards, as the new table does and the red zone table now does too, main's runs inside the 5 gained 0.85 and 0.88 a carry (real 1.06). The gap was real, a little smaller than it read.

What was wrong on main, and where it starts (`game/scrimmage.rs`, `defend`, the run fit):

- **The end zone put every defensive back near the line, and a back near the line ran at the ball.** A back fits a run under control only when he lines up more than 5 yards off the line; nearer than that he took plain pursuit at the runner (`Sim::pursue`), as a linebacker attacking. Inside the 5 the goal-line alignment caps a back's depth at a yard and a quarter of the room to the end line (`align_defense`), 3.75 yards at the 1 and 4.75 at the 5, so every corner, nickel and box safety was "near the line" because of the end zone, not his call. He ran into the backfield at the runner and either made the stop behind the line or missed and left the runner a clear path. On the NFL test league backs made 77% and 75% of the losses on runs inside the 5 (real 21%) and the first tackle on 33% of the carries (real 13%), and runs there lost yards on 24% and 23% of carries (real 14%).
- **Linebackers filled into the end zone on first and second down.** A linebacker fills to 2.6 yards past the line and holds at 2.1 (`lb_fill`), stopping a quarter yard short of the line to gain only on third and fourth down (lane SF9). On first and second and goal from inside the 3 his fill was behind the goal line, so the runner met him where a stop came too late or not at all.
- **From 6 to 10 the backs the alignment squeezed ran at the ball too.** At the 6 a back's depth is capped at 5 yards, so some still took plain pursuit: a missed run at him there left the runner the end zone, and runs from 6 to 10 scored 15.9% and 15.5% (real 11.7%).

What's built:

- **The goal line is every fit's last line** (`goal_short`: the yards to the goal less `LB_STICKS`, a quarter yard). A linebacker's fill and hold stop a quarter yard short of the goal line on every down, as they stop short of the sticks on third and fourth; a back's fit and the depth at which he attacks (the box fit, `BOX_FIT`, and `deep_fit`'s) stop there too. Nobody fits behind the goal line: he meets the runner short of it.
- **Inside the 5 every back keeps his fit** (`defend`, `squeezed`): when the goal line a quarter yard nearer is closer than the box fit's own depth (4.5 yards, `BOX_FIT`), the end zone took the room, so each back plays the run by his fit in the call wherever the squeeze put him. A corner in man still stays on his receiver until the runner is through, as before.
- **A back near the line holds at it** (`defend`): a back within 5 yards of the line who isn't fitting (a corner whose receiver blocks him, a safety walked up) takes his angle to the runner but holds at the line of scrimmage and lets him come, as a linebacker holds past it (minor bug 164). Running at the runner into the backfield he made the losses and missed the rest.
- **The read-outs**: "Goal-line runs" above (`match_check`, `goal_line_runs`), and the red zone table reads the spot in whole yards and keeps kneels out of its runs, as nflverse does.

The NFL test league, designed runs, seeds 1 and 2 (real NFL 2021-25):

| | main | built | real |
|---|---|---|---|
| inside the 5: carries a team game | 1.42, 1.48 | 1.49, 1.53 | 1.30 |
| yards a carry | 0.85, 0.88 | 1.15, 1.16 | 1.06 |
| touchdown | 38.2%, 39.3% | 38.6%, 38.8% | 41.0% |
| loss | 23.7%, 23.0% | 14.0%, 13.7% | 14.0% |
| no gain | 14.3%, 15.5% | 17.4%, 17.1% | 18.8% |
| from the 1: yards a carry, touchdown, loss | -0.12, 50.4%, 27.9%; -0.06, 50.0%, 26.6% | 0.23, 51.9%, 18.9%; 0.24, 52.9%, 18.3% | 0.31, 57.0%, 13.9% |
| from the 2 | 0.47, 35.9%, 26.6%; 0.56, 37.8%, 24.8% | 1.03, 40.7%, 11.3%; 1.08, 41.0%, 11.9% | 0.86, 44.6%, 14.6% |
| 6 to 10: yards a carry, touchdown, loss | 2.90, 15.9%, 14.4%; 3.00, 15.5%, 13.9% | 2.87, 11.4%, 11.6%; 2.91, 12.2%, 12.0% | 2.85, 11.7%, 10.9% |
| third and fourth and goal from the 1: runs scored | 40.7%, 42.5% | 50.4%, 58.2% | 56.7% |
| from the 2 | 39.3%, 41.4% | 41.8%, 47.6% | 52.5% |
| two-point tries: runs scored | 37.0%, 37.5% | 36.2%, 37.7% | 56.4% |
| inside the 5 against Cover 0: yards a carry, loss | 0.47, 27.1%; 0.44, 26.7% | 0.93, 14.9%; 0.92, 15.2% | |

Against Cover 0, which meets about half the runs inside the 5, runs no longer fail most: they lose yards as often as against other man (14.0% and 13.4%). Against zone they score less than before (48.9% and 52.2% to 33.0% and 31.9%), since the zone's corners no longer miss in the backfield; nflverse charts no coverage on runs, so only the totals have a real mark.

Who makes the first tackle on runs inside the 5, a share of the carries (of it, a loss), NFL seeds 1 and 2 (real nflverse 2023-25 with participation; the real OLB is a 3-4 edge or a 4-3 outside linebacker):

| | main | built | real |
|---|---|---|---|
| the front (line and linebackers) | 0.269, 0.269 (0.045, 0.050) | 0.343, 0.335 (0.073, 0.074) | 0.456 (0.116) |
| defensive ends | 0.066, 0.075 (0.018, 0.020) | 0.099, 0.104 (0.028, 0.034) | DE 0.096 (0.028), OLB 0.084 (0.024) |
| defensive tackles | 0.091, 0.093 (0.015, 0.018) | 0.118, 0.110 (0.025, 0.023) | 0.145 (0.034) |
| linebackers | 0.112, 0.101 (0.012, 0.012) | 0.126, 0.121 (0.020, 0.017) | 0.131 (0.030) |
| corners and nickels | 0.159, 0.160 (0.080, 0.078) | 0.067, 0.060 (0.012, 0.010) | 0.043 (0.013) |
| safeties | 0.171, 0.162 (0.100, 0.092) | 0.186, 0.193 (0.042, 0.039) | 0.087 (0.019) |
| backs' share of the losses | 77%, 75% | 40%, 38% | 21% |

The FBS test league, designed runs, seeds 1 and 2 (real cfbfastR 2022-24, FBS against FBS):

| | main | built | real |
|---|---|---|---|
| inside the 5: carries a team game | 1.59, 1.61 | 1.66, 1.67 | 1.78 |
| yards a carry | 1.20, 1.18 | 1.49, 1.46 | 1.38 |
| touchdown | 44.5%, 44.6% | 48.4%, 48.0% | 46.9% |
| loss | 16.3%, 17.0% | 8.6%, 8.9% | 9.2% |
| no gain | 14.0%, 13.1% | 13.0%, 13.7% | 15.8% |
| 6 to 10: yards a carry, touchdown, loss | 3.38, 19.4%, 10.3%; 3.33, 18.4%, 10.2% | 3.28, 15.6%, 8.6%; 3.29, 15.0%, 8.6% | 3.34, 17.2%, 9.3% |
| backs' share of the losses inside the 5 | 72%, 72% | 19%, 19% | |
| rushing touchdowns a team game | 1.164, 1.157 | 1.217, 1.191 | 1.58 |

FBS rushing touchdowns rise 0.04 a team game, and the runs inside the 10 are near real, so they are not where the rest is missing. Inside the 10 the built league scores 0.98 rushing touchdowns a team game on seed 1 (real 1.06: 2.81 carries there, real 3.08); the rest, 0.29 of the 0.36 still short, is runs of 11 yards or more (0.24 a team game, real 0.52), which are the college long runs (`GAPS.md`, "College runs rarely break long").

High school (seeds 1 and 2, no real mark by yard line): inside the 5 runs score 58.5% and 56.9% (main 54.1% and 49.6%) and lose yards on 5.8% and 5.5% (11.6% and 13.9%); from 6 to 10 they score 21.6% and 19.4% (26.8% and 24.8%).

What had to hold (seeds 1 and 2; real in brackets):

| yards a carry, yards an attempt, sacks, points a team game | main | built |
|---|---|---|
| NFL test league (4.50, 7.05, 2.41, 22.5) | 4.412, 7.56, 1.76, 26.47; 4.312, 7.91, 1.57, 27.81 | 4.432, 7.50, 1.75, 26.25; 4.309, 7.86, 1.57, 27.77 |
| FBS test league (5.12, 7.29, 2.00, 26.97) | 4.817, 7.66, 1.83, 25.60; 4.732, 8.02, 1.63, 25.69 | 4.834, 7.64, 1.78, 25.47; 4.759, 7.97, 1.64, 26.16 |
| high school test league (points 25.9, MaxPreps) | 5.613, 7.20, 1.60, 20.67; 5.405, 7.36, 1.53, 20.29 | 5.683, 7.23, 1.56, 21.35; 5.429, 7.29, 1.57, 20.26 |
| designed runs outside the 20, NFL and FBS (4.62 NFL) | 4.66, 4.57; 5.12, 5.04 | 4.67, 4.56; 5.12, 5.05 |

Outside the 20 runs play as before (a back near the line who chases is rare there). NFL rushing touchdowns fall a little (0.879 and 0.905 to 0.864 and 0.887 a team game, real 0.914): runs from 6 to 10 no longer score half again as often as real, and inside the 5 they score as before.

The tape (`tape_check`, 16 games at each level, seed 11) showed no mismatches over main 6ab127b. Merged with main at 17661f7 (the clock between snaps), the changed FBS games tipped one row of `tests::tape_cues`: an edge rusher's Anchor, shown on 39% of his snaps and read on half of them. The tape guessed a double team from two blockers within 1.6 yards of him in the frames, while the engine reads his anchor only when his block has a helper. The lane takes the muffed punt lane's exact record for it (`PlayRecord::doubled`, PR 886) line for line, so the tape shows his anchor exactly where the engine reads it.

What it doesn't fix (in `GAPS.md`, each proposed, not confirmed):

- **The NFL's goal-line front makes too few of the stops.** The front ends 34% of the runs inside the 5 (real 46%) and the safeties 19% (9%); the totals are at real because a safety meets at the goal line the runner the front let through. FBS's backs make 19% of the losses there, the NFL's 38% to 40%. Not traced.
- **Two-point tries' runs score a third of the time** (36% and 38%, real 56%), less than third and fourth and goal's runs from the same 2 yards: on a try the defense doesn't read the offense's lean to the pass, as lane EG6 found for Cover 0. Not traced.
- **A receiver never blocks a pressed corner on a run.** The stalk block takes only a man 1.5 yards or more off the line (`run_blocking`, minor bug 164), so a corner pressed at 1.2 yards is nobody's block. Letting a receiver take him lifted the wide runs from 5.35 to 5.50 a carry on the NFL test league (seed 1), already over real, so it waits for the wide run's lane.

## Goal-line passing: the end line is a wall (engine gaps item 13, 2026-12-09)

The target: `GAPS.md`, "Near the goal the quick throws inside are too easy and the end zone throws too hard" and "Too few contested throws near the goal", item 13 of the engine gaps list Cain agreed on 2026-12-08. Built over main 30c8afb under Cain's rule of the same day (logic and realism answer it, so no question). Every size is proposed, not confirmed.

How it was measured: `match_check` with `AFM_GAPS=1`, whose red zone table now prints "caught inside the 10 and outside the 20" for slants, fades and go routes, and corners. Real: nflverse play-by-play with its participation data and FTN's charting, 2023-25 regular seasons, targets with a charted route, throwaways and spikes out, no two-point tries (the script is in the project folder at `afm/goal-line-passing/`). Caught inside the 10 and outside the 20: slants 58.5% and 68.5%, fades and go routes 31.8% and 36.2%, corners 41.6% and 47.9%. The NFL and FBS test leagues on seeds 1 and 2 at 2,000 games, high school at 1,000, main 30c8afb and after.

The yardstick first. The engine's "off target" is a ball out of the receiver's reach; FTN's "uncatchable" is a charter's call and marks 59% of real fades thrown inside the 10. They are not the same count (the engine 6% league-wide, FTN 24%), so the lane compares balls caught, not balls catchable.

What was wrong on main, and where it starts (`game/scrimmage.rs`, the routes and the chase to the ball):

- **A receiver near the end line ran through it.** A route's points stopped 1 yard inside the end line, but he ran them at full speed and only turned when he got there, so his speed carried him on, out the back. The chase to a thrown ball was the same: full speed at the spot, kept inside the line only once he reached it. A defender playing the ball meets him where the ball comes down; a receiver past the line can't be met.
- **A man out of bounds could still make the catch.** The catch point never asked where he stood. On the NFL test league 65% of the fades caught inside the 10 were caught by a man past the end line, 13% of the corners and 3% of the outs outside the 20 by a man past a sideline. Fades inside the 10 were caught 23.8% of the time (real 31.8%): the defender knew he was gone, the passer often didn't, and the throws that came off were the ones the rules don't allow.
- **The corner from inside the 10 wasn't a corner.** The end line cap moved every route point past it onto the back line, so a corner from the 8 ran its 11-yard stem to the back line and then along it, flat and out the side, instead of breaking at 7 yards to the pylon.

What's built:

- **Routes fit inside the end line** (`route_job_to`): a route whose deepest point would run past a yard inside the end line is shortened in proportion from the line of scrimmage, so every cut keeps its shape: a corner from the 8 breaks at 7 yards, a fade from the 5 runs to the back line.
- **A receiver stops on the end line** (`route_step`, `run_route`, `walled`): on a route that ends at the end line he slows to the speed from which he can stop at its last point, then sits there and works only a few yards along it, as a fade sits at the back pylon. The passer's look-ahead and the defender's read of his route see him stop too (`Predict::at`, `route_ahead`).
- **Nobody runs at a line faster than he can stop** (`inside_lines`): every route step and the chase to the ball are capped at the square root of 2 × 0.9 × his braking × the room left (1 yard inside the end line on routes, 0.3 on the chase), at the end line and the sidelines. A man far from the line runs as before.
- **A catch out of bounds is an off-target ball** (`catch_point`): past the end line or a sideline it is incomplete, and the defenders still play the ball for a breakup or a pick.

The NFL test league, caught inside the 10 (real NFL 2023-25):

| | main | built | real |
|---|---|---|---|
| fades and go routes, seeds 1 and 2 | 23.8%, 28.6% | 38.8%, 43.8% | 31.8% |
| corners | 36.9%, 38.7% | 40.3%, 44.8% | 41.6% |
| slants | 73.5%, 75.6% | 71.6%, 74.2% | 58.5% |
| contested (under a yard), inside the 5 | 16.4%, 15.1% | 20.1%, 18.7% | 22.7% (FTN) |
| from 6 to 10 | 15.9%, 14.8% | 18.6%, 17.2% | 20.0% (FTN) |
| completion inside the 5 | 57.9%, 60.4% | 61.6%, 63.9% | 56.1% |
| from 6 to 10 | 62.4%, 65.9% | 64.8%, 66.8% | 56.4% |
| interceptions a throw inside the 5 | 2.74%, 2.55% | 2.65%, 2.37% | 2.55% |

The FBS test league (the same real marks, NFL's): fades inside the 10 25.6% and 23.2% to 40.4% and 39.5%, corners 31.0% and 35.0% to 40.3% and 38.0%, slants 69.4% and 72.7% to 71.3% and 73.6%; contested inside the 5 15.4% to 18.6% (seed 1). High school: fades 29.7% and 22.7% to 42.3% and 38.6%, corners 33.1% and 32.1% to 41.3% and 43.5%.

Fades and corners now behave as their routes do: a fade has the back line behind it and a defender who meets him there, a corner breaks at the pylon. Fewer fades are thrown inside the 10 (834 and 960 against 1,040 and 1,100), since the passer now sees the receiver stop where the defender is.

What had to hold (seeds 1 and 2; real in brackets):

| points a team game, completion | main | built |
|---|---|---|
| NFL test league (22.5, 64.5%) | 28.57, 68.8%; 30.39, 70.2% | 29.10, 68.9%; 30.46, 70.0% |
| FBS test league (26.97, 60.6%) | 28.00, 65.2%; 28.29, 65.9% | 28.25, 65.2%; 28.61, 65.8% |
| high school test league (25.9) | 22.81, 61.8%; 21.98, 62.6% | 22.78, 61.7%; 22.24, 63.0% |

Outs and corners caught outside the 20 fall a point (NFL outs 72.7% to about 71%): a sideline catch made out of bounds is now incomplete. Points move 0.1 to 0.5 a team game, within the noise of two seeds on the NFL and up a little on FBS, since a fade that stops on the back line is a fade that can be caught.

What it doesn't fix (in `GAPS.md`, each proposed, not confirmed):

- **Fades near the goal are now caught too often** (38.8% to 43.8%, real 31.8%), about as often as the engine's own fades outside the 20 (42-43%, real 36.2%). Real goal-line fades are timing throws (1.63 s to throw inside the 5) placed where only the receiver can get it, and FTN calls 59% of them uncatchable: thrown away from the defender, often out of bounds by design. The engine's passer throws to the receiver, not to the spot at the pylon. Not traced.
- **Slants are caught 13 points over real everywhere** (inside the 10 71.6%, real 58.5%; outside the 20 80.0%, real 68.5%). The goal line takes the same 10 points off as real's, so this is the separation at the break, item 14's lane.
- **The short throws near the goal are too easy** (completion inside the 5 61.6% and 63.9%, real 56.1%; flats, sits and drags near 70%), so the red zone's completion moves further over real with this lane. Not traced.

## The staff's kickoff call: deep, a hang kick or a squib (engine gaps item 19's follow-on, 2026-12-09)

Found in engine gaps item 19 (`GAPS.md`): no AI staff dropped a kickoff short of the goal line on purpose. Every AI kicker kicked deep (`game/kicking.rs`, `kickoff`: a big leg aimed for the end zone, the rest as far as they could), and only your plan had a pooch or a squib. So 70% of FBS kickoffs went for touchbacks (real 57%), only 5% came down from the 3 to the 24 (real 21%), and the returner's fair catch, sized on real kicks in item 19, was seldom tested: 4.5% of kickoffs fair caught against 12.8%. The cause: the kickoff had no staff's call, only an aim from the leg. It is built the way real staffs make the call (Cain, 2026-12-08: logic answers what logic can); every size is proposed, not confirmed.

- The call (`game/kicking.rs`, `kick_call`; called from `game/flow.rs`, `kickoff`, where your plan's kickoff is the staff's usual and the book leaves the kick to the kicking team, so not under the NFL's kickoff since 2024): the staff reads the yards a hang kick gives up against a touchback. A typical staff, kicker, returner and cover team start at 1.2 yards (4.3 under the NFL's books before 2024). A returner dangerous for the level adds 0.15 a point (his Speed and Elusiveness for his weight, as the NFL's kick-away reads him, against the level's typical receiver). A cover team faster than the level's typical safety and linebacker takes off 0.12 a point of Speed. A book where the fair catch is the spot of the catch takes off 0.5 (NFL 2.5): the returner seldom calls it there, so the kick forces a return. Every yard his full kick would come down short of 2 deep in the end zone (a short leg, cold, a headwind: `leg`) takes off a yard, since the deep kick gives no touchback then. The head coach's own habit takes off 0.8 a standard deviation (`Staff::kick_lean`, a keyed normal on him kept for his career, as the coordinators' nickel and dime habits are). He kicks it short with 1 / (1 + e^(yards / 2)). In the first half's last minute he squibs 7% of the time first.
- The hang kick (`kickoff`, style 4): aimed from the goal line to the 12 (or as far as his leg goes), with the spread of his Kickoff Technique, and it hangs as his full kick does: a steeper kick, not a softer one. The returner's own call from item 19 decides the fair catch.

The sizes come from FBS v FBS 2025 (cfbfastR's play text, both feeds, 7,975 kickoffs that name their length, onside kicks out): 0.569 touchbacks, 0.182 caught from the end zone to the 2 (the play text writes a return out of the end zone from the goal line), 0.151 from the 3 to the 9, 0.062 from the 10 to the 24 and 0.035 past the 25. Past the 25 is 0.025 in the first three quarters and 0.090 in the half's last minute; a kicking team ahead late squibs little more than usual (0.053 in the last five minutes up by 1 to 8, 132 kicks). Teams with 30 or more kicks put 0.45 to 0.70 into touchbacks (10th to 90th percentile). The NFL's books before 2024 from nflverse, kicks from the 35: 2022 (fair catch at the spot) 0.617 touchbacks, 2023 (fair catch inside the 25 a touchback) 0.748. College's touchbacks went from 0.43 in 2017 to 0.47 in 2018, when its fair catch inside the 25 became one.

| `match_check`, 2,000 games | main | lane | real |
|---|---|---|---|
| FBS seed 1: touchbacks | 0.707 | 0.559 | 0.569 |
| FBS seed 1: caught end zone to the 2 | 0.209 | 0.190 | 0.182 |
| FBS seed 1: down at the 3 to the 9 | 0.051 | 0.165 | 0.151 |
| FBS seed 1: down at the 10 to the 24 | 0.016 | 0.067 | 0.062 |
| FBS seed 1: down past the 25 | 0.017 | 0.019 | 0.035 |
| FBS seed 1: kickoffs fair caught | 0.045 | 0.073 | 0.128 |
| FBS seed 1: kicks caught inside the 25 fair caught | 0.261 | 0.215 | 0.279 |
| FBS seed 1: return from the end zone to the 2, 3 to 9, 10 to 24 | 26.7, 21.9, 12.0 | 26.1, 18.2, 10.5 | 23.8, 22.3, 14.4 |
| FBS seed 1: kickoff return average | 23.7 | 19.8 | 23.0 (2025, both feeds) |
| FBS seed 2: touchbacks, fair caught | 0.709, 0.034 | 0.529, 0.068 | 0.569, 0.128 |
| NFL 2022: touchbacks | 0.841 | 0.624 | 0.617 |
| NFL 2023: touchbacks, fair caught | 0.842, 0.006 | 0.758, 0.026 | 0.748, 0.033 |
| NFL 2022: return from the 3 to the 9 | 14.0 (few) | 9.7 | 22.2 |
| high school (1,000 games): touchbacks | 0.589 | 0.444 | no count |
| NFL today (1,000 games): points | 26.230 | 26.230 | |

Points a team game: FBS 25.53 to 25.25 (seed 1) and 26.01 to 26.05 (seed 2), the NFL in 2022 24.50 to 24.08 and in 2023 24.53 to 24.36, high school 21.04 to 21.21; the NFL today plays the same games (the call is not drawn under its kickoff).

Where the kicks come down is now at real at FBS and the NFL's old books. Two things are still short, and they are one gap (`GAPS.md`): the engine's returns fall off far faster than real as the kick comes down shorter. Real FBS returns go 23.8 yards from the goal line and 22.3 from the 3 to the 9; the engine's 26.1 and 18.2, and at the NFL's old books 19.5 and 9.7 against 25.1 and 22.2. So the engine's cover team is on a returner of a short kick sooner than a real one is, and with the return worth less the returner's call brings out more of them, so fair catches stay short of real (0.073 against 0.128 at FBS). Fixing the return, not the call, is the next step: a softer kick that hangs less would have put returns closer to real but by the wrong cause. `match_check` prints where kickoffs came down and their returns from each spot under the kickoff fair catch's rows, with FBS 2025's real numbers.

The changed FBS games tipped one row of `tests::tape_cues` (`tape_check fbs 16 11`): an edge rusher's Anchor, shown on 36% of the snaps where it changed the play and read on 47%, the row the muffed punt lane (PR 886) found first. The tape guessed a double team from two blockers near him in the frames; the engine reads his Anchor only when his block has a helper. This lane takes that lane's exact record, `PlayRecord::doubled` (`Notes::doubled`, set in `update_blocks`; filmed plays only), byte for byte, so the two merge cleanly.

## The passer's feet under pressure: the step up, the slide and the break-out (the pocket lane, 2026-12-08)

The target: Cain's Topic A (2026-12-08, "Agree on all"): one lane for the passer's movement under pressure, so each pressure ends as a sack, a scramble, a throwaway or a throw by his Elusiveness, Pocket Presence and Composure, measured against four real numbers (a pressure becomes a sack 0.283 times, PFR; 1.97 scrambles a team game; 18.8% of dropbacks end out of the pocket, FTN charting 2023-25; 4.1% of throws are thrown away), then the sacks with nickel and dime on the field and the team's sacks read again, with no lanes of their own. Built over main 6ab127b. Every size is proposed, not confirmed.

How it was measured: `match_check` with `AFM_GAPS=1` on the NFL test league (2,000 games, seed 1) and on world seed 321's NFL clubs (2,720 games, seed 1, with `AFM_DEFENDERS=17`, `AFM_BLITZ=1` and `AFM_STARTERS=1`); the FBS and high school test leagues (2,000 games, seed 1) for the other levels; `ab_check` for the ratings; `tests::tape_cues` for the tape. `AFM_GAPS=1` now prints the pocket's own read-out under the off-script table: the moves on a dropback, and how the dropbacks with a move or a break-out ended.

What was wrong: under pressure the passer had one move. Once the rush he saw or felt added up past 0.2 he walked straight away from it at 0.6 + 0.004 × Pocket Presence of his top speed, so he backed away from every rusher alike, the edge's and the inside man's. He never stepped up under an edge or slid away from an inside rusher before the rush got there, and he left the pocket only on the eyes-downfield roll (nobody open, or pressure past 0.5, after 1.6 s), often from a standstill with the rush already on him. So a pressure ended as a throw or a sack, seldom out of the pocket and seldom as a scramble or a throwaway: on the world's NFL clubs 3.8% of dropbacks ended out of the pocket (real 18.8%), with 0.41 scrambles a team game (1.97) and 0.5% of throws thrown away (4.1%), and of the pressured dropbacks 14% ended out of the pocket (real 36%, FTN's outside the pocket and Next Gen Stats' pressure, 2023-24). Neither Pocket Presence nor Composure read where he went.

What's built (`game/scrimmage.rs`, `quarterback`, `pocket_move`, `rush_eta`; how it works in `docs/reference/how-it-works/match-engine.md`, "Movement under pressure"):

- **The rush's clock** (`Rusher`, `RUSH_CARRY`, `PUSH_PACE`): once he is set, on any dropback but the screen, the bubble and the boot, he reads each rusher he sees or feels (the free men in his eyes, his hot and the ones he feels, and any man winning his block within 3 yards) for how soon he could be on him at a spot. A free man carries on as he is going for 0.3 s, then comes at his top speed; a man still on his block comes no faster than the pocket gives, 1.5 yards a second.
- **When he moves is his Pocket Presence** (`POCKET_SEE`, `POCKET_SEE_PP`): when the first man is 1.1 s from him for his level's typical starter, 0.5 s sooner for every 10 points of Pocket Presence over his. A passer who feels it late moves when the rush is already on him.
- **Which way is the rusher's angle, as passers are coached** (`EDGE_AHEAD`, `EDGE_WIDE`, `STEP_UP`, `SLIDE`, `POCKET_FRONT`, `POCKET_PACE`, `BREAK_AT`, `MOVE_COST`): a man coming off the edge (deeper than him or wide of him) he steps up under, 1.6 yards, never within 3 yards of the line; a man in front of him he slides away from, 2 yards across, inside the tackle box; at 0.6 of his top speed, his eyes still on his reads. A spot is good while the rush would be on him there no sooner than 0.45 s after he got there; if his first move's spot isn't good he takes the other. He sets up where he moved to (`Pass::hang`; he used to walk back to the top of his drop).
- **The break-out** (`BREAK_LEAN`, `ESCAPE_MIN`, `ESCAPE_PACE`, `ESCAPE_TIME`): when neither move buys time he breaks the pocket into the drill (lane EG7), away from the first man or the other way, to a side with no free defender near where he gets outside the tackle box 0.3 s before the rush could, flat out at 0.95 of his top speed for 0.6 s; the more he leans to scramble, the sooner he goes (the bar × 1 + 0.5 × his Scramble lean). With no such side he stays and takes what comes, so a slow passer breaks out less than a fast one.
- **The spin out of a slipped sack** (`sack_check`): out of the first man's grasp he spins away from him into the drill with the same burst, when that side is clear and he hasn't broken out already.
- **His angle at the sack** (`ANGLE_ESC`, `ANGLE_SPEED`): moving away from the man who gets to him he gets only an arm on him, moving into him he is wrapped up, up to 1.0 on the escape's logit at 3 yards a second, beside his Elusiveness, Agility and Strength against the man's tackling and his Pocket Presence, as before.
- **His eyes on the move are his Composure** (`eyes_roll`, `EYES_KEEP`, `EYES_POISE`): each move and each break-out under the rush keeps his eyes downfield 75% of the time for his level's typical starter, 3 in 100 more for each point of Composure over his (a starter one spread under the typical one keeps them on 56% of his moves, one over on 94%). When they drop he reads nothing new and has no checkdown until he is set again or the break-out's burst is done, so a rattled passer misses the man who came open while he moved, then throws late, runs or goes down.

The four numbers (real in the first column; the pressure is the book's, as PFR counts it):

| | real | NFL test league main | built | world 321 NFL clubs main | built |
|---|---|---|---|---|---|
| a pressure a sack | 0.283 | 0.246 | 0.248 | 0.239 | 0.262 |
| scrambles a team game | 1.97 | 0.77 | 0.91 | 0.41 | 0.60 |
| dropbacks out of the pocket | 18.8% | 4.9% | 9.6% | 3.8% | 7.7% |
| throws thrown away | 4.1% | 0.5% | 0.7% | 0.5% | 0.9% |
| pressured | 22.2% | 19.4% | 18.8% | 20.0% | 20.3% |
| sacks a team game | 2.41 | 1.76 | 1.73 | 1.70 | 1.89 |
| points a team game | 22.5 | 26.47 | 26.64 | 25.74 | 25.44 |

All four move toward real; none gets there. Out of the pocket about doubles on the test league and the world, and the scrambles rise by a fifth on the test league and by half on the world's clubs. A pressure becomes a sack a little more often on the world's clubs and as before on the test league, and the reason is the passers: the world's starters run about a 5.03 forty against the typical starter's 4.76 (`AFM_STARTERS`) and are harder to bring down (Elusiveness +11, Strength +30), so they break out less (4.8% of dropbacks with the spins, 6.5% on the test league), stay in more pockets that close, and slip more of the men who get to them (12.8% of sack tries, 4.0%). The world's clubs lose 0.30 points a team game: 0.19 more sacks, 0.35 fewer completions and 4.6 fewer net passing yards, with yards an attempt unchanged (7.87, main 7.85) and 0.03 fewer interceptions. The test league gains 0.17.

How the pressured dropbacks end (world 321's NFL clubs; real NFL 2023-25 from `match_check`'s own table, FTN charting with its pressure, which counts more than the book's, so read the shape):

| | real | main | built |
|---|---|---|---|
| pressured in the pocket, of dropbacks | 19.3% | 17.2% | 15.1% |
| of them sacked | 25.7% | 24.6% | 28.7% |
| pressured out of the pocket, of dropbacks | 10.7% | 2.8% | 5.1% |
| of them sacked | 15.2% | 23.6% | 21.6% |
| of them scrambles | 19.4% | 32.1% | 22.3% |
| of their throws thrown away | 26.2% | 9.9% | 6.9% |
| out of the pocket and not pressured, of dropbacks | 8.1% | 1.0% | 2.6% |

Out of the pocket a pressured passer now scrambles about as often as real and is sacked less than before, and half of the share is still missing; in the pocket a pressured passer goes down a little more often than real. The moves themselves (world 321's NFL clubs): a step up on 5.4% of dropbacks, a slide on 14.8%, a break-out under the rush on 4.4% and a spin out of a slipped sack on 0.5% (the test league 5.4%, 13.5%, 6.4% and 0.1%). A dropback with a move in the pocket and no break-out ends in a sack 11.6% of the time, a scramble 2.0%, a throw 84.7% and a throwaway 1.7%; one with a break-out or a spin 9.1%, 18.5%, 66.8% and 5.6%. A move takes his eyes off his reads on 9.2% of them (the test league 6.1%: the world's starters are 3.7 points of Composure under the typical one). No public charting counts the step up or the slide, so they have no real number.

The other levels (test leagues, 2,000 games, seed 1; main, then built):

| | FBS | high school |
|---|---|---|
| points a team game | 25.60, 25.51 | 20.79, 21.08 |
| sacks a team game | 1.83, 1.85 | 1.62, 1.64 |
| a pressure a sack | 0.222, 0.228 | 0.241, 0.242 |
| scrambles a team game | 0.71, 0.90 | 0.41, 0.60 |
| dropbacks out of the pocket | 5.0%, 10.0% | 5.4%, 11.3% |
| throws thrown away | 0.7%, 1.1% | 1.1%, 1.7% |

The ratings (`ab_check qb_pocket` and `qb_composure` on the NFL's typical team, 4,000 games an arm, a passer 15 under the typical starter against one 15 over; the two sizes were chosen on them):

| | 15 under | typical | 15 over | swing (95% band) | main's swing |
|---|---|---|---|---|---|
| Pocket Presence: sacks a pressured dropback | 27.4% | 25.0% | 24.7% | -2.74 [-3.29, -2.19] | -1.94 |
| Pocket Presence: sacks a dropback | 5.3% | 4.7% | 4.6% | -0.70 [-0.83, -0.58] | -0.44 |
| Pocket Presence: scrambles a dropback | 1.9% | 2.4% | 2.6% | +0.69 [+0.62, +0.76] | +0.12 |
| Composure: sacks a pressured dropback | 27.4% | 25.0% | 23.9% | -3.56 [-4.12, -3.00] | not read |
| Composure: scrambles a dropback | 3.3% | 2.4% | 2.1% | -1.17 [-1.25, -1.08] | not read |
| Composure: completion under pressure | 64.1% | 63.9% | 64.0% | -0.12 [-0.69, +0.44] | +0.92 [+0.26, +1.57] |

- **Pocket Presence** now moves sacks under pressure by 0.13 of the real starters' spread (17.2% to 42.4% a pressure, p5 to p95; main's swing was under a tenth of it). At 0.1 s a 10 points it moved them no more than main, and at 0.3 s no more either (-1.66): what pays is the late side, a passer 15 under the typical starter moving only once the rush is on him. A passer 15 over saves almost nothing over the typical one (24.7% against 25.0%): seeing the rush sooner gives him time he has no use for while the throwaway is missing (below). He scrambles more, since he breaks out while there is room.
- **Composure** keeps his eyes on his reads on the move, so a rattled passer goes down or runs: 3.56 points more sacks a pressured dropback and 1.17 more scrambles a dropback at 15 under against 15 over. His completion under pressure, which paid on main through the throw (`throw`'s pressure term, not touched here), shows no clear effect now; the likely reason is selection, since a rattled passer loses his hardest pressured dropbacks to sacks and scrambles before he throws, and the throws he makes are the easier ones. Not traced.
- What they are worth in points the value tables measure again on their next nightly run (lane VM3), since every dropback under pressure changed. Real play under pressure is worth as much as the clean pocket (read again 2026-12-11 without 2022's unflagged sacks: about half of it, "The passer under pressure" below); the sack side now pays, the throwaway and the throw on the move are still missing (the throw on the move built in that lane; what is left in `GAPS.md`, "A passer's good side under pressure pays a third of his poor side").

Read again, as the brief asked (world 321's NFL clubs):

- **The team's sacks**: 1.89 a team game (real 2.41; main 1.70), a fifth short where it was nearly a third. The NFL test league reads 1.73 (1.76), for the passers above. The sacks it adds land on edges and tackles alike: edges 0.76 a team game (real 1.27 with the edges listed as linebackers; main 0.70), tackles 0.75 (real 0.52; main 0.64), so the tackles' excess grows (`GAPS.md`, "An inside rusher wins his block as often as an edge does").
- **Sacks with nickel and dime on the field**: a sack on 7.3% of dropbacks against four backs, 5.3% against five and 5.2% against six (real 5.6%, 6.5% and 8.6%; main 6.8%, 4.7% and 4.7%). Every package gains about the same, so the shape is as before: more sacks against base than real and fewer against nickel and dime. The gap is still the rush and the coverage behind four rushers on passing downs, not the passer.
- **The four-man rush**: pressured on 16.3% and sacked on 4.1% of its dropbacks (real NFL 2021-25 27.2% and 6.0%; main 16.2% and 3.6%): its pressures turn into sacks 0.25 times (main 0.22), and the pressures themselves are what's short.

The tape (`tests::tape_cues`, 16 games a level on seed 11): the lane tipped two thin rows, each fixed at its cause by another lane the same night. FBS's edge rusher's Anchor (shown on 42% of the snaps it moved, read on 50%) is the muffed punt lane's `PlayRecord::doubled`. With that, high school's back's Play Recognition in protection tipped (shown on 29% of his snaps, read on 49% of those): the tape showed a back's eyes on every blitz call, and the engine reads them only when a blitzer comes near him; the throw's miss lane's `PlayRecord::eyes_on_blitz` keeps where it does. This lane built the same record and dropped it for theirs. Main kept moving under all three open lanes, so this one carried both records byte for byte as they wrote them, and both reached main first (`doubled` with the goal-line runs, `eyes_on_blitz` with the throw's miss). The merge with the sideline's call (main 8686bae) tipped a third row, high school's edge rusher's Flexibility (it changed 54% of his rush snaps and showed on 50% of them): the engine reads an edge's bend on every contain rush, and the kick fouls lane's `PlayRecord::contain` (engine gaps item 21) records who kept contain, so this lane carried its hunks byte for byte, and the muffed punt lane took them to main first. The merge with the value model gaps lane (main 80c53b8) tipped a fourth, high school's zone corner's Motor (shown on 21% of his snaps, read on 20% of them): the tape showed a man's Motor wherever the frames had the carrier past him, and the engine reads it only on a stalled rush's counter, off a block with the runner a yard and a half past him, and on the chase from 4 yards behind and 8 away. This lane keeps where it does (`PlayRecord::motor`, from `Sim::motor` at those three reads, on filmed plays only, so no game changes), and the tape shows it there and nowhere else. All three levels pass on main 2058ef5 with this lane, on main 644b203 with this lane and both of theirs, on main 5ff95d7 (with the kneels and the goal-line runs), on main c000c8f (with the throw's miss), on main 8686bae (with the sideline's call and the contain record) and on main e408244 (with the value model gaps, the muffed punts and the motor record); the match engine bands too. The band test's 160 NFL games scored 29.24 points a team game on c000c8f (29.52 without this lane) against the test's 30 edge, and 30.03 on e408244 (29.13 without it), while 2,000 games on the same seed (seed 3) went from 29.37 to 29.06 with this lane (sacks 1.63 to 1.72, scrambles 0.63 to 0.82, sacks a pressure 0.244 to 0.255, third downs 46.4% to 46.0%). So the lane lowers the points a little, and 160 games move by up to a point with any lane that changes them: the edge went to 31 with that reason (the rosters' passing runs over real, `GAPS.md`). Two quick tests that count a few events in seeded games tipped on these merges and were made robust (`GAPS.md`, "Quick tests that count a few events in seeded games tip when any lane moves the games").

What it doesn't fix (in `GAPS.md`, each proposed, not confirmed):

- **Designed boots and rollouts.** Real offenses move the pocket by design: play action out of the pocket is 6.5% of real dropbacks (FTN 2023-24), the engine's boots about 1%. That's the calling's, and it is about half of what's missing out of the pocket.
- **Out of the pocket without pressure.** Real passers leave a clean pocket on 8.1% of dropbacks when the coverage holds (a third of them scramble); here 2.6%, since receivers come open early and few reads run out.
- **The throwaway.** A pressured passer out of the pocket throws 7% of his throws away (real 26%), 0.30 a team game in all (real 1.38): he throws it away only when nobody is open, and with receivers open early somebody nearly always is.
- **The world's slow passers.** The world's NFL starters run a 5.03 forty; real starters ran 4.74 at the combine (start-weighted, 2023-24; age takes some of it). Slow passers break out and scramble less.

## High school points a play (engine gaps topic F, the high school engine lane, 2026-12-09)

The engine's high school game scored 0.37 points a play over 55 plays a team game, where MaxPreps' 2026 games score 0.58 over 46 (engine gaps item 9, `data/real-world/hs_games.json`). This lane looked for the cause in what is the engine's own at high school, beside lanes HS1-HS4, which widen the schools (`docs/design/high-school-differences.md`). It was traced and not built (the stop rule): two trial builds and 18 arms moved points a play 3% at most, and a new read of MaxPreps' kicks, returns and fumbles then showed where about half the gap is. Every size below is proposed, not confirmed.

What `match_check hs` prints now (no engine change, so every game plays the same):
- The teams' lines against MaxPreps' 190 games where both schools' entries hold their scores, by the winners, the losers and the margin. MaxPreps counts a sack, a scramble and a kneel as a run, and so does the read-out.
- Kicks, returns and fumbles against the same 68 teams' 11-player games (`data/real-world/hs_special_teams.json`, from `scripts/hs_special_teams.py`), and the points a drive by where it starts.
- With `AFM_BUDGET=1`, where a game's clock goes.

On world seed 321's 14,078 high schools (ten-game district schedules, 12,000 games, main e5ac054), a team game:

| | engine | real |
|---|---|---|
| points | 20.5 | 26.4 |
| plays | 56.3 | 45.8 |
| yards | 334 | 305 |
| yards a play | 5.93 | 6.67 |
| points a play | 0.364 | 0.576 |
| yards a touchdown | 124 | 82 |
| touchdowns | 2.70 | 3.74 |
| punts and field goal tries | 3.37 and 1.19 | 1.98 and 0.23 |
| giveaways (picks on 1.3% of passes, real 3.9%) | 0.64 | 1.23 |
| times sacked | 2.06 | 1.08 |
| pass share | 0.436 | 0.363 |
| winners: points, yards a play, points a play | 27.2, 6.44, 0.471 | 39.4, 8.29, 0.857 |
| losers: points, yards a play, points a play | 13.8, 5.39, 0.251 | 13.4, 5.04, 0.293 |

| kicks, returns and fumbles (a kick, return, try or fumble unless a team game) | engine | real |
|---|---|---|
| kickoff yards (the engine's to where it came down, MaxPreps' to where it was fielded) | 60.9 | 43.4 |
| kickoff touchbacks | 0.511 | 0.217 |
| kickoff return yards | 22.6 | 16.8 |
| punt yards | 36.6 | 32.4 |
| punt return yards | 10.1 | 14.3 |
| PAT kicks made | 0.867 | 0.856 |
| field goals made | 0.583 | 0.606 |
| a game's longest field goal made | 31.5 | 30.4 |
| fumbles lost a team game (real: giveaways less picks) | 0.32 | 0.58 |
| fumbles lost (real: of those a school entered) | 0.40 | 0.66 |
| pick sixes a team game | 0.008 | 0.082 |
| fumble return touchdowns a team game | 0.019 | 0.052 |
| kick and punt return touchdowns a team game | 0.006 | 0.069 |
| blocked punts a team game | 0.051 | 0.036 |
| blocked field goals a team game (MaxPreps' may hold PATs) | 0.244 | 0.057 |

What it shows:
- The engine's teams gain more yards than real ones and score a quarter less (124 yards a touchdown against 82), so the gap is how yards become points, not how many there are.
- The losers are at real. The gap is the winners': a real winner gains 8.3 yards a play (7.5 a carry with sacks in, 9.9 a pass), the engine's 6.4 (5.3 and 8.2).
- The kickers are as accurate as real (PATs, field goals and the longest one made) but kick too far, and the scores off returns are a sixth of real.

Read again on the same 12,000 games after two lanes merged the same day (main 5b8801e: the throw's miss and the staff's kickoff call, above):

| a team game | main e5ac054 | main 5b8801e | real |
|---|---|---|---|
| points | 20.5 | 22.4 | 26.4 |
| plays | 56.3 | 55.8 | 45.8 |
| yards a play | 5.93 | 6.24 | 6.67 |
| points a play | 0.364 | 0.403 | 0.576 |
| yards a pass, completions | 7.26, 0.549 | 7.99, 0.589 | 7.85, 0.563 |
| picks a pass | 0.013 | 0.015 | 0.039 |
| winners: points, points a play | 27.2, 0.471 | 29.1, 0.510 | 39.4, 0.857 |
| losers: points, points a play | 13.8, 0.251 | 15.8, 0.290 | 13.4, 0.293 |
| kickoff yards, touchbacks | 60.9, 0.511 | 57.9, 0.355 | 43.4, 0.217 |
| kickoff return yards | 22.6 | 18.6 | 16.8 |
| a drive after a kickoff starts at | the 22.3 | the 22.3 | about the 31 to 35 |

The throw's miss brought the passing to real or past it, so the losers now score over real and the gap left is the winners'. The kickoff call kicks shorter, and the returns came back shorter with it, so drives after a kickoff start where they did (cause 1 below).

The arms, each on the same 12,000 games (main 2058ef5, temporary switches since removed):

| arm | points | plays | points a play |
|---|---|---|---|
| main | 20.41 | 56.6 | 0.361 |
| 2 s more between snaps | 19.80 | 54.9 | 0.361 |
| 4 s more between snaps | 19.08 | 53.3 | 0.358 |
| no hurry-up | 19.68 | 54.8 | 0.359 |
| the clock starting 4 s sooner after a first down | 19.99 | 55.3 | 0.361 |
| pass rate 0.3 lower (log-odds; 39.8% passes) | 19.78 | 55.5 | 0.356 |
| pass rate 0.6 lower (36.4%, real) | 19.20 | 54.6 | 0.352 |
| going for it more on fourth down (punts 3.13, field goals 1.11) | 20.73 | 56.8 | 0.365 |
| going for it far more (punts 2.88, field goals 1.03) | 21.05 | 57.1 | 0.369 |
| fewer long field goals, two ways (1.03 tries) | 20.22 | 56.6 | 0.357 |
| the defense's run read half way to the raw scale | 20.63 | 56.6 | 0.364 |
| the run read on the raw scale (0.14 s later, 0.1 yards a carry more) | 20.76 | 56.7 | 0.366 |
| kickoffs cut to about 45 yards (no touchbacks; returns 6.7 yards) | 20.43 | 56.4 | 0.362 |
| the same, more by the kicker's leg | 20.58 | 56.6 | 0.364 |
| punts 4 yards shorter | 20.88 | 56.7 | 0.368 |
| fumbles 1.5 times as often | 20.49 | 56.7 | 0.361 |
| fumbles twice as often (giveaways 0.93) | 20.49 | 56.8 | 0.361 |
| shorter kickoffs by the leg, fumbles 1.75 times, punts 3 yards shorter | 21.08 | 56.7 | 0.372 |

Two causes, neither built:

1. **The kicks and the returns** (high school's own). A drive after a kickoff starts at the engine's 22.3 (4.36 a team game). A real high school kickoff goes 43 yards from the 40, 22% of them for touchbacks, and comes back 16.8, so a real drive starts about the 31 to 35. Two things hold the engine's at the 22. Its kicks go too far: a kickoff's reach is 55 yards plus 0.23 a point of Kick Power (`kicking.rs`, `kickoff`), a base that doesn't fall with the level, so a high school kicker reaches 61 yards and half his kicks are touchbacks. And a short kick comes back too short: the arm that cut kicks to about 45 yards had no touchbacks, but their returns went 6.7 yards against 22.6 for today's deep kicks, so the field didn't move (not traced: the hang's floor of 2.8 s, where the returner sets up and the return's own run are the places to look). By the engine's own points a drive (1.86 from the 20s, 2.30 from the 30s), real kickoff field position is worth about 1.5 to 2.5 points a team game. On top, the scores off returns come at a sixth of real (0.033 touchdowns a team game against 0.203; 2.5% of the engine's picks go back for six, about 13% of real ones), about a point more. Together about half the 5.9-point gap. Over main 5b8801e the staff's kickoff call (above) kicks shorter, 57.9 yards with 0.355 touchbacks, but the returns fell to 18.6 with it, so the start stayed at the 22.3: the short kick's return (`GAPS.md`, "Returns of short kickoffs fall off too fast", the same at FBS and the NFL's old books) is what holds the field, and the leg still reaches past real. Not measured as an arm (the stop rule); its own lane, read with the new read-out.
2. **The shape of the plays** (every level's). The world's high school backs reach 10 yards on 19.3% of their designed runs, but only 34% of those reach 15 and 44% of those 20, where real backs' runs do 50% and 58% at FBS and 42% and 51% in the NFL (`AFM_RUNDIAG=1`, the SF9 read-out against `run_lengths.json`; no high school curve exists). Safeties end 45% of the runs stopped between 10 and 19 yards. That is the same wall at 10 to 15 yards the long runs lane found at FBS (32% reach 15) and on the NFL clubs (36%), so a better team's edge doesn't become long touchdowns and the winners score like a middling team, and the drives stall into kicks (4.6 punts and field goal tries a team game, real 2.2). Wider schools alone don't fix it: every world team moved twice as far from the mean gives a 16.6-point margin and still 20.6 points (audit item 7). Lane GP1, which measures the long runs at the NFL and FBS, should measure high school too, with real winners' 8.3 yards and 0.86 points a play as the mark.

In the arms, the pace, the play callers' habits, the field goal choice, the fumbles, the run read and shorter kicks with today's returns each move points a play 2% or less, and the kicks, fumbles and punts together 3%. The defense's run read is read about the level (`level_read` in `run_snap`), and reading it raw adds only 0.1 yards a carry.

Where the clock goes (`AFM_BUDGET=1`): a game has 117.8 snaps and 17.9 kicks. After a snap that left the clock running (47.5 a game) it runs 32.0 s to the next snap, after a first down in bounds (24.6) 26.8 s, and after one that stopped it (41.8) 2.0 s. The huddle already snaps 35 to 41 s after the whistle against a 40 s play clock, so the time between snaps has little room left. The real pass share takes 2.0 plays off, and the blowouts' running clock will take some once HS1-HS4 widen the schools (48% of MaxPreps' 605 11-player games are decided by 28 or more, 9% of the engine's), but real close games still run 49.0 plays a team game against the engine's 58.4. Whether the rest is the clock or MaxPreps' count (each school's statistician's) is not settled, and none of it moves points a play.

The high school gaps it found are in `GAPS.md`: the kicks and returns, the return and defensive scores, field goal tries and punts, the pass share, the plays a game, fumbles, sacks and blocked kicks.

## Zone defenders fight for the receiver too (engine gaps item 23 of 2026-12-08, 2026-12-09)

The cause: the defense's holding, illegal contact and illegal use of hands all came from one hand fight, and only a man defender on his own man ran it (`game/scrimmage.rs`, `cover_inner`). Real defenders hold in zone too: a hook defender grabs a crosser going by, a flat defender shoves a receiver running into him, a matched corner rides a vertical. EG5 had sized the man fight on seed 1 to every scrimmage play's flags, so a man dropback flagged 2.4 times real and the league's total moved with its man share (accepted defensive holding 0.19 to 0.29 a team game over seeds 1-4).

- One hand fight for man and zone (`hand_fight`): a zone defender with a route runner within 0.9 yards (`FIGHT_REACH`, the nearest one) in the same window (0.8-2.6 s, `fighting`) draws at the man defender's chance a tick, with the same reads (crew, Discipline, his body, his Hand Use for the face) and the same kinds. How often each coverage flags comes from how long its defenders spend on a receiver, not a number of its own.
- Sized again (`HAND_FIGHT` 0.0113 to 0.0057) on the mean of the four seeds read at real's man share (41%), against nflverse 2023-25 with NGS's man and zone label on each dropback (the labels cover every dropback from 2023; before, most flagged plays have none). Proposed, not confirmed.
- `match_check`'s EG5 read-out (`AFM_GAPS=1`) gives the hand fight's flags a play by coverage against real, the share against zone and on runs (`foul_counts`, `REAL_FIGHT`).

`AFM_GAPS=1 match_check`, main 30c8afb against this, NFL the mean of seeds 1-4 at 2,000 games each, FBS and high school seed 1 at 2,000; flagged a dropback unless named:

| | NFL main | NFL now | real NFL |
|---|---|---|---|
| man dropback: holding, contact, hands | 0.0329, 0.0126, 0.0082 | 0.0174, 0.0073, 0.0045 | 0.0182, 0.0082, 0.0029 |
| zone dropback: holding, contact, hands | 0.0000 | 0.0063, 0.0014, 0.0012 | 0.0039, 0.0036, 0.0017 |
| defensive holding flagged a team game (seed range) | 0.412 (0.33-0.51) | 0.375 (0.33-0.42) | 0.384 on dropbacks, 0.452 every play |
| illegal contact flagged a team game | 0.157 | 0.126 | 0.177 (2021-25), 0.214 (2023-25) |
| points a team game | 29.16 | 29.08 | 22.51 |
| net pass yards a team game | 262.6 | 262.8 | 218.6 |

FBS points 28.00 to 28.11 and accepted defensive holding 0.333 to 0.275 (its 10 yards with a first down); high school 22.82 to 22.50 and 0.214 to 0.170. Neither has illegal contact.

Two things are still off (`GAPS.md`, "The defense never holds on runs, and zone's flags lean to holding"). Zone's flags are 70% holds and 15% contact (real 43% and 39%): its fights come mostly inside 5 yards, where only a hold or the hands are flagged. A second try read the kind from where the defender stood (a receiver getting by is grabbed, one running at him is shoved) and gave man coverage 0.025 contact a dropback (real 0.008), because the engine's man defender plays over the top of his man, so it was dropped: the kind needs the defender's technique (press, trail, a collision in zone), not his place. And the defense draws nothing on runs (real 15.5% of its holding).

## Ineligible downfield on play action: a line that shows the run (engine gaps item 24, 2026-12-09)

Cain agreed on 2026-12-08 to raise ineligible downfield to real (engine gaps item 24 of that list). Sizes are proposed, not confirmed.

**Real.** nflverse with FTN's charting, 2022-25 regular seasons (`data/real-world/scripts/ineligible_real.py`): 0.113 accepted a team game. Screens 0.034, play action 0.035 (0.019 of it with the passer out of the pocket, mostly boots), RPOs 0.027, other dropbacks 0.018 (0.008 out of the pocket, the scramble drill). Per 1,000 passes thrown past the line, a boot draws it 13 times, play action in the pocket 4.5 and a plain dropback in the pocket 0.6.

**The cause.** On main every flag came from RPOs (0.042 flagged a team game) and screens (0.013); play action and dropbacks drew none. On a play fake the line pass-set 0.4 yards behind the line (`PASS_SET`) like any dropback, and a lineman with no man of his own and nobody to help stood 1.5 yards back. A real line shows the run on the fake: on the boot it blocks the run away from the roll, and its uncovered men climb toward the second level, where a late throw on the move finds one past the limit.

**The fix.** On a play fake each lineman draws the RPO line's feel for the limit at the snap (`RPO_FEEL`, `RPO_IQ`). A lineman with no man and nobody to help shows the run: he steps up toward the nearest man off the line in front of him, or toward the fake's side, and stops short of the limit by his feel (`line_work`, `SHOW_SHORT`, `SHOW_PACE`; held by `hold_at` as on an RPO). On the boot he helps only on the plan's star or a block the rusher is winning (`LATE_HELP`) and otherwise climbs. The crew's eye is unchanged (`IDF_SEEN`, `IDF_CLEAR`).

**Measured** (`AFM_GAPS=1 match_check`, 2,000 games; main 30c8afb against the branch):

| | main | branch | real |
|---|---|---|---|
| NFL seed 1, accepted a team game | 0.045 | 0.061 | 0.106 |
| NFL seed 2 | 0.041 | 0.064 | 0.106 |
| NFL seed 1, play action in / out of the pocket | 0.000 / 0.000 | 0.006 / 0.012 | 0.015 / 0.019 |
| NFL seed 1, boots' sack rate | 0.036 | 0.051 | 0.057 |
| NFL seed 1, play action's sack rate | 0.073 | 0.080 | 0.066 |
| NFL seed 2, play action's sack rate | 0.062 | 0.070 | 0.066 |
| NFL points a team game, seeds 1 and 2 | 28.57, 30.39 | 28.85, 30.41 | 22.51 |
| FBS seed 1, accepted | 0.070 | 0.085 | 0.036-0.072 (play text, 2022-25) |
| High school seed 1 (1,000 games), accepted | 0.057 | 0.070 | no count |

Every play-action line climbing before it helps was tried first: 0.236 flagged a team game on play action in the pocket (real 0.015) and the sack rate on play action from 0.073 to 0.099, so only the boot's line climbs first. A lineman in the scramble drill whose man ran past him after the passer turning to find work was tried too and moved nothing (dropbacks out of the pocket stayed at 0.000): in the drill the line is mostly still locked on its men. What is left (screens a third of real, no flag on dropbacks, RPOs 1.8 times real, FBS over its play text) is in `GAPS.md`, "Ineligible downfield short of real".

## The passer's eyes stay on the man he decided on (engine gaps item 15, 2026-12-09)

Engine gaps item 15 of 2026-12-08 (Cain agreed): "the passer throws to his second read more than his first". `match_check`'s `AFM_QBSTATS` count read the NFL test league's throws as read 1 28.0%, read 2 34.2%, read 3 7.3%; FTN's charting has the first read thrown 52.6% of the time.

**The cause.** Once the passer decided on a man (`commit`), the ball comes out a beat later: the wait to see it (0.25 s less 0.0025 a point of Anticipation over 50, more with a man he doesn't know) and the throwing motion (about 0.3 s). His reads kept running through that beat. The read moved on to the next man, so the throw went out with his eyes on his second read: the zone defenders' lean to his eyes, the strip's blind side and the count of why he threw all read that next man, and the look-off went on as if he were still holding the safety. The count's 28% was half of it: counted when he decided, 68% of his throws went to his first read.

**The fix.** A decision ends his reading (`game/scrimmage.rs`, `quarterback`, `Pass::eyes`). Until the ball is out or the throw is called off (a rusher in the way, the man down), his read stays where it was, he looks at no new man and doesn't check down, his eyes are on the man he is throwing to and the look-off ends. Nothing else changed: when he decides, what he sees and how long he takes are as before.

**The count, as FTN charts it.** `match_check`'s `AFM_QBSTATS` read-out now prints each throw (screens out) by why he chose the man, counted when he decided, and the man's place in the progression, then FTN's four classes: his first read, a later read, after his reads ran out in the pocket (the late open man, the checkdown, the forced ball) and the scramble drill. The quick game's pair (stick and the flat, read as one picture) counts as his first read, as FTN charts a high-low read. Real: FTN charting 2022-24 (nflverse `ftn_charting`, `read_thrown`, 59,196 throws): first read 53.0%, a later read 12.2%, checkdown 14.7%, designed 10.5%, scramble drill 9.7%; with the designed throws out, 59.2%, 13.6%, 16.4% and 10.9%. FTN marks no third read: its "2" is every read after the first.

2,000 test league games a level on seed 3, main 30c8afb against this lane:

| | NFL main | NFL now | FBS main | FBS now | real |
|---|---|---|---|---|---|
| first read | 0.681 | 0.678 | 0.723 | 0.721 | 0.592 |
| a later read | 0.190 | 0.193 | 0.139 | 0.141 | 0.136 |
| after his reads (checkdown) | 0.055 | 0.056 | 0.055 | 0.055 | 0.164 |
| scramble drill | 0.073 | 0.073 | 0.083 | 0.084 | 0.109 |
| points a team game | 29.31 | 28.80 | 28.95 | 28.52 | |
| completion % | 68.6 | 68.1 | 65.0 | 64.6 | NFL 64.5 |
| yards an attempt | 8.40 | 8.20 | 8.67 | 8.58 | NFL 7.05 |
| interceptions a team game | 0.750 | 0.796 | 0.645 | 0.686 | NFL 0.756, FBS 0.80 |

(Main's read shares are its throws counted when he decided, with this lane's count on main's play; main's own count printed the NFL's first and second reads at 0.339 and 0.367. High school moved by noise: points 21.53 to 21.51, completion 58.0% to 57.9%.) The defense now reads his eyes on the man he throws to, so throws come out into a defense leaning the right way: half a point a team game less, a fifth of a yard an attempt less and more picks, each toward real at both levels.

**What is left** (built in the checkdown lane, "Checkdowns in rhythm" below): counted right, the first read is thrown more than real, not less, and the checkdown a third as often (5.6% of throws, real 16.4%); backs draw 11.4% of the NFL's targets (real 18.1%). His checkdown waits for his internal clock (3.6 s less his level's Decisions) with nobody open, so a back open underneath while his first read is covered is passed over for the later reads. That is the checkdown's own mechanism, not the read order. Every size is Claude's, proposed, not confirmed; nothing here was sized, only the beat after the decision changed.

## Checkdowns in rhythm: the outlet underneath is part of the picture (the checkdown lane, 2026-12-10)

Agreed by Cain 2026-12-09, from engine gaps item 15 ("The passer's eyes stay on the man he decided on", above): passers checked down a third as often as real, and the fifth man, mostly a back, drew too few targets (realism audit item 8, "The best receiver's share of the ball").

**Real.** FTN's charting 2022-24 (`data/real-world/checkdowns.json`; 45,355 NFL targets with throwaways and designed throws such as screens left out): his first read 61.8% at 2.37 s, a later read 14.1% at 2.98 s, the checkdown 17.2% at 2.89 s and 0.7 air yards (caught 82%, 5.6 yards a target, 64% to backs), the scramble drill 7.0% at 4.81 s. The checkdown is no last resort: it comes in the same beat as a later read, 2.89 s against 2.98 s, and from the pocket it is 23% to 30% of the throws made from 2.5 s on. It falls by down (19.7, 18.1, 13.8 and 6.1%), rises with third-down distance (8.8% at 1-3 yards to 26.9% past 10), and is 8.7% of throws against man and 22.7% against zone.

**The count.** The read-order lane counted every throw "after his reads" (an open man late, the checkdown, the forced ball) as FTN's checkdown. Read throw by throw, part of those were his hot throws under the gun (FTN's first read: the man the protection leaves free is the play's first answer) and part were his later reads thrown late. Each throw is now classed where it went (`scrimmage::read_thrown`): the scramble drill when he threw on the move out of the pocket; the checkdown for the clock's checkdown, the forced ball, the new checkdown below and any throw to a back on his check-release; his first read for his first look or a throw under the gun; past his reads a man within 7 yards counts as the checkdown, any other as a later read. Counted so, main's NFL test league checked down on 4.7% of its throws at 3.36 s, not the 5.6% the old count gave.

**The cause.** His checkdown waited for his clock (`ck_at`: 3.6 s less his level's Decisions, and less for a checkdown man; about 3.3 s at the NFL) with nobody open. Before it the back underneath was never a choice: a covered first read sent him to the second read and the third, deeper and later, and the outlet came only once the play was long. Real passers read the outlet as part of the progression from the second look on.

**The fix** (`game/scrimmage.rs`, `quarterback`; sizes proposed, not confirmed). From his second look on (`CK_FROM`), in the pocket with his eyes up, when the read he is on isn't open, he looks at every man in his route underneath, within 7 yards past the line (`CK_REACH`), but the read he is on, and takes the best one open by the need he has for any read (his caution, less the longer he has stood since his set and the closer a rusher is), a full gunslinger wanting a yard more room and a full checkdown man a yard less (`CK_SLING`), a full holder 1.4 more and a quick passer less. Past his clock the old checkdown and the forced ball are as they were. Nothing reads the sticks: a rule that kept him off it short of the line to gain on third down turned the real rise with distance upside down and lifted the conversion rate away from real.

`match_check nfl 2000 3` with `AFM_QBSTATS=1` for each start (the checkdown's share of throws and its time):

| he can check down | checkdown | time | sacks a team game | targets to backs |
|---|---|---|---|---|
| on the clock only (main) | 4.7% | 3.36 s | 1.76 | 11.1% |
| from his first look | 32.0% | 2.38 s | 1.02 | 26.0% |
| from his second look (this lane) | 13.6% | 2.80 s | 1.40 | 16.0% |
| from his third look | 6.9% | 3.18 s | 1.66 | 12.3% |
| real | 17.2% | 2.89 s | 2.41 | 18.1% |

(A wait of a quarter or half of a look before the second look's checkdown gave 11.8% at 2.94 s and 10.7% at 3.01 s, sacks 1.48 and 1.55: every step trades checkdowns for sacks, so the start that lands on real's share and time was kept.)

The test leagues (2,000 games on seed 3), main 6faf8dd against this lane:

| | NFL main | NFL now | FBS main | FBS now | HS main | HS now | real |
|---|---|---|---|---|---|---|---|
| first read | 0.691 | 0.677 | 0.737 | 0.720 | 0.755 | 0.738 | 0.618 |
| a later read | 0.190 | 0.123 | 0.139 | 0.092 | 0.109 | 0.075 | 0.141 |
| checkdown | 0.047 | 0.136 | 0.041 | 0.117 | 0.042 | 0.104 | 0.172 |
| scramble drill | 0.071 | 0.064 | 0.082 | 0.071 | 0.094 | 0.082 | 0.070 |
| checkdown's time (s) | 3.36 | 2.80 | 3.49 | 3.03 | 3.47 | 3.29 | 2.89 |
| targets to backs | 0.111 | 0.160 | 0.104 | 0.143 | 0.115 | 0.149 | NFL 0.181, FBS 0.149 |
| points a team game | 29.50 | 28.50 | 28.78 | 28.84 | 23.04 | 22.88 | NFL 22.5, FBS 27.0, HS 25.9 |
| yards an attempt | 8.25 | 7.96 | 8.51 | 8.34 | 8.08 | 7.90 | NFL 7.05, FBS 7.29 |
| completion % | 66.9 | 68.3 | 63.3 | 64.2 | 61.1 | 61.4 | NFL 64.5, FBS 60.6 |
| sacks a team game | 1.76 | 1.40 | 1.89 | 1.60 | 1.93 | 1.66 | NFL 2.41, FBS 2.00, HS 1.08 |
| pressure rate | 0.192 | 0.167 | 0.219 | 0.198 | 0.287 | 0.270 | NFL 0.222 |
| third down conversions | 0.450 | 0.446 | 0.435 | 0.438 | 0.417 | 0.418 | NFL 0.398, FBS 0.403 |

World seed 321's NFL clubs (2,720 games on seed 1) and FBS programs (3,000 games on seed 1), the same games before and after:

| | NFL before | NFL after | FBS before | FBS after | real |
|---|---|---|---|---|---|
| first read | 0.719 | 0.706 | 0.784 | 0.771 | 0.618 |
| a later read | 0.160 | 0.117 | 0.109 | 0.076 | 0.141 |
| checkdown | 0.061 | 0.123 | 0.025 | 0.076 | 0.172 |
| scramble drill | 0.060 | 0.053 | 0.082 | 0.077 | 0.070 |
| targets to backs | 0.121 | 0.156 | 0.102 | 0.132 | NFL 0.181, FBS 0.149 |
| points a team game | 28.42 | 27.65 | 30.36 | 30.32 | NFL 22.5, FBS 27.0 |
| yards an attempt | 8.39 | 8.09 | 8.53 | 8.33 | NFL 7.05, FBS 7.29 |
| completion % | 67.8 | 68.3 | 63.2 | 63.7 | NFL 64.5, FBS 60.6 |
| sacks a team game | 2.20 | 1.92 | 1.97 | 1.76 | NFL 2.41, FBS 2.00 |
| interceptions a team game | 0.524 | 0.515 | 0.584 | 0.575 | NFL 0.756, FBS 0.80 |

On the world's seasons, every game with the same starters (`AFM_SEASONS`, `AFM_LINES_ONLY=1`; 8,160 NFL games and 12,000 FBS), the fifth man among a team's top five went from 9.6% of the targets to 11.3% at the NFL (real 11.9%) and from 9.1% to 10.1% at FBS (real 11.3%); backs from 12.6% of the targets to 16.2% at the NFL (real 18.7%) and from 10.3% to 13.4% at FBS (real 14.9%), the real shares from `receiver_shares.json`.

The engine test bands (`afm-tools --test match_engine`) hold: the NFL's 160 games on seed 3 at 28.9 points, 68.1% completions, CPOE -0.6, 7.81 yards an attempt and 1.40 sacks; FBS's on seed 5 at 28.0 points, 64.8%, CPOE 0.0 and 8.23.

`match_check`'s `AFM_QBSTATS` read-out now prints FTN's four classes beside real (share, time to throw, the aim's depth, catch rate, yards a target, picks and who caught it), the backs' targets by class, and the checkdown by down, by third-down distance, against man and zone, by rushers, and the reads by time in the pocket.

**What is left** (`GAPS.md`):

- **Sacks fall with it.** Plays that ran long because the outlet wasn't there end on it now: on the NFL test league throws from the pocket at 3.5 s or more went from 7.7% of throws to 3.8% (real 8.4%). Real plays last that long for reasons the engine keeps short: the first read thrown late (36% of real throws at 3.5-4.0 s are still the first read, 9% in the engine), everyone covered with the back in to block, and the scramble drill at 4.8 s (the engine's at 2.7 to 2.8 s). "NFL sacks are a fifth short of real" now reads two fifths short on the test league and still a fifth on the world's clubs.
- **The first read is thrown too often, more against zone than man.** Real first reads are 71.4% of throws against man and 55.5% against zone; the engine's 55.5% and 73.7%, so its checkdown comes against man (22.1%, real 8.7%) more than zone (9.4%, real 22.7%).
- **The checkdown doesn't read the down or the distance**: 12.9 to 14.3% on every down (real 19.7% on first falling to 6.1% on fourth), and 13.2 to 15.9% on third down at every distance (real 8.8% to 26.9%).
- **Before 2.5 s only his first read is thrown**: 92% to 99% of the throws (real 74% to 88%), since his first look runs until the route breaks.
- **The checkdown is caught 74% of the time** (real 82%) for 4.4 yards a target (5.6).

Every size is Claude's, proposed, not confirmed.

## Kickoff legs and short returns (the kickoff lane, 2026-12-09)

Two gaps (`GAPS.md`): high school kickoffs went too far (59.5 yards from the 40 with 44% touchbacks, MaxPreps' 2026 teams 43.4 and 21.7%, `hs_special_teams.json`), and at every level the returns of short kicks fell off far faster than real (FBS from the 3 to the 9 18.2 yards, real 22.3; from the 10 to the 24 10.5, real 14.4; under the NFL's 2022 book 9.6 and 6.7, real 22.2 and 14.8). So high school drives after a kickoff started at the 22, where real ones start about the 31 to 35. Four causes, each fixed where it starts; every size is proposed, not confirmed.

- **The leg didn't fall with the level** (`game/kicking.rs`, `kickoff_leg`, `LEG_SHORT`). A kickoff carried 55 + 0.23 a point of Kick Power, a line sized on the NFL's touchbacks, so the typical high school kicker (Kick Power 38) carried 64 yards to FBS's 69. Now a weak leg also loses 35 / (1 + e^((Kick Power - 37.6) / 3)) yards: nothing at FBS and the NFL, 16 yards for the typical high school kicker (47 yards), and a man who never kicks levels off at 20. The staff's call reads the same leg (`kick_call`).
- **Every kick hung as long as a big leg's** (`kick_hang`, `LAUNCH`). The hang was 3.4 s less 0.014 a point of Kick Power under 60, so a 47-yard high school kick hung 2.95 s and the coverage was down the field. Now it hangs as a ball does: √(2 · carry · tan θ / g), the launch θ by his Kickoff Technique, sized to give the typical NFL kicker 3.85 s and FBS's 3.40 as before; high school's comes down in 2.55.
- **The NFL's 2018-23 coverage had the old running start** (`running_start`, `cover_run`). From 2018 the NFL's cover men line up a yard behind the ball; college and high school allow five. The engine ran every cover man at 0.9 of his top speed from the kick, 3 to 5 yards farther through a hang than a standing start gives. Now a standing start builds on his sprint (`GamePlayer::sprint_tau`); the returner's fair catch call reads the same run.
- **A short kick's return had nobody in front of it** (`run_return`, `WALL_FRONT`, `KR_CATCH_PACE`). The return wall set at fixed depths in front of the catch (the front line 23 to 29 yards), so on a kick to the 15 the front line stood behind a coverage already past it, and the returner fielded every kick standing. Now each man sets where he meets the coverage, 2 yards in front of the first cover man, and the returner, lined up at his goal line, fields a kick in front of it on the move at the pace he builds over the yards he comes up (0.7 of his top speed at most; not a squib, not under the NFL's kickoff since 2024).
- **High school's book** (`kickoff`): under the NFHS's rules a kick that breaks the plane of the goal line is a touchback at once (MHSAA's officials; Texas plays the NCAA's book); it used to be the returner's call.
- **College's book** (`run_return`): the NCAA's statisticians measure a return of a kickoff that went over the goal line from the goal line (Football Statisticians' Manual, returns, article 2), and FBS 2025's real returns are written that way; the book counted from the catch, so the engine's returns from the end zone read 1.6 yards long. High school keeps the same book, the NFL the catch.

| `match_check`, 2,000 games | main f2213c2 | lane | real |
|---|---|---|---|
| FBS: touchbacks | 0.563 | 0.545 | 0.569 |
| FBS: return from the end zone to the 2, 3 to 9, 10 to 24 | 26.2 (24.6 from the goal line), 18.2, 10.5 | 24.8, 20.0, 14.0 | 23.8, 22.3, 14.4 |
| FBS: kickoffs fair caught | 0.073 | 0.079 | 0.128 |
| NFL 2022: return from the end zone to the 2, 3 to 9, 10 to 24 | 19.6, 9.6, 6.7 | 27.1, 20.2, 15.9 | 25.1, 22.2, 14.8 |
| NFL 2022: touchbacks | 0.619 | 0.608 | 0.617 |
| NFL 2023: return average, fair caught | 15.9, 0.023 | 23.7, 0.009 | no count, 0.034 |
| high school: kickoff yards, touchbacks | 59.5, 0.442 | 48.1, 0.235 | 43.4, 0.217 |
| high school: kickoff return yards | 19.7 | 13.8 | 16.8 |
| high school: drives after a kickoff start at the | 22.1 | 27.3 | about 31 to 35 |
| FCS (1,000 games): touchbacks | 0.491 | 0.411 | no count |

Points a team game: FBS 28.12 to 28.31, the NFL in 2022 26.31 to 27.01 and in 2023 26.42 to 27.02, high school 22.73 to 23.45, FCS 28.67 to 28.32 (1,000 games); the NFL today 29.05 to 29.09 (its kickoff starts nobody before the ball lands, so only the hang's clock moved).

Left (`GAPS.md`): high school returns are still 3 yards short and its drives after a kickoff 4 to 8 yards short, most of it the breakaway (kickoff return touchdowns 0.002 a team game against MaxPreps' 0.042, "Return breakaways still short"); the returner's fair catch call was sized on the old coverage, so under the NFL's 2023 book he now fair-catches a quarter as often as real (0.009 against 0.034) and at FBS 0.079 against 0.128; under the NFL's kickoff since 2024 the returns already run over real (28.7 against 25.9), so the returner's run-up isn't given there.

## How separation is made at the catch point: the defender's drive to the ball and the receiver's fight for it (engine gaps item 14, 2026-12-09)

Engine gaps item 14 of 2026-12-08 (Cain's yes to "one lane for how separation is made"): wide receivers were contested (under a yard of separation at the catch) on 13% of their targets against FTN's 17%, tight ends on 10% (13.7%) and backs on 3% to 4% (5.4%); throws behind the line were broken up 5.3 times a 100 (real 7.4). Every size below is Claude's, proposed, not confirmed.

What was wrong, traced on the NFL test league (1,000 games on seed 11, every target's spots at the release and at the catch):

- **The defender eased onto the catch point.** Once he read the throw, every defender within 25 yards went to the spot the ball would come down with `Sim::go_to`, the move for a spot a man means to stop on: full speed, then from about 4 yards out (his top speed over 2.2) slowing by the gap, so he closed the last yards ever more slowly and never got there. The passer's window (`window`) has the same man reacting and then running at full speed all the way. So the window and the field disagreed by 1.4 yards on the average throw: the man the passer read as arriving at the ball came in a yard or more short, and a contested ball became an open one.
- **A pick read nothing of the receiver.** A defender closer to the ball than the receiver picked it by the square of how close it came to him (`FRONT_PICK`), with the receiver at his hip or 3 yards away. The engine picked 7.3% of the balls under a yard of separation and 1.4% of the rest; real contested balls are picked 2.1% of the time and the rest 2.4% (FTN charting joined to nflverse, NFL 2022-24, 51,424 targets). With the defenders arriving on time, the contested picks became 8.2% and the league's picks 3.2% of targets.

What changed (`game/scrimmage.rs`):

- **The break on the ball is a drive to get there with it** (`defend`, `BREAK_EASE`): at full speed while he can't make it in time, and never slower than the speed that lands him on the spot as the ball arrives; with time to spare he steps onto it with the same ease as before. The receiver already timed his arrival the same way.
- **The receiver fights for a ball a defender is in front of** (`catch_point`, `PICK_FIGHT`): the pick keeps the share of its old chance that the defender's distance from the receiver is of 1.5 yards, none with the receiver on him and all of it from 1.5 yards out; what isn't picked goes on to the breakup and the catch as before.

What it does (match_check, main 30c8afb, then after; real NFL in brackets):

| | NFL seed 11 | NFL seed 2 | NFL seed 1 | FBS seed 1 | high school seed 1 |
|---|---|---|---|---|---|
| wide receivers contested, % of targets (17.0) | 13.4 > 17.2 | 12.1 > 15.7 | 13.2 > 17.2 | 13.0 > 16.1 | 13.4 > 16.3 |
| tight ends contested (13.7) | 10.3 > 16.8 | 10.2 > 17.0 | 11.0 > 17.5 | 11.2 > 17.2 | 11.0 > 15.7 |
| backs contested (5.4) | 3.5 > 6.9 | 3.1 > 5.2 | 4.0 > 7.4 | 4.6 > 6.2 | 4.4 > 5.6 |
| picks, % of targets (2.3) | 2.52 > 2.34 | 2.21 > 2.05 | 2.45 > 2.29 | 2.03 > 2.01 | 1.69 > 1.75 |
| throws behind the line broken up a 100 (7.38) | 5.26 > 6.38 | 4.34 > 4.75 | 5.24 > 6.57 | 3.70 > 4.14 | 2.42 > 2.95 |
| throws of 0-9 yards broken up a 100 (8.21) | 9.01 > 10.43 | 8.29 > 9.60 | 9.24 > 10.78 | 6.92 > 8.08 | 5.78 > 6.68 |
| the back seven's breakups a 100 targets (8.2) | 8.14 > 9.72 | 7.18 > 8.45 | 8.36 > 9.88 | 6.43 > 7.40 | 4.84 > 5.79 |
| completion % | 68.2 > 67.0 | 70.2 > 69.1 | 68.8 > 67.4 | 65.2 > 64.4 | 61.6 > 60.8 |
| an inch of a wide receiver's height, contested catch rate, points (+0.72) | +0.51 > +0.86 | +0.68 > +0.31 | +0.23 > +0.59 | +0.45 > +0.88 | +0.30 > +0.24 |
| points a team game | 28.00 > 27.68 | 30.39 > 30.49 | 28.57 > 28.69 | 28.00 > 28.10 | 22.82 > 22.61 |

Why: the man the passer reads as arriving now arrives, so the tight windows he already threw into are tight at the catch. Wide receivers come to FTN's contested share at every level, and backs near it; tight ends go past it (16% to 17.5%, real 13.7%), since they work the short middle, where the linebackers' drives are shortest. The defender at the ball breaks up more of the short throws, so throws behind the line come toward real (still short of it), but 0-9 and 10-19 yard throws go past it (0-9 about 10.5 a 100, real 8.2), and the back seven's breakups run 1.0 to 1.5 a 100 over real at the NFL (FBS and high school come toward it). Picks fall a little at every level but high school: the receiver now wins back the balls a defender in front of him used to pick clean, and those were most of the engine's picks (72% of them were the defender in front); on seed 11 a contested ball is picked 4.4% of the time (main 7.3%, real 2.1%) and the rest 1.7% (main 1.4%, real 2.4%). Height's slope on contested catches is noisy over single seeds (+0.31 to +0.88), about real on average. Points barely move: the passer's throws are where they were, and only what happens at the ball changed. On the red zone read-out (`AFM_GAPS=1`, seed 1) every band's throws under a yard of separation rose 3.5 to 10 points (inside the 5 16.4% to 26.3%, real 22.7%; outside the 20 13.8% to 17.7%, real 13.4%); that count holds picks at no separation, so about 2.3 points of each are picks.

The scheme-fit check (`fit_check`, NFL seed 161, 2,400 games an arm, main then after) on the outside receivers:

- **Route Running +15** draws 2.0 to 2.2 fewer points of his targets contested in three of the four arms (main -0.4 to -1.4) and adds +0.27 to +0.75 points a game (main +0.11 to +0.18), since his man is no longer contested by a defender who never arrives; his separation against zone still moves -0.08 to +0.01 yards (main -0.17 to -0.04), inside the noise (below).
- **Height** (a 6'4" X): +0.9 points of his targets contested (main +0.7), and his contested catch rate +0.7 (main +1.5), both inside the noise for the catch rate.
- **Speed +15** sends 2.03 and 3.63 more deep targets a season (main 1.65 and 2.75); on the league the forty's slope of deep targets moves from -1.27, -1.15 and -0.10 to -1.46, -1.32 and -0.53 points a 0.1 s on the NFL's three seeds (real -2.85).

Tried and dropped: the defender stopping half a yard (0.4 and 0.7) short of the catch point on his own side, so he never stands on the ball (more picks: 3.7% and 3.5% of targets, since an early man then stood closer to the receiver's path), and the pick reading the receiver's reach to the ball rather than his distance from the defender (0.6 and 0.9 of the pick at the receiver's hands: picks 2.87% and 2.70%, the contested picks still 3 times real). For route running against zone, a zone defender turned by a route anywhere in his area (the area his drop reads) rather than within 6 yards (`TURN_NEAR`): an outside receiver's separation against zone moved -0.02 to +0.09 yards, inside the noise, so it isn't in (`GAPS.md`).

Still off (`GAPS.md`): receivers are open by about a yard too much at the catch on average (wide receivers 4.1 to 4.4 yards, Next Gen Stats 2.90; tight ends 3.8, 3.37), almost all of it on short throws, where the zone defender is about 8 yards from the catch point at the release, which the drive can't close in a second's flight; tight ends and backs now contested past FTN's share; short breakups over real and long ones under; picks on contested balls twice real and on the rest under it (4.4% and 1.7% of each on seed 11, main 7.3% and 1.4%, real 2.1% and 2.4%), and contested balls broken up a little more than real and caught less (36.7% and 40.9%, real 31.8% and 47.9%, the engine's count with picks and balls off target); an outside receiver's route running buys no separation against zone; height in the contested catch is noisy; fast receivers' deep targets.

## Fouls on kick plays (engine gaps item 21, 2026-12-08)

The target: `GAPS.md`, "Fouls on a kick play aren't drawn live" and "No fouls on punts that are not returned", engine gaps item 21 of the 2026-12-08 list (agreed under Cain's rule of that day: ask only what logic and real life don't settle). Built over main 6ab127b. Every size is proposed, not confirmed.

The cause: a kick's protection and rush were a formula (`kicking::place_block`, `punt_block`) with no rep a protector could lose and grab, no rusher who could still reach the kicker after the ball was away, a jump at a kick's snap only ever a dead neutral zone infraction, and the jammers' battle with the gunners played only inside a punt return (`run_return`), so a punt fair caught, downed or out of bounds drew nothing. The same formula had let blocked punts drift to 1.29% of NFL punts on main since lane EG3 sized them at 0.51% (real 0.48%).

What's built (`game/kicking.rs`, `game/flow.rs`, `game/fouls.rs`; how it works in `docs/reference/how-it-works/match-engine.md`, Penalties, "During a kick"):

- **The punt rush rep by rep** (`punt_block`, `PUNT_BEAT`, `PUNT_CLEAN`, `RIDE`). A rusher who beats the man in front of him is grabbed at that man's scrimmage grab chance (`kick_grab`, `sim::grab_chance`), a hold called at the scrimmage eye; one let go is clean through or ridden wide of the punter and late. The shield picks up the clean men as before, and a man still free blocks the punt if he gets there first.
- **The kicker** (`kicker_contact`, `KICKER_WINDOW`, `PUNT_HIT`, `PLACE_HIT`, `ROUGH_SHARE`). With the ball away a man who missed it or came late may still reach the punter, or the place kicker and his holder: the sooner he comes, the likelier the hit and the harder (roughing, else running into him), read on his want of discipline and the crew's personal-foul eye.
- **The snapper** (`snapper_hit`, `SNAP_HIT`, `fouls::snapper_guard`). The man over him fires into him as the ball goes, twice as often on an all-out rush; the NFL guards the snapper only on place kicks, college and the NFHS on every kick.
- **The gunners' release on every punt** (`JAM_BEAT`, `JAM_GRAB`, `JAM_SLOW`). Each jammer beaten off the line may hold his gunner, a hold called at the scrimmage eye, and a held gunner comes 1.5 yards late to the ball, so the coverage gap grows by it (its base 5.2 to 5.11 keeps the fair catches). The return's own blocks keep only the rest of a punt return's holds (`RET_GRAB_PUNT` 5.4 to 0.6).
- **Offside at a kick's snap** (`kick_snap_foul`, `SnapFlag`, `KICK_JUMP_*`). Every jump at a kick's snap is drawn there: three in ten in the neutral zone before the snap, a dead ball, the rest offside at the snap, a live-ball foul of the kick; under NFHS rules all of it is encroachment.
- **The call on every book** (`kick_flags`, `punt_flags`, `kick_replay`, `try_flags`, `fouls::post_kick_spot`, `fouls::try_carry`). Each team takes the better of the play and the flag by expected points. A foul taken is marked from the previous spot and the down played again (a first down for roughing, or when the yards reach the line to gain); fouls by both teams offset; a half's last snap gets its untimed down where the book gives one. The return team's hold on a gunner is a post-scrimmage kick foul, from where the kick ended, the return team keeping the ball. The punt team's hold gives the return team the result, the replay or the yards added on, and clean hands when it fouls on its own return. A try that scored keeps its point and the foul carries to the kickoff where the book allows (the NFL and the NFHS any foul, the NCAA a personal foul or unsportsmanlike conduct); one that missed is kicked again, closer.
- **The read-out.** `AFM_GAPS=1 match_check` prints each kick's fouls during the kick against real NFL 2021-25, flagged a kick snap, and the return team's holds on punts not returned and returned; the foul-by-kind rows read scrimmage plays only, as nflverse's count does (kick fouls had been counted in them since bug 403). `tests::rule_books` holds the yards, the books and the share.

The NFL test league, a kick snap (8,000 games on seed 1; real NFL 2021-25 from nflverse, flagged, the return team's holds 2025):

| NFL | main | built | real |
|---|---|---|---|
| punts: the punt team's holds | 0 | 0.0061 | 0.0059 |
| punts: the return team's holds, not returned / returned | 0 / about 0.06 | 0.032 / 0.063 | 0.033 / 0.062 |
| punts: running into / roughing the kicker | 0 / 0 | 0.0049 / 0.0021 | 0.0048 / 0.0024 |
| punts: offside at the snap | 0 | 0.0034 | 0.0033 |
| punts blocked | 0.0129 | 0.0048 | 0.0048 |
| fair catches a punt | 0.277 | 0.276 | 0.275 |
| field goals: running into and roughing the kicker | 0 | 0.0013 | 0.0009 |
| field goals: roughing the snapper | 0 | 0.0039 | 0.0041 |
| field goals: offside at the snap / jumps before it | 0 / 0.0022 | 0.0097 / 0.0048 | 0.0109 / 0.0032 |
| tries: running into and roughing the kicker | 0 | 0.0003 | 0.0007 |
| tries: roughing the snapper | 0 | 0.0035 | 0.0036 |
| tries: offside at the snap / jumps before it | 0 / 0.0023 | 0.0056 / 0.0026 | 0.0055 / 0.0028 |

The jumps before a place kick's snap are counted again with each place kick told by the play that came next (lane EG5's 0.0026 and 0.0015 don't reproduce). Accepted fouls on kicks go from 0.591 to 0.691 a team game (2,000 games; real 2025 0.86), on punts from 0.144 to 0.225 (real 0.368 at 3.61 punts a team game against the engine's 2.94). The league's totals hold within the games' own spread, main against built on seeds 1 to 3 (2,000 NFL games each): points 26.47 / 27.81 / 27.11 to 26.68 / 27.86 / 27.03, accepted fouls on scrimmage plays 4.79 / 4.72 / 4.74 to 4.85 / 4.75 / 4.79 (real 5.24). FBS (2,000 games on seed 1): points 25.60 to 25.59, blocked punts 1.89% to 0.67% (real FBS against FBS 2023-24 about 0.8%, cfbfastR's blocked flag), running into and roughing the kicker 0.0038 and 0.0020 a punt (real FBS, from the play text, 0.0025 and 0.0021). High school (1,000 games): points 20.67 to 20.94, blocked punts 3.18% to 0.94% (no real count found), every jump a dead ball.

Measured again with the kickoff fair catch lane (item 19) and the muffed punt lane (item 20) merged in, every kick foul above stays where it was on 8,000 NFL games (the punt team's holds 0.0061, the return team's 0.033 not returned and 0.063 returned, running into and roughing the punter 0.0049 and 0.0022, offside 0.0034, blocked punts 0.0048; roughing the snapper 0.0038 a field goal and 0.0037 a try).

A kick a flag wiped out is a no-play in the book (`stats::kick_no_play`): its distance, return and tackles are not kept, as the play-by-play keeps none for a no-play, but the film of the kick as it was played stays with it (its return, or the loose ball off a block), starting where the ball came down or came loose, not at a snap. The frames test and the film room read those frames as a kick's (`stats::kick_call` for a reader that has only the call), and the film room draws a wiped-out punt's return as a punt from the record's own line, where every fielded punt's catch plus its distance is (`kicking::punt`'s `from`; `tests::views` holds it with the returner's spot at the start of the film). Since muffed punts became live balls (engine gaps item 20), a muffed punt's frames start with the ball loose a tick after the catch: the film room draws every fielded punt from that line to where its frames start, and reads a kick's frames as the side listed first in them, the engine's side 0 (the return team on a return, the kicking team on a blocked kick), not as the side of the man with the ball, which a loose ball doesn't have and which had drawn a muffed punt the wrong way round.

The changed games tipped two thin rows of `tests::tape_cues`: the high school edge's bend on his rushes (shown on 47% of the snaps it changed) and the FBS edge's anchor, which the muffed punt lane's record fixes (`PlayRecord::doubled`, on main with the goal-line runs lane). The tape showed an edge's bend only on a speed move, but the engine reads it on every rush where he keeps contain, in his get-off and in his reach at the passer (`Sim::engage`'s `EDGE_GETOFF_BEND`, `sack_check`'s `bend_reach`). The record now keeps who rushed keeping contain at the snap (`PlayRecord::contain`, never written) and the tape shows the bend there: shown on 98% to 100% of the snaps it changes at every level, no mismatch at any level. With the re-injury and timeouts lanes on main a third row tipped, the high school linebacker's press in a return block (shown on 20% of his snaps, read on none): the tape took any return man near a gunner when the ball came down for a jammer, but the engine reads the press of the two jammers on the gunners only, on every punt. The tape now takes the gunners and the jammers from the record's own order on a punt (`kick_on[1..=2]`, `ret_on[1..=2]`). Merged with the goal-line runs lane, a fourth row tipped, the high school punter's chase (his acceleration and agility changed 20% of his snaps, his pursuit and play recognition 21%, shown on none): every returned punt starts him 30 to 38 yards down the middle as the last man, chasing the returner like any cover man (`kicking::run_return`), but the tape showed only his punt. It now shows his chase on every returned punt, and his tackling when he tried a tackle or broke down.

Still off (`GAPS.md`): the punt team's coverage fouls (fair catch and kick catch interference, a man out of bounds, ineligible downfield, illegal touch, its formation; about 0.018 a punt real); leverage and leaping on place kicks; running into the kicker taken 93% of the time (real 50%); false starts before place kicks split evenly between field goals and tries.

## Pass interference after the drive to the ball, and where NFL passing runs hot (realism audit item 16, 2026-12-09)

The audit's item 16: NFL passing and scoring run over real. How it was measured: `match_check` with `AFM_GAPS=1` at the NFL (2,000 games, seeds 1 and 2), FBS and high school (2,000 games, seed 1), main ab2c1eb against the lane; a scratch read-out (not committed) that split dropbacks by down, distance and how they ended, against nflverse's 2022-24 play by play read the same way; and scratch switches (not committed) for the defender's drive to the ball, the passer's bar for an open man and the man and zone defenders' lag.

What was wrong:

- **Pass interference read his body, not his eyes.** A trailing defender drew the high chance (0.8) when his body did not point at the ball at the catch. Since engine gaps item 14 a defender drives at the catch point to arrive with the ball, and a trailing man's run is turned by the receiver's body, so it counted as back to the ball: NFL defensive interference went from 0.73 accepted a team game (the old ease-in, same games) to 1.37 (real 0.50), FBS 1.11. The chance's depth size was fitted (lane EG5) when defenders arrived a yard short.

What changed (`game/scrimmage.rs`, `pi_contact`, `PI_DEPTH`; sizes proposed, not confirmed):

- **Found the ball or not.** The trailing man's high chance now reads whether he has found the ball (`ball_in_eyes`, the read the catch point already uses: his eyes back to the passer, or turned and found it over his shoulder), as real officials call a man playing through the receiver rather than the ball.
- **The depth size again.** 0.05 + air / 32 (was 0.35 + air / 22), so the NFL test league's flags a target sit within a quarter of real's in every air-yard band (1-5 yards 0.006, real 0.008; 6-10 0.016, 0.017; 11-15 0.028, 0.028; 16-20 0.031, 0.027; 21-30 0.040, 0.038; 31+ 0.039, 0.043; nflverse 2021-25, accepted).

The league (main > the lane; real NFL 2021-25):

| | NFL seed 1 | NFL seed 2 | FBS seed 1 | high school seed 1 | real NFL |
|---|---|---|---|---|---|
| points a team game | 28.52 > 27.98 | 29.74 > 29.09 | 27.72 > 27.09 | 23.22 > 23.04 | 22.51 (FBS 26.97) |
| defensive interference accepted a team game | 1.37 > 0.59 | 1.31 > 0.60 | 1.11 > 0.51 | 0.58 > 0.24 | 0.497 |
| completion % | 67.1 > 66.7 | 68.5 > 68.3 | 64.2 > 63.7 | 60.5 > 60.3 | 64.5 |
| yards an attempt | 7.93 > 7.93 | 8.27 > 8.29 | 8.27 > 8.23 | 7.72 > 7.71 | 7.05 |
| third downs converted | 45.0 > 45.2 | 46.9 > 46.4 | 44.1 > 43.7 | 42.8 > 42.5 | 39.8 |
| EPA a dropback | 0.220 > 0.197 | 0.282 > 0.261 | 0.226 > 0.205 | 0.106 > 0.092 | 0.029 |

Why: a flag the defense no longer gives away is a down the offense has to earn, so points fall 0.5 to 0.7 at the NFL and FBS comes to real. FBS interference by both sides is now about 0.66 a team game against about 0.67 in cfbfastR's play text. High school has no real count; it follows the same size.

Where the rest of the NFL's extra points come from (traced, not built):

- **A thrown ball is caught at the real rate.** Taking throwaways out, the test league completes about 67.8% of its targets against real's about 67.5%, and each route's catch rate and yards a target sit near FTN's.
- **Every dropback gains more.** By down and distance (seed 1 against nflverse 2022-24) a dropback gains 1.2 to 1.9 yards more than real in every bucket: third and 6-9 is converted 44.7% (real 37.2%), third and 10+ 27.4% (20.3%), second and 6-9 44.1% (34.8%). Third downs are reached about as long as real ones (the distance mix is close), so it is the plays, not the field.
- **Third down is where it shows most.** 61% of third-down dropbacks are completions (real 50%), 4.3% sacks (9.6%) and 2.4% scrambles (6.0%): 7% end without a throw where real ones end so 16% of the time. On first and second down it is 7% against 10%. This is the "missing sacks sit in nickel and dime" entry in `GAPS.md` seen from the offense's side.
- **No single lever moves it.** With the passer wanting 0.6 yards more room on every read, points fell 0.7 and his first read came down from 65% to 60% (FTN 59%), but third downs and completions did not move; a man defender's lag 0.1 s shorter took 0.3 off, a zone defender's 0.15 s shorter 0.5. Each moved the shares a little and none moved the third downs.
- **Zone defenders never play the sticks.** The underneath zones sit at fixed depths (the hook 10 yards, the curl-flat 9, the flat 4; `assign_defense`) whatever the down and distance, where real underneath defenders sink to the sticks on third and long and rally to tackle short of them. Nothing in the coverage reads the line to gain except a linebacker's run fit (`lb_fill`). A new mechanic, its own lane (`GAPS.md`).
- **The passer checks down a third as often as real** (`GAPS.md`): backs draw 11.4% of targets (real 18.1%) and 11.6% of targets are behind the line (17.6%), so targets run deeper than real (10.1 air yards an attempt, real 8.9, on the book's count).

These numbers were read on the check tools' old league schedule (each team met the same two opponents; engine gaps item 25 found it and moved them to one round robin the same day). The lane's own change is a like-for-like A/B on the same games, so its size holds; the levels against real move a little on the new schedule.

Merged over engine gaps item 23 (zone defenders' hand fight, 2026-12-10), the hand fight rolls its chance only on a dropback with the ball still in the passer's hands (`scrimmage::hand_fight`), the only place a flag can come from. Before, it rolled on runs and after the throw too and threw the roll away, so a receiver's route on a run changed the play through the random stream alone; flag rates are the same, games move only by the stream. The tape shows a blocker's route running where a man defender had him at the snap (`PlayRecord::manned`, filmed plays only), not on every man call.

## Air yards are where the target stood (engine gaps item 26, 2026-12-09)

The blind test and the coach review saw 1.4% of NFL test-league throws with more air yards than the field holds. Two causes, both traced on 2,000 NFL games (seed 1):

- **The book read the ball, not the man.** `PlayRecord::air_yards` was where the ball came down (the aim plus the throw's miss), where nflverse and the scorers chart where the targeted man stood when the ball got there, caught or not. A deep ball that sailed out the back of the end zone counted past the field while its man was inside it.
- **The receiver ran out the back himself.** On main a man near the end line carried on past it, so 1.9% of throws found their man out the back of the end zone. That is the goal-line passing lane's root cause (engine gaps item 13, PR 912: routes fit inside the end line and a receiver stops on it).

What changed (`game/scrimmage.rs`, where the ball comes down; `game/stats.rs`, `PlayRecord`):
- Air yards are yards past the line to where the targeted man stood as the ball came down, and its side of the field (`throw_y`) is his too. Yards after the catch run from his spot, so the two add up to the gain.
- The ball's own landing spot is kept beside them (`ball_air`). Whether a pass crossed the line, for the fouls, reads the ball's, so pass interference and ineligible downfield are judged as before.
- A ball thrown away or batted at the line has no man at it, so its air yards are the ball's (a batted ball's where it was going).
- The coaches' memory of deep throws (15+ air yards) and the replay's spots read the target's now, so games change a little: on the same 2,000 NFL games 28.52 to 28.32 points a team game, completion 67.1% to 67.0%, picks 0.757 both (one standard error is about 0.2 points).
- The expected-completion model behind CPOE (`XCOMP`) and the after-the-catch model behind YACOE (`XYAC`) are refitted on the new count (`xcomp_fit 600`, `xyards_fit 600`): the old weights read CPOE -0.9 to +0.7 and missed 40+ yard throws by 8 to 13 points; YAC 0.14 a catch short at high school to 0.06 over at FBS.

Throws with more air yards than the field holds (`match_check`'s new rows, 2,000 games, seed 1; real none):

| | the ball's spot | the target's spot |
|---|---|---|
| NFL, this lane over main | 1.8% | 1.9% |
| NFL, with the goal-line lane (PR 912) too | 1.6% | 0.4% |
| FBS, this lane over main | 1.7% | 1.4% |
| High school, this lane over main | 1.5% | 1.0% |

So the book's count needs both lanes. What is left with both (0.4%) are men a yard or less over the end line on digs, slants and corners near the goal, all incomplete (`GAPS.md`).

NFL completion by 10 yards of air, the target's spot and the ball's, with the goal-line lane (real nflverse with FTN 2022-24): 0-9 71.8% and 71.4% (74.2%), 10-19 53.6% and 53.4% (58.1%), 20-29 42.8% and 46.4% (41.0%), 30+ 32.1% and 30.2% (30.4%). On the ball's count an overthrow meant for 15 yards sat with the 20+ throws, so 20-29 yard throws looked 3.6 points easier than they are.

## The best receiver's share of the ball (realism audit item 8, 2026-12-09)

The audit's world gave 17 thousand-yard FBS receivers a year (real 28 to 33), and the best regular receivers 10% to 13% short at the top. Two causes, both in the feed of the best receiver (`game/scrimmage.rs`, `feed_chance`, `receiving_read`), the only place a better receiver earns more of the ball: with the feed off, the world's FBS receivers ranked by how good a receiver each is draw the same targets a route (0.206, 0.210, 0.203, 0.196, 0.188, best to fifth).

1. **Its size was never measured on real targets by rank.** New real counts (`data/real-world/receiver_shares.json`, cfbfastR and nflverse 2022-24): among a team's five most targeted men, real FBS teams give 32.5 / 23.8 / 18.3 / 14.1 / 11.3% of the targets and NFL clubs 32.2 / 23.6 / 17.8 / 14.5 / 11.9%. On the world's own FBS teams (12,000 games) the engine gave 30.0 / 24.4 / 20.1 / 15.9 / 9.6, and on its NFL clubs (8,160 games) 30.4 / 24.5 / 19.6 / 15.6 / 9.8: the top man short, the middle men over. `FEED_BASE`, `FEED_PER_POINT` and `FEED_MAX` go from 0.1, 0.02 and 0.55 to 0.25, 0.03 and 0.75, sized on four arms at both levels (proposed, not confirmed).
2. **It read each man against the test league's typical starter.** The world's FBS tight ends stand 2.5 points of Route Running and 3.2 of Release over the test league's typical tight end, while its receivers sit at the typical receiver, so a tight end looked like the best receiver too often, and a bigger feed fed him past real: at the new sizes on the old read a tight end was the most targeted man on 33% of the world's FBS teams (main 30%, real 7%) and 18% of its NFL clubs (main 12%, real 12.5%). The feed now reads each receiver, tight end and back against his own league's typical starter at his spot, as the calls do since "The calls read each league's own men" (`feed_refs`: the mean of the league's first three receivers, its first tight end and its back from `roster_fit::LeagueMen`, on `Tactics::feed_ref`). A team with no league table (the test leagues, tools) and any other position read the level's typical starter as before.

Measured on the world seed 321's FBS teams and NFL clubs, every game with the same starters (`match_check` with `AFM_AB_WORLD`, `AFM_SEASONS`, `AFM_LINES_ONLY=1`; the fair read is the share among the top five, since the same starters every game lift the top men's share of the whole team):

| | FBS before | FBS after | FBS real | NFL before | NFL after | NFL real |
|---|---|---|---|---|---|---|
| targets among the top five | 30.0 / 24.4 / 20.1 / 15.9 / 9.6 | 32.3 / 24.8 / 19.2 / 14.8 / 8.9 | 32.5 / 23.8 / 18.3 / 14.1 / 11.3 | 30.4 / 24.5 / 19.6 / 15.6 / 9.8 | 32.3 / 24.7 / 19.0 / 14.6 / 9.4 | 32.2 / 23.6 / 17.8 / 14.5 / 11.9 |
| receiving yards among the top five | 32.6 / 25.2 / 19.8 / 14.2 / 8.1 | 35.5 / 25.2 / 18.7 / 13.0 / 7.5 | 35.0 / 24.5 / 17.6 / 13.0 / 10.0 | 33.5 / 25.0 / 19.2 / 14.5 / 7.8 | 35.7 / 25.2 / 18.5 / 13.5 / 7.1 | 34.7 / 23.6 / 17.7 / 13.5 / 10.5 |
| most targeted man a tight end | 30% | 28% | 7% | 12% | 11% | 12.5% |
| points a team game | 28.45 | 28.65 | | 26.89 | 26.96 | |

Measured over main ab2c1eb; over 6b0fd59 (engine gaps item 13, goal-line passing) every share above is the same within 0.2 points. On the test leagues (800 games, seed 7, no league table) points go 28.06 to 28.12 at the NFL, 27.68 to 28.42 at FBS and 24.04 to 23.76 in high school; completions and picks within noise. `match_check`'s season lines (`AFM_SEASONS`) now print each rank's share of targets and receiving yards, of the whole team and of its top five, the top man's share at the 10th, 50th and 90th percentiles, receivers, tight ends and backs, and the group of the most targeted man, each beside real at FBS and the NFL, then the men by how good a receiver each is (`receiving_ability`, every rating about the level's typical receiver) with their share of the targets and targets a route.

What is left (in `GAPS.md`): the world's own season counts (thousand-yard receivers, the 90th and 99th percentiles) need a world run; FBS tight ends draw 22% of the targets (real 15.7%) and are the most targeted man on 28% of teams, from the concepts and personnel that read them, not the feed; the fifth man (mostly a back) draws short, with the checkdown (since "Checkdowns in rhythm" below, 10.1% at FBS and 11.3% at the NFL).

## The fastest receiver on the deep route (separation leftovers, 2026-12-11)

The ask (agreed 2026-12-09 with engine gaps item 14's leftovers, traced 2026-12-10 in `GAPS.md`): fast receivers drew too few deep targets. In the real NFL a 0.1 s slower forty takes 2.85 points off the share of a wide receiver's targets that go 20 yards or more downfield (95% band 1.86 to 3.85; nflverse 2018-25 with combine forties, 596 receiver seasons of 40 or more targets; `data/real-world/ab_real.json`, `wr_forty__deep_tgt_share`). The NFL test league read 1.86.

The cause: a concept hands out its routes by spot (X, Z, slot), and the depth chart fills the spots in order. So the deep route went to whoever stood there. A receiver's speed reached the deep ball only through the caller's lean to deep concepts, jet motion, the passer's trust in a fast man deep and the defense's respect. Real staffs move their fastest man to the go route.

**What changed** (`game/flow.rs`, `deep_man`; `game/playbook.rs`, `Route::reach`; sizes proposed, not confirmed):

- **The staff lines its fastest receiver up on the deep route.** On a dropback whose receivers' deepest route can take a man 20 yards downfield or more (a go, seam, fade, wheel, post or corner; `DEEP_REACH`), with more than 20 yards to the goal (`DEEP_ROOM`: nearer, the end line takes the deep ball away), the fastest wide receiver on the field by his forty swaps places with the man there. The chance is his edge in the forty over that man, in seconds, over 0.45, at most 1, times the play caller's creativity over 20 (`DEEP_MAN_FULL`): a staff that fits its calls to its men also fits its men to the call. A typical NFL caller (creativity about 14) moves a man a tenth faster 16% of the time and one three tenths faster 47%. The draw is keyed, so the game's own stream is untouched. Screens, Hail Marys and laterals keep their spots, and a man already on a route as deep stays.
- **A promised deep man and the burner run it every time.** The man your word promised shots (the promises on usage) lines up there first. The burner who comes in on a deep shot (speed update S10) now runs the call's deepest route; before, he ran the Z's own route, whatever it was.
- What it doesn't read: the rest of a real staff's reasons for its spots (the X who beats press, the routes a man knows, the field and the boundary). The creativity chance stands in for them.

**Result** (`match_check nfl 4000` with `AFM_RECDIAG=1`, seeds 11 to 15, main 810addf then the lane; wide receivers with 40 or more targets):

| a 0.1 s slower forty | real | main | lane |
|---|---|---|---|
| share of targets 20+ yards out | -2.85 (-3.85 to -1.86) | -1.86 | -2.83 |
| air yards a target | -0.79 (-1.21 to -0.37) | -1.08 | -1.31 |

Seed by seed the deep share's slope went -2.22 to -3.25, -2.08 to -3.07, -0.75 to -1.85, -2.22 to -2.81 and -2.01 to -3.19. The league holds: points 26.86 to 26.83 a team game (real 22.51), yards an attempt 7.84 to 7.85, completions 67.7% both, throws 20+ yards out 11.4% to 11.5% and their completions 40.7% to 40.9%. The call still picks the deep route; the lane only picks who runs it. Tight ends aren't moved (their deep share's slope -1.45 to -1.37, air yards -0.79 to -0.77; real -0.31, band -0.79 to 0.17).

The size: the move on every chance the fastest man was faster read -5.77 (air yards -1.91), and a full move at a tenth's edge without the caller's creativity -5.53. Read by creativity, an edge of 0.40 s for a full move read -2.94, 0.45 s -2.83 and 0.50 s -2.61.

The other levels (4,000 games on seeds 11 and 12, main then the lane): FBS points 26.90 to 26.94 and 28.00 to 28.00, the deep share's slope -3.00 to -3.93 and -2.48 to -3.31, air yards -1.62 to -1.86 and -1.67 to -1.87 (no real FBS figure in the repo); high school points 24.20 to 24.10 and 22.80 to 22.74, the deep share's slope -1.70 to -2.06 and -1.53 to -1.77. The band test (`afm-tools --test match_engine`, 160 games on seed 3, before the merge with main) read NFL points 26.75 to 28.20 (band 20 to 31) and FBS 27.85 to 27.36, every number inside its band.

What is left (`GAPS.md`, "A slower receiver's air yards fall too fast with his forty"): air yards a target now fall faster than real with the forty. By a rough split, a deep target lands about 22 yards past a short one, so the deep share gives about -0.64 of the slope on the lane and in real life alike. The rest is about -0.66 yards on main and the lane against about -0.15 real, so main sat inside the band only because its deep share was too flat. Not traced.

## Where the teams' spread comes from (engine gaps item 25, 2026-12-09)

The ask: backs' yards a carry spread 0.69 between 204-carry blocks (real 0.57), the NFL clubs' run games 0.62 by team season (real 0.448) and the FBS teams 17.2 points of strength (real 13.3), with the luck at real in each. Is the lasting part the schemes or the rosters? Measured on world seed 321's own teams with a new switch, `AFM_FLAT`, that makes the teams alike in one part at a time and reads what spread is left.

**A measuring bug first.** Every check tool played the league view on `h = 7k mod 32`, `a = 13k + 5 mod 32` (`match_check`, `ab_check`, `tendency_check`, `fire_check` and the five model fits). Both repeat every 32 matchups, so each team only ever met the same two opponents, home and away, however many games were played. A club's numbers then carried those two opponents' strength, and every spread between clubs read wider than the clubs are. The NFL world clubs and the test leagues were measured this way; the college and high school worlds play their own schedules and were not. All nine now play one double round robin (`afm_tools::schedule::league_pair`, the circle method: every team once a round, every pair once each way in 992 games). Spreads between NFL clubs measured before 2026-12-09 read wide. On the round robin (world seed 321's clubs, 2,976 games):

| read | old schedule | round robin | real |
|---|---|---|---|
| backs' yards a carry by team season | 0.586 | 0.534 | 0.448 |
| a club's lasting yards a carry (offense) | 0.527 | 0.423 | about 0.33 (Claude's estimate) |
| backs' 204-carry blocks, lasting yards a carry | 0.563 | 0.478 | 0.402 |
| the same, before contact | 0.440 | 0.383 | 0.355 |
| five or more backs by club, spread on the log odds | 0.82 | 0.61 | 0.64 |
| receivers' separation, true sd between men | 0.51 | 0.42 | 0.42 |

The defenses' packages by club and the receivers' separation were the schedule and are at real. A third safety in the nickel by club (3.00, real 2.40) and the receivers' drops (0.75, real 0.54) are not.

**The NFL clubs' run games: the rosters, mostly the line.** A club's lasting yards a carry with each part made alike (offense; a group's men keep their depth, `RB!` makes every back the league's typical starter there):

| made alike | lasting ypc | its share of the spread's variance |
|---|---|---|
| nothing | 0.423 | |
| the offensive line | 0.310 | 0.46 |
| the backs, every one the same | 0.373 | 0.22 |
| the receivers and tight ends | 0.389 | 0.15 |
| chemistry | 0.397 | 0.12 |
| the quarterbacks | 0.410 | 0.06 (about the noise) |
| the staffs (team 0's for all) | 0.358 | 0.28, with the mean moved too (before contact 2.32 to 1.98) |
| every group's starters | 0.272 | 0.59 |
| every man the same | 0.131 | 0.90 |
| every man, the staffs and chemistry | 0.110 | 0.93 |

So the schemes aren't the spread: with every man made alike, giving every club one staff moves the lasting part from 0.131 to 0.110 (3% of the spread); a staff alone moves it more only because it changes which runs every club calls. What the starters' level leaves (0.27) is each club's depth and its weak links. Before contact the backs' blocks are near real (0.383, real 0.355), the line half of it. After contact they spread too little (0.167, real 0.263) and follow the yards before contact (correlation +0.42 between the two parts, real -0.18): a good line's backs gain more after contact too, and the back's own game there decides too little. That coupling is what is left too wide (`GAPS.md`). Half the clubs almost never call a back's run to the edge (15 of 32 under 10%), which explains 9% of the spread.

**FBS: the starters' level, not the schemes.** On the world's own schedule (12,000 games) the teams' strength spreads 16.8 points. Every position's starters made alike at the league's mean leave 2.6 (2% of its variance), the offense's alone 9.9, one staff for every school 17.1. The starters' overall spreads 3.86 from school to school; 0.8 of that gap (`AFM_STRETCH=0.8`) gives 13.4 (real 13.3) but margins of 15.2 (16.9), since a game's own luck is 13.1 (14.3). So FBS wants a narrower talent gap (program fortunes, lane P3) and a little more luck a game together, as `GAPS.md` has it.

How to read it: `AFM_FLAT="OT,IOL;RB!;STAFF;CHEM;ALL"` with `AFM_AB_WORLD` and `AFM_RUNDIAG=1`; the run diagnostic now prints each club's lasting yards a carry and before contact over every game on offense and defense, after contact for the backs' blocks, and each club's run mix.

## How lucky an NFL game is, and why favourites win too often (logic lane L1, 2026-12-10)

The ask: NFL champions repeat too often (realism audit item 11). On world seed 321 (1984 to 2034) 8 champions repeated in 50 seasons, with two three-peats, and 78% of champions had one of the season's top three records (nflverse 1999-2024: 58%).

**What is at real.** The records spread as real ones do (win share sd 0.192, real 0.191). Win share carried to the next season reads 0.33 to 0.45 by decade (real 0.29 to 0.37 by era), and two seasons on 0.23 (real 0.27), so strength doesn't last too long. Injuries, star passers and the playoff games' own flag don't explain it either.

**What isn't: a game's luck.** In the world's own 2026-2034 games the clubs' strength spreads 4.84 points a game (real 5.24) and a game's luck about it is 11.76 (12.59). In the playoffs the favourite by the regular season's ratings won 69% (real 63%), and the margin about the ratings spread 11.2 (13.6). On the seed 321 clubs in `match_check` (each club plays every other six times) strength spreads 5.53 and luck 11.21, so strength over luck is 0.49 against real 0.42, and the stronger club wins more often at every spread. A title model (32 clubs, 17 games, the 14-club playoffs) puts most of the excess of champions with top-three records on the playoff games' luck.

**Why the luck is small.** One side's luck is real-sized: 9.1 points a game after each club's offense and defense, real 9.1. But the two sides' luck in one game moves together (correlation +0.29 on the NFL test league over main b745c35 and +0.22 in the world's games; real +0.04), so part of it cancels in the margin. In real games one side's points in a quarter come out of the other's, because the ball and the clock are shared:

| quarter's luck, the two sides' correlation | 1st | 2nd | 3rd | 4th |
|---|---|---|---|---|
| real, play-by-play 2018-2025 | -0.145 | -0.157 | -0.099 | +0.053 |
| engine, today's kickoff | -0.031 | +0.014 | -0.003 | +0.197 |
| engine, the 2019 kickoff (`AFM_YEAR=2019`) | -0.102 | -0.121 | -0.083 | +0.086 |

(`match_check nfl 2976 1` over main b745c35, each club against every other six times.)

Ruled out on the test league (before the merge with main b745c35, when the two sides read +0.24): the pace (the drives and plays taken out leave +0.22), the weather (fixed in the check), the points (a wind that takes scoring to real leaves +0.16), overtime (regulation alone +0.23), injuries, turnovers, the crew and each man's form.

**The cause found: the kick game.** Under the 2019 kickoff the first three quarters read about as real ones do, the fourth comes near, and the two sides' luck falls from +0.29 to +0.16 (a game's luck 11.16 to 11.60). Under today's kickoff a drive after a kickoff starts 65.8 yards from the goal (real 2025 69.1) with an sd of 7.5 (9.3), and one after a punt at 78.4 (76.5). Each score hands the other side a start 12.6 yards better than a punt does (real 7.4), so the two sides' scores move together. The rest (+0.16 against +0.04) isn't traced. Part of it may be the kick game too: under the 2019 kickoff a drive after a kickoff still starts 2.6 yards better than one after a punt (74.2 and 76.8 yards from the goal), where real 2018-2023 drives started 1.0 yard better (74.5 and 75.5). The fix lane reads it first.

| kickoffs, NFL 2025 rules | engine | real 2025 (nflverse) |
|---|---|---|
| touchbacks | 18.0% | 20.7% |
| caught in the end zone to the 2: share, return | 10.4%, 35.3 yards | 26.8%, 27.8 yards (to the 28.4) |
| caught at the 3 to the 9 | 58.5%, 28.9 | 42.1%, 25.4 (to the 30.6) |
| caught at the 10 to the 24 | 12.3%, 21.0 | 5.7%, 21.4 (to the 33.2) |
| return touchdowns a team game | 0.031 | 0.011 |
| out of bounds a team game | 0.121 | 0.070 |

(The engine's column is the test league before the merge with main b745c35; its touchbacks read 17.7% after.)

Two parts, both the engine's: kickers land too few kicks deep, and returns from the goal line come out 3.5 to 7.5 yards too far. Punts lean the same way a little (returns of 20 yards or more 0.045 a team game, real 0.080).

**Not built here** (built since in "NFL kickoff field position" below). The fix reaches every level's kick units and returns (`kicking.rs`: the aim under the landing zone in `kickoff`, the wall and the coverage from a stand in `run_return`; the kick units' men in `Side::cover_best`, whose kickoff team carries 2.4 linemen a kick, real 0.4), so it is its own lane (`GAPS.md`, "NFL drives after a kickoff start too far up"). After it, read the records' spread again: the world's in-season strength spread is under real (4.84), so more luck a game could leave the records too close.

**How to read it.** `match_check nfl` prints the clubs' strength, a game's luck, the favourite's wins by spread, the two sides' points and luck correlations, each quarter's, and where drives start after a kickoff and after a punt, against nflverse (`nfl_history.json`, `parity`). `AFM_SCORES=<file>` writes each game's scores, drives, plays, turnovers and yards, and `AFM_PLAYLOG=<file>` each play, for a closer read.

## NFL kickoff field position (realism audit item 11's fix lane, 2026-12-10)

The ask: under the NFL's kickoff since 2024 a drive after a score started 12.6 yards better than one after a punt (real 2025 7.4), which tied the two sides' luck in a game together and left a game too little luck, so favourites won too often ("How lucky an NFL game is" above). Real targets are nflverse's 2025 regular season, 2,706 kickoffs from the 35 with onside kicks out, by where the play text has them fielded.

**Why.** Five causes, all in `game/kicking.rs` and `game/sim.rs`:

- **The aim.** Under the landing zone the kicker aimed at the 2 to the 10, drawn evenly. Real kicks are fielded around the 3: 27.2% from the end zone to the 2 and 43.2% at the 3 to the 9. Now the staff's target is the goal line to the 5 (`KO_ZONE_AIM`).
- **The placed kick lost its leg's swing.** A full kick carries his leg's own swing (`max` against `full`, sd 3 yards), but a kick he placed short of his full leg landed where he aimed give or take his technique alone (2.5 yards at the typical NFL kicker's). Now a placed kick swings with his leg in proportion to the yards he kicks it, so some carry into the end zone by mistake, as real ones do.
- **Kick-away against every returner.** The staff kicked into the end zone 20% of the time plus 0.012 a point of the returner's danger, at least 8%, against any returner. Real clubs' touchback shares spread about as chance alone would (sd 0.052 across the 32 kicking teams, 0.044 by chance), so few kick away on purpose. Now only a returner more dangerous than the league's typical one is kicked away from, 0.012 a point (`KO_AWAY`).
- **Cover men stayed in their blocks.** A defender in a block in space works off it once the runner is past the line and three yards to his side (`SPACE_BLOCK_LEAVE`, `LB_LEAVE`), but only when his label is a back's or a linebacker's. Every man on a kick unit is labelled `ST`, so a cover man never worked off a block: under the NFL's setup zone, where the two lines stand five to ten yards apart, the coverage was blocked to the whistle and the returner ran through to the two safeties and the kicker about the 35. Now a cover man on a kick unit leaves a block as his own position does at scrimmage, a linebacker as a linebacker and every other man as a back, since all of them are in space. This reaches every return at every level.
- **A return run out of bounds was a kick out of bounds.** The return wrote its own out of bounds into the kick's flag (`KickResult::out_of_bounds`), so the flow booked the kicking team's foul and wrote the play as a kick out of bounds whenever a returner was pushed out, and the UFL's punt rule moved such a return inside the 35 to it. The kick's chance to go out of bounds had been sized on that count (0.0042 × (1.4 - Kickoff Technique / 100)); with the count fixed it read 0.010 a team game, so it is 0.029 now (`KO_OUT`).

**Result** (`match_check nfl 2976 1`, the same games before and after; sizes proposed, not confirmed):

| NFL, 2025 rules | before | after | real 2025 |
|---|---|---|---|
| touchbacks | 18.1% | 25.5% | 21.2% |
| fielded from the end zone to the 2 | 10.3%, returned 35.2 | 25.1%, 28.7 | 27.2%, 27.9 |
| fielded at the 3 to the 9 | 58.6%, 29.0 | 45.0%, 25.7 | 43.2%, 25.4 |
| fielded at the 10 to the 24 | 12.1%, 21.1 | 3.6%, 18.7 | 5.6%, 21.2 |
| return touchdowns a team game | 0.031 | 0.010 | 0.011 |
| kicks out of bounds a team game | 0.124 (with run-out returns) | 0.077 | 0.070 |
| drive start after a kickoff (yards to goal) | 65.8 | 68.2 | 69.1 |
| its sd | 7.5 | 6.6 | 9.3 |
| drive start after a punt | 78.4 | 78.5 | 76.5 |
| the two sides' luck, correlation | +0.288 | +0.180 | +0.041 |
| quarters 1 to 4 | -0.03, +0.01, 0.00, +0.20 | -0.07, -0.06, -0.05, +0.13 | -0.15, -0.16, -0.10, +0.05 |
| a game's own luck (sd) | 11.16 | 11.71 | 12.59 |

Under the 2019 kickoff (`AFM_YEAR=2019`) the two sides' luck now reads +0.105 (+0.16 before), each quarter's within 0.03 of real, and a game's luck 12.00. The rest of the link under today's kickoff isn't traced here (the lane's brief); a drive after a kickoff still starts 10.3 yards better than one after a punt (real 7.4): punts come back too little (below) and kickoffs a little too far by the touchbacks' 35.

**What it moved elsewhere.** The cover men's leave reaches punts and every level's returns: NFL punt returns 8.97 to 8.40 yards (real 9.5) and those of 20 or more 0.046 to 0.038 of punts (0.080); FBS kickoff returns 20.6 to 19.3 (from the 3 to the 9 20.5 to 19.2, real 22.3; from the end zone to the 2 24.9 to 22.8, real 23.8) and punt returns 9.84 to 9.21 (9.5); high school kickoff returns 13.9 to 13.4 (MaxPreps 16.8) and punt returns 10.4 to 9.9. These were short of real in their long returns before ("Return breakaways still short" in `GAPS.md`); the leave takes the coverage's blocked men back into the play, so what is left is the long run itself. The NFL's 2018-23 kickoff: from the goal line 27.1 to 25.1 yards (real 2022 25.1), from the 3 to the 9 20.1 to 19.1 (22.2).

## Punt return men who hold up and run with their man (realism audit item 11, the field position leftovers, 2026-12-10)

The ask: after the kickoff field position lane a score still gave the other side 10.2 yards more field than a punt (real 2025 7.4, nflverse), with punt returns too short and too alike and kickoff returns short of long ones. Real targets are nflverse's 2025 regular season: 827 punt returns, 10.2 yards, sd 12.7, 9.4% of 20 or more, quantiles 0/0/3/8/13/19/27/74 at 5/10/25/50/75/90/95/99%; 2,056 kickoff returns from the 35, 26.0 yards, sd 8.7, 4.2% of 40 or more, 16/18/22/25/29/33/38/57.

**Why punts came back short.** On a returned punt the two jammers were on the gunners, but the other eight men of the return team stood in a band 8 to 16 yards in front of the catch, spread across the field in lanes, with nobody to block (`run_return`). The coverage's eight other men ran down free behind the gunners and through the band, so every return met the whole unit about 7 yards upfield: NFL returns bunched at 5 to 9 yards (25th to 75th percentile, real 3 to 13) with 3.8% of 20 or more. A real return team's front holds up the man across from it at the line and runs down the field with him, so it is on him when the ball comes down.

**The fix.** Each return man but the returner and the jammers now starts with the cover man across from him (the same place in the unit, so the same lane): from half a yard in front of him to two behind, drawn evenly, and 0.05 yards farther behind a point of Speed the cover man has over him (`HOLD_UP_SPOT`, `HOLD_UP_SPEED`), running at his man's pace, half a yard inside him, and he blocks him man to man as the jammers block the gunners (`block_man`). Whether he is between his man and the ball when it comes down decides the rep, so a slow return unit against a fast coverage gets little.

**Result** (`match_check nfl 2976 1`, the same games before and after; FBS and high school 2,000 games; sizes proposed, not confirmed):

| | before | after | real |
|---|---|---|---|
| NFL punt returns, yards (returned, not fair caught) | 8.1 | 10.3 | 10.2 (2025), 9.9 (2024) |
| their sd | 7.5 | 9.6 | 12.7 |
| 5/10/25/50/75/90/95/99% | 2/4/5/7/9/12/16/41 | 3/4/6/8/11/19/26/57 | 0/0/3/8/13/19/27/74 |
| 20 or more | 3.8% | 9.3% | 9.4% |
| punt return touchdowns a team game | 0.005 | 0.009 | 0.012 |
| drive start after a punt (yards to goal) | 78.4 | 77.3 | 76.5 |
| drive start after a kickoff | 68.2 | 68.2 | 69.1 |
| the two sides' luck, correlation | +0.205 | +0.170 | +0.041 |
| a game's own luck (sd) | 11.47 | 11.52 | 12.59 |
| NFL points a team game | 26.66 | 26.60 | |
| FBS punt return average (the box's count) | 9.1 | 11.1 | 10.8 (2024), 12.8 (2025), cfbfastR |
| high school punt return average | 9.6 | 12.8 | 14.3 (MaxPreps 2026) |
| high school kick and punt return touchdowns a team game | 0.003 | 0.017 | 0.069 |

The luck correlation's move is inside its noise on 2,976 games; the gap between the two drive starts is 9.1 yards (real 7.4). What is left on punts: no return is stopped at the catch (the bottom tenth of real returns gain nothing, the engine's 3 to 4 yards), and punts land inside the 20 42% of the time (real 39%).

**Kickoffs, traced and stopped.** Kickoff returns are at real on average (26.5 yards) but bunch in the middle (21 to 31 yards from the 25th to the 75th percentile, real 22 to 29) and lack the long ones (40+ 2.2%, real 4.2%). Since the kickoff field position lane a cover man leaves a block in space once the returner is past the line and 3 yards to his side (`update_blocks`, `SPACE_BLOCK_LEAVE`); on a return the line is the catch, so he walks off any block, a sealed one too, the moment the returner steps up, the wall barely counts and the coverage converges before a seam can open. Two tries on the NFL test league, both stopped: the leave read only once the returner is within 5 or 10 yards of the cover man (31.3 and 30.8 yards, 40+ 10.7% and 9.3%), and also when the cover man is winning his block (30.9 to 31.5). Without any leave they go 31.6. So the blocks are the cause: held, a return blocker seals nearly every cover man under the NFL's setup zone, where real cover men get past the blocks and stop the returner about the 29, in front of the return team's own line. The fix is the block in space on kick units, its own lane (`GAPS.md`, "Kickoff return blocks are sealed or worthless"). `match_check nfl` prints both returns' quantiles against real now.
## The rest of the two sides' link, traced (realism audit item 11, 2026-12-10)

The ask: after the kickoff lane the two sides' luck in an NFL game still moves together, so a game holds too little luck. Trace only, no fix; two attempts. Over main b2cdf22, `match_check nfl 2976 1` reads +0.205 (a game's luck 11.47, one side's 9.09). The real one, read the same way on nflverse's 2018-2025 regular seasons with each season's offense and defense, is +0.054. It is +0.051 in 2024-2025 alone (544 games), so the 2024 kickoff didn't lift the real link: the drive start after a kickoff that is still 2.9 yards too good against a punt's (10.2 yards better, real 7.4) can only be a small part.

**Where the link sits.** Each quarter's luck on one side against each quarter's on the other, added up: inside the same quarter the engine sums -0.008 (real -0.097), across quarters +0.212 (+0.150). So about 60% of the excess is inside a quarter and 40% across. The first quarter is already short (-0.083, real -0.169), before the score means much.

**Ruled out.**
- The pace. An extra drive in a game lifts each side's luck 0.58 points in the engine (real 0.26), but with each game's drives taken out the link still reads +0.174 (real +0.045).
- A shared day. The two sides' yards a play move together as real ones do (+0.086, real +0.107), so nothing in a game (weather, crew, field) lifts both offenses.
- The score's pull on the call (attempt 2). The two sides' pass rates pull apart less than real (-0.134, real -0.377): in the fourth quarter's first half a team down 9 or more throws 57% to 62% on first and second down (real 66% to 74%), and a team up 9 or more with 8 to 2 minutes left 27% to 28% (real 18% and 12%), since the table's "normal" clock row runs to 7:00 and garbage time pulls the leader up to `RUN_OUT_PASS` (0.22) where the table's late row is 0.06 to 0.09. A throwaway knob brought those near real (down 9 or more 70% to 73%, up 9 or more late 21% to 24%), and the link read +0.206 to +0.216 and a game's luck 11.36 to 11.45. So the pass rates follow the points; they don't make the link.
- Turnovers handed over. The engine's turnovers give the other side a drive 3 yards worse (58.4 yards to the goal, real 55.4) and are returned for a touchdown 0.072 a team game (real 0.105); sized on the points a turnover gives the other side, that is about 0.01 of the link.

**What is left, not traced.** The two sides' turnovers don't pull apart (-0.002, real -0.111): late, a trailing side turns it over on 2.0% of first and second downs (real 3.0%) and a leading one on 1.2% to 1.5% (0.7% to 1.0%). With each side's turnovers and pass rate taken out, the engine and real read alike (+0.33 and +0.36), but pass rates proved a symptom, so the turnovers may be one too. The short first quarter says the rest is in how two sides share possessions and the clock inside a quarter, not in the score. Tools and tables are in the project folder at `afm/nfl-luck-trace/`.

## How the two sides share possessions and the field, traced (realism audit item 11, second trace, 2026-12-10)

The ask: the trace above left "how the two sides share possessions and the clock inside a quarter, starting with the first quarter", and the two sides' turnovers that don't pull apart. Trace only, no fix; two attempts. Same games: `match_check nfl 2976 1` (`AFM_PLAYLOG`, `AFM_SCORES`) over b2cdf22's engine, against nflverse 2018-2025 regular seasons, every read after each season's offense and defense. Tools in the project folder at `afm/nfl-luck-trace/quarters/`.

**Possessions and the clock inside a quarter are at real.** First quarter, a side: 2.52 drives (real 2.60), the gap between the two sides' drives sd 0.75 (0.80), 441 seconds of possession (440), 14.3 plays (14.2). A drive takes as long as a real one by its end: a touchdown drive 218 seconds (220), a field goal drive 241 (235), a drive with no points 124 (128). A punt gives the other side a start within about a yard of real from every spot (punted from the punter's own 20 to 30, the other side starts 70.8 yards from the goal, real 69.8 in 2024-25). So the clock and the possessions don't make the link.

**Half the first quarter's gap is the kickoff era.** Since the 2024 kickoff, real teams' first-quarter scores pull apart less: the two sides' first-quarter correlation is -0.141 in 2024-25 (544 games) against -0.178 in 2018-23; the engine, on the 2026 rules, reads -0.083. Against 2024-25 the excess inside a quarter is 0.033 of the game's 0.154; about 80% of it sits across quarters (2018-23 made it look like 60% inside). The game's link itself didn't change with the kickoff (+0.051 against +0.054).

**What differs: the field the two sides trade.** Each drive's points were split into what its start is worth (the level's own points by start) and what the offense did beyond it.
- The offense's part links the two sides as real ones do (+0.20 of the game's link in the engine, +0.21 in 2018-23, +0.15 in 2024-25; about 0 inside a quarter in both).
- The field doesn't trade off as much. The two sides' average starts in a game correlate -0.18 (real -0.35 in 2018-23, -0.32 in 2024-25); inside the first quarter -0.11 (-0.21, -0.20). With each side's own yards taken out, the first quarter's points link reads -0.09 (real -0.23 and -0.18).
- Why: the drives end differently. In the engine 47.8% of drives score (real 39.6% in 2018-23, 41.7% in 2024-25), 30.5% punt (40.5%, 38.1%) and 14.2% turn it over (11.5%, 10.8%). A score hands the other side a kickoff whose start doesn't depend on where the drive went, so the more drives score, the less one side's good field is the other's bad. And a score hands it 10.1 yards more than a punt does (real 2024-25 7.3): on average punts leave the receiver 1.7 yards further back than real (the kickoff lane's leftover 4; about a yard of it by spot, the rest the mix of spots) and kickoffs come back 1.1 yards too far.
- The scoring level matters on its own. Real games' link rises with the points expected from the two teams (+0.02 under 40, +0.14 over 52). The test league expects 53.3 points a game (real 45.8). At the same expected total the engine is still higher (44-48: +0.17 against +0.09; 48-52: +0.19 against +0.05), so hot scoring is a part, not the whole.

**The turnovers.** Inside a quarter the two sides' turnovers correlate +0.04 to +0.10 (real about 0, -0.10 in the fourth). Most of it is possessions: a turnover adds a drive, and the engine turns it over on 2.1% of first-quarter plays (real 1.7%). With the quarter's drives taken out the engine reads -0.06 to 0.00 and real -0.09 to -0.10, so given the drives real turnovers still pull apart a little more. The game's -0.11 in real is mostly the fourth quarter.

**Ruled out.** The team fit's size: split into pseudo-seasons of 17 games a team, the engine still reads +0.207. Weather: `match_check` plays no weather, so a shared day can't come from it.

**Not found.** One cause. The excess is spread over the field's trade (its drive mix and the score-to-kickoff gap), the drive count's weight while every drive is worth more, and a little more carry from one side's early luck to the other's third quarter (+0.047 a point, real +0.029 and -0.010). The next reads are the drive mix (scores and turnovers a drive) at real NFL scoring, then the link again.

**Cain's answers (2026-12-10, "agree" to all four).**
1. Item 11's quarter-by-quarter reads are compared against real 2024-25 games (the kickoff rules the engine plays); the game's target stays about +0.05.
2. The link is measured again once NFL scoring on the test league is at real (expected total 53.3, real 45.8), after item 3's trace.
3. A fresh trace: why 47.8% of NFL drives score (real 41.7%) and turnovers a play run about 20% over real.
4. A small lane for the field after punts and kickoffs, so a score hands the other side 7.3 yards more than a punt as real ones do (the kickoff lane's leftover 4 plus the kickoff's 1.1 yards).

## Blocked kicks read about each league's men and college's own two-point habit (realism audit item 19, 2026-12-09)

The FBS home edge and finals by 3 and 7 were short (home teams 54.9%, real 58.5%; finals by 3 6.7%, real 9.9%; by 7 6.2%, real 8.6%; `docs/trials/realism-audit-seed321.md`, item 19). Two of the three causes were in the engine; the third, the schedule, is in `docs/world-model.md` ("Non-conference contracts").

- **Blocked place kicks.** The rush against a field goal or try read raw ratings: the two men over the snapper pushed by e^((power - anchor) / 15) and the edges came clean by e^((rush - stop) / 10). The test league's men were drawn with those sums close, but a world's real tackles carry Power Rush and its snappers and wings little Pass Blocking, so world seed 321's FBS teams blocked 0.37 kicks a team game and 4.8% of extra points, and its NFL clubs 0.55 (real NFL 0.072). An extra point blocked takes a final off 7, a field goal blocked one off 3. Each matchup is now read as every block reads it: the level's typical gap plus the bend (`sim::bend`) of this man's edge over his league's typical tackles, snapper and guard, edges and wings (`kicking::kick_men`, the league table on `GameTeam::league`). On the same 4,000 games of the world's FBS teams: 0.13 blocked kicks a team game, 1.0% of extra points; its NFL clubs 0.06. The test league is unchanged within noise (FBS 0.067 to 0.047, NFL 0.037).
- **College's two-point habit.** Every level read the NFL's real habit (9.8% of tries; engine gaps item 19). Real FBS teams go for two on 6.7% of tries in regulation (cfbfastR 2022-25, FBS against FBS; `data/real-world/college_two_point_habit.csv` from `scripts/college_two_point.py`, read from each touchdown's play text, so close, not exact), and make 44.2% (the NFL 47.5%). College now reads its own table and rate (`tables::real_two_point_habit`, `calling::two_point_make`); high school still reads the NFL's. On the world's FBS teams two-point tries went from 0.38 to 0.31 a team game.
- **Result** (`AFM_GAPS=1 AFM_AB_WORLD=<seed 321> match_check fbs 4000 1`, its new final-margin line against FBS 2014-25): finals by 3 8.6% (real 9.9%), by 7 7.7% (8.6%), by 14 3.3% (4.4%); home teams 56.6% on the world's old schedule (55.9% before). What is left (kicks over 40 yards still blocked too often, field goals made 1.07 a team game against 1.19, the two-point tries still over real) is in `GAPS.md`. Sizes are real; the readings are proposed, not confirmed.

## Why too many NFL drives score, traced (realism audit item 11, third trace, 2026-12-10)

The ask: the second trace of item 11 found 47.8% of the NFL test league's drives scoring (real 41.7%), turnovers a play about 20% over real and 53.3 points expected a game (real 45.8). Trace only, no fix; two attempts. Same games as before: `match_check nfl 2976 1` (main 76a0408) with `AFM_PLAYLOG` and `AFM_SCORES`, against nflverse's 2024 and 2025 regular seasons (544 games, regulation, FTN's charting joined for rushers, blitzers and throwaways). The test league scores 26.66 a team game (real 2024-25 22.96). Tools in the project folder at `afm/nfl-luck-trace/drives/`.

**Not the field.** Drives that don't end the half score 48.0% of the time (real 42.0%). The engine's drive starts with real teams' scoring rate by start give 41.8%, real starts with the engine's rate 48.2%: all of the excess is what a drive does from where it starts.

**Not the turnovers.** The play log's `to` flag also marks a missed or blocked field goal and a kick turned over (0.31 a team game of its 1.48), so a drive count on that flag puts missed field goals among the turnovers. Counted as nflverse does, 11.1% of drives end in an interception or a lost fumble (real 10.8%) and 2.5% in a missed field goal (2.8%). A play turns it over 1.90% of the time (1.84%), in the first quarter 1.76% (1.50%: real teams turn it over less early), and a team game has 0.75 interceptions and 0.45 lost fumbles (0.70 and 0.42 in 2024-25).

**A set of downs converts too often.** A series from a first down ends in a first down or a touchdown 72.7% of the time (real 67.4%), at every spot on the field:

| a series | engine | real 2024-25 |
|---|---|---|
| converted on first or second down | 50.1% | 45.6% |
| reached third down | 43.4% | 47.4% |
| third down converted (yards to go) | 44.5% (6.4) | 39.6% (7.0) |
| the engine's third downs at real teams' rate by distance | 39.1% | |
| fourth down faced, gone for | 22.6%, 25.3% | 26.7%, 21.1% |

So about half the excess is first and second down (a dropback gains 6.84 yards, real 6.46) and half is third down, where the distance doesn't explain it: at the same distance the engine converts 5 points more.

**Where it comes from, replayed.** Drives replayed from the engine's starts and fourth-down habit, each play drawn from that down, distance and spot's plays (within 16 points), give 47.7% scoring (the engine's own 48.0%). Swapping in real plays:

| plays drawn from real 2024-25 | drives scoring | touchdowns |
|---|---|---|
| none (engine) | 47.7% | 31.6% |
| every play | 44.5% | 26.8% |
| dropbacks only | 44.6% | 26.9% |
| runs only | 46.9% | 31.0% |
| first and second down dropbacks | 46.6% | 29.0% |
| third and fourth down dropbacks | 45.3% | 29.0% |
| every play, and real fourth-down calls and kicks | 44.1% | 27.1% |
| every play, and real penalties between plays (the engine's calls) | 43.1% | 25.3% |

Of the 6.0 points of excess (in drives scoring): every play together 3.2, nearly all of it the dropbacks (3.1, third and fourth down about two thirds), the runs 0.8 on their own but almost nothing beside the dropbacks; the fourth-down calls 0.4 to 0.7 (the engine goes on fourth and 4 or more in its own half 8-11% of the time, real 1-7%); the penalties 0.6 to 0.8; the rest the replay's roughness (it leaves out the clock and plays its penalties as plain yards). All of the touchdown excess is the dropbacks.

**The dropback that goes wrong is missing.** Real drives die on the long dropback: a sack, a scramble short of the sticks, a throwaway. The engine's passer rarely has one (`AFM_GAPS=1`, the off-script read-out; real NFL 2023-25):

| a dropback | engine | real |
|---|---|---|
| time to throw; held past 3.94 s | 2.33 s; 1.4% | 2.65 s; 9.6% |
| ends out of the pocket | 8.1% | 18.8% |
| thrown on the drill out of the pocket, at | 2.68 s | 4.81 s |
| sacked | 3.9% | 6.6% |
| scrambles | 1.8% | 5.2% |
| throwaways of throws | 0.7% | 4.1% |
| four-man rush pressured, sacked (`AFM_BLITZ=1`) | 13.0%, 2.7% | 27.2%, 6.0% |
| yards a dropback | 7.08 | 6.18 |

Three quarters of dropbacks are four-man rushes, and they are pressured half as often as real ("The four-man rush gets half the real sacks", "NFL sacks are a fifth short of real" in `GAPS.md`); the pressure that comes, comes early (2.03 s, real 2.9). The passer who isn't pressured throws to his first open man by 2.5 s on 66% of dropbacks (real 50%) and seldom leaves the pocket ("Few passers get out of the pocket, and few scramble").

**Third down is played like first down.** Sacks a dropback by down (scrambles out; real FTN-joined 2024-25, win probability 10-90%; engine within 14 points):

| | 1st | 2nd | 3rd, 1-3 | 3rd, 4-6 | 3rd, 7+ |
|---|---|---|---|---|---|
| sacked, engine | 4.3% | 4.1% | 3.6% | 2.9% | 3.5% |
| sacked, real | 5.0% | 5.8% | 7.5% | 10.1% | 10.7% |
| completed, engine | 67.6% | 66.2% | 68.0% | 67.2% | 63.9% |
| completed, real | 68.2% | 67.6% | 60.8% | 58.7% | 58.9% |
| short of the sticks, caught, converted: engine | | | 66.4% | 53.7% | 30.6% |
| real | | | 64.7% | 51.6% | 24.8% |

Real defenses rush about as many men on third down (4.34 against 4.26) but blitz more (36% of dropbacks against 26%) and hit the passer twice as often (22.6% against 11.9%), and real passers wait for routes past the sticks. The engine's checkdown share is flat by distance on third down (0.14 to 0.17, FTN 0.09 to 0.27), its underneath zones sit at the same depths on every down ("Zone defenders never play the sticks"), and on first and second down its completions are at real: the excess is third down's.

**The penalties.** Between plays the offense loses 1.70 yards a drive to fouls on 0.26 fouls a drive (real 2.44 on 0.34) and gains 2.21 on 0.21 (2.13 on 0.22). The fouls behind it: offensive holding 0.72 a team game (real 0.89), intentional grounding 0.013 (0.077), ineligible downfield 0.069 (0.106), roughing the passer 0.13 (0.18). Grounding and holding come with the long dropback above.

**Causes, in size order.** (1) The four-man rush wins half as often as real, and late wins are missing. (2) The long dropback (out of the pocket, the drill, the throwaway, the scramble) is missing. (3) Third down isn't a passing down for the defense: no extra pressure, no coverage at the sticks. (4) Offensive fouls a fifth short, partly from (1) and (2). (5) Fourth and long gone for in the engine's own half. (1) to (3) are existing `GAPS.md` entries; this trace sizes them against the drives. The runs and the field are at or near real.

**How to read it.** `AFM_PLAYLOG` now also writes each play's distance, first down, completion, interception, lost fumble, air yards, yards after the catch, throwaway, a nullified play, a kick good, a touchback, the kick's distance and its return. Its `to` flag marks missed field goals and kicks turned over too, so count turnovers on `int` and `fum`. The replay (`drive_sim.py`) and the drive, series and down tables (`analyze.py`, `stages.py`, `eng_down.py`, `real_down.py`, `pen_drift.py`) are in the project folder.

## The four-man rush wins late (realism audit item 11, lane D1, 2026-12-10)

The ask: the drive-scoring trace (above) put the four-man rush first among the causes. On the NFL test league it was pressured 13% of the time and sacked 2.7% (real 27% and 6.0%). Make it win late as real rushes do, through the rusher and blocker battles. Game planning lane GP5's parts (stunts, slides, simulated pressure, the rush call mix, the inside rusher, six or more rushers) are untouched, and the long dropback, third down and the zones at the sticks are lanes D2 to D4. Measured on `match_check nfl 2976 1` (main 810addf's engine) with `AFM_RUSH=1`, `AFM_BLITZ=1` and the trace's drive replay, against nflverse's 2023-25 regular seasons with Next Gen Stats' time to throw and FTN's charting (win probability 10-90%; the scripts in the project folder at `afm/four-man-rush/`).

**What was wrong.** The battle wasn't the problem: late in the down a rusher still won reps, but he won them too far from the passer to land. The tackle met the end 2.1 yards behind the line (`set_spot`), and from there the pair went straight at the passer at the pocket's give, 0.35 to 0.6 yards a second. At a throw at 3 to 3.5 s the end stood 3.2 yards behind the line and 4.5 from a passer 6.6 deep. Real ends run the arc to the passer's depth and carry the tackle past him or turn the corner on him. Two more things were missing: a rusher still on his block could never hit the passer as he threw (only free men could), and a hit didn't touch the throw. Real throws from the pocket on four-man rushes are completed 70.8% of the time, 46.6% when the passer is hit.

**Attempt 1 (dropped).** More late wins in the rep itself (a floor on how far a rep sinks, repeated counter moves, the rep drifting to the rusher over time) raised the late shed rate but left the late hits and sacks where they were (sacks 1.38 to 1.45 a team game): the wins came 4.5 yards away.

**What changed (attempt 2).**
- The race up the arc (`game/sim.rs`, `update_blocks`, `ARC_PACE` 0.15, `ARC_BEND` (0.5, 0.8), `ARC_PAST` (3.0, 2.0)): on a speed or finesse rep by a man with an outside contain lane, not doubled and not fooled, the pair runs the arc together at 0.15 of the rusher's top speed toward a landmark at the passer's depth. When the rusher is winning the rep it is 0.5 yards deeper than the passer and 0.8 outside him, at his shoulder; when the blocker has it won, 3 yards deeper and 2 outside, carried past him; in between by the rep. Past the landmark's depth the pair goes at the passer as every pass rep does. So who is winning the rep decides whether the end turns the corner or runs by.
- The hit as he throws (`game/scrimmage.rs`, `throw`, `HIT_REACH` 1.6): a rusher still on his block who is winning it (w above 0) within 1.6 yards of the passer at the throw, a long-armed edge's stab added (`edge_arm_reach`, as in the sack), hits him as he throws. Free men hit him as before.
- The hit spoils the throw (`HIT_MISS` 2.1, `HIT_POISE` 0.6): the throw's miss grows by 1 + 2.1 × max(0.6 - (Composure - his level's typical starter's) / 100, 0.1), so a calm passer loses less. Worked out before the placement; the roughing and injury checks on the hit are as before.

**Results on the NFL test league** (main, then the lane; real in brackets):

| | main | lane D1 | real |
|---|---|---|---|
| four-man rush: pressured (the book's flag) | 12.5% | 21.6% | NGS 27.2% |
| sacked | 2.7% | 5.1% | 6.0% |
| hit, of dropbacks that weren't sacks | 5.6% | 8.1% | 7.8% |
| hit at the throw from the pocket, thrown at 2.5-3.0 s | 3.5% | 7.9% | 9.8% |
| 3.0-3.5 s | 3.7% | 11.4% | 10.6% |
| 3.5-4.0 s | 2.9% | 13.0% | 13.1% |
| 4.0-5.0 s | 5.8% | 16.1% | 19.2% |
| from the pocket, completed: not hit, hit | 67.3%, 73.1% | 68.1%, 46.3% | 70.8%, 46.6% |
| sacks a team game | 1.38 | 2.20 | 2.41 |
| the book's pressure, of dropbacks; a pressure a sack | 16.4%; 0.228 | 24.7%; 0.244 | PFR 22.2%; 0.283 |
| edges' sacks a team game; tackles' | 0.68; 0.39 | 1.50; 0.36 | 1.27; 0.52 |
| completion; yards an attempt | 67.8%; 7.65 | 65.9%; 7.41 | 64.5%; 7.05 |
| third downs converted | 44.9% | 42.0% | 39.8% |
| points a team game | 26.47 | 24.57 | 22.51 |
| offensive holding a team game | 0.73 | 0.69 | 0.89 |

**Drives.** On the same games, drives that don't end the half score 44.3% of the time (main 48.2%, real 42.0%): about 60% of the excess. A dropback gains 6.20 yards (main 6.73, real 6.22) and is a sack 6.1% of the time (3.8%, 6.5%); a set of downs converts 70.4% (72.9%, 67.4%); a team game has 2.83 touchdowns (3.14, 2.43) and 3.29 punts (2.86, 3.65). The trace's replay (`drive_sim.py x`), drives played from the engine's starts and fourth-down calls with each play drawn from its down, distance and spot:

| replayed drives scoring | main | lane D1 |
|---|---|---|
| the engine's plays | 46.8% | 43.1% |
| real 2024-25 plays | 44.1% | 44.1% |
| the engine's plays, real penalties between plays | 45.5% | 41.4% |
| real plays, real penalties | 43.0% | 42.9% |

So the engine's plays no longer score more than real ones from the same spots (a point less now); what is left of the drive excess sits around the plays: penalties between plays (offensive fouls a fifth short, holding lower still, likely because a beaten tackle now gives up the sack before his grab), the fourth-down calls and the replay's roughness. Third down still converts 2 to 5 points over real at each distance, with sacks there half of real, and the passer still throws early (from the pocket 63% of throws by 2.5 s, real 54%; past 3.94 s 1.3% of four-man rushes' throws, real 10.1%): those are lanes D2 to D4.

**Other levels** (`match_check fbs 3000 1`, `hs 3000 1`): the FBS test league goes from 1.64 sacks a team game to 2.14 (cfbfastR 2.00), completion 64.5% to 60.9% (60.6%), yards an attempt 8.08 to 7.71 (7.29), third downs 43.4% to 41.3% (40.3%) and points 26.75 to 25.34 (26.97, short since its slow backs run short). The high school one from 1.53 sacks to 1.91 (MaxPreps 1.08, perhaps short), completion 61.0% to 56.8% (56.3%), yards a pass 7.62 to 7.18 (7.85) and points 23.51 to 22.36 (26.39). Hit throws are completed less at the lower levels (FBS 36%, high school 31%; no real count), where more throws are hit (10.6% and 13.2%), and both levels' completion is now at real.

**The expected-completion model refitted** (`game/stats.rs`, `XCOMP`, `xcomp_fit 600 1`): the old weights read CPOE -4.4 to -2.6 at the five levels, with pressured throws 10 to 11 points over what they now complete.

**What else it touches.** The same code runs at every level and in every league (the other leagues' books included), in every game the world plays, so passers' lines, the sack ladders and the hits' roughing and injury checks move with it. The value tables are measured again by the nightly check; the roster lean's weights, the fit scores, the call table and the analysts' models are not rebuilt (`GAPS.md`, "Tables measured before the even run block"). World seed 321's NFL clubs weren't read: their passers are slower than the test league's and took more sacks on main (1.92 a team game against 1.40), so read them at the next world measure.

Sizes proposed, not confirmed. `match_check`'s `AFM_RUSH=1` prints the four-man rush by the clock against real, the hit throws and every throw's CPOE.

## The long dropback (realism audit item 11, lane D2, 2026-12-11)

The ask: the drive-scoring trace (above) named the long dropback as a cause: a passer out of the pocket, the scramble drill at its real length, throwaways and scrambles at real (Cain's "agree" of 2026-12-10). Lane D1 left the early throws from out of the pocket hit about half the time (real 2% to 5%). Game planning lane GP5's parts (stunts, slides, simulated pressure, the rush call mix) are untouched; third down and the zones at the sticks are lanes D3 and D4. Measured on `match_check nfl 2976 1` (main a416c75's engine) with `AFM_GAPS=1`, `AFM_RUSH=1`, `AFM_QBRUN=1` and the trace's drive tables, against nflverse's 2023-25 regular seasons with FTN's charting and Next Gen Stats' time to throw (the real columns `match_check` prints).

**What was wrong.**
- The flag. FTN charts a passer out of the pocket once he has left it. The engine flagged him from the moment he decided to break out, still inside the tackle box. Most of the hit "early throws from out of the pocket" were pocket throws under the rush: he broke out in the middle of a throw he had started, or threw as he set off. Counted as FTN counts, main has 3.5% of its dropbacks out of the pocket, not 8.7% (real 18.8%), and its out-of-pocket throws by 3 s on four-man rushes were hit 10.8% of the time, not 51.4% (real 4.8%).
- The burst. Broken out under the rush, he ran flat out for 0.6 s (`ESCAPE_TIME`) but read on and threw during it, with the man he fled about three yards behind him.
- The drill. Every receiver turned for open grass the moment the passer decided to go, with his back to him. And 1.2 s after the break-out the passer tucked it and ran three times as readily whatever was in front of him (`EXTEND_RUN`), or threw it away from 1.0 s (`DRILL_AWAY`). The drill ended before it could work.
- Throwaways. A rushed passer's bar falls with the rush, so he threw to any man over it, covered men he would never throw to from a clean pocket. Only the forced ball on his clock read his sense to give up. The test league threw it away on 0.7% of its dropbacks (real 4.1%).

**What changed** (`game/scrimmage.rs`; sizes proposed, not confirmed):
- The flag as FTN charts it: out once he has been outside the tackle box with the ball (4 yards either side of the ball's spot, the grounding rule's box), or scrambled (`Pass::out`, `PlayRecord::out_of_pocket`). No game logic reads it; the play log keeps it.
- Getting away: during the burst he starts no throw, reads no man and takes no checkdown (`bursting`); once his throw is under way he finishes it where he is and doesn't break out (`pocket_move`).
- Receivers work the drill once they have seen him go (`drill_seen`, `Sim::drill_seen`): 0.3 s after the break-out with the passer in his eyes (`DRILL_SEE`), 0.9 s after it on a look back otherwise (`DRILL_LOOK`), each 0.1 s sooner a 10 points of Football IQ over his position's typical starter (`DRILL_IQ`). Until then each runs his route.
- The run out of the pocket waits for the drill's clock (`DRILL_CLOCK`, 1.5 s from the break-out, or his own clock if later) unless he has open grass or the rush is on him. Open grass (`run_on`, `GRASS_AHEAD` 5 yards, `GRASS_SHED` 0.5 s): at his top speed he gets 5 yards downfield before any defender, at his own top speed, gets within a yard of that spot, a man on a block half a second later. With open grass, the drill's clock out or the pass given up he runs three times as readily (`RUN_READY`). The throwaway 1.0 s after the break-out is gone; the drill's "play long dead", 0.5 s past its clock, stays.
- A throw that isn't worth it (`give_up_chance`): with pressure over 0.3, urgent or out of the pocket, when his best man's window is under the clean pocket's bar (`READ_NEED` 0.3) and he can get a flick away now, he gives up on the pass with the forced ball's chance (`GIVE_UP`, moved by his Decisions and Football IQ about his level's typical starter), then throws it away or runs.

**Results on the NFL test league** (main counted as FTN counts, then the lane; real in brackets):

| | main | lane D2 | real |
|---|---|---|---|
| out of the pocket, of dropbacks | 3.5% (old flag 8.7%) | 4.4% | 18.8% |
| four-man rush, out-of-pocket throws by 3 s hit | 10.8% (old flag 51.4%) | 6.9% | 4.8% |
| out of the pocket: sacked, scrambled, thrown | 1.3%, 57.0%, 41.7% | 1.9%, 58.5%, 39.7% | 8.7%, 25.6%, 65.8% |
| out of the pocket, time to throw: median, 90th | 3.5, 4.5 s | 3.4, 4.8 s | 4.0, 6.1 s |
| scrambles a team game; yards a carry | 0.71; 6.65 | 0.90; 7.48 | 1.95; 7.85 |
| scrambles, of dropbacks | 2.0% | 2.5% | 5.2% |
| throwaways, of dropbacks | 0.7% | 1.2% | 4.1% |
| throwaways a team game: in the pocket, out of it | 0.15, 0.08 | 0.31, 0.10 | 0.55, 0.83 |
| pressured in the pocket, thrown away | 0.9% | 1.7% | 6.2% |
| intentional grounding a team game | 0.013 | 0.024 | 0.08 |
| in the pocket: throws hit; completed hit, not hit | 8.3%; 45.6%, 68.0% | 7.6%; 45.2%, 68.0% | 7.1%; 46.6%, 70.8% |
| sacks a team game; of dropbacks | 2.26; 6.3% | 2.40; 6.8% | 2.41; 6.6% |
| expected points a dropback | 0.086 | 0.082 | 0.035 |
| CPOE | +0.02 | +0.35 | 0 |
| points a team game | 25.30 | 25.38 | 22.51 |

**Drives.** On the same games (`analyze.py`), drives that don't end the half score 45.3% of the time (main a416c75 45.4%, real 42.0%; lane D1 measured 44.3% on its branch, before main's late calls, deep receiver, jam and blocks-in-space lanes joined it). A set of downs converts 70.9% (70.9%, 67.4%), a team game has 2.93 touchdowns (2.92, 2.43) and third downs convert 42.6% (42.4%, 39.8%). The lane moves no drive's end: its scrambles and throwaways come off throws to covered men and runs into traffic that gained about as much. What is left of the excess is third down and the sticks (lanes D3 and D4), the penalties and the fourth-down calls the trace found.

**Why the volume is still short.** Real passers are out of the pocket on 18.8% of dropbacks, the test league's on 4.4%. The drill now works once he is out, but few get there: under the rush he gets out on 14% of pressured dropbacks (real 36% of Next Gen Stats' wider count), and a clean pocket's passer throws sooner than real (median 2.2 s, real 2.5; 1.2% of dropbacks past 3.94 s, real 9.6%), likely because a man comes open sooner, so he seldom has to leave. Breaking out sooner on its own (`ESCAPE_MIN` 0.1 and 0.0) added only 0.6 points of out-of-pocket share. And out of the pocket the drill is too kind: sacked 1.9% (real 8.7%), throws completed 66.6% at 9.7 yards an attempt (61.0%, 6.26) and 0.30 expected points a dropback (0.02), since a passer on the move is seldom run down and his men are open. These are in `GAPS.md`.

**Over the passer under pressure lane** (main ee7ba09, merged into the lane before it landed; the same games, main then the lane): points 25.11 to 25.36 a team game, sacks 2.28 to 2.38, interceptions 0.741 to 0.735, scrambles 0.72 to 0.95 a team game at 6.65 to 7.53 a carry, throwaways 0.7% to 1.2% of dropbacks and grounding 0.014 to 0.029 a team game. Out-of-pocket throws by 3 s on four-man rushes are hit 6.2% of the time (50.7% on the old flag, real 4.8%), and out-of-pocket throws are completed 64.4% at 9.2 yards an attempt (66.6% and 9.7 over a416c75; real 61.0% and 6.26), likely since that lane's throw on the move reads the level's typical starter. Drives that don't end the half score 45.2% (44.6% on main ee7ba09, real 42.0%): likely because that lane made a hit or moving throw worse, so a throwaway or a scramble now replaces more bad throws (the share rises 0.6 where over a416c75 it fell 0.1). The band test passes on the combined code (NFL 26.03 points, CPOE +0.26; FBS 26.78, CPOE +0.74).

**Other levels** (`match_check fbs 3000 1`, `hs 2000 1`, main then the lane): the FBS test league's scrambles go from 0.74 a team game at 4.94 yards a carry to 0.90 at 5.65, throwaways from 1.0% to 1.5% of dropbacks, out of the pocket from 3.8% to 4.5%, sacks 2.19 to 2.23 (cfbfastR 2.00) and points 25.75 to 25.59 (26.97). The high school one's scrambles from 0.49 at 4.77 to 0.59 at 6.12, throwaways from 1.5% to 2.0%, out of the pocket from 4.3% to 5.1%, sacks 1.92 to 1.97 (MaxPreps 1.08) and points 23.21 to 23.13 (26.39). CPOE stays inside a point at every level (NFL +0.35, FBS -0.31, high school -0.48), so the expected-completion model isn't refitted.

**What else it touches.** The same code runs at every level and in every league, in every game the world plays, so passers' scrambles, throwaways and grounding move with it. The value tables are measured again by the nightly check; the roster lean's weights, the fit scores, the call table and the analysts' models are not rebuilt (`GAPS.md`, "Tables measured before the even run block").

## Backs' yards after contact: the back's own skill in the tackle fight (engine gaps item 25's follow-on, 2026-12-09)

The ask (Cain's yes, 2026-12-09): a back's yards after contact followed his line's blocking instead of his own skill. On world seed 321's NFL clubs (2,976 games on the round robin, `AFM_RUNDIAG=1`) backs' 204-carry blocks spread 0.162 a carry after contact (real 0.263), the clubs' backs 0.139 on offense and 0.156 on defense (real 0.23 and 0.17: in real football the runner's side spreads more than the tacklers'), and a back's after contact rose with his yards before contact.

**Why.** Two reads took the carrier smaller than the tackler.

- The tackle fight (`fight_tick`). A tackler's pull reads his Tackling at 0.03 a point and his Strength at 0.012, 0.042 together. The carrier's resistance read his Strength, Leg Drive, Balance and Elusiveness at 0.003, 0.005, 0.003 and 0.002, 0.013 together. So who tackled him decided his yards after contact about three times as much as who he was.
- The miss and the break (`first_hit`, `fight_tick`). Minor bug 334 kept 0.45 of his gap from his level's typical man. It was sized against real backs' broken tackles from one season to the next (r 0.21), on `match_check`'s old schedule, where each club met the same two opponents all along. Within a season real backs' broken tackles carry r 0.27 between alternate-game halves of about 120 carries (PFR by week 2018-25, 160 back seasons of 100+ carries). At 0.45 the world's backs carried r 0.07 at that size, with the whole gap 0.29, and their broken tackles' lasting spread was 0.011 a carry (real 0.018 from the same halves, 0.022 in `ab_real.json`).

**What changed** (`game/sim.rs`; sizes proposed, not confirmed):

- In the fight his after-contact skill over his level's typical man at his position counts three times (`CARRIER_FIGHT`), so a point of his counts about what a point of the tackler's does. The typical man fights as before.
- The miss and the break read his whole evade and break-tackle scores (`CARRIER_SPREAD` is gone). The typical man evades and breaks tackles as before.

World seed 321's NFL clubs, 2,976 games, the same games before and after (main df71c5a):

| read | before | after | real |
|---|---|---|---|
| backs' blocks, after contact, lasting spread | 0.162 | 0.258 | 0.263 |
| backs' blocks, before contact, lasting spread | 0.384 | 0.367 | 0.355 |
| backs' broken tackles a carry, lasting spread | 0.011 | 0.023 | 0.018 |
| their link to after contact | +0.54 | +0.76 | +0.81 |
| clubs' backs after contact, lasting, offense | 0.139 | 0.204 | 0.23 |
| the same, defense | 0.156 | 0.171 | 0.17 |
| backs' yards before and after contact a carry | 2.32, 2.05 | 2.27, 2.09 | 2.30, 2.08 |
| receivers' yards after the catch | 5.04 | 5.19 | 5.20 |
| points a team game | 26.87 | 27.39 | 22.51 |
| backs' blocks, yards a carry, lasting spread | 0.463 | 0.508 | 0.402 |
| clubs' backs' yards a carry by team season | 0.545 | 0.550 | 0.448 |

On the head merged with main aaba844 (whose field goals now read the league's own kickers, about 0.6 points a team game more on these clubs) the same read gives 0.254 after contact, the clubs 0.204 and 0.169, 2.28 and 2.09 a carry before and after contact, receivers 5.16 after the catch and the backs' blocks 0.505 in all.

The sizing. Three times with his level's typical starter in place of the typical man gives 0.274 after contact but takes the world's backs 0.1 a carry lower (1.96 after contact), since the world's NFL backs sit below the test league's starters there; the typical man, as the miss and the break read him, keeps the world's. Twice gives 0.210, two and a half 0.261, the whole gap in the miss and the break alone 0.201.

The test leagues (2,000 games, seed 3), whose carriers are mostly starters, above the typical man: the NFL's 4.40 to 4.51 a carry (real 4.50) and 28.60 to 28.93 points a team game; FBS 4.77 to 4.89 (real 5.12) and 28.58 to 28.76; high school 5.29 to 5.40 and 22.23 to 22.54 (real 25.9 points).

**What is left: the link to the line.** A back's after contact still rises with his yards before contact (+0.30 between the lasting parts, real -0.21), so now that his own part is the right size the backs' blocks spread wider than real in all (0.508 a carry, real 0.402; 0.463 before). With every back made alike the link stays (+0.024 of covariance): it is the team's. Made alike, the lines take a back's after contact against his teammates' yards before contact from +0.31 to +0.05 (real -0.09), the receivers and tight ends to +0.17. Without the runner's speed in the hit's momentum, or without the open field's edge in the miss, it goes to +0.19; neither is wrong on its own. Weight doesn't explain it: real heavier backs gain 0.128 a carry less before contact per 10 lb and 0.051 more after, so weight carries half the real link (-0.13 with weight held); the world's backs gain 0.06 less and 0.07 more, and with weight held their link is +0.50. So the engine's yards after contact still read the run's context (contact deeper and at speed, the help later) more than real ones do (`GAPS.md`).

How to read it: `AFM_RUNDIAG=1` now prints the backs' lasting link between before and after contact and with broken tackles, the body (weight's slopes and the link with weight held), teammates, the slopes within one back game by game, after contact by where contact came, and the clubs' after contact on offense and defense, each with its real number.

## Route running against zone (agreed engine lane, 2026-12-10)

The ask (agreed 2026-12-09, traced 2026-12-10 in `GAPS.md`): a receiver's route running bought him room against man but next to none against zone. Before the throw a zone defender read only his own skill. The underneath man walls the deepest route in his area and plays where it was a beat ago, a lag read from his own Zone Coverage and Play Recognition (`ZONE_LAG`). The deep man reads each route ahead by his own Football IQ (`CONCEPT_LEAD`), and his cushion and carry read how fast the man is going now. So a sharp stem and break never moved a zone defender before the turn at the throw (`ZONE_TURN`, within 6 yards).

**What changed** (`game/scrimmage.rs`, `zone_stem`, `ZONE_RR`; the size proposed, not confirmed):

- **The underneath man's lag reads the route runner too.** The beat he plays behind the route he walls grows 0.012 s a point of that man's Route Running and route craft about his level's typical starter at his position, the same size as a point of the defender's own zone read. So the typical receiver against the typical defender is where he was, and a better route runner hides his break longer.
- **The deep man reads a better route runner less far ahead.** His read of each route is his Football IQ's lead less the same 0.012 s a point. Past zero he reads the route a beat behind, and now with the way the man was going then, not only where he was: his cushion and his carry read the stem he saw, not the break that came since (before, a deep man read a beat behind used the man's speed now).

**Result** (`fit_check run nfl 9600 161`, Route Running +15 against the typical arm of its context, main a1fd997 then the lane; * past the noise on every cell but those marked):

| arm | sep vs zone | yds/route vs zone | catch% vs zone | aDOT | pts/g |
|---|---|---|---|---|---|
| X, West Coast | -0.39 > -0.18 | +1.06 > +1.35 | -3.7 > -2.6 | +1.83 > +2.22 | +0.65 > +0.82 |
| X, Air Raid | -0.37 > -0.16 | +1.04 > +1.36 | -5.9 > -5.0 | +2.41 > +2.83 | +0.37 > +0.98 |
| Z, West Coast | -0.13 > -0.07 | +0.71 > +0.91 | -1.6 > -1.3 | +1.02 > +1.30 | +0.63 > +0.81 |
| slot, West Coast | +0.23 > +0.37 | +1.09 > +1.25 | -0.3 > +0.1 (both inside) | -0.12 > +0.10 | +0.86 > +0.81 |
| slot, Air Raid | +0.12 > +0.24 | +0.96 > +1.14 | -0.4 > -0.1 (both inside) | +0.08 > +0.36 | +0.43 > +0.70 |
| first tight end, 12 personnel | +0.22 > +0.33 | +0.62 > +0.85 | +1.0 > +0.3 (after inside) | +0.33 > +0.63 | -0.06 (inside) > +0.32 |

Why: a better route runner now gets more room against zone at every spot, and his yards a route against zone rise 0.16 to 0.32 more than before. Against man he gains what he did (+0.23 to +0.61 yards). The X and Z still read a little under the typical man's separation against zone, because the passer now sends their targets deeper still, and separation falls with depth (3.9 yards at 0-9 air yards, 2.7 at 10-19, below). At double the size (0.024) their separation against zone moved only 0.02 to 0.09 more, so the even duel stays (`GAPS.md`, "Outside receivers' route running wins room against zone but their targets go deeper").

The leagues (`match_check`, 8,000 games on seed 1, main then the lane): NFL points 26.99 to 27.22 a team game (real 22.51), yards an attempt 7.58 to 7.65, completions 67.6% to 67.8%, picks 0.718 to 0.711; FBS points 27.09 to 27.15, yards an attempt 8.06 to 8.08; high school 23.59 to 23.64 and 7.61 to 7.65. Separation by depth holds (NFL 0-9 air yards 3.91 to 3.93, 10-19 2.67 to 2.70, 20+ 2.73 to 2.80). The read is even for the typical pair, so the league moves only through the spread between men. Most of the NFL's +0.22 is the route runner's read (+0.15 with the deep man's old speed read kept; the speed read alone moved -0.02). Likely why it lifts the league rather than cancels: the feed and the passer's reads go to the open man, so a better route runner's gain is thrown to more than a poorer one's loss (not traced). NFL points already run 20% over real on the test league; that is the scoring lane's, not this one's.

## A heavy linebacker's turn in coverage is his body's (the heavy Mike hips lane, 2026-12-20)

The gap (from the heavy Mike lane, PR 1254): a Mike 10 lb heavier cost his team 0.10 points a game like for like (his forty slowed by the real 0.044 s that heavier linebackers at the same draft slot run), real 0.01 (`docs/value-vs-real.md`, "Weight like for like").

**Root cause.** A linebacker's weight was counted twice in coverage. His body already turns and runs later when he is heavier: his grip, his cut and his brake all read his weight (`game/roster.rs`, `accel`, `cut`; `body.rs`, `grip`), fit to the combine's 3-cone and shuttle by weight, as for every coverage man. On top of that `lb_hips` (L2, bug 307) added 0.1 s to his read in man and in zone for every 10 lb over the level's typical linebacker. A read delay is his eyes, not his hips: he played where the route was a beat ago all route long, so he trailed and gave up yards after the catch. It was sized when the book charged a throw to the nearest defender, before PR 1254. Corners, safeties and edges dropping into coverage never had it: their turn was already their body's alone.

**The body alone is at least real.** Real linebackers at the same draft slot (nflverse combine 2005-2025, weight plus log pick and year, as `forty_weight.json`) run the 3-cone 0.041 s slower every 10 lb (band 0.019 to 0.062) and the shuttle 0.031 (0.017 to 0.045). The engine's heavier twin at the same ratings runs them 0.062 and 0.039 slower. So no extra turn cost is owed on top; the delay is gone (`game/scrimmage.rs`, `man_job` and the zone read).

**Measured.** The Mike alone, on the typical NFL team in the West Coast Cover 3 4-3 (`fit_check` twin arms, 226 against 246 lb around his 236, 8,000 games an arm, seed 161), per 10 lb, before > after:

| | Like for like (forty +0.044 s) | The engine's forty (+0.033 s) | Forty held |
|---|---|---|---|
| points allowed a game | +0.11 > +0.03 (real +0.01 ±0.03) | +0.13 > +0.03 | -0.05 > +0.02 (noise) |
| team EPA a dropback | +0.007 > +0.000 | +0.009 > +0.002 | +0.004 > +0.004 |
| catch rate on him | +1.0 > +0.3 pts (real +0.9, band +0.1 to +1.7) | +0.5 > +0.4 | +0.8 > +0.1 |
| yards a target on him | +0.28 > +0.00 (real +0.11, band -0.02 to +0.23) | +0.30 > +0.07 | +0.28 > +0.04 |

Noise: about ±0.05 points, ±0.004 EPA, ±0.4 pts of catches and ±0.08 yards a target per 10 lb. Every linebacker on every team (`ab_check lb_weight`, 225 / 237 / 249 lb, 4,000 games an arm, seed 1, pure), per 10 lb: at the NFL catch rate allowed +0.39 > +0.20 pts, yards a target +0.18 > +0.07, yards after the catch +0.14 > +0.04 (real +0.10), the team's EPA a dropback +0.012 > +0.008; at FBS the team's EPA a dropback +0.008 > +0.003 and yards a target +0.08 > +0.07; in high school +0.006 > +0.005. His blitzes (+1.2 pts a dropback per 10 lb), missed tackles and run stops did not move. The leagues (`match_check`, 4,000 games on seed 1, before > after): NFL points 24.74 > 24.84 a team game, completions 20.43 > 20.53; FBS points 25.16 > 25.26, completions 18.18 > 18.26, inside a game's noise.

What is left: the catch rate on a heavier Mike rises about a third of real's +0.9 pts at the same slot, though his body changes direction more slowly than real's. Traced 2026-12-21 (the next section): it isn't his change of direction. The value tables are measured again on the nightly run, since the games changed.

## A linebacker's change of direction at the catch, traced (2026-12-21)

The ask (from the heavy Mike hips lane above): a heavier Mike's catch rate rises +0.3 pts every 10 lb like for like, real +0.9. The guess was that the catch barely reads how a linebacker changes direction. Traced, and it does read it at about real's size, so the engine is unchanged.

**The engine.** A new A/B arm moves only a linebacker's 3-cone, a standard deviation either side of the combine's linebackers (7.13 s, sd 0.22; `ab_check lb_cone`, his Agility and Flexibility solved for the cone, nothing else moved, every linebacker on every team, 4,000 NFL games an arm, seed 1). Per 0.1 s slower: catch rate on him +0.24 pts (band +0.14 to +0.34), yards a target +0.10, yards after the catch +0.09, the team's EPA a dropback +0.007. His feet reach the catch through his place at the ball (`catch_point`: the nearest defender's distance, his breakup reach and the contest) and his man read (`man_job`, his Agility and Flexibility against the receiver's).

**Real.** nflverse 2018-2025 (PFR advanced defense, linebackers with 200 or more defense snaps and 30 or more targets, the combine's drills, the draft slot and season held as in `ab_real.json`), per 0.1 s slower, completions allowed a target: 3-cone +0.50 pts (se 0.32, 206 seasons of 65 men), shuttle +0.69 (se 0.44), forty -0.49 (se 0.46). Per 10 lb: +0.90 (se 0.42) alone, and it stays with his drills held: +1.53 with the cone held (se 0.58), +1.24 with the shuttle, +1.08 with the forty, +1.46 with forty and cone, +0.78 with the depth of the targets on him. Yards a target and after the catch don't follow the cone (-0.02 and -0.05 per 0.1 s, se 0.07).

**Why the gap isn't his feet.** Through the cone alone a heavier real linebacker gives up 0.041 s × 0.50 = about +0.2 pts every 10 lb, and the engine's heavier twin 0.062 s × 0.24 = about +0.15: the same small share. The rest of real's +0.9 comes with weight however fast he moves, so it is something weight carries that his drills don't. Likely, not traced: his job. Heavier linebackers play inside, in the hook zones and on the backs and tight ends, where throws are completed more; the draft slot doesn't hold that. The engine's twins and A/B arms keep each man in his job, so they read none of it; the world reads it only where coaches place heavier men at Mike (`GAPS.md`, "Weight only slows a man": the heavy Mike's placement). PFF's alignment counts (box against slot snaps by man) could check it. The engine's cone does carry more yards a target than real's (+0.10 against -0.02 ± 0.14), at the band's edge.

The scratch real read, its output and the A/B run are in the project folder at `afm/lb-cone/`.

## Kick return blocks as a battle, traced (realism audit item 11, 2026-12-11)

The ask: make the block in space on kick units a real battle, so kickoff returns spread as real ones do (nflverse 2025: 26.0 yards, sd 8.7, 13.6% under 20 yards, 4.2% of 40 or more, quantiles 16/19/22/25/29/33/38/56 at 5/10/25/50/75/90/95/99%), with FBS and high school checked. Two attempts, no fix landed, so the engine is unchanged. Every run is `match_check` on 1,000 games of seed 1 against main 42256fa on the same games; the trial code, its knobs and every run's output are in the project folder at `afm/kick-return-blocks/`.

**What main's return blocks are.** A cover man walks off any block once the returner is past the catch and 3 yards to his side (`update_blocks`, `SPACE_BLOCK_LEAVE`), and his blocker lands on him again 0.15 to 0.3 seconds later (`kicking.rs`, `block_man`; `sim.rs`, `lands_block`). So each block is a cycle of leaves and grabs: 46 tries to land a block on an NFL kickoff return, 22% of them whiffs (FBS 23.5 tries, high school 12.8). Every level's returns rest on that cycle: NFL 26.4 yards (16.5% under 20, 40+ 2.1%), FBS 19.4, high school 13.4.

**Attempt 1: the battle.** A return block starts by the two men's fit, not off a snap: the cover man's burst and read against the blocker's Blocking In Space, feet and hands, and the angle he meets him at (a blocker off the man's line to the ball gives up ground). Who is winning then moves by the blocker's power in space (Blocking In Space as his technique, on the run block's body) against the cover man's shed. A cover man comes off a block only when the runner is on his free side (more than 73 degrees off his blocker), at a 50% chance a tick, less the more the blocker has him (none when sealed). A cover man who comes off a block, or slips it at contact, has beaten his blocker: the blocker can't land on him again until he has his feet back and is between him and the ball, as with a climber a linebacker slipped. Read at any distance, the leave fired at contact (53% of blocks ended in 0.27 seconds) and NFL returns went 21.2 yards. Read with the runner within 5 yards of the cover man, the blocks behaved (leaves mostly 2.5 to 4 seconds after the catch, sheds 15%, pancakes 6%, 22% still sealed at the whistle), but the returns did not (the table).

**Attempt 2: the contact.** With the grab cycle gone the contact decides the return: 29% of the tries to land a block whiff, and each whiff is a free cover man. `lands_block` counts a return blocker as set (6% whiffs) on only 9% to 17% of tries. A blocker sliding to stay on his man's line to the ball moves at up to 3 yards a second, and the speed across his face is read against his own heading, so a man running straight at a sliding blocker reads as crossing it (the other branch: 17%, plus 5% a yard a second across). Two trial fixes: the NFL setup-zone blocker who goes to get his man arrives under control (2.2 yards a second), and the whiff reads the two men's speed across the line between them. Whiffs fell only to 25% of tries, with 17% set.

| | NFL yards | under 20 | 40+ | NFL kickoff return TDs a team game | FBS | high school | NFL punt returns |
|---|---|---|---|---|---|---|---|
| main (the grab cycle) | 26.4 | 16.5% | 2.1% | 0.008 | 19.4 | 13.4 | 10.1 |
| attempt 1, the leave near the runner | 25.3 | 26.1% | 2.3% | 0.004 | 16.6 | 12.0 | 7.8 |
| attempt 1, whiffs not beaten | 29.1 | 11.5% | 4.7% | 0.012 | 17.9 | 12.8 | 9.1 |
| attempt 1, nothing beaten (the grab back) | 30.8 | 11.5% | 9.0% | 0.031 | 19.2 | 13.5 | 11.0 |
| attempt 2 | 25.9 | 22.4% | 2.2% | 0.005 | 17.1 | 12.4 | 7.9 |
| real | 26.0 (2025) | 13.6% | 4.2% | 0.011 | 19.5 (2024), 23.0 (2025) | 16.8 (MaxPreps) | 10.2 |

**What it found.**
- The wall holds only through the grab cycle: take it away and returns shorten at every level, FBS and high school most, since a cover man who slips or leaves a block is free for good. Put back, the battle's blocks hold too well under the NFL's setup zone (30.8 yards, 9% of 40 or more).
- The open-field contact is the weak point: about one try in four whiffs. Real 2025 returns end short of the 25 16% of the time; with eight first contacts a return, that fits a whiff on about one in twenty if two in five freed men are in the returner's way (a rough estimate, not measured).
- The punt hold-up's sizes (`HOLD_UP_SPOT`) rest on the cycle too: under the battle NFL punt returns fell from 10.1 to 7.8 yards; the hold-up man starting 1.5 yards in front to 1 behind (with the across read) brought them to 9.8.
- Touchbacks stayed 24.6% to 25.5% in every run (real 21.2%), so the return blocks don't set them.

**Next (proposed, not confirmed).** The contact in space as its own lane: `lands_block`'s set and across reads for a blocker who mirrors his man. Scrimmage's blocks in space (the climb to a linebacker, screens, the wall after a catch) share them, so the run game and screens need measuring with it. Then the battle above on top of it, and the punt hold-up spot sized again.

## Blocks in space that connect (realism audit item 11's follow-on, 2026-12-11)

The ask: the kick return blocks trace above found that one try in four to land a block in space whiffs, because `lands_block` reads a blocker sliding to stay in front of his man as not set. Fix how a block in space makes contact (set, mirror, leverage, speed) for every block in space, measured on scrimmage too (screens, outside runs, the second level) at every level; the return battle is its own lane. Every run is `match_check` against main 0b03f20 on the same games: the NFL test league on 2,976 games of seeds 1, 2 and 3 (the NFL rows are their mean), FBS on 6,000 games and FCS and high school on 4,000, seed 1. The trial code, its knobs, the read-out of every try (`AFM_BLOCKDIAG=1`) and every run are in the project folder at `afm/block-in-space/`.

**The cause.** `lands_block` (`game/sim.rs`) has two whiffs: a set block's, clamp(0.06 + 0.004 × (slip - skill), 0.02, 0.25), and an open one's, clamp(0.17 + 0.006 × (slip - skill) + 0.05 × (speed across - 2)₊, 0.05, 0.55). A block was set only for a blocker moving under 2.5 yards a second with the man coming at him at over 2, and the speed across was the man's against the blocker's own heading. A blocker in space is rarely still: he slides to stay on his man's line to the ball (a stalk, a climb, a return wall), so a man running straight at him read as crossing his face. On main's NFL test league only 0.8% to 7.7% of the tries in space read as set, and return blockers whiffed on 22.3% of 1.32 million tries (30.5% of first tries).

**Attempt 1: the reads fixed.** Set for a blocker under control (his own speed at the man under 2.5 yards a second, whatever his slide) and the speed across on the line between the two men. Return whiffs went from 22.3% to 21.4%: a set block barely fits space, since the man is moving and what decides contact is whether his path comes through the blocker's reach.

**Attempt 2, built: the path past him.** The whiff runs from the set block's to the open one's by the furthest off of three reads, each 0 to 1 (sizes proposed, not confirmed):
- The man's path: how near it comes to the blocker, from the two men's motion against each other, less what the blocker's feet slide across before the man gets there (3 yards a second for up to half a second). Inside half a yard it is the set block, past 0.9 the open one (`path_miss`, `SPACE_SHUFFLE`, `SPACE_REACH`).
- Control: a blocker running at the man from 2.5 to 5 yards a second is out of control, can't slide with him, and a dip or a side-step gets by (`SPACE_CONTROL`).
- Leverage: a blocker behind the man (the man between him and the ball, carrier or returner he is going to), from beside him to a cosine of -0.5, gets the open whiff (`SPACE_BEHIND`; each caller passes where the man is going).

The open whiff's speed across is the two men's across the line between them. The ratings are the same (Blocking In Space, Agility, Big Man Who Moves and Heavy Climb against Agility, Block Shedding and Sudden), and it is one draw as before. Climbs landed more, so with the old slip linebackers made 26.6% of the first tackles on seed 1 (main 28.6%, real 27.8%) and backs gained 4.69 a carry (main 4.51); `LB_SLIP` went from 0.2 to 0.25 (28.0% and 4.55). A trial that also gave a block not squarely in front of the man (the leverage cosine from 0.7 down to 0) part of the open whiff played about the same (NFL 4.52 a carry, kickoff returns 26.98) and was dropped: a man whose path comes through the blocker can be hit wherever the ball is.

| main → the fix | NFL | FBS | FCS | high school | real |
|---|---|---|---|---|---|
| return blockers' whiffs | 22.3% → 16.0% | 24.9% → 15.2% | 24.3% → 14.8% | 26.6% → 16.1% | |
| climbs to a linebacker, whiffs | 40.6% → 37.7% | 39.0% → 36.0% | 39.0% → 35.9% | 37.2% → 34.1% | |
| blocks on a back (stalks), whiffs | 15.1% → 12.2% | 14.4% → 11.1% | 15.0% → 11.4% | 14.9% → 11.1% | |
| screen blocks before the catch, whiffs | 28.4% → 24.3% | 28.2% → 25.0% | 28.6% → 26.2% | 31.2% → 28.3% | |
| yards a carry | 4.47 → 4.54 | 4.88 → 4.96 | 5.21 → 5.32 | 4.99 → 5.08 (team, MaxPreps' count) | NFL 4.50, FBS 5.12, MaxPreps 5.99 |
| backs' wide runs | 5.30 → 5.35 | 5.98 → 6.07 | 6.31 → 6.41 | 7.01 → 7.13 | NFL 4.72 |
| backs' inside runs | 3.93 → 4.02 | 4.34 → 4.44 | 4.70 → 4.83 | 5.40 → 5.53 | NFL 4.26 |
| linebackers' first tackles | 27.5% → 26.8% | 30.1% → 29.3% | 31.0% → 30.2% | 31.2% → 30.3% | NFL 27.8% |
| screens, yards a target | 5.84 → 5.88 | 7.24 → 7.34 | 7.36 → 7.38 | 7.35 → 7.55 | NFL 5.47 |
| points a team game | 27.31 → 27.74 | 27.14 → 27.75 | 27.99 → 28.29 | 23.85 → 24.17 | NFL 22.5, MaxPreps 26.4 |
| kickoff returns | 26.4 → 27.1 | 19.3 → 19.9 | 20.1 → 20.7 | 13.4 → 13.8 | NFL 26.0 (2025), FBS 19.5 (2024), MaxPreps 16.8 |
| punt returns | 10.7 → 11.3 | 11.3 → 11.6 | 11.7 → 12.2 | 12.8 → 13.4 | NFL 10.2 (2025), MaxPreps 14.3 |

The whiffs are seed 1's at the NFL.

**What it found.**
- The whiff falls where the blocker is in the man's path: a return blocker's by 28% to 39%, a stalk's by 19% to 26%, a screen block's by 8% to 14%, and a climb's by 3 points (the linebacker's slip is on top of it). Flags barely moved (NFL seed 1: illegal blocks in the back at scrimmage 0.036 to 0.032 a team game, real 0.031; on kickoff returns 0.067 to 0.071; offensive holding 0.74 to 0.72).
- The offense gains a little at every level: 0.07 yards a carry at the NFL (4.54, real 4.50), more inside (4.02, real 4.26) than wide (5.35, real 4.72); FBS (4.96, real 5.12) and high school (5.08, MaxPreps 5.99) move toward real, and NFL points rise 0.4 on a test league already over real (`GAPS.md`, "NFL and FBS passing run over real").
- Returns rise at every level. NFL kickoff returns spread more at the top (sd 7.7 to 8.3 on seed 1, 40 or more 2.1% to 2.9% over the three seeds; real 8.7 and 4.2%) but run a yard long in the middle (the 75th percentile 31 to 32, real 29); punt returns of 20 or more went 9.8% to 11.5% on seed 1. The return sizes were set on the old contact: the leave-and-grab cycle that holds the wall (`SPACE_BLOCK_LEAVE`), the punt hold-up's spot (`HOLD_UP_SPOT`) and the escort's illegal blocks on returns (`RET_IBB`). On main 79% of a return blocker's tries are on a man he had blocked before and 58% come from behind the man, and only the escort reads a block from behind as a foul (`scrimmage.rs`, `escort`, `from_behind`; `kicking.rs`, `block_man` doesn't). A trial that gave every block from behind a higher whiff took NFL kickoff returns to 23.1 to 24.9 yards, 40 or more to 0.3% to 1.0% and runs to 4.28 to 4.43 a carry: the wall holds through blocks taken again from behind. Sizing those again, with the battle above on top of this contact, is the return battle's lane.
- A blocker who breaks down inside 3 yards of his man (his speed at the man held to 2.5 yards a second) got to fewer men: blocks on backs fell from 843,000 tries to 602,000 and NFL runs to 4.17 a carry; on the escort it changed little. Dropped.

## The return battle on the new contact, traced (realism audit item 11's follow-on, 2026-12-11)

The ask: with the contact in space fixed (above), size the return battle again: the punt hold-up spot (`HOLD_UP_SPOT`) and the illegal blocks on returns (`RET_IBB`), with a block from behind called on every return block, since `block_man` never reads one though 58% of its tries come from behind the man. NFL kickoff returns ran 27.1 yards (real 26.0) and punt returns 11.3 (10.2). Two trial builds, no fix landed, so the engine is unchanged. Every run is `match_check` on 2,976 NFL games and 2,000 FBS and high school games of seed 1 against main 4018901 on the same games (the game code is the same on main 0f162c8); a trial build with every knob off plays main bit for bit. The trial code, its knobs, the read-out of every return block (`AFM_KRDIAG=1`) and every run are in the project folder at `afm/return-battle/`.

**Attempt 1: the battle and the rule.** The battle from "Kick return blocks as a battle, traced" on the new contact: a block starts by the two men's fit and the angle the blocker meets him at; a cover man comes off it only with the runner within 5 yards on his free side; a man who slips or leaves a block has beaten his blocker. With it the rule: a return blocker behind his man (the escort's `from_behind`) lets him go unless he loses his head (`throws_it`, once a pair a snap), and the crew flags one it sees, as the escort already does. Sized on the NFL over 45 arms: the fit even, with 0.8 more to the cover man for a blocker 90 degrees off his line to the ball; the hold-up man from 1.5 yards in front of his man to a quarter of a yard behind; blocks from behind thrown at 3 times the scrimmage habit.

**Attempt 2: the read-out and the wall's feet.** A read-out of every try to land a return block (`lands_block`'s whiff and each of its reads, the man's speed, the blocker's angle when a block starts), and three trial fixes for college kickoffs: the blocker sets on the way the man runs as well as on his line to the ball; he breaks down inside 5 yards (2.2 yards a second at the man); a beaten blocker gets his feet back sooner. FBS moved 0.6 yards at most.

| | main | the battle | real |
|---|---|---|---|
| NFL kickoff returns | 27.3 (sd 8.2) | 26.6 (sd 7.6) | 26.0 (sd 8.7) |
| at 5/10/25/50/75/90/95/99% | 18/19/22/26/32/36/38/48 | 17/19/21/26/31/35/38/45 | 16/19/22/25/29/33/38/56 |
| under 20 yards, 40 or more | 14.8%, 3.0% | 17.1%, 2.5% | 13.6%, 4.2% |
| NFL drive start after a kickoff, yards to go | 67.7 | 68.9 | 69.1 |
| NFL kickoff holding, of returns | 1.4% | 13.3% | 6.1% |
| NFL kickoff blocks in the back, of returns | 2.05% | 0.26% | 0.82% (1.13% in 2024-25) |
| NFL punt returns, 20 or more | 11.0, 11.0% | 10.3, 7.2% | 10.2, 9.4% |
| NFL punt blocks in the back, of returns | 1.7% | 3.65% | 3.5% (3.2% in 2024-25) |
| FBS kickoff returns | 19.7 | 17.4 | 19.5 (2024), 23.0 (2025), 20.5 to 21.2 (2014-19) |
| FBS punt returns | 11.3 | 10.6 to 11.4 | 10.2 to 10.8 (2014-19) |
| high school kickoff returns | 13.7 | 12.4 to 12.6 | 16.8 (MaxPreps) |
| high school punt returns | 13.4 | 12.9 to 13.3 | 14.3 |

The real NFL rows are nflverse's 2025 regular season (returns from the catch; accepted fouls a team game: kickoffs' holding 0.232 and blocks in the back 0.031, punts' blocks in the back with blindside blocks 0.053); FBS from `college_plays.json`, high school from `hs_special_teams.json`. The college and high school punt and battle ranges are three arms of build 1.

**What it found.**
- Under the NFL's setup zone the battle works. Holds and blocks in the back come from where real ones come from (a beaten blocker grabbing, a blocker behind his man throwing it), drives after a kickoff start at real, and punt returns and their blocks in the back are at real. At one size for both kinds kickoff holding runs twice real at today's grab (`RET_GRAB_KICKOFF`) and kickoff blocks in the back a third of real (about 10 times the scrimmage habit would fit them), so both need sizing by kind. The middle still runs a yard long and the top short, as in "Return breakaways still short" (`GAPS.md`).
- College and high school kickoffs fall: FBS 19.7 to 17.4, high school 13.7 to 12.5. The rule alone, on main's cycle, takes FBS to 18.4 and flags 6.7% of its returns: main's college returns lean on blocks from behind that are illegal and never called. No arm of the battle kept FBS: without its whiffs beaten 17.7, without its leaves beaten 18.6, with nothing beaten 18.9, with the run block's start in place of the fit 18.9 (and NFL returns 29.0).
- The contact is not the cause now. Under the battle a try to land a return block whiffs 15.4% at the NFL and 13.9% at FBS (main 16.1% and 14.9%), and 59% to 62% of kickoff tries read set. What differs is how many cover men the wall reaches: 10.7 return blocks start an NFL kickoff return under the setup zone, 6.6 an FBS one (main's cycle 42 and 21, mostly the same men again). At both levels they start from the side (the blocker 67 to 69 degrees off the man's line to the ball on average), so the man is ahead and sheds it in about half a second.
- What is left is the old-style wall (FBS, FCS, high school and the NFL's books before 2024; not tried). Each return man stands at rest at his depth when the ball is caught, at most 2 yards in front of the first cover man (`WALL_FRONT`), takes the cover man in his lane counted from the outside, and sets on that man's line to the ball while the man comes down his lane at full speed (`kicking.rs`, `run_return`, `block_man`). Real front lines drop with the coverage during the hang, turn and fit on their man from in front, and wall him off the return's designed lane (middle, left or right), which the returner runs to. Main's leave-and-grab cycle hides it: the blocker who lost his man lands on him again from behind.

**Next (proposed, not confirmed).** The old-style kickoff wall as its own lane: the front line drops with the coverage and fits from in front, each man walling his cover man off the designed lane, the returner running to it. Then the battle and the rule on top with the sizes above (`afm/return-battle/README.md`), the kickoff grab and the blocks-in-the-back habit sized by kind.

## Late-game calling: the score against the clock (realism audit item 11, 2026-12-10)

PR 1020's trace found NFL sides up 9 or more with 8:00 to 2:00 left throwing 27-28% of first and second downs (real 18% and 13%) and sides down 9 or more early in the fourth throwing 57-62% (real 66-75%). Measured with `match_check <level> <games> 1` and `AFM_LATE=1`, a new read-out: first and second downs by the offense's margin in nine bins and five windows (each of the first three quarters, the fourth to 8:00, 8:00 to 2:00), pass rate (sacks and scrambles as passes), turnovers a play and picks a pass against `data/real-world/late_calls.json` (nflverse 2021-25; cfbfastR FBS 2023-24 for every level below; `data/real-world/scripts/late_calls.py`).

**Causes (six, all in `game/calling.rs` and `game/tables.rs`):**
1. The real pass table pooled every snap before the fourth quarter's last 7:00 into one row, so down 10 in the first quarter (real 50%) and down 10 with 12 minutes left (66%) read the same rate. The table now has a row for each quarter (q2 to its last 2:00, q4 to its last 7:00), and a lead or deficit of 22 or more (three scores) has its own rows in each quarter and the late clock, since the widest bucket pooled up 15 with up 35 (`real_pass_rate`; the old rows unchanged).
2. Garbage time pulled a leader toward a flat 22% by his ease and a conceded side 70% of the way to 45%, on top of a real table that already holds how the typical coach calls a decided game. So a leader whose real row is 6% (first and ten, up 15, last 7:00) was pulled up. Now his own read moves the call only by how far it parts from the typical coach's read at the same score and time, on the log odds (`garbage::Read::typical_ease`, `typical_concede`; `EASE_RUN` 1.2, `CONCEDE_RUN` 0.9).
3. The hurry-up floor (85% passes) came on for any deficit from 5:00, so sides down one score threw 77% (real 58-64%). Now a side hurries when the time left is under 2:00 plus 3:00 for each score needed past the first (`HURRY_SCORE`), and the floor stays only in the second quarter: in the fourth the late and two-minute rows already hold how real sides that must hurry call it.
4. The leans (scheme, aggressiveness, the in-game pass and run results, the plan, the weather) were added to the share, so a 0.09 lean moved a 17% call to 26%. Now they go on the log odds (a 0.09 lean takes 50% to 59% and 17% to 19.6%; `EVEN_ODDS`).
5. The self-scout flip turned 0.45 × creativity / 20 of a run-heavy look's runs into passes whatever the snap, so a leader's run-out look flipped about one run in nine. Now it scales by 4p(1-p) of the snap's odds.
6. An RPO's throw added passes on top of the real rate in the four-minute offense and while easing. A side running out the clock no longer calls the RPO there (`rpo_chance`).

**Results** (first and second downs, engine / real; before in brackets):

| NFL, 2,976 games | Q4 15:00-8:00 | Q4 8:00-2:00 |
|---|---|---|
| down 17+ | 0.714 / 0.745 (0.621) | 0.729 / 0.759 (0.746) |
| down 9-16 | 0.658 / 0.662 (0.569) | 0.794 / 0.846 (0.839) |
| down 4-8 | 0.571 / 0.531 (0.530) | 0.637 / 0.636 (0.774) |
| down 1-3 | 0.534 / 0.503 (0.529) | 0.592 / 0.582 (0.773) |
| up 9-16 | 0.399 / 0.383 (0.424) | 0.230 / 0.179 (0.272) |
| up 17+ | 0.331 / 0.308 (0.300) | 0.179 / 0.126 (0.283) |

| FBS, 2,000 games | Q4 15:00-8:00 | Q4 8:00-2:00 |
|---|---|---|
| down 17+ | 0.551 / 0.588 (0.517) | 0.559 / 0.620 (0.582) |
| down 9-16 | 0.583 / 0.580 (0.517) | 0.713 / 0.765 (0.776) |
| down 4-8 | 0.515 / 0.463 (0.493) | 0.566 / 0.555 (0.768) |
| down 1-3 | 0.514 / 0.432 (0.484) | 0.533 / 0.503 (0.740) |
| up 9-16 | 0.327 / 0.318 (0.392) | 0.191 / 0.120 (0.250) |
| up 17+ | 0.358 / 0.296 (0.300) | 0.218 / 0.150 (0.252) |

High school (2,000 games, the FBS line as a stand-in): late leaders 0.138 up 9-16 and 0.145 up 17+, trailing late 0.54 and 0.64; the level runs more everywhere (0.445 of all snaps). Turnovers late: NFL trailing sides 1.9% to 2.4% a play (real 2.8% to 3.0%), leaders 0.9% to 1.0% (0.5% to 0.8%). NFL points 26.66 to 26.52, the pass rate 0.583 to 0.586, first-down neutral 0.508 to 0.512. "Q4 pass rate, up 28+ after Q3" 0.281 to 0.320 at the NFL (real 0.275) and 0.312 to 0.331 at FBS (0.277): the flat 22% pull happened to hold blowouts at real; what is left is in `GAPS.md`. Sizes proposed, not confirmed.

## The jam at the line: Press against Release, rep by rep (value model engine fix, 2026-12-11)

The ask: a corner's Press and a receiver's Release paid nothing (the value tables, lane VM1: -0.01 to +0.02 and 0.00 to +0.04 points a game for 10 points at FBS and the NFL), so make the jam a real battle between them that changes the route's timing and separation, through the ratings. Sizes proposed, not confirmed.

**Why they paid nothing.** The jam was read on every pressed route, but as a flat rule: the receiver's release (0.55 Release, 0.25 Agility, 0.2 Strength, his links and tools) less the corner's jam (0.55 Press, 0.25 Strength, 0.2 Agility, his links and tools), plus luck of 9 points, changed the rep only past 9 points either way. Below it the release ran 0.45 s late, above it the corner's trail grew 0.3 s. So 10 points moved about one rep in ten, and neither tail cost much: the passer doesn't wait on a held man, he reads the next one, and a longer trail costs nothing on a straight stem, which has no break to lose. A better press corner even gave up more deep balls on the audit's fit check (below).

**The fix** (`game/scrimmage.rs`, `jam_at_line`). Every pressed rep is one battle, read against the level's typical receiver and corner at their spots, so a typical rep is even. How clearly it was won (its margin over the 9 points of luck, `PRESS_LUCK`) moves each part a little more, with no line where it jumps:
- The corner wins: his hands hold the release 0.4 s for each 9 points (at most 0.8 s, `PRESS_HOLD`), and he rides him in phase, reading the break 0.3 s sooner for each 9 points (at most 0.6 s, `PRESS_PHASE`).
- The receiver wins: he beats him clean, and the corner is off balance once his man is off the release, 0.25 s for each 9 points (at most 0.5 s, `PRESS_BEATEN`; `defend`, `Agent::hold_until`), then trails him from there. The trail no longer grows on its own.
- Length and Sudden, one release, a release package, lunges and mirror press read as before; a corner who lunges and misses is beaten cleaner, up to twice his flaw.
- One draw a pressed man, as before, so only the reps change.

**What it does** (`jam_trace`, a scratch tool in the project folder at `afm/value-model/jam/`; NFL test league, 2,000 games, seed 1): a pressed receiver who lost by 9 or more is open by 2.18 yards when the ball gets there (2.26 before), one who won by 9 or more by 3.95 (4.58), deeper (13.6 air yards, 10.6) and for more a target (11.3 yards, 10.9). Man coverage tightens a little toward real: 69.1% completed and 0.093 expected points a dropback (69.9% and 0.105 before; real Cover 1 57.6% and 0.07). Points a team game: NFL 26.92 and 26.24 on seeds 3 and 4 (8,000 games each; 26.80 and 26.23 before), FBS 27.68 (27.90, 4,000 games), high school 22.38 (22.33).

**What it pays** (NFL, seed 161; twins are the typical team's games with his rating 15 over and 15 under, 10,000 pairs; the fit check is the audit's `fit_check run`, 9,600 games an arm, +15):

| | Twins, 30 points | Fit check, +15 | Before (twins, fit check) |
|---|---|---|---|
| X receiver's Release, points scored | +0.31 (noise 0.12) | +0.50* | +0.23, +0.09 |
| X receiver's Route Running | +1.29 | +1.01* | -, +0.97* |
| Corner's Press, points allowed | -0.17 (noise 0.11) | -0.05 | -0.33, -0.17 |
| Corner's Man Coverage | -1.48 | -0.68* | -, -0.73* |

\* past the fit check's 95% band.

Release now pays half of what Route Running does on the fit check: 2.0 more targets a game and 348 more yards a season. Press wins the rep (77% of his jams at 15 over, 27% at 15 under; his man's separation 3.21 yards against 3.55, his targets 13.1% of passes against 14.6%, a little more sacked, 7.8% against 7.4% of dropbacks), and the deep balls a better press corner gave up on main are gone (touchdowns on him +0.28 a season and deep catches +2.2 points before, +0.09 and +0.2 now, both noise). But his team's points barely move, for two causes:
- The passer reads around a covered man. The jam comes before the throw: a corner who wins it takes his man off the reads, and the ball goes to the next man at about the same worth. A receiver who wins it draws throws (16.2% of passes against 9.6%). Man Coverage pays at the break and at the catch point, where there is no one else to throw to.
- Bigger sizes lift scoring. A held release and a corner in phase are absorbed by the passer's other reads, but a corner beaten clean gives up the big play. A stall of 0.3 s for each 9 points took NFL points to 27.20 and 26.32 (Press -0.29, Release +0.49 on the twins); with the trail also growing 0.3 s for each 9 points, 27.61 on 2,000 games (-0.13, +0.59); a hold of 0.5 s and a stall of 0.5 s, -0.64 and +0.78 (points not read). No stall at all, 26.66; 0.15 s, 26.85.

Press is also rare: only the outside corners in Cover 0, 1 and 2-man press (1.2 yards), so 18.1% of the test league's receiver routes are pressed (PFF, as its articles quote it: 34% in the NFL, 25% in college); 16.5% at FBS. Both are in `GAPS.md` with the re-route a real jam forces, which the routes don't have.

**The tape.** The jam reads a pressed corner's strength on every rep, so `tests::tape_cues` found it on 22% of an FBS corner's snaps in man and shown on none: the tape now shows his strength beside his Press. The new reps also tipped one thin row, the high school safety's pursuit in kick coverage (it changed 24% of his snaps and showed on 40%): the tape guessed the chase from the frames (the returner past him), but the engine reads his angle every time he chases the returner (`Sim::pursue_cap`). The record now keeps who chased on an angle (`PlayRecord::chased`, filmed plays only, never written, so every game plays the same), and the tape shows his pursuit there, where he broke down on the returner and on his tackle.

Real numbers from public articles only: pff.com and nfl.com are blocked from the thread's network.

## The passer under pressure (value model engine fix, 2026-12-11)

The target: the agreed queue row "QB under pressure" (value model topic 6, fix the engine): a passer's play under pressure paid nothing in the value tables (Pocket Presence, Composure and Throw on the Move together 0.00 a step on the 12-07 tables, 0.19 on the 12-10 ones) where real play paid 1.85 points a game a step; and lane D1's leftover, a throw he is hit on picked 2.3% of the time against a real 4.35%. Built over main a416c75 beside lane D2 (the long dropback), which keeps the throwaway, the scramble and the break-out; this lane keeps the throw's miss under pressure and under a hit, the eyes, the feel and the escape. Every size is proposed, not confirmed.

How it was measured: `match_check` with `AFM_QBPRESS=1` (new: passers under pressure against nflverse 2023-25 with the participation data's pressure, below) and `AFM_RUSH=1` on the NFL test league (2,976 games, seed 1) and the FBS and high school ones (3,000); `ab_check` on the NFL's typical team (4,000 games an arm, a passer 15 under his level's typical starter against one 15 over, now with expected points a dropback, a pressured dropback and a clean one, `qb_press_epa`, `qb_clean_epa`); one build with temporary knobs for the sizes.

**The real number was wrong first.** The 1.85 came from `scripts/value_real.py` on 2022-24, and nflverse's 2022 participation data flags no sack as pressured (2023-25 flag 99.9% of them): in 2022 every pressured dropback was a throw or a scramble, so the passers' pressured seasons were spread by which year they played. Read on 2023-25 with every sack counted as pressured (`data/real-world/qb_pressure.json`, `data/real-world/scripts/qb_pressure.py`; 107 passer seasons of 250 or more charted dropbacks): a pressure is 30.0% of dropbacks, 22.1% of them sacks and 7.6% scrambles, worth -0.36 expected points against +0.19 for a clean one. A step under pressure is 1.02 points a game (true spread 0.096 a dropback over 10.5 a game; a bootstrap puts it between 0.6 and 1.3), not 1.85, and a step in a clean pocket 1.89 (1.75). The two go together: with the luck taken out a passer's clean and pressured play agree at 0.69 (0.42 to 1.05), and his throws under pressure agree with his clean ones at 0.98, so throwing under pressure is mostly the same skill as throwing clean. What is his own under pressure is about 0.73 a step, and most of it is the sack: a pressure becomes a sack 4.1 points more or less often a step (0.60 points a game; it was 0.91 on PFR's spread), and only a third of that goes with his clean play (-0.34). Hit as he throws from the pocket (not thrown away, not a screen) he completes 47.0% and is picked 4.85% (67.8% and 2.27% when not hit), twice as often at every depth past the line. `value_real.json` and `docs/value-vs-real.md` carry the corrected numbers.

**What was wrong in the engine:**

- **A hit throw went wide of everyone.** Lane D1 made the hit widen the throw's miss (2.1 times its poise term), so a hit throw was completed at the real rate, but a ball that misses that wide lands where nobody can play it: picked 2.5% of the time, no more than a clean throw, where a real hit throw flutters or dies short and the man trailing the route or under it takes it. At FBS and in high school, where the throw's miss is wider to start with, the same widening left hit throws completed 37% and 30%.
- **The good side of each rating was capped or nearly flat.** His eyes on the move (Composure) kept 3 in 100 more a point to a cap of 99 in 100, reached 8 points over his level's typical starter, so a passer past that kept no more; his feel for a free man outside his eyes (Pocket Presence) grew a tenth a 10 points; and Throw on the Move read his own rating on one line, 0.2% of the miss a point, so a passer 15 under the typical one missed 3% wider on the move.

**What's built** (`game/scrimmage.rs`; how it works in `docs/reference/how-it-works/match-engine.md`, "The quarterback: reads, decisions, the throw"):

- **The hit takes speed off the ball** (`throw`, `HIT_SHORT` 0.35, `HIT_HANG` 1.5, `HIT_ARM` 0.5, `HIT_MISS` 2.1 to 1.6): after the miss is drawn, the ball comes down short of its spot by 0.35 of the throw for a hit of the force his level's strip reads (`STRIP_SACK_FORCE` at the level's scale), more for a harder hit up to twice that, at most 0.6, and hangs 1.5 times that share of its flight longer; a man still on his block gets an arm on him, half that force at least; a passer with more poise than his level's typical starter takes less off it, as with the miss. The miss itself is smaller, since the short ball now carries part of it.
- **His feel for the blind side on a log scale** (`quarterback`, `FEEL_SLOPE` 0.1 to 0.7): twice as often for a passer 10 points of Pocket Presence over his level's typical starter, half as often 10 under, the same for him.
- **His eyes on the move on log-odds** (`eyes_roll`, `EYES_POISE` 0.3 a point on a line to 1.6 a 10 points on log-odds): the same 75% for the typical starter and the same slope at him, 52% and 89% a spread under and over him at the NFL, and no rating makes it always or never.
- **Throw on the Move against his level's typical starter** (`throw`, `MOVE_MISS` 0.25, `MOVE_MISS_POINT` 0.002, `MOVE_SLOPE` 0.8): the typical starter's miss on the move is what it was at each level, so the levels keep their gap, and his own grows or shrinks e^(0.8) a 10 points under or over him: 30% wider 15 under, 3% wider 15 over (9% for him).

The league (main, then built; real NFL 2023-25 in brackets, the hit read as lane D1 counts it, `AFM_RUSH`):

| | NFL | FBS | high school |
|---|---|---|---|
| points a team game | 25.30, 25.11 (22.51) | 25.75, 25.68 | 23.30, 23.08 |
| sacks a team game | 2.26, 2.28 (2.41) | 2.19, 2.16 | 1.93, 1.92 |
| interceptions a team game | 0.687, 0.741 (0.756) | 0.600, 0.660 | 0.338, 0.383 |
| a hit throw completed | 46.1%, 47.0% (46.6%) | 37.0%, 43.8% | 29.6%, 41.0% |
| a hit throw intercepted | 2.50%, 4.27% (4.35%) | 2.10%, 3.87% | 2.01%, 3.59% |
| CPOE, points | 0.02, 0.11 | -0.67, 0.07 | -0.56, 1.42 |

A hit throw is now picked at the real rate and completed as before at the NFL, and FBS and high school hit throws are completed about as much less than the NFL's as their other throws are. The picks add 0.05 to 0.06 interceptions a team game at every level, toward real at the NFL. Sacks barely move. High school CPOE sits at +1.4 since its expected-completion model (`XCOMP`) was fitted when hit throws were completed 30%; `xcomp_fit` again with the next lane that moves completions there.

The ratings (`ab_check`, the NFL's typical team; a passer 15 under his level's typical starter, typical, 15 over; main, then built):

| | main | built |
|---|---|---|
| Pocket Presence: sacks a pressured dropback | 29.2%, 25.5%, 24.5% | 29.7%, 25.8%, 23.8% |
| Pocket Presence: expected points a dropback | 0.062, 0.085, 0.093 | 0.039, 0.064, 0.073 |
| Composure: sacks a pressured dropback | 28.9%, 25.5%, 24.0% | 29.1%, 25.8%, 24.3% |
| Composure: completion under pressure | 56.2%, 57.2%, 58.8% | 57.6%, 58.7%, 59.5% |
| Composure: expected points a dropback | 0.056, 0.085, 0.100 | 0.031, 0.064, 0.076 |
| Throw on the Move: completion on the move | 59.1%, 59.4%, 60.5% | 54.8%, 58.6%, 60.3% |
| Throw on the Move: expected points a dropback | 0.083, 0.085, 0.088 | 0.059, 0.064, 0.066 |

(The typical team's expected points a dropback fall 0.021 with the hit throw's picks. "Completion on the move" read scrambles before, which carry no throw, so it was always empty; it reads the throws on the move now.)

- **What they are worth**: a step (the starters' spread, 5.6, 6.3 and 6.0 points) times the average slope over the 30 points, at 35.6 dropbacks a team game: Pocket Presence 0.21 points a game on main and 0.23 built, Composure 0.33 and 0.34, Throw on the Move 0.04 and 0.05, so 0.58 on main and 0.61 built, against 0.73 real for what is a passer's own under pressure (1.02 with what goes with his clean play). The 12-10 value tables read 0.19: they were measured before lane D1 made the four-man rush win late and doubled the test league's sacks, and most of these ratings' worth is in the sacks. The nightly value tables (lane VM3) measure them again on this code.
- **The sacks**: a step of the two ratings moves a pressure's sack 2.1 points (real 4.1 a step between passers, from every skill): Pocket Presence's swing grows a quarter (-5.93 points against -4.68), and its good side now counts (-2.0 points against -1.0). The passers' sacks a pressure in all spread like real ones on the test league (true spread 0.051, real 0.041), from all their ratings together.
- **The good side still pays less than the poor side**: 15 over the typical starter gains about a third of what 15 under loses, on every rating. A little of that is real: real starters' sacks a pressure run from 17% at the 5th percentile to 42% at the 95th around PFR's 28%, a little further on the poor side. More of it is that a good passer who sees the rush has little to do with his time: the throwaway, lane D2's, is still at a sixth of real. The +15 arm also reaches the 99 cap for most NFL starters (86.9 on average), so it is nearer +12.

What it doesn't fix (in `GAPS.md`, each proposed, not confirmed):

- **The throwaway** (lane D2): the way out a good passer uses most once he has seen the rush.
- **The test league's passers are spread twice as wide as real ones** and their skills move together: clean expected points a dropback 0.181 a passer with the luck out (real 0.077), and clean with pressured play at 0.99 (0.69), so `AFM_QBPRESS`'s "step under pressure" reads 1.82 points a game there (real 1.02). The world's own passers weren't read.

## Third down as a passing down (realism audit item 11, lane D3, 2026-12-11)

The ask: the drive-scoring trace (above) put third down among the causes: the engine played it like first down, with no extra pressure and a passer who didn't wait for the sticks (Cain's "agree" of 2026-12-10). Make it a passing down for the defense (more blitzes and hits) and for the passer (routes past the sticks). Game planning lane GP5's parts (stunts, slides, simulated pressure, the mix of blitzes) are untouched, and the zones at the sticks are lane D4. Measured on `match_check nfl 2976 1` (main 9ae80a4's engine) against nflverse's 2023-25 regular seasons with FTN's charting and Next Gen Stats (dropbacks outside the red zone at 10-90% to win, engine games within 14 points; the scripts in the project folder at `afm/third-down-d3/`).

**What was wrong.** On main third down was the least pressured down, the reverse of real:

| a dropback | 1st | 2nd | 3rd, 1-3 | 3rd, 4-6 | 3rd, 7+ |
|---|---|---|---|---|---|
| sacked, engine | 8.4% | 7.3% | 4.3% | 4.4% | 5.9% |
| sacked, real | 5.2% | 5.7% | 7.9% | 10.5% | 10.9% |
| hit, engine | 18.2% | 16.7% | 12.7% | 11.6% | 14.0% |
| hit, real | 12.3% | 13.1% | 16.4% | 21.5% | 22.4% |

Three causes, each read on the play log:
- The calls. Coordinators sent five or more as often on third down as on first (19% to 31%; real 22.7% to 42.9%, most on third and 7 to 9) and played man no more often (31% to 42%; real 52% to 59% on third and 9 or less). Only a flat 0.1 on third and 4 to 9 read the down.
- The rush. A rusher came off the ball the same way on every straight dropback. Real four-man rushes on straight dropbacks (no fake, no screen, no blitzer) are pressured 33.6% of the time on third down and 20-22% on first and second. About half of that is the passer holding the ball longer; the rest is the rush itself: thrown at the same time after the snap, third-down throws are pressured about 1.3 times as often (at 2.5-3.0 s 23.7% against 18.1%), as rushers who needn't play the run pin their ears back. On the engine they were pressured as often at every time on every down.
- The passer. He threw to the first open man whether or not the catch reached the sticks: third-down throws went past the sticks less often than real (37% on third and 7 or more, real 44%; 60% at 4-6, real 68%), his checkdowns were flat by distance (14% to 18%; FTN 9% to 27%, rising with it) and his clean throws came out at 2.1-2.3 s on third down (real 2.3-2.5 s, 0.3 s later than on early downs on straight dropbacks).

On main the play action rush ran far over real on every down (below), so first and second down were sacked more than real while third down was sacked half as often.

**What changed** (sizes proposed, not confirmed):
- The coordinator's call (`game/calling.rs`, `third_lean`, `THIRD_RUSH`, `THIRD_MAN`): on third and fourth down the blitz chance leans on the odds by -0.25, 0.4, 1.35 and 0.27 at 1-3, 4-6, 7-9 and 10+ yards to go (the flat 0.1 is gone), and man coverages by 0.65, 0.85, 0.8 and 0, sized as the gap between the test league's calls and real coordinators'. The shells' long and short terms stay.
- The rush (`game/sim.rs`, `engage`, `EARS_BACK`; `game/scrimmage.rs`, `passing_down`): a rusher not held by a fake adds 15 points to his get-off times the defense's certainty of a pass. The certainty is the level's real pass rate in that down, distance, score and clock (`tables::real_pass_rate`), from nothing at 0.75 to all of it at 0.88: full on third and 4 or more (real NFL offenses pass 88-90% of the time there) and in a late chase, nothing on first and 10 (44%) or third and short (66%). It goes through the get-off he already has, so the rep against his blocker still decides.
- The passer (`game/scrimmage.rs`, `quarterback`, `sticks_need`, `STICKS_WAIT`, `STICKS_SPAN`, `STICKS_CLOCK`): on third and fourth down, before his clock, in the pocket and not under the gun, a man whose catch would come short of the line to gain needs up to 2.5 yards more window (full at 3 yards short, less nearer), on his reads, past them and as the checkdown in rhythm; on his clock he takes a checkdown short of the sticks up to 0.4 s later. Late, out of the pocket or under the gun he takes any man open, as before. At 0.8 the wait moved nothing: short men on third and long are often 3 or more yards open.

**Results on the NFL test league** (main, then the lane; real in brackets):

| | main | lane D3 | real |
|---|---|---|---|
| sacked: 3rd and 1-3, 4-6, 7+ | 4.3%, 4.4%, 5.9% | 5.8%, 6.3%, 9.8% | 7.9%, 10.5%, 10.9% |
| hit: 3rd and 1-3, 4-6, 7+ | 12.7%, 11.6%, 14.0% | 14.7%, 15.4%, 20.1% | 16.4%, 21.5%, 22.4% |
| five or more rushers: 3rd and 1-3, 4-6, 7-9, 10+ | 30.8%, 26.4%, 27.5%, 19.1% | 30.0%, 29.0%, 42.8%, 22.6% | 28.9%, 28.0%, 42.9%, 22.7% |
| man coverage, same | 42.1%, 36.1%, 33.3%, 31.2% | 59.1%, 57.3%, 53.5%, 32.2% | 58.6%, 57.7%, 52.2%, 30.4% |
| four-man straight dropbacks on 3rd: pressured, sacked; time to throw | 15.4%, 4.1%; 2.38 s | 22.0%, 6.4%; 2.44 s | NGS 33.6%, 10.9%; 2.88 s |
| completed: 3rd and 1-3, 4-6, 7+ | 68.2%, 67.3%, 63.4% | 67.5%, 65.9%, 62.8% | 62.9%, 60.3%, 60.7% |
| thrown past the sticks: 3rd and 1-3, 4-6, 7+ | 77.6%, 60.4%, 37.1% | 77.5%, 58.9%, 38.8% | 79.1%, 68.4%, 43.6% |
| checkdowns of throws, 3rd and 1-3, 4-6, 7-10, 11+ | 14.3%, 16.5%, 17.9%, 18.0% | 15.9%, 18.7%, 21.7%, 25.0% | FTN 8.8%, 9.6%, 13.3%, 26.9% |
| third downs converted | 42.4% | 40.9% | 39.8% |
| sacks a team game | 2.38 | 2.66 | 2.41 |
| points a team game | 25.36 | 25.06 | 22.51 |

**Drives** (the trace's `analyze.py` on the play log): drives that don't end the half score 44.2% of the time (main 45.2%, real 42.0%), a set of downs converts 69.8% (70.6%, real 67.4%), a team game has 2.87 touchdowns (2.92, 2.43) and 3.38 punts (3.21, 3.65). Most of it came with the calls and the rush (the first build: 44.1%); the passer's wait changed the shape of third down (checkdowns now rise with the distance, more sacks and throws past the sticks on third and long) but not the drives. What is left of the excess: the zones at the sticks (lane D4: a short catch on third and 7 or more converts 30% of the time, real 23%), the penalties and the fourth-down calls the trace found.

**Why sacks now run over real.** The play action rush was already far over real on main and is untouched: four-man rushes behind a fake are pressured 44.6% of the time and sacked 12.7% (real 27.7% and 4.7%, nflverse 2023-25 with FTN and Next Gen Stats), so first down is sacked 8.2% of dropbacks (real 5.2%). Third down's sacks now come closer to real, so the total runs 10% over (2.66 a team game, real 2.41). Its own lane, built 2026-12-20 ("Play action protection" below).

**What is still short on third down.** A four-man rush on a straight dropback is pressured 22.0% of the time (real 33.6%) and sacked 6.4% (10.9%), and the passer still throws by 2.44 s (real 2.88 s): the four-man rush is short on straight dropbacks on every down (first down 14.3% pressured, real 20.4%), so the gap is the rush on straight dropbacks, not the down (`GAPS.md`). Checkdowns at short and medium distances run high (16% to 19%, real 9% to 10%): with the zones sitting at the same depths on every down, the man underneath is open early. Third-down completion is still 3 to 5 points over real, which lane D4's zones at the sticks are for.

**Other levels** (`match_check fbs 3000 1`, `hs 2000 1`, main then the lane): the FBS test league's third downs go from 42.0% converted to 40.7% (cfbfastR 40.3%), sacks from 2.19 a team game to 2.39 (2.00) and points from 25.56 to 25.14 (26.97); the high school one's third downs from 41.7% to 40.2%, sacks from 1.92 to 2.09 (MaxPreps 1.08) and points from 23.16 to 22.90 (26.39). The real pass rate the rush reads is each level's own table (college's for college and high school). The coordinator's leans are the NFL's at every level, with no real college or high school count by down. CPOE stays inside a point (NFL +0.46), so the expected-completion model isn't refitted, and the band test passes (NFL 25.81 points, CPOE -0.70; FBS 25.81, CPOE +1.05).

**What else it touches.** The same code runs at every level and in every league, in every game the world plays, so passers' lines, the sack ladders and third-down rates move with it. The value tables are measured again by the nightly check; the roster lean's weights, the fit scores, the call table and the analysts' models are not rebuilt (`GAPS.md`, "Tables measured before the even run block"). `match_check`'s `AFM_PLAYLOG` now also writes each play's blitz, man coverage, hit, pressure, time to throw, scramble, rushers and play action.

## Weight in the pass rush (the pass rush weight lane, 2026-12-20)

The weight trace (`docs/trials/weight-lane-trace.md`) found that the run side already pays weight at about real, and the cost sits in the pass rush: at the same ratings a heavier edge lost pressures and sacks many times faster than real heavier edges, and a heavier tackle about twice as fast. Three causes, each fixed where it starts (`game/scrimmage.rs`, `game/sim.rs`):

- **The old weight cut on an edge's reach** (`WEIGHT_REACH`, bug 358). Sized when heavy power rushers finished too many sacks; the lanes since took that away on their own, so the cut alone made a heavy edge's pressures turn into sacks 5.5 times slower than real. Removed: an edge's reach to the passer reads no weight.
- **An edge's bull rush stayed at the inside pace.** The four-man rush lane gave an edge's won speed or finesse rep the arc race to the passer, but a won bull rush from 4 to 5 yards wide still came at him at the pocket's give for an inside man (0.8 to 1.3 yards a second). Heavier and stronger edges pick the bull rush more, so they won more and got home less: on main 15 points more Power Rush either way cost an edge 1.45 pts of pressures a rush snap. Now a won bull rush walks the tackle back on top of the pocket's give, up to `EDGE_BULL_WALK` 1.3 yards a second at a full win (the arc race's pace for the typical NFL edge). It is won with power, so it reads no top speed. A double team or a fooled rusher gets none of it.
- **The tackle's two-gap step was oversized** (`TWO_GAP`, bug 285). Sized at 2.7 when that gave real's slope; the lanes since made the first step worth more, so 2.7 gave 1.7 times real's pressures and 2.6 times its sacks. Now 2.2.

Sizes proposed, not confirmed.

**Results** (`ab_check edge_weight` and `dt_weight nfl 4000 1`, 243 to 285 lb edges and the same span for tackles; per 10 lb, points of a defense snap; pure keeps his ratings, as recruited is the generator's man at the same overall; real from `ab_real.json`):

| per 10 lb | main | this lane | real |
|---|---|---|---|
| edge pressures, pure | -0.33 | -0.24 | -0.02 (-0.13 to +0.08) |
| edge sacks, pure | -0.26 | -0.07 | -0.03 (-0.06 to +0.01) |
| edge sacks a pressure, pure | -2.79 | -0.05 | -0.49 (-1.26 to +0.28) |
| edge pressures, as recruited | -0.76 | -0.44 | +0.01 (-0.11 to +0.12) |
| edge sacks, as recruited | -0.41 | -0.14 | -0.02 (-0.06 to +0.02) |
| edge sacks a pressure, as recruited | -3.06 | -0.23 | -0.62 (-1.42 to +0.18) |
| tackle pressures, pure | -0.38 | -0.28 | -0.22 (-0.29 to -0.14) |
| tackle sacks, pure | -0.16 | -0.12 | -0.06 (-0.08 to -0.04) |
| tackle pressures, as recruited | -0.22 | -0.11 | -0.21 (-0.29 to -0.13) |
| tackle sacks, as recruited | -0.10 | -0.06 | -0.06 (-0.08 to -0.03) |

Edges' sacks a pressure are now at real; their sacks a snap pure sit at the band's edge. The edges' pressures left over come from the pure twin's slower forty and turn (with a heavier man's body reads held at the typical edge's weight they fall -0.09, inside the band): the same frame question as the value row, its own lane. The tackles can't fit both arms: the two-gap step moves pure and as recruited the same way, and 2.2 puts two of four rows in the band and the others at 0.5 and 2.1 times real (main: one in four).

**Other levels** (no real slopes; per 42 lb, pure). FBS: edges' pressures -0.92 to -0.60 pts, sacks -0.28 to +0.01, sacks a pressure -2.3 to +2.3 (heavier college edges now finish a little more: checked below); tackles' pressures -1.16 to -1.03, sacks -0.28 to -0.26. High school: edges -0.36 to -0.24, -0.16 to -0.07, -2.6 to -0.3; tackles -0.58 to -0.54, -0.10 to -0.09.

**League totals** (`match_check <level> 2000 3`, main then this lane): NFL sacks 2.77 to 2.92 a team game (real 2.41), pressure rate 0.275 to 0.283 (0.222), points 25.23 to 25.29; dropbacks without play action sacked 6.5% to 6.7% (7.3%), with play action 14.9% to 16.5% (6.6%). FBS sacks 2.44 to 2.55 (cfbfastR 2.00), points 26.62 to 26.14. High school sacks 2.25 to 2.34, points 21.76 to 21.40. The play action rush was already far over real and is the most of the sacks over real.

**The freak tail** (`freak_check 10 86-89`, main then this lane): edges' sacks a pressure 26.2% to 27.3% (real 27.4%); the top 1% of edge sack seasons 42.0 to 39.5 sacks (real 17.5) and seasons of 20 or more 129 to 165 a 1,000 (real 2): the tail was far over real on main too.

**Heavier college edges' finish, checked** (2026-12-20, `ab_check edge_weight fbs 4000 1` on main after this lane, with scratch rows split by how each pressure came; nothing in the engine changed). No public college source counts pressures (only PFF, paid; CFBD, cfbfastR and Sports Reference keep sacks), so the target is the NFL's real slope, the same act between a rusher and a passer: sacks a pressure -0.49 pts a 10 lb (-1.26 to +0.28). FBS pure is +0.57 (+0.47 to +0.67) a 10 lb, over that band, but it is not the finish:

- Sacks a snap don't move with weight at FBS (+0.008 pts per 42 lb, -0.016 to +0.033), as real's (-0.03 a 10 lb). The ratio rises because a heavier edge's pressures fall (-0.62 pts a defense snap per 42 lb, real about flat), most of them hurries.
- About 40% of the rise is quick throws: the share of his pressures on balls out under 2.5 s, which can't end in a sack, falls from 21.4% to 16.3%. On the dropbacks where the ball wasn't out by 2.5 s the slope is +1.43 per 42 lb (+0.34 a 10 lb, the band's edge); at the NFL it is -1.14.
- Split by how he got there, a heavier edge finishes less after a won bull rush (-3.3) and after a won speed or finesse rep (-2.9); the rise is all in pressures without a won rep (13.1% to 17.5%), mostly men still on their block near the passer.
- The bull rush walk (`EDGE_BULL_WALK`) is about a fifth of it: with it off the slope is +1.87 per 42 lb, and sacks a snap fall -0.17.

So a cut on the finish would only move the sacks off real. What is left is the pressures a heavier man loses with the same ratings, at both levels (NFL -0.25 a 10 lb, real -0.02), the leftover named above. As recruited, FBS's heavier group (246 against 239 lb at the same overall) sacks more (+0.30 pts a rush snap), from the generator's draw: at the same overall it has more Hand Use (+5.1) and Motor (+5.6) and less speed (-8.3).

**Read again at each level's own weights** (2026-12-20, `ab_check edge_weight fbs|hs 4000 1` on main 9926d0c plus the A/B tool's level-right weights; nothing in the engine changed). The as-recruited groups above were mixed: until 2026-12-20 they were fixed NFL ranges, which 91% of FBS heavy edges and every high school group couldn't fill, so those men kept the league's own man. The pure arms also set every man to the NFL's pounds (264 lb typical). Now both read his level's men at his position and overall (`Knob::RecruitTail`, `Knob::AtLevel`):

- FBS pure: 228 / 242 / 256 lb. Per 28 lb: pressures a rush snap -0.85 pts (-0.97 to -0.73), a defense snap -0.40, sacks a defense snap -0.004 (no clear effect), sacks a pressure +1.26 (+0.82 to +1.71). A 10 lb: pressures -0.14 a defense snap and sacks a pressure +0.45, about the same as before; it now reads where FBS edges are.
- FBS as recruited: 230 against 257 lb. The heavier group sacks more, +0.37 pts a rush snap (+0.31 to +0.43), on the same pressures (+0.05, no clear effect): power rush wins +3.6 pts, speed rush wins -1.0, sacks a pressure +3.0. At the same overall the generator gives it Strength +13.7, Lower Body +13.6, Balance +7.2 and Anticipation +4.8, against Speed -11.7, Anchor -6.4 and Agility -3.4. The Hand Use (+5.1) and Motor (+5.6) gaps above were the mix, not the draw.
- High school pure: 184 / 197 / 210 lb (264 before). Per 26 lb: pressures a rush snap -0.33 pts (-0.46 to -0.19), sacks a defense snap -0.02 and sacks a pressure +0.20 (both no clear effect).
- High school as recruited: 186 against 211 lb. Pressures a rush snap -0.20 pts (-0.33 to -0.08); sacks a defense snap +0.01 and sacks a pressure +0.23 (both no clear effect). The draw: Speed -11.0, Strength +8.8, Lower Body +8.6, Balance +4.1, Pursuit +3.5.

**The A/B tool's other body numbers read at each level's own men too** (2026-12-21, `ab_check` only; nothing in the engine changed, no result changes at the NFL). Heights, arms and drills (forty, split, cone, shuttle, bench) in the pure arms, the matchup grids and the position swaps were the NFL's numbers at every level, so a high school corner's "typical" height was 5'11. Now every set body number is the NFL's number read as the same spreads from his level's typical man at his position and overall (`Knob::AtLevel`, `run.rs` `set`): a high school corner's three heights are 5'5 7/8 / 5'8 / 5'11 1/8. Results already published at FBS and high school for height, arm and drill tests were read at NFL marks: read them again with the next run.

## Play action protection (2026-12-20)

On main a passer behind a run fake was sacked 16.5% of the time on the NFL test league (real 6.6%, nflverse with FTN 2024) and pressured 2.24 times as often as on a straight drop (real 1.19), so play action lost 0.006 expected points a dropback (real +0.149) and most of the league's sacks over real came from it. A trace of each pressure on four-man rushes (who was nearest, free or in a block and with whom, and each rusher's ground to the passer every half second) found two causes in the fake's protection, each fixed where it starts (`game/scrimmage.rs`). Sizes proposed, not confirmed.

- **The half-slide's far side was paired a gap off** (`pa_protection`). Each far-side lineman took the man nearest his gap in turn from the center out, so with the far A gap empty the center took the 3-technique, the guard the end and the tackle nobody: an end beating a guard was the nearest man on 16.4% of four-man play action rushes (2.6% on a straight drop). Now the far side's gaps (each lineman's spot 0.7 yards away from the fake, `SLIDE_GAP`) are paired with the rushers there in order across the formation (`pair_in_order`, the standard protection's pairing), and the fake side's guard and tackle are paired with the down linemen over them the same way. Alone: play action sacked 16.5% to 14.2%.
- **The line kicked back while the ends played the run** (the `Job::PassBlock` step, `SHOW_SET`). A rusher still fooled by the fake plays the run at the line (`fooled_until`), but his blocker took his vertical set against a man coming round the edge (`set_spot`) as on any drop, so the two never met and a bitten end stood unblocked beside the mesh when he read the pass; switching the fooled rusher's run play off cut play action's sacks from 14.2% to 11.1%, so the fake's hold was helping the rush. Now against a man still playing the run the lineman meets him at the line, half a yard off him toward the passer and never past his pass set's limit, and takes his vertical set once the man reads the pass: the firm set of real run-action protection. 0.2 and 0.5 yards gave the same sacks, 1.0 a tenth more. Not on the boot, whose line blocks the run away from the roll.

**Results** (`match_check <level> 2000 3`, main e91554a then this lane; real NFL):

| | main | this lane | real |
|---|---|---|---|
| NFL play action sacked | 16.5% | 11.1% | 6.6% |
| NFL straight drop sacked | 6.7% | 6.8% | 7.3% |
| NFL boots sacked | 6.8% | 6.9% | 5.7% |
| NFL pressure, play action against none | 2.24 | 1.58 | 1.19 |
| NFL EPA a dropback, play action | -0.006 | +0.124 | +0.149 |
| NFL EPA a dropback, no play action | +0.085 | +0.092 | +0.031 |
| NFL sacks a team game | 2.92 | 2.47 | 2.41 |
| NFL pressure rate | 0.283 | 0.245 | 0.222 |
| NFL points a team game | 25.29 | 26.05 | 22.51 |
| FBS play action sacked | 12.4% | 9.9% | |
| FBS straight drop sacked | 7.4% | 7.4% | |
| FBS sacks a team game | 2.55 | 2.32 | 2.00 (cfbfastR) |
| FBS points a team game | 26.14 | 26.75 | 27.0 |
| High school play action sacked | 11.2% | 9.7% | |
| High school straight drop sacked | 10.3% | 10.1% | |
| High school sacks a team game | 2.34 | 2.22 | |
| High school points a team game | 21.40 | 21.89 | 25.9 (MaxPreps) |

On seed 1 the NFL goes 15.8% to 10.5% on play action and 2.86 to 2.39 sacks a team game. First down's four-man rushes outside the red zone (the cell D3 read; real nflverse 2023-25 with FTN and Next Gen Stats): behind a fake pressured 48.6% to 29.1% (real 27.7%) and sacked 15.6% to 8.0% (4.7%); straight 16.1% and 3.9% before and after (20.4% and 5.0%).

**What is left.** Second by second a fake's rush now comes slower than a straight drop's (an end's ground to the passer at 2.5 s 4.4 yards against 3.9), but play action plays last longer (2.70 s to throw on first down against 2.19), so more of them meet the rush, and a pressure behind a fake becomes a sack 27% of the time (straight 24%, real 17% and 25%): the engine's passer throws the ball away under pressure 1.5% of the time on either, real passers far more, which long plays feel most (`GAPS.md`, "NFL and FBS passing run over real": throwaways a sixth of real). Points rise 0.5 to 0.8 a team game at every level as play action now gains what real play action does; NFL scoring was already over real (realism audit item 16). The call table's play-action rows, the roster lean's weights and the fit scores are not rebuilt; the value tables are measured again by the nightly check.

**What else it touches.** The same protection runs at every level and in every league, in every game the world plays, so passers' sack lines, the edges' and tackles' sack ladders and the offensive linemen's pressures allowed move with it.

## Heavier edges' pressures (the heavy edges lane, 2026-12-20)

What the weight lane and the finish check left: at the same ratings a heavier edge lost pressures 12 times as fast as real heavier edges at the same draft slot (NFL -0.25 pts a defense snap a 10 lb, real -0.02, band -0.13 to +0.08), most of them hurries. Traced on `ab_check edge_weight nfl` (243 / 264 / 285 lb, pure) with scratch switches that held one weight read at a time at the typical edge's 264 lb (2,000 games an arm; per 42 lb, main -1.04 pts):

| held at the typical edge's weight | pressures a defense snap, per 42 lb |
|---|---|
| nothing (main) | -1.04 |
| his Dynamic Links (as weight moves them) | -0.60 |
| Bend alone | -0.80 |
| Get-off alone | -0.96 |
| the race up the arc's pace (his top speed in it) | -0.84 |
| his move pick (his mass in the power move, for the pick only) | -0.87 |
| his burst and grip on the rush (`rush_feet`) | -0.97 |
| his top speed when free on the rush | -1.01 |
| all of them | -0.15 (in the band) |

Two causes, each fixed where it starts (sizes proposed, not confirmed):

- **Bend read his raw forty** (`links.rs`, `Part::SpeedForSize`). A link's speed part was his forty at his own weight against the position's combine, so 21 lb more at the same ratings, 0.07 s more forty, took Bend from an edge the way a slower man loses it. Bend now reads his speed for his size: his forty run at his position's mean combine weight, the way scouts read a big man's forty. Burner and Battering ram still read the raw forty (top speed and momentum are what they are). Bend's flexibility and balance parts are unchanged.
- **The race up the arc ran at his own top speed** (`sim.rs`, `arc_speed`). The pair runs the arc together, at the rep's pace, the blocker's kick as much as the rusher's feet, and a faster rusher's edge is already in the rep (his Speed and Bend in the speed move). It now runs at the top speed of the typical man at his position and level, as tired as he is, as `EDGE_BULL_WALK` reads none.

His move pick is left as it is: a heavier man picks the bull rush more, as real ones do. His burst on the rush keeps his own weight: reading every edge's feet at the typical edge's weight failed Cain's freak check in the edge lane (light edges out of the top seasons).

**Results** (`ab_check <test> nfl 4000 1`, main then this lane; per 10 lb or 0.1 s, points of a defense snap; real from `ab_real.json`):

| | main | this lane | real |
|---|---|---|---|
| edge pressures a 10 lb, pure | -0.25 | -0.13 | -0.02 (-0.13 to +0.08) |
| edge sacks a 10 lb, pure | -0.07 | -0.03 | -0.03 (-0.06 to +0.01) |
| edge hurries a 10 lb, pure | -0.10 | -0.05 | -0.01 (-0.06 to +0.03) |
| edge sacks a pressure a 10 lb, pure | -0.08 | +0.15 | -0.49 (-1.26 to +0.28) |
| edge pressures a 10 lb, as recruited | -0.48 | -0.29 | +0.01 (-0.11 to +0.12) |
| edge sacks a pressure a 10 lb, as recruited | -0.24 | -0.01 | -0.62 (-1.42 to +0.18) |
| edge pressures a 0.1 s faster forty, pure | +0.36 | +0.25 | +0.04 (-0.08 to +0.15) |
| edge sacks a 0.1 s faster forty, pure | +0.16 | +0.12 | +0.03 (-0.01 to +0.06) |
| edge pressures a 0.1 s faster forty, as recruited | +0.35 | +0.23 | +0.12 (+0.02 to +0.21) |

Pure, the edge's pressures, sacks, hurries and sacks a pressure are all inside the real band now. As recruited (the generator's heavier man at the same overall, 16 points stronger and 10 slower) he still loses pressures, and an edge's forty still buys about 6 times the pressures real forties buy at the same draft slot (2 times as recruited): the speed rush's own price, left over.

**Over today's main** (16cf2e6: play action protection and the A/B tool's own weights at each level; 2,000 games an arm, main then this lane, per 10 lb). NFL pure: pressures -0.27 to -0.16 (just outside the band's -0.13 end), sacks -0.07 (outside the band) to -0.035 (inside), sacks a pressure -0.05 to +0.11. NFL as recruited (256 against 283 lb): pressures -0.37 to -0.19. FBS pure at its own 228 / 242 / 256 lb: pressures -0.14 to -0.10, sacks flat both, sacks a pressure +0.45 to +0.34 (FBS has no public pressure count; the NFL's real is the target).

**Over main 82c48c2** (also the heavier men's draw fix, which stopped the generator drawing heavier men too strong inside a position; this lane, 16,000 games an arm, per 10 lb). NFL pure: pressures -0.15 (just outside the band's -0.13 end), sacks -0.03 and sacks a pressure +0.13 (both inside). NFL as recruited (256 against 282 lb): pressures -0.07, inside the real band now; sacks +0.03 (at the band's edge); sacks a pressure +0.79 (real -0.62, over: the heavier recruited man finishes more of his pressures).

**Over main 21ab3e2** (also sacks through a block and passers escaping the pocket; this lane, 16,000 games an arm, per 10 lb). NFL pure: pressures -0.14 (just outside the band's -0.13 end), sacks -0.05, hurries -0.07, sacks a pressure -0.49 (real -0.49). As recruited (256 against 282 lb): pressures -0.07, sacks -0.04, hurries -0.04, sacks a pressure -0.51, every one inside the real band.

**Other levels** (2,000 games an arm, per 42 lb, pure, main then this lane, at the NFL's 243 / 264 / 285 lb before the A/B tool read each level's own weights). FBS: edges' pressures -0.62 to -0.51 pts, sacks flat (+0.01), sacks a pressure +2.3 to +2.0. High school: pressures -0.24 to -0.25, sacks -0.07 to -0.05, sacks a pressure -0.3 to +0.2 (flat). Defensive tackles (`dt_weight nfl`, per 10 lb): pressures -0.28 pure and -0.09 as recruited, sacks -0.12 and -0.05 (main -0.28, -0.11, -0.12, -0.06): Bend barely reaches them.

**League totals** (`match_check <level> 2000 3`, main then this lane): NFL sacks 2.92 to 2.93 a team game (real 2.41), pressure rate 0.283 to 0.280 (0.222), points 25.29 to 25.07; FBS sacks 2.55 to 2.57, points 26.14 to 26.04; high school sacks 2.34 to 2.34, points 21.40 to 21.59.

**The freak tail** (`freak_check 10 86-89`, main then this lane; real 2018-25 edges): light edges (under 250 lb) in the top 10% of pressure seasons against their share 1.31 to 0.91 (real 0.83), 290 lb or more 0.79 to 0.93; sacks a pressure 27.1% both (real 27.4%); the top 1% of sack seasons 42.5 to 40.0 sacks (real 17.5) and seasons of 20 or more 164 to 159 a 1,000 (real 2), the tail still far over real as on main. The 6-0, 240 lb freak still ranks with the best on every seed (his best season in the top 0.2% to 4.4%, main 0.3% to 6.9%).

What else reads the cause: Bend is read for every position (a back's or receiver's tight turn at speed, `Agent::steer`), by college staffs and the services in a recruit's projected gifts (`links::gift`), by NFL clubs' grades and by your staff's read on the player page, so a heavier man with the same speed for his size now carries the same Bend everywhere.

## Throwing it away when the sack is coming (2026-12-20)

On main the NFL test league's passers threw the ball away 0.31 times a team game from the pocket (real 0.55, FTN 2022-24) and on 1.4% of their throws when pressured in the pocket (real 6.2%, FTN and Next Gen Stats 2023-25), and 32.1% of those pressured dropbacks ended in a sack (real 25.7% on Next Gen Stats' wider pressure). A trace of every pressured pocket dropback (which of the throwaway's checks held on each tenth of a second) found that on 94% of the sacks there was never a tick he could throw it away. Sizes proposed, not confirmed.

- **The cause.** Inside the pocket the throwaway waited for a rusher within 2.2 yards (with pressure over 0.4), or pressure over 0.6, while a free rusher who will reach him in half his release stops the flick (`flicked`, minor bug 138). A free man closing at full speed does that from about 4 yards, so the two never overlapped: by the time the rush read as "on him" he could no longer get it off, and he held it and went down. A man winning his block barely registered on the old read at all.
- **The fix** (`game/scrimmage.rs`, `quarterback`). He reads when the first man who can bring him down will be on him, with the read his move in the pocket already uses (`rush_eta`): a free rusher he sees or feels, or one far enough through his block to drag him down (`THROUGH_W`, 0.45, the sack's own mark, now named). When that is within 0.35 s for his level's typical starter, 0.2 s sooner a 10 points of Pocket Presence over his (`AWAY_SEE`, `AWAY_SEE_PP`), the play is dead to him: with nobody worth the throw he gets rid of it at the throwaway's old chance a tenth of a second, read from his Decisions (`THROW_AWAY_DECIDE`), so a poor decider still holds it and takes some of those sacks. The old distance reads are gone; keeping them beside the new one changed nothing (2,000 NFL games: the same throwaways and sacks to the second decimal). On the play action branch 0.3, 0.35, 0.4, 0.6 and 0.8 s gave 0.51, 0.59, 0.71, 1.54 and 2.31 throwaways a team game from the pocket.

**Results** (`match_check <level> 2000 3` with `AFM_GAPS=1 AFM_QBPRESS=1`; main 16e9a7a, then this lane; real NFL 2021-25 unless marked):

| | before | this lane | real |
|---|---|---|---|
| NFL throwaways a team game, in the pocket | 0.31 | 0.58 | 0.55 |
| NFL throwaways a team game, out of it | 0.09 | 0.09 | 0.83 |
| NFL pressured in the pocket: sacked | 32.1% | 30.5% | 25.7% |
| NFL pressured in the pocket: thrown away, of throws | 1.4% | 4.4% | 6.2% |
| NFL throwaways inside the 5, of throws | 3.5% | 4.3% | 7.8% |
| NFL sacks a team game | 2.44 | 2.31 | 2.41 |
| NFL sacks a pressure (the book's pressure) | 0.275 | 0.262 | 0.283 (PFR) |
| NFL grounding flagged a team game | 0.029 | 0.051 | 0.080 |
| NFL completion | 65.8% | 65.1% | 64.5% |
| NFL EPA a dropback | 0.120 | 0.116 | 0.029 |
| NFL points a team game | 26.26 | 26.09 | 22.51 |
| FBS throwaways a team game, in the pocket | 0.36 | 0.64 | |
| FBS sacks a team game | 2.33 | 2.23 | 2.00 (cfbfastR) |
| FBS completion | 61.2% | 60.9% | 60.6% |
| FBS points a team game | 26.79 | 26.90 | 26.97 |
| High school throwaways a team game, in the pocket | 0.34 | 0.60 | |
| High school sacks a team game | 2.21 | 2.10 | |
| High school completion | 58.4% | 57.4% | |
| High school points a team game | 21.73 | 21.49 | 25.9 (MaxPreps) |

A pressure-free pocket keeps its throwaways at about real: the new ones come with a man about to get him, some before the book counts a pressure (a free man 4 yards off). Pocket Presence's worth under pressure is about where it was (a 10 points over the typical starter takes 0.057 off his sacks a pressure, 0.055 before).

**What is left.** Out of the pocket he throws it away on 13% to 15% of his throws (real 17.5%), but only 4% of the league's dropbacks get out of it (real 18.8%), so most of the throwaways still missing come with them (`GAPS.md`, "Few passers get out of the pocket"). In the pocket he is still sacked a little more than real once pressured, with the book's narrower pressure. High school points, already under real, fall 0.2 with the throwaways. The match engine test's bands hold (its NFL and FBS games). The value tables are measured again by the nightly check; the call table, the roster lean's weights and the fit scores are not rebuilt.

**What else it touches.** The same passer runs at every level and in every league, so passers' sack lines and incompletions, the rushers' sack ladders and the linemen's sacks allowed move a little with it.
## Separation from speed (2026-12-21)

After the travelling corner lane (PR 1265, `docs/trials/corner-speed-trace.md`) a fast receiver still came open far more than real ones do, so a corner's speed was still worth about 8 times the most real tracking allows, and receivers read about a yard more open at the catch than Next Gen Stats shows. Real first (Next Gen Stats 2018-25 joined to nflverse play-by-play, participation and the combine): a wide receiver's forty buys no separation against man at the same depth (-0.17 ± 0.10 yards a 0.1 s faster, 2023-25) and a little against zone (+0.23 ± 0.09); across men at the same air yards, +0.10 yards a 0.1 s (se 0.016). In the engine, twin games that moved one X's Speed and Acceleration by 8 (about 0.2 s of forty) on the same seeds (NFL seed 161, 10,000 pairs) gave him +0.48 yards against man on throws under 10 air yards and nothing against zone.

- **The cause.** The corner gave a burner the defense feared up to 3 yards more cushion, 6 in press man (a bail to soft press, S10a), so every short route of a fast man came open against man: the speed premium was the cushion, not the race. Next Gen Stats' cushion is the same for burners as for anyone (5.95 yards at a 4.20-4.35 forty, 6.02 at 4.42-4.50, `data/real-world/cb_speed.json`). Capping the defender's chase and the route's pace first (attempt 1) moved nothing, which is how the cushion was found.
- **The fix** (`game/scrimmage.rs`, `align_defense`). A known burner gets the cushion anyone gets, outside and in the slot. The defense still answers him with what it really uses: the single-high safety's lean and depth, the two-high shell, the travelling corner and the bracket.
- **Separation as Next Gen Stats keeps it** (`catch_point`). The play log's separation is now the yards to the defender nearest the receiver as the ball comes down, not to the defender nearest the ball. The old read ran 0.27 yards wide for wide receivers and 0.5 to 0.7 on throws past 10 yards, where the man nearest the spot is a safety coming over while the corner is on the receiver's hip. It only records: no game changes with it. The expected-completion, YAC and rush models (`XCOMP`, `XYAC`, `XRUSH`) were fitted again on it (the old weights read CPOE +0.3 to +2.0; `XRUSH` had drifted 0.2 to 0.4 yards a carry short with the run lanes since 2026-12-08).

**Results** (twins on NFL seed 161, 10,000 pairs; leagues `AFM_RECDIAG=1 match_check <level> <games> 1`, NFL 4,000, FBS 2,000, high school 1,000; main 970d959, then this lane; real NFL 2021-25 or Next Gen Stats 2018-25 unless marked):

| | before | this lane | real |
|---|---|---|---|
| X Speed and Acceleration +8: separation against man, under 10 air yards | +0.48 | +0.09 | about none |
| the same against man, every depth | +0.33 | +0.08 | none (-0.17 ± 0.10 a 0.1 s faster) |
| a corner's Speed and Acceleration: points allowed a game, a 0.1 s of forty | 0.31 | 0.26 | 0.04 at most |
| NFL wide receivers' separation | 3.78 | 3.53 | 2.88 |
| NFL tight ends' separation | 3.65 | 3.36 | 3.27 |
| NFL separation by air yards: under 0 / 0-9 / 10-19 / 20+ | 4.85 / 3.78 / 2.64 / 2.67 | 4.67 / 3.64 / 2.32 / 2.18 | 6.5 / 3.0 / 2.0 / 1.9 (wide receivers) |
| NFL pass yards a team game | 214.8 | 214.4 | 218.6 |
| NFL completion | 65.2% | 65.0% | 64.5% |
| NFL interceptions a team game | 0.70 | 0.73 | 0.76 |
| NFL points a team game | 24.85 | 24.98 | 22.51 |
| NFL Cover 1 robber, EPA a target | +0.208 | +0.144 | |
| FBS pass yards a team game | 209.1 | 209.2 | |
| FBS completion | 60.8% | 61.1% | 60.6% (cfbfastR) |
| FBS points a team game | 25.40 | 25.39 | 26.97 (cfbfastR) |
| High school pass yards a team game | 124.3 | 122.7 | |
| High school points a team game | 22.91 | 23.07 | 25.9 (MaxPreps) |

The separation rows before this lane are main's own read (the defender nearest the ball): about 0.27 yards of the wide receivers' drop is the new measure, the rest the cushion. League passing barely moves: the burner's cushion was a small share of all throws, and the play log's measure changes no game. Pass yards on these seeds sit 1.9% under real at the NFL, not 6%. Over main 9fcd417 (with the sacks-through-a-block and heavy linebacker lanes) the same NFL run reads 217.4 pass yards a team game (real 218.6), 64.6% complete, 25.24 points, and wide receivers 3.64 yards apart, tight ends 3.48; over main 21ab3e2 (with the pocket escape and ball speed lanes) 222.8 pass yards, 64.7%, 25.74 points, wide receivers 3.70, tight ends 3.68. The models were fitted again on that last tree.

**What is left.** Wide receivers are still about 0.65 yards too open, almost all of it on short throws against zone (0-5 air yards about 5.3 yards, real about 3.3), where the underneath zone defender is about 5 yards from the receiver when the ball is thrown (`GAPS.md`, "Receivers are open by a yard too much on short throws"). The spread is too wide at both ends: on the new measure 21% of targets are under a yard (Next Gen Stats' tight windows, 15.2% of the league's), so `match_check`'s contested share, which counts throws under a yard, now reads wide receivers at 22.7% of targets (FTN's charted contested balls 17.0%); the catch itself doesn't read the record, so no game changed with it. A corner's speed is still worth about 6.5 times real: his targets fall with his speed (-0.31 a game for 0.2 s), likely the passer's window reading his true closing speed, not traced. Sizes proposed, not confirmed.

**What else it touches.** The same engine runs at every level, so receivers' and corners' lines move a little, CPOE and YAC over expected read the refitted models (the Data section, the stat book, the tape's throw rows and growth from results' throw evidence, `expected_completion_at`), and the value tables measure again on the nightly run.
## Getting out of the pocket (the escape lane, 2026-12-21)

The ask: `GAPS.md`'s "Few passers get out of the pocket" (high), raised again by the throwaway lane: out of the pocket the NFL test league threw it away 0.09 times a team game (real 0.83), because few passers ever got there. Trace the cause and size the escapes, scrambles and rollouts against real. Measured with `match_check <level> <games> <seed>` and `AFM_GAPS=1` on main 616bd4c and on the lane, against nflverse's 2023-25 regular seasons with FTN's charting and Next Gen Stats' pressure (60,543 dropbacks). Every size is proposed, not confirmed.

**The real shape** (FTN 2023-25; screens and RPOs apart): a passer is out of the pocket on 18.8% of dropbacks, 10.7% pressured (36% of the pressured dropbacks) and 8.1% not. Play action is out on 32.8% of its dropbacks (7.2% of all of them; 37.5% under center, 26.6% from the gun), a dropback with no fake on 15.9%. Out of the pocket he runs on 25.6% of them, is sacked on 8.7% and throws it away on 17.5% of his throws; with no pressure 34% of them are runs, with pressure 19.5%.

**What was wrong** (a scratch trace of each pressured dropback's pocket, how it ended and why it didn't break out):
- **The way out came last.** Under the rush he weighed the step up and the slide first and looked for a way out only once neither bought him time (`pocket_move`), and by then the rush had shut it: 60% of the sacks in the pocket under pressure had come to that point, and on 43% of them both sides were shut (a free man near, 42%, or no time to get outside the box, 47%). He was out of the pocket on 4.5% of dropbacks, 3.4% pressured (real 10.7%).
- **The boot was a rare call.** It is one concept among the play-action calls and drew 6.5% of them (1.6% of dropbacks), where about a fifth of real play action is a boot or a naked roll ((0.328 - 0.159) / (1 - 0.159), play action's out-of-pocket share over a straight drop's).
- **Open grass ended the escape at once.** Out of the pocket, open grass in front of him made him run three times as readily from the moment he broke out (`run_on`, `RUN_READY`), while his eyes were downfield in the burst and no man had come open on the drill. With the way out weighed earlier, 86% to 94% of his runs out of the pocket began within a second of the break-out, and he ran on 52% of his dropbacks out there (real 25.6%).

**What changed** (`game/scrimmage.rs`, `pocket_move`, `quarterback`; `game/calling.rs`, `concept_weights`, `BOOT_CALL`):
- He takes the way out when it leaves him more time to spare than the move in the pocket would, as well as when no move buys him any. The way out is the one he had (a side with no free man near where he gets outside the box 0.3 s before the rush, `ESCAPE_MIN`); 0.1 s and -0.1 s there moved the share out of the pocket by under half a point, so it stays. Not once his throw is under way.
- Open grass counts for the run once the break-out's 0.6 s burst is done (`bursting`).
- The boot's weight among the play-action calls is 3.5 times what it was (`BOOT_CALL`; the gun's half stays): it draws 19% of the NFL test league's play action.
- `match_check` prints play action's and the straight drop's share out of the pocket against FTN's.

**Results** (main 616bd4c, then the lane; real NFL 2023-25 unless marked):

| | NFL seed 3, 2,000 games | NFL seed 1, 2,976 | real |
|---|---|---|---|
| out of the pocket, of dropbacks | 4.5%, 10.6% | 4.7%, 10.2% | 18.8% |
| pressured and out of it | 3.4%, 7.7% | 3.5%, 7.6% | 10.7% |
| pressured in the pocket | 20.9%, 18.2% | 20.5%, 17.9% | 19.3% |
| pressured in the pocket, sacked | 30.5%, 33.0% | 30.4%, 32.7% | 25.7% |
| play action out of the pocket | not read, 25.9% | not read, 25.3% | 32.8% |
| no play action out of the pocket | not read, 7.6% | not read, 7.4% | 15.9% |
| boots, of play action | 6.5%, 19.3% | 5.9%, 18.0% | about 20% |
| out of the pocket: sacked, scrambled | 2.8%, 54.8%; 2.7%, 26.6% | 2.2%, 59.0%; 2.5%, 30.3% | 8.7%, 25.6% |
| out of the pocket, EPA a dropback | 0.216, 0.284 | 0.287, 0.331 | 0.016 |
| scrambles a team game | 0.90, 1.02 | 1.02, 1.13 | 1.95 |
| throwaways a team game, in the pocket, out of it | 0.58, 0.09; 0.65, 0.25 | 0.59, 0.10; 0.67, 0.23 | 0.55, 0.83 |
| sacks a team game | 2.31, 2.26 | 2.30, 2.23 | 2.41 |
| sacks a pressure (the book's) | 0.262, 0.236 | 0.259, 0.235 | 0.283 (PFR) |
| interceptions a team game | 0.690, 0.626 | 0.727, 0.685 | 0.756 |
| yards an attempt | 7.67, 7.68 | 7.40, 7.42 | 7.05 |
| points a team game | 26.09, 25.93 | 25.34, 25.72 | 22.51 |

The other levels (2,000 games, seed 1; main, then the lane): FBS out of the pocket 4.8% to 9.8% of dropbacks, scrambling on 59% to 32% of them, scrambles 0.98 to 1.08 a team game (real about 2.7, no college charting), sacks 2.21 to 2.04 (cfbfastR 2.00) and points 25.78 to 25.90 (26.97); high school out of the pocket 5.4% to 9.9%, scrambling on 50% to 30% of them, scrambles 0.63 to 0.69, sacks 2.01 to 1.84 and points 23.16 to 23.10 (MaxPreps 25.9). The band test passes (NFL 26.61 points, CPOE +1.2; FBS 26.94, +1.0).

**What is left.**
- **The clean pocket left when the coverage holds.** Out of the pocket with no pressure is 8.1% of real dropbacks, a third of them runs, and the lane's passers get there on about 3% (most of them boots): he throws by a median 2.3 s (real 2.5) and after 3.94 s on 1.6% of dropbacks (9.6%), so in a clean pocket he seldom runs out of time to throw. It is why the scrambles are still half of real while the share of runs out of the pocket is real, and why the straight drop is out of the pocket half as often as real.
- **The drill is too kind.** Out of the pocket he is sacked 2.5% to 2.7% of the time (real 8.7%; 3.7% pressured, real 15.2%) and gains 0.28 to 0.33 expected points a dropback (real 0.02). With twice the dropbacks out there, that is part of why sacks a pressure fall (0.262 to 0.236), and the pressured passer left in the pocket is sacked more (33%, real 25.7%): the ones who stay are the ones with no way out.
- Throwaways in the pocket rise a little over real (0.65 to 0.67, real 0.55) and out of it stay a third of real (0.25, real 0.83).

**What else it touches.** The same passer and the same calls run at every level and in every league, so passers' scrambles, sacks and throwaways, rushers' sack lines, the boot's share of the calls and the value tables (measured again on their next nightly run) all move a little with it.

## Ball speed by Arm Strength, on the real map (2026-12-21)

The ball's speed out of the passer's hand rose only 0.13 yards a second an Arm Strength point (16.5 + 0.13 × Arm). That is 6.6 mph across 54 to 79, where the real step from an elite high school senior (43.4 mph) to the NFL passer (54.3 mph) is 11 (`docs/research/throw-speed.md`). The NFL end was right and every arm below it threw too fast: a typical high school starter's 44 mph, about 7 mph over the map.

Now the ball's speed is the research map read backwards: (43.4 + (Arm - 54) / 2.3) mph, 0.213 yards a second a point (`game/scrimmage.rs`, `ball_speed`; the window's flight and the Hail Mary both read it). The test leagues' typical starters throw 36.8 mph in high school (was 44.0), 47.1 in FBS (50.3) and 57.7 in the NFL (56.9). A slower ball spends longer in the air, so the defender closes more of the window and the passer takes shorter, surer throws.

Measured with `match_check` on 4,000 games a level, seed 7, old and new on the same games over main 616bd4c (before the sacks through a block lane below) (each level against its own real; high school against MaxPreps' 2026 team lines):

| level | points (real) | completion (real) | yards an attempt (real) | picks a game (real) | sacks a game (real) |
|---|---|---|---|---|---|
| NFL | 25.78 to 25.80 (22.51) | 65.6% to 65.8% (64.5%) | 7.58 to 7.57 (7.05) | 0.64 to 0.63 (0.76) | 2.35 to 2.36 (2.41) |
| FBS | 26.53 to 25.68 (26.97) | 61.5% to 62.2% (60.6%) | 7.71 to 7.57 (7.29) | 0.55 to 0.58 (0.80) | 2.17 to 2.26 (2.00) |
| FCS | 27.20 to 26.23 (26.27) | 60.9% to 62.0% (59.4%) | 7.64 to 7.48 (7.04) | 0.50 to 0.55 (0.83) | 2.20 to 2.31 (1.83) |
| small college | 27.42 to 26.08 (26.43) | 60.7% to 61.9% | 7.58 to 7.33 | 0.50 to 0.55 | 2.24 to 2.44 |
| high school | 23.78 to 22.42 (26.39) | 58.0% to 59.6% (56.3%) | 7.19 to 6.73 (7.85) | 0.32 to 0.41 | 2.04 to 2.27 (1.08) |

- The NFL plays as before: its passers sat where the old line and the map cross.
- FCS and the small colleges score at real now; FBS a point under it. Yards an attempt and picks move toward real at every college level; completions and sacks move a little away (shorter throws, a passer who holds it a few hundredths longer: time to throw 2.46 to 2.48 at FBS, 2.53 to 2.58 in high school).
- High school passing falls further under real (7.19 to 6.73 yards a pass, MaxPreps 7.85; 1.12 touchdown passes a team game, 1.28 before). The old fast ball had been hiding part of that gap. The rest is not the ball: high school completes more than real (59.6% against 56.3%) on throws shorter than real, and its runs and points a play were short before this lane too ("High school points a play" above). Not re-masked here.
- The match engine test bands (`tests/match_engine.rs`, NFL 160 games seed 3 and FBS 160 seed 5) stay inside on the new ball: NFL 26.2 points, 64.6%, CPOE -0.4, 7.81 a throw; FBS 24.7, 61.3%, CPOE +1.1, 7.52.
- A strong arm is worth more than before at every level, since 10 points are now 2.1 yards a second, not 1.3. The value tables measure it again on their next night.

## Sacks through a block (the top rushers' sack seasons, 2026-12-20)

On main the NFL test league's best sack season a year was 37.6 (real 19.4) and the 10th best 19.0 (12.0), with 8.7 men a year at 20 or more (real 0.2) and a team's sack leader holding 37% of its sacks (real 25%). The league's total sat at real (2.41 a team game), but edges had 1.55 (ends and edges listed as linebackers 1.27) and everyone else less than real. Measured on `match_check nfl 2720 1` with `AFM_DEFENDERS=17` and `AFM_BLITZ=1`, and a scratch trace of every sack (who, his body, free or still on his block, his move, how near the passer he was against his reach); sizes proposed, not confirmed.

**The cause.** A rusher still on his block can drag the passer down once he is past the blocker's shoulder (w above 0.45 of the rep's way to the shed), and he did it with all of a free man's reach: 1.2 yards, his finish and an edge's long-armed stab, whatever the rep. That mattered little while a won rep went at the passer at the pocket's give from 4 yards away: on 2026-11-25 12% of edges' sacks came through a block. The race up the arc (lane D1, 2026-12-10) carries a winning pair to a landmark just behind the passer's shoulder, so the same reach now reached him on most won reps: 39% of edges' sacks came through a block, 48% of the 15 best rushers' and 64% of edges over 295 lb, half of those only on the stab (read by his weight up to three times). The best rushers win the most reps, so the excess went to them. Taking the stab away alone moved the best season a year only to 30.2, and a flatter rep curve for the pass rush (`BLOCK_BEND` 12) moved the bottom of the ladder little: the reach was the cause.

**The fix** (`game/scrimmage.rs`, `sack_check`, `THROUGH_W`, `through_reach`). A man through his block reaches only as far as he has won it: nothing at the shoulder (w 0.45), all of his reach at the shed (w 1), in a straight line between, the blocker's hands still on him taking the rest. 11% of edges' sacks now come through a block. A square root (more reach early in the win) gave 17% and nearly the same ladder.

**Results** (NFL test league, 2,720 games on seed 1, ten seasons of 17 games with the same men and nobody hurt; FBS and high school test leagues 3,000 games, seasons of 13, 32 teams, so their nth best is among 32 teams, not FBS's 134):

| | main | this lane | real |
|---|---|---|---|
| NFL sacks: the nth best a year (1, 2, 3, 5, 10) | 37.6, 30.3, 27.5, 24.1, 19.0 | 26.9, 23.3, 20.9, 17.2, 14.1 | 19.4, 16.5, 15.8, 14.5, 12.0 |
| NFL sacks: the nth best a year (25, 50, 100, 200) | 12.7, 7.8, 4.0, 1.2 | 9.8, 6.6, 3.4, 1.1 | 9.0, 6.6, 4.2, 2.0 |
| NFL men a year with 10, 12, 15, 20 sacks | 37.0, 28.1, 17.9, 8.7 | 25.0, 16.3, 8.3, 2.8 | 19.2, 9.8, 3.8, 0.2 |
| NFL a team's sack leader: share, count | 0.371, 15.0 | 0.346, 11.4 | 0.253, 10.3 |
| NFL sacks a team game: edges, tackles, linebackers | 1.55, 0.48, 0.28 | 1.17, 0.45, 0.25 | 1.27, 0.52, 0.36 |
| NFL sacks a team game, all | 2.41 | 1.97 | 2.41 |
| NFL sacked: four-man rushes, five, blitzes | 5.4%, 9.6%, 11.7% | 4.2%, 8.1%, 10.3% | 6.0%, 8.1%, 8.3% |
| NFL points a team game | 25.06 | 25.71 | 22.51 |
| FBS sacks: the best, 2nd, 3rd, 5th, 10th a year | 22.2, 19.3, 17.9, 14.7, 11.9 | 19.3, 16.2, 14.2, 12.6, 10.3 | (FBS's 134 teams) 15.8, 15.5, 14.2, 12.2, 10.8 |
| FBS sacks a team game; points | 2.30; 25.62 | 2.06; 25.79 | 2.09 (ESPN's boxes), 2.00 (cfbfastR); 27.0 |
| High school sacks: the best a year; a team game; points | 24.9; 2.07; 22.88 | 19.9; 1.89; 23.15 | 25.9 points (MaxPreps) |

Over main with the throwaway lane (PR 1271, which reads the sack coming and throws it away), on the same games: NFL sacks the nth best a year 25.1, 21.6, 20.0, 17.2, 13.7 (1, 2, 3, 5, 10) and 9.4, 6.0, 3.2, 1.0 (25, 50, 100, 200); men a year with 10, 12, 15, 20 sacks 22.4, 13.7, 7.7, 2.4; a team's sack leader 0.341, 10.8; sacks a team game 1.89 (line 1.55, linebackers 0.27, backs 0.07); points 25.70. FBS sacks a team game 1.99, the best a year 17.4 and the 10th 10.2; points 25.78.

The freak check (`freak_check 10 86-89`, four NFL test leagues of ten seasons with a 6-0, 240 lb edge of top Strength, Agility and Finesse Rush): edges' sacks a defense snap 1.27% to 0.96% (real 0.94%), the top 1% of edge sack seasons 34.0 to 27.0 (real 17.5) and the median 6.5 to 5.0 (4.0), seasons of 20 or more 99 to 44 a 1,000 (real 2). The freak still rushes with the best: his best season in the top 0.1% to 5.0% of edge seasons in every league (0.1% to 6.3% on main). Nothing is capped.

**What is left.** The top of the NFL ladder is still over real (26.9 against 19.4 for the best season a year), while edges' sacks a team game are now a little under real: what is left there is the spread between men, not the reach (`GAPS.md`, "The best NFL sack seasons run over real"). The league's sacks are now under real at the NFL (1.97 a team game, 1.89 with the throwaways; the excess through a block had filled the gap), and what is missing is everyone else's: tackles, linebackers' and backs' blitzes that get home (linebackers sacked 2.8 times a 100 rushes, real 5.0 a 100 blitzes) and the late sack of a passer who holds the ball (four-man rushes have the ball out at 2.39 s, real 2.75; `GAPS.md`, "NFL sacks", "The four-man rush", "Sacks and tackles for loss a team game are short"). The world's NFL clubs have slower passers than the test league's and took more sacks on main, so read them at the next world measure. FBS is now at real.

**What else it touches.** Every level and league, every game the world plays: passers' sack lines, the edges' and tackles' sack ladders and awards that read them, linemen's sacks allowed, and the strip sacks that come with sacks. The value tables are measured again by the nightly check; the call table, the roster lean's weights and the fit scores are not rebuilt.

## Who the coordinator sends, and where the missing sacks are (the inside rushers and blitzers, 2026-12-21)

After the sacks through a block lane the NFL test league took 1.91 sacks a team game (real 2.41). Read by where a man lines up (PFF's position, which is how the engine's EDGE and DT go: a 3-4 end is interior, a 3-4 outside linebacker an edge; Pro Football Reference's advanced defense 2018-24, `data/real-world/blitz.json`, `by_pff_position`, from `tools/research/blitz_pff.py`), edges had 1.13 (real 1.24), interior men 0.44 (0.68), off-ball linebackers 0.23 (0.29), corners 0.03 (0.07) and safeties 0.03 (0.12). Measured on `match_check nfl 2720 1` with `AFM_DEFENDERS=17` and `AFM_BLITZ=1`, and a scratch trace of every dropback (each rusher, whether a blocker was set on him, whether the passer knew him as his hot, where he was when the ball came out, and every sack with its time); sizes proposed, not confirmed.

**Who is sent.** Linebackers rushed 8.77 times a team game (real 6.50 blitzes), safeties 1.09 (3.12) and corners 1.00 (1.40): the total behind the line was real (10.9 against 11.0), the mix was not. The coordinator's blitz calls weighed a linebacker blitz 4 to a back blitz 2, the double-A and simulated pressure sent only linebackers, and the back sent was the nickel about three times in four. Now a linebacker blitz weighs 2.5 and a back blitz 3.5 (`calling.rs`, `BLITZ_LB`, `BLITZ_DB`; the five-man and six-man shares unchanged, 21.7% and 5.1%), simulated pressure sends a back on half of them (the creeper off the nickel or a safety, `scrimmage.rs`, `SIM_DB`) and the strong safety goes at 1.2 times the nickel's weight (`SS_BLITZ`, 0.35 before). Linebackers now rush 6.34 times a team game, safeties 3.20 and corners 1.36.

| NFL test league, a team game (seed 1, 2,720 games) | before | this lane | real |
|---|---|---|---|
| rushes: linebackers, safeties, corners | 8.77, 1.09, 1.00 | 6.34, 3.20, 1.36 | 6.50, 3.12, 1.40 (blitzes) |
| sacks: edges, interior, linebackers, corners, safeties | 1.13, 0.44, 0.23, 0.03, 0.03 | 1.12, 0.43, 0.20, 0.04, 0.07 | 1.24, 0.68, 0.29, 0.07, 0.12 |
| sacks a 100 rushes: linebackers, corners, safeties | 2.63, 2.72, 2.42 | 3.11, 2.85, 2.12 | 4.41, 4.62, 3.88 (a 100 blitzes) |
| sacks, all | 1.91 | 1.93 | 2.41 |
| points | 25.12 | 25.53 | 22.51 |

On seed 3 (2,000 games) sacks went 1.91 to 1.87 and points 25.62 to 25.80; FBS (3,000 games, seed 1) sacks 2.00 to 2.01 and points 25.56 to 25.25; high school sacks 1.83 to 1.88 and points 23.04 to 22.95. The best sack season a year stays 25.5 (real 19.4) and the 10th 13.9 (12.0). The match engine band test passes. A back blitz gives up more than a linebacker blitz on the test league (7.78 yards an attempt against 7.18), so the points rise a little on seed 1.

**Where the rest are: the late sack.** Every group gets home less often a rush than real, by a like share (linebackers 0.7, safeties 0.55, corners 0.6, interior men about 0.75, edges about 0.9 of real), and the trace says why: the engine's sacks come early. Half of them come inside 2.5 s and 9.5% after 3.5 s, at 2.53 s on average, where Next Gen Stats puts the NFL's average time to sack above 4 s (4.52 over three weeks in 2016, its quickest edges near 3.9 s and a quick interior man at 4.3). The sack after 3.5 s needs a passer who still has the ball, and few do: 4.5% of the engine's throws come after 3.5 s against 16.3% of real dropbacks (nflverse participation 2023-24), and from the pocket at 2.0 to 2.5 s 87.5% are his first read (FTN 73.5%). Interior men and blitzers lose the most, since they get home late in real football: a guard's anchor gives late, and a blitz is picked up and wins later or the coverage holds. A free blitzer the passer knew as his hot makes a sack on 2.6% of those rushes (20% when he didn't know): the hot throw beats him, which is real. So what is left is the passing clock, coverage holding receivers long enough to make the passer wait, not the rush, and it is left in `GAPS.md` ("NFL sacks run a fifth under real"). Not built here.

**Your plan's "send him".** With fewer linebacker blitzes called, your staff's plan to send a linebacker you promised blitzes kept the promise in 59% of the usage test's 200 games (the floor is 75%; `tests::usage`, `free_him_up_and_send_him_move_his_rushes`). Two causes: half of simulated pressure's creepers are backs now, and the man promised could only take a creeper's place from his own group; and the plan's lean (`flow::SEND`, a four-man call turned into his blitz) was sized when coordinators called more linebacker blitzes on their own. Now the promised man is the creeper on simulated pressure whichever group the pick came from (66% kept), and the lean is half the four-man calls, 33 in 100 before (89% kept; his blitzes 7.7% of his rushes without the plan, 35.3% with it). Only your games with that promise change: AI staffs never set a plan. Proposed, not confirmed.

**What else it touches.** Every level and league's coordinator calls (the call weights are shared), the blitzers' and nickels' and safeties' pressure and sack lines and the awards that read them, a back's blitz in the Data section, the coverage behind a back blitz. The call table, the roster lean's weights and the fit scores are not rebuilt; the value tables are measured again by the nightly check.

## Debug tools
- `cargo run --release --bin tendency_check -- nfl|fbs|fcs|small|hs [games per arm] [seed] [spread|ends|fit|orders|levels|all|drift|centers] [keys]`: the tendency proofs; `drift` shows which tendency moves the league average (a comma list of keys runs one arm with those at the spread).
- `cargo run --release --bin match_check -- nfl|fbs|hs|cfl|arena|nfle|xfl2001|xfl|aaf|usfl1983|usfl|ufl2009|ufl [games] [seed] [pbp]`: averages against real data (the other leagues' books against their own real averages; `usfl` is the 2022 USFL); `pbp` prints the first game play by play with its whys. `AFM_ROSTERS=file.json` plays a trial's exported rosters (`python3 tools/rosters/export_rosters.py <raw dir> <out.json> [division]`, a college division (FBS by default) or NFL; the raw files must be unzipped), `AFM_DUMP=file.json` writes the synthetic teams, `AFM_AB_WORLD=<world file>` plays a world's 32 NFL clubs, or at `fbs` its FBS programs as its season played them on its own schedule (`AFM_CONF=1`: conference games; `AFM_TEAMS=<file>` keeps the teams, a world file takes a minute to read), `AFM_STARTERS=<points>` prints the teams' starters against the level's typical starter in every rating that far apart, `AFM_TYPICAL="OT,IOL;RB:Speed,weight"` moves those positions' men so their starters average him (`ALL` for every position), `AFM_FLAT="OT,IOL;RB!;STAFF;CHEM"` makes the teams alike in those parts (each group's starters at the league's mean, `!` every man there the mean, `STAFF` one team's staff for all, `STAFF7` team 7's, `CHEM` the mean chemistry; engine gaps item 25), `AFM_SEASONS=13` reads the games as seasons of that many (thousand-yard backs and receivers, the leaders, the Heisman voters' read), `AFM_DEFENDERS=13` the defenders' season lines against `data/real-world/defenders.json` (realism audit item 3: the nth best sack, tackle-for-loss and tackle season a year, the men over each mark, team leaders' shares, the top men with their rush lines, the rush and the run defense by a man's lead on the typical blocker, a team's tackles by rank, snap shares and who covers kicks; and for who makes the tackle: tackle credits by play and by how far it went, plays that end out of bounds and who is credited, credits a 100 snaps by position on runs and on dropbacks, a team game's tackles by the final margin, the kick units' men and tackles, and the defense's backs on the field by the offense's receivers and the down, by the call and by listed position, by team, with the pass rush by the call's backs, who fills each back's slot and each receiver's place, the staffs' nickel and dime habits and who is named to the corner jobs; and for the front seven's share: on designed runs by their yards and catches by the yards after them, who makes a tackle alone and who shares one by listed position, how the book writes the tackled plays, credits a 100 runs and the pairs on a shared run tackle, each with the real NFL line, and the debug counts of the candidate rules for a second man and of the front at a run's first contact), `AFM_RUNDIAG=1` adds the run diagnostic (lane SF3: who starts the tackle by his block at the hit, the line's edge against yards before contact, the backs' lasting spread; and lane SF9's read-out, whose run lengths sit beside the level's own real curve, `data/real-world/run_lengths.json`, the NFL's, FBS's or FCS's and none below, every other real column there being the NFL's and saying so), `AFM_GAPS=1` the engine gaps audit's counts (lane EG1: injuries by position, cause and body part against nflverse, the sideline and concussion checks; lane EG2: fumbles by how the ball came out, by nflverse's kinds with who came up with them, and each kind's rate by position) and the rule books and flags (lane EG5: each foul kind flagged, accepted, declined, its yards and first downs against real; safeties on the offense's foul; pass interference by air yards; ineligible downfield by call and where the lineman stood; kickoffs; free plays; throwaways and grounding; pre-snap fouls a snap by down; delays on fourth down; fouls before a kick's snap; the hard count; the defense's hit fouls by where), and `AFM_RECDIAG=1` the receivers' (lane SF4: wide receivers', tight ends' and backs' contested share, contested catch rate and drops against real, their true spreads between men, an inch of height against contested balls, separation's spread and its slope on Speed, drops' slope on Catching with the spread Catching alone gives them, and the forty's slopes of aDOT and of targets 20+ yards downfield). At `hs` it also prints the teams' lines and their kicks, returns and fumbles against MaxPreps' 2026 games, and `AFM_BUDGET=1` where a game's clock goes ("High school points a play").
- `cargo run --release --bin dynasty_check -- value [games] [seed]`: what each position and the play callers are worth (`AFM_LEVEL`, `AFM_ONLY`). `cargo run --release --bin call_values -- 400`: rebuilds the coaches' what-beats-what table (`AFM_CELL=concept:Coverage` shows one cell's outcomes).
- `cargo run --release --bin fit_check -- run <fbs|nfl|hs> [games] [seed] [out] [arms]`: the scheme-fit check (`docs/design/scheme-fit.md`, lane SF0): does a man's skill pay inside his team's scheme? Team 0 is the level's typical team; each arm changes one thing on it (a rating, a body number, a drawn man, the scheme) and replays the same games as its context's typical arm. `fit_check read <dir>` writes the tables (each job's measures, the items' measures against real, as recruited, personnel, where men lined up, ratings nothing reads, the world's fit weights against what +15 moved); `fit_check repeat` compares runs on the claims behind the items.
- `cargo run --release --bin fire_check -- hits <nfl|fbs|fcs|hs> [games] [seed]`, `talks <level> [seed]`, `run [games] [seed] [stakes]`: coach fire ("Coach fire" above): the big hit's line and the fire counts a team game; the AI coaches' pregame picks against main's; each prototype room's landing on a Branch-type safety and a calm pocket passer, then the two men under each room, A/B on the same seeds against their coach's own read (stakes 0.8 for playoff games).
- `cargo run --release --bin garbage_check -- fbs|nfl|hs [games] [quality sd] [seed]`: garbage time against real play-by-play (who plays the 4th quarter by lead, run-out, 4th downs, sample why lines).
- `cargo run --release --bin leagues_check -- <start year> <history years> [scale] [seed]`: the other leagues in a small world (college on the stand-in): every season's table, scoring against the real league, champions, rosters and Canadians, the CFL draft, the best passing lines and the coaches' seats.
- `cargo run --release --bin play_trace -- <run|pass|N> [seed] [sweep]`: one snap traced tick by tick, or a sweep of seeds. `AFM_LEVEL=fbs|hs`, `AFM_COV=0-9`, `AFM_LOS=yards` and `AFM_BASE=1` set the level, coverage, spot and personnel; `AFM_PRESSURE=0-5` the pressure, `AFM_BF=uc|pistol|gun` the backfield and `AFM_FAKE=1` a run fake before the throw (scheme-fit item 3). The one-snap mode prints every agent; the sweep prints one line a seed (`AFM_TRACE=1` is `match_check`'s switch for the agent trace).

## High school passing depth: the defender's break and a ball that reaches its spot (2026-12-21)

After the ball speed lane (over main 7214c78), high school passers threw 6.61 yards a pass (MaxPreps 7.85) and completed 59.4% (56.3%) on the high school test league: too many throws, too short. Only 6.1% of targets went 20+ yards (FBS 9.7%, the NFL 10.8%) and go, fade and seam routes drew 2.8% of targets (FBS 5.1%). Counting each read's window against what the passer needs (a throwaway count, seed 7, 2,000 games a level): on a read 15+ yards down the field the window a high school passer saw averaged -3.43 yards (FBS -2.72, the NFL -2.14) and it was open enough for him 5.4% of the time (FBS 12.5%, the NFL 15.2%). Two causes in the window, both fixed where they start (`game/scrimmage.rs`, `window`):

- **The defender's break, read as an NFL man's.** A typical or poorer passer allowed every defender who sees the throw 0.3 s to break on it. That is the NFL's typical defender (0.27 to 0.29 s by `ball_read` at his Play Recognition). A defender really breaks at 0.16 + 0.004 × (100 - Play Recognition) + a tenth of luck, so high school's typical corner, safety and linebacker take 0.45 to 0.46 s and FBS's 0.35 to 0.37. The high school passer saw his windows about a yard tighter than they were. Now he allows each defender his level's typical starter's break at his position (`typical_break`); a better reader still blends in the man's own (`READ_SHARP`).
- **A ball too slow to get there.** On the throw speed map the typical high school starter's ball is 36.8 mph, 18 yards a second. Thrown at 45 degrees with no air that carries 30 yards at most, but he may throw to a spot 42 yards from him (25 + 0.45 × Arm) and his longest throw is 52 (`longest_throw`), which real varsity passers reach. So the engine flew balls the map's speed can't carry, slowly, and every deep window closed. Now a throw `d` yards from him comes out at least at the speed that reaches it, the square root of gravity times `d` (`ball_speed`, `GRAVITY_YARDS`). Every throw the map's speed carries keeps it: only throws past 30 yards from the passer change in high school, past 49 at FBS and 74 in the NFL. The map is a combine-style best throw on a thin source (`docs/research/throw-speed.md`); this keeps it and makes it consistent with the range the engine already gives the arm. Proposed, not confirmed.

Measured with `match_check` on 4,000 games a level, seed 7, over main d46b7f8 on the same games (high school against MaxPreps' 2026 team lines):

| | high school | FBS | NFL |
|---|---|---|---|
| points a team game (real) | 22.76 to 23.19 (26.39) | 25.89 to 26.01 (26.97) | 25.87 to 25.89 (22.51) |
| completion (real) | 59.1% to 58.3% (56.3%) | 61.3% to 61.2% (60.6%) | 65.0% to 65.1% (64.5%) |
| yards a pass (real) | 6.65 to 6.75 (7.85) | 7.40 to 7.43 (7.29) | 7.38 to 7.38 (7.05) |
| air yards a target | 6.42 to 7.06 | 7.73 to 7.91 | 8.35 to 8.32 |
| targets 20+ yards, their completion | 5.8% at 29.3% to 7.1% at 29.5% | 9.4% at 31.1% to 9.7% at 31.3% | 10.6% at 40.3% to 10.6% at 40.4% |
| sacks a dropback | 8.2% to 7.7% | 5.7% to 5.6% | 5.2% to 5.3% |
| winners: yards a pass, completion (real) | 8.10, 64.7% to 8.15, 63.8% (9.93, 63.0%) | | |
| losers: yards a pass, completion (real) | 5.36, 54.1% to 5.50, 53.4% (6.14, 50.8%) | | |

Each fix alone in high school, over main 7214c78 (6.61 and 59.4% before): the break 6.69 yards a pass and 59.1%, the ball 6.70 and 58.8%. A ball 7 mph faster on every throw (a throwaway arm) gave 7.04 and 57.9%: the map's speed on the short and middle throws is the biggest part of what is left in the window, and it rests on the research's thin high school source.

**What is left.** High school throws still come up 1.1 yards a pass short, and the short yards aren't only the passing: runs gain 4.98 a carry with sacks in (MaxPreps 5.99) and the game 0.45 points a play (0.58), while the winners score their margin by running 54 plays a game (real 46), not on 8.3 yards a play (engine 6.9). Not traced here (the stop rule): the long-play wall the college and pro runs share, a test league whose high school starters are drawn at 42 ± 4.5 overall when the player model's high school seniors run 32 to 49 and its five-stars 63, and high school defenses playing two-high zone on 51% of dropbacks (FBS 42%), since a high school coordinator reads too little to lean off his family's base mix.
