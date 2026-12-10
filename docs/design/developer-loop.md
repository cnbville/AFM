# The developer's loop: finding, racing for and getting credit for the kid nobody else sees

Proposal, 2026-12-06. Thread "Gap test: rewarding the developer mindset". Cain agreed to the problem list on 2026-12-06 ("i like it, build a propasal to implement it asap"). The problems are in `docs/trials/gap-test-developer-loop.md` (problems 1-12). Problem 13 (out of state, your own search finds kids only by stars) came from Cain later the same day: "it needs a place in manual scouting searching too otherwise i'm at a severe dissavantage for out of state".

Everything here is the realistic default, and the sizes are proposed, not confirmed, until each lane measures them. The only open choice is the go and the order (end of this doc).

## The goal in one line

The under-grown kid gets the same full loop the under-seen kid has today:

- people tell you about him;
- your eye catches the one thing;
- a rival with a sharp eye can beat you to him;
- a clock tells you how long you have;
- your staff works your way when you hand them the week;
- the world tells the story when you were right, and the credit lands somewhere.

## What it does in the game

| Lane | Problem | What you'll see |
|---|---|---|
| DL1 People name the projection | 1 | A Home coach calls about his raw 6-5 junior: "Plays like he's 14, but he grew two inches this year and his dad's 6-7." NFL area scouts note the raw senior too. |
| DL2 You notice what's there | 2 | At practice: "Moore lost every rep in one-on-ones, asked his coach what he did wrong after each one, and won the last three." |
| DL3 The high school coach says what he sees | 3 | Your promo: "Can play for you, as a safety. He learns faster than anyone I've coached." Colleges that trust you read him there. |
| DL4 Friday nights in the fall | 4 | September to November, Ground's scenes go on: the Thursday practice, then the Friday game from the sideline, with the kid on the other team who catches your eye. |
| DL5 The clock on the choice | 5 | The lead card: "He runs at the Atlanta showcase on the 14th. If he runs what you think, every staff has his time by the 16th. Georgia State is Trusted with his coach." |
| DL6 Rivals who project | 6 | A Group of 5 staff with a sharp eye offers your raw junior three weeks before you, and the rivals page shows the man who found him. |
| DL7 Your staff works your way | 7 | Hand them the week: your men drive to the raw kids your staff's read likes, and a night call stops your evening for a two-star your man calls special. |
| DL8 Stories for every position | 8 | "Ochoa, a fifth-round guard, has graded as the league's best guard for eight weeks. Twenty clubs passed on him five times." His stars and who believed first are in the line. |
| DL9 Credit that lands | 9 | Your pitch: "Four of our six NFL linemen were two-stars nobody else offered." Coaches in your areas hear it and call you first about their raw kids. |
| DL10 Draft grades and looking back | 10 | The day after the draft, the desks grade every club's class. Three years on they grade it again: "The class that got a C is the league's best." |
| DL11 The tape shows what the engine reads | 11 | A receiver's run snaps on tape narrow his Run Blocking, the rating his block uses. |
| DL12 Show the unlock | 12 | "Our receivers sprang 9 of Gibbs's 14 runs of 20 yards or more." "Hutchinson drew a double on 31% of his rushes; McNeil had 7 sacks against single blocks." |

## Each lane

### DL1: people name the projection

- **Who's on a list:** each teller (his coach, his trainer, a 7v7 man, a tipper) reads a kid two ways: his film today, as now, and what he'll be. That second read is his ceiling plus a miss sized by the teller's own eye, the same miss his film read has (`leads.rs`, `coach_list`: 1.5 + 0.45 × (20 − eye)).
- **The cut:** a kid goes on the list when either read clears your level's bar.
- **The claim:** a projection claim says why, from what is true of him: still growing, his frame, a late start, another sport, a better spot.
- **His agenda** pushes the projection up the way it pushes size and speed today (a family 0.9, a high school coach 0.6).
- **His record:** the teller's word settles three years on, as finds do. Overselling a raw kid costs him with you.
- **At the NFL**, an area scout notes an unlisted senior when his own read of the man at 24 reaches the list's median, as well as his read today (`pro/scouts.rs`, `fall`).
- Every Ground channel that ranks by `leads::worth` (the weight room, camp stations, open practice) reads the same two-way value.
- **Built 2026-12-10** (`world/ground/projection.rs`; the claim in `ground/leads.rs` and `folk/tips.rs`; the man at 24 in `pro/scouts.rs`, `at_24`; how it works in `docs/reference/how-it-works/ground.md`, "Lane DL1", and `scouting.md`). The build's picks, proposed, not confirmed:
  - the ceiling read is the overall at today's ceilings (`Player::potential`), never under the film, placed among the class's ceilings; a kicker's is his film;
  - the cut reads the tips' bar and floor (`tips::two_way`): a projection only when it claims a level more than the film;
  - the agenda's push is 2 points of ceiling at a full lean (about a quarter of a class's spread);
  - the reasons and their order: grew 1.5 inches or more this year, else an inch still to grow; a frame 15 lb or more over his weight; one season or none on the field of two or more; a new spot this year; another sport; a better spot by the teller's eye (margin 0.05); young for his class (under 17¼ on 1 September of his senior year); learns fast (aptitude read a spread above the middle); a father who played (the world stores no parent's height, so "his dad's 6-7" is "his dad played in the league"); two at most; with none, only the film counts;
  - the record settles on September 1 once the kid's road shows, on the tips' test at your level (two college seasons, the pros or out of football), for every claimed lead from a person on your ground, a find by its own bloom or bust; a projection's settling is your staff's memo;
  - the man at 24 closes 0.15 of his room to his ceiling a year (the middle of a technique skill's base growth rate), against the listed men's median man at 24;
  - a tip's teller sends the kid he can claim most for, his best film first among equals; a favour call says the reasons before the claim.
  - Not measured on a world (no world run in the brief): how many projected leads a spring brings, how often they hold, and how many raw seniors the NFL's fall now notes.

### DL2: you notice what's there

**Built 2026-12-06** (`world/ground/scenes/eye.rs`; how it works in `docs/reference/how-it-works/ground.md`, "Lane DL2"). The build's own picks, proposed, not confirmed: a thing shows only 0.85 spreads above his class at his position; a group read shows a spread or more either way, with a miss of 1.5 − 0.05 × eye; the subtleties of work ethic and following (0.45) and of taking coaching, aptitude and a knack (0.7); the night call's practice set from April, May and the fall; the one-on-one pit as its own stop at your camp.

- **What each place can show:**
  - the weight room: strength, lower body, work ethic, how the others follow him;
  - practice: motor, blocking, hands, toughness, taking coaching;
  - camp stations: agility, footwork, hands;
  - one-on-ones: hand use, press, release, routes;
  - coaching a group yourself: how fast he fixes a coaching point;
  - your man's night call: what that man rates highest.
- **Which one you catch:** the trait where the kid stands out most against his class, among those the place can show.
- **Whether you catch it:** the built notice roll (`scenes/mod.rs`, `notice`) with that trait's subtlety, so a mental trait is harder to catch than a body one.
- **The line:** each trait gets its own lines in the line bank, never one fixed sentence.
- **Coaching a group** reads the hidden knack and learning aptitude through your eye. This answers round 2's "a recruit's knack and aptitude can't be scouted".

### DL3: the high school coach says what he sees

- **What a promo carries:** a position ("as a safety") and up to one hint from your own file (frame, still growing, learns fast, works).
- **What a college does with it:** a staff that trusts you reads him at that position, with your hint weighted by your credibility (`scouting/hs.rs`, `credibility`). This needs DL6's projected position.
- **How it settles:** two seasons on, as now, plus whether he played the position you named.

### DL4: Friday nights in the fall

- **When:** Ground's scenes run September to November inside the fall evaluation period, on the seat's real road rules (`ground/week/road.rs`; `own.rs`, `trip_day` already holds the head coach's limits).
- **The Thursday practice:** a scene.
- **The Friday game:** a scene on the sideline:
  - pregame with his coach;
  - the game from the stands (the built trip's look);
  - who else is watching;
  - a kid on either team your eye catches (DL2);
  - the handshake after.
- **The map:** shows Friday nights' scores and breakout pings (GR5, agreed in Ground's design).
- **Time:** a fall week's hours are tight already (`film/time.rs`), so at a head coach's seat the scenes go mostly to your men, and you hear the night calls.

### DL5: the clock on the choice

- **What each choice's risk says:** it reads the world instead of a fixed sentence:
  - his next public event (a showcase he's entered, a college camp, his season's first game);
  - the services' next update (`scouting/services.rs`, `update_days`);
  - how long that news takes to go public (`news.rs`, `public_lag`);
  - who has heard (`who_else`) and who is Known or better with his coach.
- **A memo:** when a lead you value has under 10 days on its clock, your coordinator writes.
- **The look:** Claude's pick, Cain's to change.
- **Built 2026-12-06** (`world/ground/window.rs`; how it works in `docs/reference/how-it-works/ground.md`, "Lane DL5"). On the lead card and the recruit file, for any kid you are ahead on, on Ground or not (`docs/design/national-recruiting.md`). The build's picks, proposed, not confirmed: who counts as a kid you value for the memo (a lead whose teller said he can play for you, a lead you worked, a board recruit you haven't offered), his calendar read a year ahead, three staffs named as close to his coach, Friday nights in season shown but never a memo, track meets on the card only.

### DL6: rivals who project

- **The eye:** an AI college staff reads a recruit's ceiling with its own eye: the position coach's potential read, on the same formula as your file. Today it gets the services' projection.
- **The position:** it projects his best college spot, as pro scouts do (`athlete::better_position`), and evaluates him there too.
- **The edge:** a sharp staff finds a gem first and a dull one misses. Your edge becomes your eye against theirs.
- These are round 2's proposals 3 and 4, and the race half of problem 6.
- **Coordination:** it changes how the whole world recruits, so it's measured on a world before it merges (cost on the lane's brief, Cain's yes first), and it lines up with the value model's step 2 (`docs/design/value-model.md`).
- **Before (2026-12-09, seed 411 at full size on main df71c5a; `docs/trials/national-reach-seed411.md`, the same tool as NR15's):** the sharpest third of FBS staffs signs 0.7-0.9 points more ceiling over the services' projection than the dullest, nearly all of it the program's standing (the eye's correlation with it +0.02 to +0.04 once prestige is out); 23% of the sharpest third's signees are gems against 23-26% of the dullest's; the first staff to reach a raw kid has the sharper eye 50% of the time. A class holds about 5,000-5,600 raw kids (2 stars or less with the median FBS signee's ceiling or better); 18% sign at FBS. The drafted 2-stars and unrated are 17% of picks (real 24%) and started at FBS 37% of the time (real at least 50%). The marks the lane should reach are in the report (proposed, not confirmed).

### DL7: your staff works your way

- **Road days:** the week's plan weighs a board recruit by your staff's own read of what he'll be against your level's bar, with stars as the sign of who else will want him. Today stars alone set it (`ground/week/plan.rs`).
- **The night call:** a call matters when your man's eye caught something on a kid your staff reads above your bar, whatever his stars (`week/phone.rs`, `matters`).
- **The portal's tape:** goes best first by your staff's read where it has one, else the public's (`scouting/portal_tape.rs`).
- **Assignments:** best now or projection, in `docs/design/national-recruiting.md`, NR14.
- **Built** 2026-12-06 (`ground/week/road.rs`, `kid_weight`, `PROJ_STEP`, `PROJ_RANGE`; `week/phone.rs`, `special`, `tonight_ceiling`; `scouting/portal_tape.rs`, `order_read`; how it works in `docs/reference/how-it-works/ground.md`, "The plan", and `scouting.md`, the portal's tape). Sizes proposed, not confirmed. Not measured on a world (no world run in the brief). The coaches' calls name the best kid by the same weight; assignments are NR14's projection look.

### DL8: stories for every position

- **Who opens a rise story:** every starter, ranked by the season grade the world already keeps for honors (`recruiting.rs`, `honors`, `last_performance`; the pros' grades the same way), among starters at his spot. The five stats stay as the lines that fit (`storylines/detect/weekly.rs`).
- **What the line names:** where he came from. His stars, his offers, the program that believed first, the round he went in.
- **Your find:** when the story is about one, it names you.
- **Built** 2026-12-06 (`world/storylines/detect/rises.rs`; how it works in `docs/reference/how-it-works/people.md`, "Rise stories for every position"). The read is the honors voters' stats-and-film read against the ten best at his spot, at college the position awards' (`college::award_stats`), since `last_performance` is drawn at fall camp and reads no game. Bands proposed, not confirmed.

### DL9: credit that lands

- **The alumni index** keeps each pick's stars and the program that offered him first (`folk/claims/alumni.rs`). That gives a pitch fact: "N of our M picks at your position were three stars or fewer".
- **Word travels:** your blooms reach the coaches in your areas by the built word (`ground/word.rs`). A Known or better coach weighs calling you first on a raw kid by your finder record.
- **The program's name:** a developer record by position (picks and starters from three stars or fewer). Recruits read it in the development part of a school's appeal. This is round 2's "developer reputation".
- **The press** writes the program that keeps finding them.
- **Your own job market and reputation as a coach** belong to Cain's new coach design (his rule: nothing built on the current coach system). DL9 hands it the finder record as an input.
- **Built 2026-12-10** (`world/developer.rs`; `folk/claims/alumni.rs`, `first_offer`; `ground/finds.rs`, `calls_first`, `first_call`, `record`; `ground/word.rs`, `spread_words`; `ground/news.rs`, `Why::Finder`; `data/lines/developer.txt`; how it works in `docs/reference/how-it-works/recruiting.md`, "The developer record", "The pitch" and "The press", and `ground.md`, lane G4's finds and news order). The build's picks under the night proxy, proposed, not confirmed:
  - **The line** is the find's: three stars at FBS, two below (`developer::line`), so a find and the record read the same kid as rated low.
  - **Picks only, not starters.** At Group of 5 and FCS programs nearly every starter came in under the line, so a starters' count would read a program's level, not its staff's eye or teaching. The record is the round-weighted picks from at or under the line at each position group in ten drafts, against 12 (`FULL`) and the division's mean, so 0 is the level's typical program. Starters could join later as a share above the level's typical program.
  - **Who reads it:** high school, prep and junior college recruits at that group, 0.25 of it on the development part (`READ`), in full at or under the school's line and at 0.3 above it (`ABOVE`). A transfer reads none yet.
  - **"Nobody else offered"** is known only for men still in the world's people: the alumni list keeps no offers.
  - **The first call:** a high school or prep coach, on a kid your find line still reads low, calls you first within your level with him on a keyed roll of name / (name + 8) (`FIRST_CALL_HALF`). It never lifts you past a staff a level closer to him. Only your seat keeps finds, so only you have a name as a finder.
  - **The word:** every bloom travels from the kid's high school head coach, at the teller's points: his ties at half, the head coaches in his area your program knows at a quarter, every head coach there (up to 40) on a big bloom.
  - **The press:** the day after each draft, at FBS and at the FCS, the program with the most such picks in five drafts, at least three.
  - Not measured on a world: no world run was in the brief, so the sizes wait on a measure with Cain's cost yes.

### DL10: draft grades and looking back

Built 2026-12-06 (`world/scouting/grades.rs`; how it works in `docs/reference/how-it-works/draft.md`, "Draft grades and looking back", and `recruiting.md`, "Four years on"). Choices taken in the build, proposed, not confirmed: the re-grade comes the day after the draft three years on, one verdict for the league (what the men did is the same for every desk) with each desk's weekend letter checked against it; the class re-rank comes the day after the draft four years on, once for the services together; the sizes in the code's knobs.

- **The day after:** each public draft desk (`scouting/public.rs`) grades every club's class against its own board.
- **Three years on:** it grades the class again on what the men became (the look-back's own outcome rank, `scouting/lookback.rs`), with a "steals" line. That is news, and a line for your club.
- **College:** each service re-ranks a recruiting class four years on, by what it became.

### DL11: the tape shows what the engine reads

- **The audit:** each kind of snap's cue list (`film/tape.rs`, `cues_of`) against the ratings the engine reads on that snap, for every position. Fix every mismatch; the receiver's run block shows Run Blocking.
- **The test:** a test fails when a role's engine reads aren't on its cue list.
- **Built** 2026-12-06: the engine's reads recorded and probed per man per snap (`game/reads.rs`), every job's list rebuilt from them (`film/tape.rs`, `cues_of`), `tape_check` and `tests::tape_cues` at zero mismatches on NFL, FBS and high school test leagues. Sizes proposed, not confirmed. A lineman's footwork and leg drive and the long snapper's composure are read by no engine block or snap, so they left the tape and the film questions (`GAPS.md`); how it works in `docs/reference/how-it-works/scouting.md`, "What a snap shows".

### DL12: show the unlock

- **The play log keeps:** on each run of 10 yards or more, the blocker who sprang it (the one whose man was nearest the lane at the moment); on each dropback, each rusher's double or chip.
- **Season lines:** sprung runs and doubles drawn.
- **On the screens:** the Data tab and the room show them. Pairs come from the play log: "McNeil's sacks against single blocks while Hutchinson was doubled."
- **Stories:** DL8 can tell a unit's story from them.
- **What it doesn't decide:** whether the engine pays for a unit is the value model's question; this lane only shows what happens on the field.
- **Built 2026-12-10** (proxy picks, proposed, not confirmed): the play log keeps the blocker who sprang each designed run of 10 yards or more (`PlayRecord::sprung`, `Sim::spring_watch`) and each dropback's double teams (two blockers for 0.4 s or more, ESPN's count) and chips (`PlayRecord::doubles`, `chips`); counts only, every game plays the same (the engine's fingerprints match main's). Each man's game and season line keeps them (`StatLine::sprung`, `doubles`, `chips`), the Data section's position cards show them (sprung runs of 10+ and 20+; double-team and chip rates; pressure rate and sacks while a teammate drew the double) and the locker room's Groups tab gives each room its line ("Our receivers sprang 9 of Gibbs's 14 runs of 20 yards or more; St. Brown sprang 4."). How it works: `docs/reference/how-it-works/match-engine.md` ("The unlock") and `people.md` ("The locker room's unlock"). The picks:
  - Who sprang it: not the man nearest the lane at the handoff, which would credit the point-of-attack block on almost every run and never the downfield block that makes 10 yards 20. It is the block on the last defender the runner went by within 3 yards, held in a live block or on the ground from a pancake (`SPRING_REACH`); a run with no such block is the back's own.
  - The rooms read runs of 20+ once the team has 4, else 10+ (`UNLOCK_RUNS`); a rusher's double rate shows from 30 rushes (`UNLOCK_RUSHES`); the teammate named is the one with the most pressures without a double on him while the room's man was doubled.
  - Stories: the fields are on every line for DL8's detectors; no unit story is told yet, since a new story changes the world's draws (`GAPS.md`).

### Away from home (problem 13)

The raw kid out of state has its own proposal, `docs/design/national-recruiting.md` (lanes NR1-NR15), which replaced DL13 and DL14 on 2026-12-06 after Cain found them too thin: "It needs to be equally detailed and exhaustive".

## Lanes and order

One lane a fresh thread; lanes with no arrow between them run at once.

| Wave | Lanes | Why then |
|---|---|---|
| 1 (now) | DL11, DL5, DL8, DL10, DL2, DL7 | Each stands alone, small to medium, and none changes how the AI recruits. National recruiting's own waves start beside it (NR13, NR14). |
| 2 | DL1, DL9, DL12 | DL1 and DL9 read Ground and the alumni index from wave 1. DL12 adds play-log fields (saves). |
| 3 | DL6 with NR15, then DL3 | DL6 and national recruiting's NR15 change the world's recruiting and share one world measure (Cain's yes on its cost). DL3 needs DL6's projected position. |
| 4 | DL4 | Ground's fall: the biggest lane; it reads DL2's notices. |

## Cain's answers

- 2026-12-06: the 12 problems agreed ("i like it, build a propasal to implement it asap"). Wave 1 goes ahead as listed (decisions section 42). Sizes stay proposed, not confirmed.
