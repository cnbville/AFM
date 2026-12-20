# Agreed, not built: every item Cain said yes to that hasn't started

Audit of 2026-12-09, about 23:00 UTC (thread "Find every agreed lane never started"). Read only: nothing was built.

Checked: `docs/handoff/decisions.md`, every lane table in `docs/design/`, the trial plans in `docs/trials/`, `GAPS.md`, the "Not built" notes in `docs/reference/how-it-works/`, the project memory and the project folder's lists. Each lane was checked against all 943 pull requests and the threads running tonight.

Keep this file as the queue (proposed, not confirmed): a lane leaves it when it merges, and every new yes adds a row.

## How to read it

- **Not started**: agreed, with no pull request and no thread.
- **Blocked on X**: agreed, but X must land first.
- **Waiting on Cain**: needs his answer, his hour or his yes on a cost.
- **After**: what must land before the lane starts. "Nothing" means it can start now.
- Lanes already started are listed once, at the end, so nobody starts them twice.

## Why items fell through

1. There was no single queue. Agreed work lived in about 20 design docs, the decisions file, three trial plans and `GAPS.md`. The memory index named only some designs, and the planned lists were built from it.
2. Leftovers inside designs marked built are written only as "Not built" notes in the how-it-works pages or in `GAPS.md`. No list reads those notes.
3. `CLAUDE.md`'s read-first list is out of date both ways: it calls progression unbuilt, never says talk negotiation was built, and names no lane for several unbuilt items below. Only this file and the code say what is done.

## 1. Custom promises (PW1-PW5)

Agreed 2026-12-06 (decisions section 41, `docs/design/custom-promises.md`). PW1 merged 2026-12-10 (the spec's section 17), PW3 merged 2026-12-10 (section 18), PW4 merged 2026-12-10 (section 20), PW2 merged 2026-12-10 (PR 1014, section 19), PW5 merged 2026-12-11 (section 21). Every lane is built; the leftovers are in `GAPS.md`.

## 2. Talks that weigh what you say (WA1-WA5)

Agreed 2026-12-06 (decisions section 40, `docs/design/talk-arguments.md`). WA1 (the weighing for a recruit's talks) merged 2026-12-10 and left the table; so did WA2 (people as themselves, real standing on the cards) on 2026-12-11, and WA3 (honesty that costs you) on 2026-12-11.

| Lane | What it does | Status | After |
|---|---|---|---|
| WA5 | The weighing for staff, bosses, boosters, agents, GMs and the press. Negotiation's true points move into it with the same results | Not started | Nothing (WA1 merged) |

## 2d. Talks with a person (TD1-TD15)

Agreed 2026-12-10, 23:20 UTC ("agreed"; decisions section 48, `docs/design/talk-direction.md`). TD7-TD15 agreed 2026-12-11, 11:16 UTC ("it's fine", the night's proxy picks; the spec's section 12). One fresh thread each, in this order.

| Lane | What it does | Status | After |
|---|---|---|---|
| TD10 | Football's voice: "yes sir" and "Coach" as often as real ones say them; his fire on his card and in the voice's rules (items 21, 22) | Not started | Nothing (TD1 and TD5 merged) |

## 2e. Live talks with people who think (MT0-MT4)

Agreed 2026-12-17 (Cain: "all 7"; decisions section 54, `docs/design/talk-understanding.md`, version 3). One fresh thread each, in this order: the lane names are kept from version 2, so MT2 runs before MT1. Sizes proposed, not confirmed. MT0's runs on the real models cost API money: say the cost and get Cain's yes first.

| Lane | What it does | Status | After |
|---|---|---|---|
| MT0 | The measure and the core: one call a line that plays the whole man, what he returns, checked and booked once, and the tests, with cost and speed measured on Haiku and Sonnet. Nothing a player can see | Built 2026-12-18 (measure PRs 1187, 1188, 1192; the core, spec section 23) | Nothing |
| MT2 | Your players, one on one: promises only on your quoted words; stay, go and wait booked and read by the portal's day; the record of practice work a promised chance needs. It fixes the stay word undone the next day and the practice promise judged without the work | Built 2026-12-18 (spec section 24) | MT0 |
| MT1 | Donors: one book per donor, real terms, money on a condition not counted until it is met, the capital screens on the same book. It fixes a booster's money in a talk having no terms | Not started | MT2 |
| Cain plays both | A doubtful donor who changes the deal, and an angry player who stays for a chance he can really lose | His hour | MT1 |
| MT3 | Your boss: goals in your words, his own goals, his yes or no to your asks | Not started | Cain has played both |
| MT4 onward | One kind each: recruits and their families, staff, coaches elsewhere, agents and GMs, the press. The ear leaves one-on-ones after the last | Not started | MT3 |

## 3. The developer's loop (DL)

Agreed 2026-12-06 (decisions section 42, `docs/design/developer-loop.md`). Wave 1 is built (DL2, DL5, DL7, DL8, DL10, DL11), and DL1, DL9 and DL12 (2026-12-10).

| Lane | What it does | Status | After |
|---|---|---|---|
| DL6 | Rival staffs project raw kids too, and beat you to them | Not started. The "before" world read on today's code ran tonight | With NR15 (one shared world measure) |
| DL3 | The high school coach says what he sees, and colleges that trust him listen | Not started | DL6 |
| DL4 | Friday nights in the fall: Ground's scenes run September to November | Not started | Last wave (the biggest lane) |

## 4. National recruiting (NR)

Agreed 2026-12-06 (decisions section 42, `docs/design/national-recruiting.md`). NR1, NR2, NR3, NR4, NR5, NR6, NR7 and NR8 (2026-12-10), NR13 and NR14 are built.

| Lane | What it does | Status | After |
|---|---|---|---|
| NR9 | Your camp draws by your name | Not started | Nothing (NR wave 2 built) |
| NR10 | Satellite camps | Not started | Nothing (NR wave 2 built) |
| NR11 | The open combine circuit | Not started | Nothing (NR wave 2 built) |
| NR12 | Track meets and basketball circuits | Not started | Nothing (NR wave 2 built) |
| NR15 | Every AI staff on the same channels, with one world measure | Not started | NR1-NR12, with DL6 |

## 5. Coordinator-grade game planning (GP)

Topics agreed 2026-11-27 (decisions section 35, `docs/design/game-planning.md`). The lane split is proposed, not confirmed. GP0 is built (#683). Of the small fixes, the clock between snaps is built (#884) and throws past the end line are being traced.

| Lane | What it does | Status | After |
|---|---|---|---|
| GP1 | The defense remembers direction; keys and false steps; college long runs (Cain's yes 2026-12-08) | Not started | The engine lanes open tonight |
| GP2 | Series links; self-scouting and chosen breakers | Not started | GP1 |
| GP3 | Read defenders; gap-scheme blocking | Not started | GP1 |
| GP4 | Disguise and rotation; match rules | Not started | GP1 |
| GP5 | Pressure and protection; time before the snap (with three rush gaps, #914) | Not started | GP1 |
| GP6 | Situations; halftime adjustments with a change budget | Not started | GP1 |
| GP7 | Calibration, tables rebuilt, a world measure | Not started | GP1-GP6; cost yes for the world |

## 6. Infractions (IF, IS)

Agreed 2026-12-09, one lane at a time (decisions section 44, `docs/design/infractions.md`). IF0 (#909), IF1 (#923), IF2 (#941), IF3 (#961), IF4 (#985), IF5 (#1026) and IF6 (#1092) are built.

| Lane | What it does | Status | After |
|---|---|---|---|
| IF7 | High school associations | Not started | IF6 (built) |
| IF8 | The NFL league office | Not started | IF7 |
| IF9 | History and the world measure | Not started (cost yes given 2026-12-09, "when due") | IF8 |
| IS1-IS3 | The screens | Not started | The lanes they show |

## 7. Logic and screen lanes L1-L8: entries left

Agreed 2026-12-08 ("don't ask what real life answers"), one entry per thread; restated 2026-12-09 18:03 UTC ("agree on all, start what's possible"). Full entry text: `/mnt/project-files/afm/gaps-with-no-proposed-fix.md`.

| Lane | Entries not started | Built or in flight |
|---|---|---|
| L1 NFL structure | Too few undrafted players (27.9%, real 40.8%); games missed at a quarter of real; few players re-sign before free agency; good veterans left unsigned at the cutdown | GM tenure and drafts #920, owners #933; champions repeating traced 2026-12-10 (item 11 below) |
| L2 College structure | FBS champions concentrate over a decade; the Heisman and MVP go to quarterbacks half as often as real; quarterbacks as first picks | Prestige drift PR 935; Group of 5 spending #991 (the FCS with it) |
| L4 Roster calls | A roster call doesn't read a position move, health or money; NFL staffs don't install by their roster's fit; a coach hired after last season reads as "one season" | #930, #917, spring releases #949, draft #979 |
| L5 Talks | "I'll show you the film" fails on a call; "he gives you nothing" under a warm reply; no voicemail; a recruit's leverage reaches only his tone; a guarded recruit tells wants in a typed talk; booster lines name people who don't exist; the position coach in his room doesn't speak; the high school holdover room is empty; the old interview never names a candidate's scheme; a candidate takes less than his own number; a man who said he'll enter the portal reads at the base rate | Every question answered #925 |
| L6 Screens | the 400-row cap; Go to chips ignore your seat; agent desk names are plain; class clashes; team abbreviations | #916, #931, plans that land later #959, Go to chips follow your seat #1234, one number helper (app/ui/numbers.js) |
| L7 Memory and size | The autosave reads the whole world; resident memory 0.4 GB over the heap; retired careers kept whole | Bonds store #932; updates PR 940 |
| L8 Money | A season's tape barely moves a college price; no revenue step when a media deal starts; an expansion club adds no revenue; House designations | NIL medians #924 |

## 8. Realism audit (seed 321)

Agreed 2026-11-24: yes to items 1-22, 24 and 25 (`docs/trials/realism-audit-seed321.md`).

| Item | What it is | Status |
|---|---|---|
| 5 | The Heisman and the MVP go to quarterbacks half as often as real | Not started (also L2) |
| 11 | NFL champions repeat too often | Traced 2026-12-10 (L1); the kick game's half built 2026-12-10 (the kickoff field position lane: NFL kickoffs at real 2025 field position, the two sides' luck +0.29 to +0.18, real +0.04). Not started: the rest of the link, untraced (`GAPS.md`, "The two sides' luck in an NFL game still moves together") |
| 13 | Too few undrafted players in the NFL | Not started (also L1) |
| 15 | NFL games missed read at a quarter of real | Not started (also L1) |
| 17 | Stars against the draft: unrated recruits are 5.5% of picks (real 25.2%), five-stars spread over too many programs | Not started |
| 21 | Draft picks come from 118 colleges a year (real 97) | Not started |
| 24 | Reader housekeeping: odd-28 still shows open; the champions count, quarterbacks' peak age and roster size read the wrong thing | Not started |
| 2 | Program fortunes: talent read like for like (#918) | Results on an engine world wait on Cain's cost yes |
| 18 | Kickers last 14 years at the median (real 6) | Built 2026-12-10: every club and the market read a kicker's kicks (`world/pro/kicks.rs`). Measured on the next full world built on main (Cain 2026-12-10; queries in the project folder at `afm/kicker-careers/`) |
| 3 | Defenders' impossible seasons: its lanes built 2026-11-25 to 2026-12-07 | The college side and two men at the catch were traced, not built (college long runs went to GP1) |
| 4 | Quarterbacks go first overall too rarely | Built once (#662), still short of real |
| 6 | The lower divisions score too much | The name read built (#871); two causes traced, not built |
| 20 | FBS portal entrants | Built (#795, #799); the January window by era is left in `GAPS.md` |
| 25 | The future run | Run (PR 667); its scoring creep lane waits on Cain |

Items 7, 8, 10 and 16 are in flight (end of file).

### 8b. Too many NFL drives score (audit item 11, third trace)

Agreed 2026-12-10 (Cain: "agree" to all five): one engine lane at a time, in this order, each in a fresh thread, each read again on the share of drives scoring with the trace's drive replay (`docs/match-engine.md`, "Why too many NFL drives score, traced"; tools in the project folder at `afm/nfl-luck-trace/drives/`). Offensive fouls and fourth and long in the own half are read again after, not tuned now. Check each against GP5 (pressure and protection) before it starts, so nothing is built twice.

| Lane | What it does | Status | After |
|---|---|---|---|
| D4 | Underneath zones sink to the sticks on third and long and rally short of them | Stopped 2026-12-11 after two attempts, nothing built (`docs/trials/zones-at-the-sticks-d4.md`): trace the short third-down catches first | Cain's call on the trace |

## 9. Value model: engine fixes for skills that pay nothing

Agreed 2026-12-06, topic 6: "fix the engine", each skill real football pays and the engine doesn't in its own lane (`docs/design/value-model.md`). VM2 found them 2026-12-07. Only the skills that cost points are fixed (#898).

| Lane | What it fixes | Status | After |
|---|---|---|---|
| DB hands | A defensive back's hands pay almost nothing. Also needed before safeties and linebackers are placed by their hands (agreed 2026-12-09) | Not started | Nothing |
| Weight | Weight only slows a man; it never holds the point or stops a run | Traced, stopped 2026-12-20: the run side pays weight at real; the cost is the pass rush and the twin test's frame (`docs/trials/weight-lane-trace.md`) | Cain's pick of the three next lanes in the note |
| Power Rush | An edge's Power Rush pays a quarter of his Finesse Rush | Not started | Nothing |
| Anchor and Strength | A lineman's Anchor and Strength pay little | Not started | Nothing |
| LB Play Recognition | A linebacker's Play Recognition pays little | Not started | Nothing |
| CB Communication | A corner's Communication pays nothing | Not started | Nothing |
| A back's hands | A back's hands pay about nothing (real 0.22 a step) | Not started | Nothing |

Found but never asked: the skills that pay too much (a back's speed two to four times real, size, a defensive back's tackling three times, RPO throws). They are in `GAPS.md` only.

## 10. Other designs with lanes left

| Lane | What it does | Agreed | Status | After |
|---|---|---|---|---|
| N8 | AI coaches, GMs and agents use the same deals, asks and terms as you (live talks question 11) | 2026-11-15 | Not started | Last live-talks lane; it changes every world |
| Live talks facets | Talk sets for the council meeting, the officials and a prospect's family | 2026-11-15 | Not started | Nothing |
| CS7 | Capital's big moments (board 7) | 2026-11-17 | Not started | Nothing (C4 is built) |
| C7 | Measure Capital on a world | 2026-11-17 | Not started | Waiting on Cain's cost yes |
| G12 | The favors trial (six 30-year worlds); favors stay off until it passes | 2026-11-15 | Not run | Waiting on Cain's cost yes |
| M3 | Memory diet item 13: 8-byte numbers stored in 4 | 2026-11-17 | Not started | Every engine lane merged; never beside a world build |
| Height in contested catches | A tall receiver's frame counts at the catch point on chest-high balls too, as the defender's does | 2026-12-09 | Traced and tried 2026-12-10, stopped after two tries; next size proposed in `GAPS.md` | Nothing |

## 10b. The coaching carousel (from the CL7 world measure)

Agreed 2026-12-10 (Cain: "agreed" to the five questions of `docs/trials/cl7-family-moves.md`; decisions section 38). Each has its entry in `GAPS.md`. One fresh thread each. In-state searches and the offer bar both change `staff::weigh_offer` and the searches, so they never run side by side.

| Lane | What it does | Status | After |
|---|---|---|---|
| Coordinator turnover | Trace why FBS coordinators change jobs in 56% of seasons (real about 40%; 27% of seasons end with him let go by his head coach), on the seed 321 world's book first | Traced 2026-12-10 (`docs/trials/coordinator-turnover.md`, PR 988); the fix is PB5 (10c) | Done |

## 10c. The program's bar and the hot seat (PB)

Agreed 2026-12-10 (Cain: "agreed" to items A-C; decisions section 49). Spec `docs/design/program-bar.md`; its four questions agreed 2026-12-20 ("agreed"). One fresh thread each, in this order. PB5 replaces the "Coordinator turnover" fix in 10b (the trace is done, PR 988).

| Lane | What it does | Status | After |
|---|---|---|---|
| PB0 | `bar_check`: the ladder's shares from a world, the bar replayed on real paths, the world's firing tables beside `coach_firings.json` | Not started | Nothing |
| PB1 | The bar per program, club and school; the ladder by level and era; 40/20 moves; the drift toward the program's means; replayed through history | Not started | PB0 |
| PB2 | Goodwill, heat and the firing read at every level; the roster read both ways; progress in years 1-3 | Not started | PB1 |
| PB3 | The boss's preseason goals from the bar, the press, donors and recruits reading the heat, rewards on the bar | Not started | PB2 |
| PB4 | The in-season hot seat reads the season's pace against the bar and the bank | Not started | PB2 |
| PB5 | Coordinators on their own side's EPA against the roster, two seasons, no flat base; position coaches on their own room | Not started | PB2 (both rewrite the reviews; the offer bar merged 2026-12-10) |

## 11. Draft and recruiting items

| Item | What it does | Agreed | Status | After |
|---|---|---|---|---|
| Draft values speed | NFL boards value speed like real teams (real: 94% of combine 4.30s are drafted) | 2026-11-17 | Not started | Nothing (it waited on the scheme-fit lanes, all built) |
| Production on boards | Draft boards read what a man produced on tape at every school, not only against weak schedules | 2026-11-15 | Not started | Nothing (it waited on the engine lane, built) |
| Exploding offers | "Commit by this date for a bigger promise" in recruiting | 2026-12-05 (asked as its own update) | Not started | Sizes go to Cain first |
| January room | Each AI class plan keeps places open for the January window, held only when the staff expects a transfer better than the best high schooler it could sign for that place now (`docs/trials/january-portal-commitments.md`, proposal 1) | 2026-12-10 | Not started (fresh thread asked) | Nothing |
| Push by read | An AI staff pushes off the commitment it reads lowest at the transfer's spot, only when his read sits well below his class, not the one with the fewest stars (same doc, proposal 2) | 2026-12-10 | Not started (fresh thread asked) | Nothing |

## 12. Game day and practice, designed and agreed, never built

Agreed with section 9 in the final build (2026-10-21, Cain 20:41 "yes"), training (2026-10-20) and plays and tactics (2026-10-14). The hands-on test of 2026-12-06 saw each missing and said it "needs a place in the build order". None got a lane.

| Item | What it does | Status |
|---|---|---|
| Game morning | Game-time decisions from warmups, inactives on both sides, the kicking line | Not started |
| Halftime changes | Each coordinator's adjustments with reasons, changes to the plan, a second-half script (the engine side is GP6) | Not started |
| After the game | The locker-room talk, and the next day's grades by position coaches that feed the depth chart | Not started |
| The forecast | The forecast shows in the weekly plan and shapes it | Not started |
| What a practice gives back | Watch a period or read its summary: reps, one-on-one winners, coaches' notes, install progress | Not started |

## 12a. What recruits weigh besides money (RW1-RW6)

Agreed 2026-12-17 (thread "Balance what recruits weigh besides money", `docs/design/recruit-weights.md`).

| Lane | What it does | After |
|---|---|---|
| RW3 | The stay-home lean and the childhood team scale with how much he wants home | Nothing |
| RW4 | One full-size world on the National reach check (about 5 hours, cost agreed) and home refit to the real marks | RW1-RW3 |
| RW6 | Home on the screen shows all of home, without crowding it | RW3 |

## 12a2. The room at his spot, read against him (RR1-RR4)

Agreed 2026-12-19 (thread "Review Codex's recruit reasons audit", `docs/design/room-read.md`, "agree to all").

| Lane | What it does | After |
|---|---|---|
| RR1 | One public room read at his spot, against him: the fact sheet, promises, honesty checks, AI promises, quarterback rivals (items 1-4, 6) | Nothing |
| RR2 | The decision reads the same room: early race, race page, staff case, signing day, portal ranking, with his competitiveness (items 5, 7, 8; measured in RW4's run) | RR1 |
| RR3 | Portal usage promise keeps its doubt, the family-pressure check on real offers, the transfer's reason kept to decision day (items 9-11) | Nothing |
| RR4 | Codex A4-A8: the staff file's evidence, the advice and the loss messages (item 12) | RR1-RR3 |

## 12b. The summer start (SS1-SS5)

Agreed 2026-12-18 (thread "Design the summer-start rebrand", `docs/design/summer-start.md`, decisions section 55).

| Lane | What it does | After |
|---|---|---|
| SS2 | The summer takeover: the old coach's summer exit, your interim job and the November decision, held jobs only after the head job empties, the window by the rule of the day for everyone, the job's season label, the spread fortnight, AI summer exits | SS1's small test world |
| SS3 | Ground waits: the lock page, your staff works your ground under it, Ground's calls to your coordinator, the carousel warning on the Staff screen; opens the day after signing day | SS2 |
| SS4 | Planned moves: player cuts and coach releases, the list, the reminders, places after planned exits, the carousel's read of a planned release, and the planned NIL cut (spec section 9, agreed 2026-12-19) | Nothing |
| SS5 | The summer test world in the screen tests' cache and its first-morning check | SS1 |

## 13. Leftovers inside designs marked built

Each was agreed with its design and is written only as a "Not built" note.

| Design (agreed) | What is left |
|---|---|
| Promises (2026-11-13) | The 49 promise line parts were never written (plain fallback lines in code). A rival's promise as a line ("he tells every kid that"). A recruit's own conditions (qualify, weight, camp). AI coaches' one-on-ones promise nothing. AI staffs' promises at high school and in the NFL |
| Usage promises (2026-11-14) | Plan settings for tempo, a flexed tight end, a spy on a named man and pulling a tackle |
| Coach bonds (2026-11-17) | Brothers as people to each other. Bonds with strength coaches and NFL position coaches. The returns (summer visits, the hall of fame, a son named after you, a hometown discount). Your own time in a bond. A coach leaving shaking a high-need kid's stability |
| Support departments (2026-11-17) | In-game fatigue from the strength staff. The dietitian's in-season hold. The sports scientist's load read on a screen |
| Individual practice (2026-11-14) | Private trainers and camps (7.3, 7.4). A mentor passing a tool on (7.2). A player asking for a tool (8.3). Scouts and press reading a fix (9.5) |
| Coach life (2026-12-05) | Your people call you (design item 7). A newborn costs sleep and evenings |
| Live talks (2026-11-14/15) | Scouts and the analyst as people. Asking an assistant to target or call a recruit. A booster backing off. Self-reports, waivers and appeals. The press after the game. A typed talk to one unit at the half. Agents and GMs who call you first. Tag and extension timing as terms. Coaches' agents, college NIL agents, draft-day calls. The 7-on-7 coach, trainer, teacher, counselor and street agent in the room. Package deals. Early enrolment and a shut-down recruitment as states. Job-interview commitments carried into the new job. Typed press conferences. AI high school and NFL coaches fired for cause |
| Tendencies (2026-10-18) | Fit notes on the boards: `tendencies::team_fit` and `fit_note` have no caller |
| Talk facts (2026-11-12) | Facts with no record: a decommitment, a test score, a building announced or opened, your pro day, a skipped voluntary week |
| CFL and spring leagues (2026-11-14) | The CFL's negotiation list of Americans and the spring leagues' drafts (answers 3 and 4) |
| 3D view (2026-10-23) | The shared low-poly body and motion capture wait for assets. The frame rate on an M1 was never measured |

## 14. Waiting on Cain

| Item | What it needs |
|---|---|
| SP11 (speed on his Mac), then SP9 | His hour |
| Three new full world seeds | Yes given 2026-12-09 22:02 UTC; they start when the engine lanes open tonight merge |
| Program fortunes on an engine world | His cost yes |
| The scoring creep lane (future run, PR 667) | His answer |
| Football 101 (114 walkthroughs, agreed 2026-11-04) | He paused it 2026-11-05 |
| Coach ratings | His own new design (thread "Design a new coach ratings system") |
| The AD layer (PR 386) | His answer |
| Value model step 2 onward | Proposed only; the hands decision waits for it |
| Bug 404 | His yes |
| Live talks checks on the real model | His Mac and key |
| The high school seat's recruiting side (the coach's highlight reel, SK75) | Ground was kept to college (2026-11-15); waits for his high school update |

## 15. Started, not merged (so nobody starts them twice)

- World measures: DL6 and NR15 "before" read (thread).
- Realism audit 8 (PR 936), 10 (PR 935, also L2) and 16 (PR 927). Engine gaps 23 zone holds (PR 910) and 26 air yards (PR 922). Throws past the end line (trace thread).
- L7 updates (PR 940).
- New lanes of 2026-12-09: New minor bugs (thread).

## 16. Checked and built (where `CLAUDE.md` reads otherwise)

Talk negotiation NG1-NG6 (#546, #567). Progression, both designs (#456 to #518). Live talks N0-N7. Every Ground lane (G1a-G11b, S1-S8). Hands-on J1-J24. Coach life CL1-CL7 and CS1. Value model VM0-VM3. High school HS1-HS4, and HS5 measured on a world (#972). The 2026-12-08 engine gaps list, except the open pull requests above.
