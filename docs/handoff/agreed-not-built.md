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

Agreed 2026-12-06 (decisions section 41, `docs/design/custom-promises.md`). PW1 merged 2026-12-10 (the spec's section 17), PW3 merged 2026-12-10 (section 18), PW4 merged 2026-12-10 (section 20), PW2 merged 2026-12-10 (PR 1014, section 19); PW5 not started.

| Lane | What it does | Status | After |
|---|---|---|---|
| PW5 | Lines from the bank for play without a key | Not started | Nothing (PW2 merged) |

## 2. Talks that weigh what you say (WA1-WA5)

Agreed 2026-12-06 (decisions section 40, `docs/design/talk-arguments.md`). WA1 (the weighing for a recruit's talks) merged 2026-12-10 and left the table.

| Lane | What it does | Status | After |
|---|---|---|---|
| WA2 | Parents, guardians, the caller on the line and agents speak as themselves. Every card shows real standing (offers, ranking, market) | Not started | Nothing (WA1 merged) |
| WA3 | Honesty that costs you builds a recruit's trust | Not started | WA2 |
| WA4 | The weighing in your players' one-on-ones and team rooms | Not started | Nothing (WA1 merged) |
| WA5 | The weighing for staff, bosses, boosters, agents, GMs and the press. Negotiation's true points move into it with the same results | Not started | Nothing (WA1 merged) |

## 2b. Leverage in every talk (LV6)

Agreed 2026-12-09, 23:58 UTC ("1. agreed", "make the leverage read exhaustive"; decisions section 45, `docs/design/leverage.md`). LV1, the shared read with a coach on your staff and respect for every kind, merged 2026-12-10, and LV8, the press, LV2, your players, LV5, your boss, LV9, everyone else (juniors, support staff, candidates, coaches elsewhere, high school coaches, a recruit's circle, scouts, prospects, officials, compliance, a school hiring you), LV7, boosters, and LV3 and LV4, recruits, transfers and their families (PR 1013), the same day. Each lane fills its kind's factors in `talk::leverage::read` (the spec's "Factors by kind"), so the stance, the fair challenge, asks, gives and wants reach it with no new code of their own. One fresh thread each.

| Lane | What it does | Status | After |
|---|---|---|---|
| LV6 | Agents and GMs: the client against his market, other teams' interest and cap, the deadlines | Not started | Nothing |

## 2c. Group meetings that feel alive (GM1-GM5)

Agreed 2026-12-10, 21:47 UTC ("agree on all"; decisions section 46, `docs/design/group-meetings.md`). One fresh thread each, in this order.

| Lane | What it does | Status | After |
|---|---|---|---|
| GM1 | The fixes and the screen: one read with directions, the second man hears the first, the list as the room, the room's sounds, no repeats, ideas by moment, the summary | Not started | Nothing |
| GM2 | Questions from what's at stake, the answer counted for everyone who shares it, open questions that stay open | Not started | GM1; never beside WA4 |
| GM3 | Body language, the spokesman's own story | Not started | GM1 |
| GM4 | A typed meeting moves the portal lean, everyone who held back comes, the word gets out, the men who weren't there | Not started | GM2 |
| GM5 | Your position coach speaks, your staff in the room | Not started | GM1 |

## 2d. Talks with a person (TD1-TD6)

Agreed 2026-12-10, 23:20 UTC ("agreed"; decisions section 48, `docs/design/talk-direction.md`). One fresh thread each, in this order.

| Lane | What it does | Status | After |
|---|---|---|---|
| TD1 | Power: who leads a talk, how he speaks by power, what he calls you; an interview opens with you (items 3-5) | Not started | Nothing; not beside a lane mid-build in `stakes.rs`, `speech.rs` or `voice.rs` |
| TD2 | The interview: the job on his card and in the scene, his wants read against it, you as the head coach hiring him, What he's after and the ideas (items 11-13) | Not started | Beside TD1 |
| TD3 | Your lead: the ear hears your direction, the talk keeps it, his asks wait for their moment, his card follows the talk (items 1, 2, 6, 7) | Not started | TD1 and GM1 |
| TD4 | He feels what you just said (item 8) | Not started | TD3 |
| TD5 | He chooses what to say and asks you back (items 9, 10) | Not started | TD4 |
| TD6 | A coach knows his own coaching (item 14) | Not started | TD2 |

## 3. The developer's loop (DL)

Agreed 2026-12-06 (decisions section 42, `docs/design/developer-loop.md`). Wave 1 is built (DL2, DL5, DL7, DL8, DL10, DL11), and DL1, DL9 and DL12 (2026-12-10).

| Lane | What it does | Status | After |
|---|---|---|---|
| DL6 | Rival staffs project raw kids too, and beat you to them | Not started. The "before" world read on today's code ran tonight | With NR15 (one shared world measure) |
| DL3 | The high school coach says what he sees, and colleges that trust him listen | Not started | DL6 |
| DL4 | Friday nights in the fall: Ground's scenes run September to November | Not started | Last wave (the biggest lane) |

## 4. National recruiting (NR)

Agreed 2026-12-06 (decisions section 42, `docs/design/national-recruiting.md`). NR1, NR3, NR4, NR5, NR6, NR7 and NR8 (2026-12-10), NR13 and NR14 are built.

| Lane | What it does | Status | After |
|---|---|---|---|
| NR2 | The national power schools | Not started | Nothing (NR wave 2 built) |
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

Agreed 2026-12-09, one lane at a time (decisions section 44, `docs/design/infractions.md`). IF0 (#909), IF1 (#923), IF2 (#941), IF3 (#961) and IF4 (#985) are built.

| Lane | What it does | Status | After |
|---|---|---|---|
| IF5 | The college case and its penalties, with the Commission's desk | Not started | IF4 (built) |
| IF6 | Your part: warnings, interviews as live talks, your choices, your job | Not started | IF5 |
| IF7 | High school associations | Not started | IF6 |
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
| L6 Screens | "Asking for you" shows nothing; columns can't be sorted; the 400-row cap; Ground's counts show late; Go to chips ignore your seat; agent desk names are plain; no one number helper; class clashes; team abbreviations | #916, #931, plans that land later #959 |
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
| 18 | Kickers last 14 years at the median (real 6) | Not started |
| 21 | Draft picks come from 118 colleges a year (real 97) | Not started |
| 24 | Reader housekeeping: odd-28 still shows open; the champions count, quarterbacks' peak age and roster size read the wrong thing | Not started |
| 2 | Program fortunes: talent read like for like (#918) | Results on an engine world wait on Cain's cost yes |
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
| D1 | The four-man rush wins late as real ones do (pressured 13%, real 27%; sacked 2.7%, real 6.0%) | Not started | Nothing |
| D2 | The long dropback: out of the pocket, the drill at its real length, throwaways and scrambles at real | Not started | D1 |
| D3 | Third down a passing down for the defense: more blitzes and hits, a passer who waits for routes past the sticks | Not started | D2 |
| D4 | Underneath zones sink to the sticks on third and long and rally short of them | Not started | D3 |

## 9. Value model: engine fixes for skills that pay nothing

Agreed 2026-12-06, topic 6: "fix the engine", each skill real football pays and the engine doesn't in its own lane (`docs/design/value-model.md`). VM2 found them 2026-12-07. Only the skills that cost points are fixed (#898).

| Lane | What it fixes | Status | After |
|---|---|---|---|
| QB under pressure | A passer's play under pressure pays nothing (real: 1.85 points a game between average and good) | Not started | Nothing |
| DB hands | A defensive back's hands pay almost nothing. Also needed before safeties and linebackers are placed by their hands (agreed 2026-12-09) | Not started | Nothing |
| Weight | Weight only slows a man; it never holds the point or stops a run | Not started | Nothing |
| The jam | A corner's Press and a receiver's Release pay nothing | Not started | Nothing |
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
| Fast receivers' deep targets | The fastest receiver lines up where the call's deepest route runs | 2026-12-09 | Traced 2026-12-10 (`GAPS.md`) | Nothing |

## 10b. The coaching carousel (from the CL7 world measure)

Agreed 2026-12-10 (Cain: "agreed" to the five questions of `docs/trials/cl7-family-moves.md`; decisions section 38). Each has its entry in `GAPS.md`. One fresh thread each. In-state searches and the offer bar both change `staff::weigh_offer` and the searches, so they never run side by side.

| Lane | What it does | Status | After |
|---|---|---|---|
| Coordinator turnover | Trace why FBS coordinators change jobs in 56% of seasons (real about 40%; 27% of seasons end with him let go by his head coach), on the seed 321 world's book first | Traced 2026-12-10 (`docs/trials/coordinator-turnover.md`, PR 988); the fix is PB5 (10c) | Done |
| Searches that read interest | Every college and NFL search reads each man's likely interest before it calls him and skips a clear step down unless his seat is hot or he is out of work; a head job's short list draws from the men it is a step up for. Agreed 2026-12-10 (`docs/trials/sitting-head-coaches.md`). Measured with `family_check` on seed 529 against real (49% of new FBS head coaches were head coaches) | Not started | Nothing (in-state searches and the offer bar merged 2026-12-10, `docs/trials/in-state-searches.md`, `docs/trials/offer-bar.md`) |

## 10c. The program's bar and the hot seat (PB)

Agreed 2026-12-10 (Cain: "agreed" to items A-C; decisions section 49). Spec `docs/design/program-bar.md`, four questions open there. One fresh thread each, in this order. PB5 replaces the "Coordinator turnover" fix in 10b (the trace is done, PR 988).

| Lane | What it does | Status | After |
|---|---|---|---|
| PB0 | `bar_check`: the ladder's shares from a world, the bar replayed on real paths, the world's firing tables beside `coach_firings.json` | Waiting on Cain (the spec's questions) | Nothing |
| PB1 | The bar per program, club and school; the ladder by level and era; 40/20 moves; the drift toward the program's means; replayed through history | Waiting on Cain | PB0 |
| PB2 | Goodwill, heat and the firing read at every level; the roster read both ways; progress in years 1-3 | Waiting on Cain | PB1 |
| PB3 | The boss's preseason goals from the bar, the press, donors and recruits reading the heat, rewards on the bar | Waiting on Cain | PB2 |
| PB4 | The in-season hot seat reads the season's pace against the bar and the bank | Waiting on Cain | PB2 |
| PB5 | Coordinators on their own side's EPA against the roster, two seasons, no flat base; position coaches on their own room | Waiting on Cain | PB2 (both rewrite the reviews; the offer bar merged 2026-12-10) |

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
