# Sanity check seed 402, a month by hand: the build plan for the 14 (2026-12-02)

Part 2 is at the end of this file: the ten proposals from the big stretches played by hand (15 to 24, lanes J15 to J24), agreed by Cain on 2026-12-06.

Source: "Proposals for Cain" in `sanity-check-seed402-hands-on.md`. Cain agreed to all 14 on 2026-12-02 ("agree on all, build propasal to start asap"). This file cuts them into lanes, says where each one starts in the code, what has to come first and what can run side by side. Planning only: nothing here is built, and passing a lane to a build thread is the coordinator's job with Cain's message attached.

Rules that shape the cut (project instructions): one item per thread, a written brief with a fixed scope, the root cause in one or two sentences before any code, stop after two failed attempts, one final reply. Each lane updates its `docs/reference/how-it-works/` page and `GAPS.md` in its own PR and carries a patch note. Every outcome comes from attributes and relationships, the AI's coaches run on the same functions, and hidden numbers (a man's lean, his bar, true ratings) reach the screen only as your staff's words and ranges.

Code pointers were read on main `4af710c`. A lane checks them again before it builds.

## What moved on main since the month was played

The month was played on `6390c74`. Three merged lanes change where these builds start:

- **T1** (`world/decisions.rs`, PR 697): one list of what needs you, read by Continue, holiday mode, the pinned row, the inbox and Home. A warning that asks for a decision goes on that list (J7), not on a path of its own.
- **O4** (`world/counts.rs`, PR 704): the class's places have one function (`places_left` over `recruiting::class_outlook`), and your staff stops taking commitments past the class. J7 reads it. O4 also left the gap J7 closes (`GAPS.md`, "Nothing tells you when a recruit's yes waits for a place in your class").
- **A1** (PR 708): every big action asks first and says what it costs. J9 and J12 use that one dialog.

Not merged yet, and named below where a lane waits on them: **T5** (the signing day stop opens a board), **T3** (holiday's huge moments), **T4** (one recap after time away), **T6** (one digest per desk), and the routine-meetings button (baseline item 26; built 2026-12-03, `scene::Kind::routine`, how it works in `docs/reference/how-it-works/clock.md`, "Can Continue carry on past an open meeting?").

## The lanes

One lane per agreed item, under Cain's name for it. Size is a guess from past lanes: S small, M medium, L large.

| Lane | Item | Scope in one line | Starts at | Needs | Don't run with | Size |
|---|---|---|---|---|---|---|
| **J1** | The staff's read in the talk | A stay-or-go talk shows why he is looking and how set he is, before, during and after | `recruiting.rs` (`Intent`, `intent_told`, `lean_on`), `folk/talks.rs` (`finish_talk`), the portal desk's read in `lane_frontoffice/college.rs`, the talk page | none | J12 | M |
| **J2** | What might have kept him | The leavers' memo gives every man a line and says what might have kept him | `lane_core/mail.rs` (the "Portal: N of ours enter" memo, `.take(3)`), `lane_help.rs` (`portal_why`), `lane_frontoffice/stand.rs` as the model | J1 | T4, T6, J10, J13 (`mail.rs`) | S |
| **J3** | My decisions as story beats | A ruling, a signing or a cut writes a beat in the story it touches and moves its next step | `world/storylines/` (`mod.rs` `fact`, `open_id`, `BeatKind`; `view.rs` the next-step line), the places where you decide | J4 | J4, J9 | M |
| **J4** | A leaver's file closes | The day a man's time at a program ends, everything open about him there closes | the landing of a transfer in `recruiting.rs`, `folk/talks.rs` (`lapsed`, `check_promises`), discipline in force, `storylines`, `decisions.rs` | none | J3, J9 | M |
| **J5** | Where a promise stands | The ledger shows the state the engine already keeps, and every open promise | `folk/promise.rs` (`State`), `lane_people.rs` (the promises list, `.take(12)`), `app/ui/screens/people.js` | none | none | S |
| **J6** | My place in a race | The daily lists show my place and its direction, from the same read as the man's file | `lane_frontoffice/college.rs` (the same words in two places, "Behind {other}, for now"), `lane_frontoffice/stand.rs` | none | J7 (same file) | S |
| **J7** | Class places running short | A ledger of what moved the class's places, and a warning the day they run short | `world/counts.rs` (`places_left`, `left_of`), `recruiting.rs` (`class_outlook`), `world/decisions.rs`, the board | none | J6 (same file) | M |
| **J8** | Portal opening day | The day a window opens is a live day on a board, like signing day | `docs/design/screens.md` (the big moments), lane T5's board, `recruiting.rs` (`ask_first`) | T5, J1, J11 | T3, T5 (the clock), J10 | L |
| **J9** | A private move opens the talk | A private move that is a word with a person runs as a talk with him | `storylines/moves.rs` (`make`, `open`, `answer`), `folk/scene.rs` | J3 | J3, J4 | M |
| **J10** | A morning report from my staff | One record of what your staff did in your name, with reasons, and a letter from it | `front_office/mod.rs` (`Duty`) and every place a duty acts, a small store at your seat, `lane_core/mail.rs` | J11 | T4, T6, J2, J13 (`mail.rs`) | L |
| **J11** | Staff watches the portal's tape | On a window's days your staff watches entrants at positions you need, so the reads exist | `lane_core/mail/portal.rs` (`day_messages`), `world/scouting/` (your staff's looks), `world/departments.rs`, the portal duty in `front_office/college.rs` | none | J10 (same duty code) | M |
| **J12** | Intent on a hand-off | A handed meeting carries what you want from it: keep him, let him go, or find out what he wants | `folk/handoff.rs` (`one_on_one`: "asks him to stay"), `folk/talks.rs` (`hand`), the hand-off sheet in `people.js` | J1, the routine-meetings lane | J1, the routine-meetings lane | M |
| **J13** | "Leave it to..." does the work | Three mail answers worded as a hand-off become real hand-offs | `lane_core/mail.rs` (the draft-day memo and the morale memo), `lane_core/mail/trainer.rs`, all three wired to `act::ACK` | J10 | T4, T6, J2, J10 (`mail.rs`) | S |
| **J14** | One scoreboard for the job | The boss's goals, your ambitions and the five chases in one place, each with a light and its number | `w.folk.goals`, `docs/design/ground/goals.md`, `lane_legacy.rs` (`ambition_row`, `chases`), Home | Cain's yes to one mock-up | H2 (Home) | L |

## Each lane: the cause, the build, the proof

### J1. The staff's read in the talk

- **Cause.** The game holds the answer in three places: the man's intent (`recruiting::Intent`: his reason and the bar his lean must stay above), his lean with its dated factors (`cal.lean_events`), and the portal desk's read of him ("mood about staying", "what your staff hears", what keeps him). The talk page reads none of them. Its card shows mood and trust, each move's forecast is about mood, and the closing line is about mood (`talks::finish_talk`).
- **Build.** One read-only function for "where he stands on staying": the reason he gave (`intent_told`, known from the day of the talk, as today), how set he is in words, what would keep him (the largest factors in his lean that are yours to change), what your staff hears. The desk and the talk page both call it. The card shows it during a stay-or-go talk. Each move's forecast adds its effect on staying in words, as the hand-off sheet already does ("his lean to leave eases by 8 to 20 in 100, by your read"). The closing line adds your staff's read after the talk.
- **Realism.** It is your staff's read, in words and ranges. The lean and the bar stay hidden. If the desk's read is exact today, the lane says so and proposes how a staff's eye should blur it before it builds anything.
- **Proof.** A test on a seat: the reason shows on the card on the talk's day and not before; the words move after a move that changes his lean; no hidden number is in the page's data.
- **Built** (2026-12-03): `world/stay_seen.rs` (`Seer::read` for the desk and every screen, `in_talk` for the card, `forecast` for each move, `after_talk` for the closing line). For a man who asked to see you it stands on `stay_read::lean_if` (his lean as his own day's read will leave it), on the day's read context the screens keep while the clock stands (`kept_ctx`); anyone else is read on his lean as it stands, so no screen walks every person for him. J2 reads `Seer::read`. The desk's read was exact, so the build blurs it: one steady misread a term sized by your staff's eye and his trust, halved once he has sat down with you, and a weaker staff hears fewer reasons but never a wrong one. Taken under Cain's night proxy (his answer was pending), proposed, not confirmed. How it works: `docs/reference/how-it-works/recruiting.md`, "Your staff's read of where he stands".

### J2. What might have kept him

- **Cause.** The memo prints one word a man (`cal.portal.why`) and a detail line for the first three only. The dated factors of his lean, which say what pushed him and what was yours to change, are not read.
- **Build.** Every man in the memo gets his line. Each line adds what might have kept him, from J1's function as it stood on the day he decided. Where nothing of yours would have changed it (a graduate, a move up), the line says so. The same line stays on the man's page.
- **Realism.** Words only. No figure for money: the game never names money for you (Cain, 2026-11-08).
- **Proof.** A test: two leavers with different top factors print different lines; the fourth man in a memo has a line.
- **Built** 2026-12-04 (`world/stay_seen.rs`, `Left`, `note_left`, `left_of`, kept at your seat in `Career.left`; the memo in `lane_core/mail.rs`, the news line in `lane_help::news_why`, his page's "When he left you"; tests `tests/stay_seen.rs` and `lane_core/left_tests.rs`; how it works in `docs/reference/how-it-works/recruiting.md`, "What might have kept him"). The read is taken the day he decides: for a man who asked to see you, before his own day's read runs and on its context, so it is the read his decision stood on. Under Cain's night proxy, proposed, not confirmed: the words ("Your staff's read the day he decided: ... What might have kept him: ..."), that a graduate, a move up, a man the program sent on and a school that dropped football read as nothing of yours, and that the record stays for good as history.

### J3. My decisions as story beats

- **Cause.** A story moves on what its detectors notice in the world and on the moves you make on its own page (`storylines::moves::make`). A decision made on another screen never reaches the story about that man, so its next step stays its family's fixed line (`view.rs`: "the decision on his status").
- **Build.** At each place where you decide on a person or group that has an open story (`storylines::open_id`), write a dated beat with what you decided and move the story on: rulings (suspension, dismissal, reinstatement), roster moves (a cut, a signing at the story's position), promises, staff moves. The next-step line reads the beats. The lane lists every such place before it builds. Read first: the Claude Doc "The storyline engine" (the design named in `storylines/mod.rs`).
- **Realism.** An AI coach's decisions reach his team's stories through the same function. How loud a beat is comes from the story's own heat.
- **Proof.** A test: suspend a man with an open off-field story; the story holds a beat dated today that names the ruling, and its next step is no longer "the decision on his status".
- **Built** 2026-12-03 (`world/storylines/decided.rs`, `tests/story_beats.rs`; every decision place and what it does in `docs/reference/how-it-works/people.md`, "Decisions as story beats"). Under Cain's proxy (proposed, not confirmed): which rulings the public sees (the start, a game or more, every answer to an arrest), the beats' words, a suspension ending a social media storm, which stories a signing reaches (by the position they are about), staff moves through the carousel's own look, and an AI staff's promise staying inside its building.

### J4. A leaver's file closes

- **Cause.** There is no one point where a man's time at a program ends. Each store closes on its own clock or never: a promise of his place lapses on its due day (`talks::lapsed`), and his suspension and his story stay open (24 Jan: all three on my screens for a man enrolled at Cincinnati).
- **Build.** One function, called on every exit (a transfer lands, a dismissal, a cut, graduation, the draft, retirement), for every program. It closes what is keyed to him there: promises, discipline in force, open stories (a closing beat), meetings that wait on him, hand-offs, plan settings that keep a promise. The lane first lists every store keyed by a player and says for each: closes, moves with him, or stays as history. A man in the portal has not left: his rows are marked, and they close when he lands. A save from before the change cleans up on load.
- **Also touches** (the bug process's list): people, promises, team rules, stories, the needs list, the depth chart, practice plans, NIL, saves.
- **Proof.** A test: a suspended man with a promise and a story lands elsewhere; no open promise, no suspension row, the story closed with a beat, nothing about him on the needs list. The same test for an AI program.
- **Built** 2026-12-02 (`world/folk/leaving.rs`, `tests/leaver.rs`; the store list and how it works in `docs/reference/how-it-works/people.md`, "A leaver's file closes"). Pick 6 built as proposed: a man in the portal is still yours until he lands.

### J5. Where a promise stands

- **Cause.** The engine keeps each open promise's state (`promise::State`: waiting, on track, behind, owed, missed, paused). The ledger's row carries only open, kept, broken or closed, and the list stops at the newest twelve without saying so.
- **Build.** The row carries the state, the test it is judged by (`usage::kept_by` exists for usage promises) and the day it is judged next. Every open promise is listed; closed ones fold. A promise behind or owed sorts first.
- **Proof.** A screen test: a promise that is behind reads "Behind" with its reason; fourteen open promises all show.

### J6. My place in a race

- **Cause.** The daily lists' words come from the gap to the leader alone, in two copies of the same code. The man's file works out my place among the schools after him (`stand.rs`).
- **Build.** One function for the words, in place of both copies. It adds my place and its direction ("16th of 232, up 4") wherever the file has that read, and marks the day a school passes me. The row opens the file's panel. The lane checks whether recruits have the same read as transfers and says so if they do not.
- **Proof.** A test: the list and the file print the same place for the same man on the same day.
- **Built** 2026-12-02: one `margin` for the words, your place on the board and the portal desk from the race the file reads, its move and the school that passed you from the day's close (`world/front_office/places.rs`, `lane_frontoffice/place.rs`; how it works in `docs/reference/how-it-works/recruiting.md`, "Your place in a race"). Recruits have the same read of the race as transfers (their top schools, the same race), so both get it; only transfers have "Where you stand" reason by reason.

### J7. Class places running short

- **Cause.** The board prints your staff's estimate of the class's places, worked out fresh each day with no memory of yesterday. On 20 January it was 18, on the 24th it was 0 with 14 offers out, and six of the 18 could be explained from the screens.
- **Build.** Trace first: which parts of `class_outlook` moved on those days, in the save (`afm/sanity-check-402/hands-on/save/`). If a part is wrong, fix it at its cause. Then: the outlook returns its parts with names (transfers signed, commitments, men expected to leave who stayed); a dated line each day a part moves (a small saved store); the board shows those lines under the number; a letter from the recruiting office the day the class can no longer take every yes you are waiting on, with what took the places and what you can do; an entry on the needs list (`world/decisions.rs`) while a man's yes waits for a place, naming him.
- **Realism.** It stays an estimate by your staff and says so.
- **Proof.** A test: a signed transfer lowers the places by one and writes a line that names him; the letter comes once, not daily; the lines survive save and load. Closes the `GAPS.md` entry on a yes that waits for a place.
- **Built** 2026-12-03 (`world/front_office/class_places.rs`, `recruiting.rs`, `class_chances`, `world/decisions.rs`, `lane_core/mail/places.rs`, `tests/class_places.rs`; how it works in `docs/reference/how-it-works/counts.md`, "What moved the class's places"). The trace was read from the code and the 20 to 24 January notes, not replayed on the save (loading it takes minutes and the days are not kept): the number is the roster limit less the men your staff expects back (a sum of chances, rounded) and the signees, less the specialists' walk-on places, less the commitments, cut off at zero. Nothing in the sum is wrong at its cause. What is left unexplained is which parts moved on those days: the likely part is the men your staff expected to leave, since each man's chance is read from today's date and the January window closes (they become men who stay), but only the new ledger will show it on a played year. The cut-off at zero hid the minus (four commitments for two places read 0). Now the parts have names, each close keeps them and writes a dated line for each part that moved with the men named, the board shows the sum and the lines and says "N over" for the minus, a man whose yes waits is on the needs list, and one letter comes the day a yes first waits. Line sizes proposed, not confirmed.

### J8. Portal opening day

- **Cause.** Big days are built one by one (`docs/design/screens.md`, the big moments). The portal's opening day is not on that list, so it arrives as mail: 36 letters in 49 minutes and six meetings (4 Jan).
- **Build.** A one-page design for Cain's yes first (confirmed 2026-12-02), then the build on lane T5's board. Proposed: the morning shows my men who asked to go, ranked by what they mean to the team, each with J1's read and three choices (see him today, hand it, let him go). Through the day's six sections the entrants at my positions of need come in with my staff's fits (J11) and the rivals' moves on my men and my targets. The evening closes the day: who I saw, who entered, what tomorrow needs. One live day per window (confirmed 2026-12-02); the later days keep the daily memo.
- **Realism.** The windows come from each era's rule book (`calendar/rules.rs`). My hours are real: I cannot see 36 men in a day (the six talks a day in `ask_first` are "proposed, not confirmed"), so who I see first is the decision. AI coaches run the same day through the same functions.
- **Proof.** A screen test of the board on a seat with intents; holiday mode treats the day by T3's rules.

### J9. A private move opens the talk

- **Cause.** A story's private move is made in `storylines::moves::make`: it writes a beat and returns lines, and the screen shows a confirm and a toast (19 Jan, a sit-down with my coordinator about his job). The scene engine that runs every other meeting is not used for it.
- **Build.** A private move that is a word with a person opens a one-on-one with him on the story's subject. It runs on the game's own moves without a key and as a live talk with one. The beat is written from how the talk went. Moves that are not a conversation stay instant (J3 covers them).
- **Realism.** He answers as himself: his makeup, your relationship, how you talk (coach voice).
- **Proof.** A test: the private move on a staff story makes a scene with that coach; ending it writes the beat with the talk's result.
- **Built** 2026-12-03 (`world/storylines/private.rs`, `moves::make_after`, `view::choose_talk`, `scene::log_scene`'s hook, `tests/private_talk.rs`; how it works in `docs/reference/how-it-works/people.md`, "A private move opens the talk"). A private answer that names one person is the game's own one-on-one (a player of yours), sit-down (a coach on your staff) or call (a recruit, on the era's contact rule); the beat is written when the talk ends, from his trust and mood across it, and a talk your staff held leaves a note and no move. Two men or the leaders in stay instant (`GAPS.md`). Cut-offs and record sizes proposed, not confirmed.

### J10. A morning report from my staff

- **Cause.** A duty left to your staff (`front_office::Duty`: the board, visits, the portal, NIL; in the NFL contracts to waivers) acts inside the daily step and leaves no record of what it did or why. My staff signed four transfers in six days, and each reached me as a line under other schools' news. Handed meetings do report ("Lately: what came of it"), so the pattern exists for meetings only.
- **Build.** A small saved store at your seat: who did what in your name, about whom, his reason in a sentence, and what you can still do about it. It is written at every place a duty acts, at every level, and where a handed meeting or a "Leave it to" answer is carried out (J13). A letter from your chief of staff on mornings with something to report, grouped by duty, every line with a door. The "Who runs what" block opens the same list. Lane T4's recap reads the same store for days away.
- **Realism.** The reason is the staff member's own read of the man, as a range, so you can judge his eye. No money named by the game: an NIL move links to the NIL desk.
- **Proof.** A test: with the portal at your staff, a signing writes one act with its reason and shows in the next morning's letter; no letter on a day with no acts; the store survives save and load and is trimmed after a season.
- **Built** 2026-12-03 (`world/front_office/report.rs`, a hook at each staff-held duty, `lane_core/mail/report.rs`, `foActs` on "Who runs what", `tests/staff_report.rs`, `tests/morning_report.rs`; how it works in `docs/reference/how-it-works/people.md`, "Your staff's morning report"). One act for each move: portal landings, official and home visits, the coordinator's fill offers, signings, re-signings, extensions, tags, claims, trades, cap moves, the cutdown, practice squad signings and call-ups, injured reserve, squad moves. The letter is dated the morning after. Keep time, the 40 lines shown, visits limited to official and home, the board's recommendations left out and the coverage as built: Cain agreed to all five, 2026-12-03. What no act covers is in `GAPS.md`.

### J11. Staff watches the portal's tape

- **Cause.** The daily memo names a man under "Fits what we need" only when your staff's read of him exists (`day_messages`). A read exists only for a man someone watched, and on a window's days nobody on your staff watches entrants unless you do: 17 memos, 5,418 entrants, one name. The staff's own portal duty signed four men in the same weeks, so an evaluation happens that leaves no read on your file.
- **Build.** Trace how the duty evaluates an entrant and why that leaves no read. Then: on each day of a window your recruiting and personnel people (`world/departments.rs`) and position coaches watch entrants at the positions the needs map marks thin or a hole, best first by what is public, as many as their hours allow. Each look writes a normal read (`world/scouting/`), so the memo, the desk and the duty use one read. The memo says how many were watched and how many were not, by position.
- **Realism.** Hours and accuracy come from the department's size and the watchers' ratings. Sizes are proposed, not confirmed until measured. The lane checks that AI staffs choose transfers on the same looks.
- **Proof.** A test: with a hole at kicker and three kickers entering, the next memo lists the watched ones with reads; a staff half the size watches fewer. A measure on a small world: the share of entrants at positions of need that get a read in a window.
- **Built** 2026-12-03 (`world/scouting/portal_tape.rs`, `world/needs.rs`, `tests/portal_tape.rs`; how it works in `docs/reference/how-it-works/scouting.md`, "The transfer portal's tape"). The trace: the duty chose by the market's read of each man's season (`recruiting.rs`, `suitors`), and the board's film reached an entrant only through a lean that never passes 1 (`dept::watch`), so it signed men nobody had watched; a watched man's report also came in 1 to 3 weeks late. The memo, the desk and the duty now read one board of your staff's reads. AI staffs still choose transfers by the market's read, with no tape (in `GAPS.md`). Measured on seed 417 (a 0.02-scale world, UMass, January): 45% of the entrants at its positions of need had a read in the file, 18% by the day after they entered; sizes proposed, not confirmed.

### J12. Intent on a hand-off

- **Cause.** A handed stay-or-go talk has one built-in aim: "{coach} asks him to stay" (`handoff::one_on_one`, `talks::hand`). The hand-off has no place for what you want from it. All 7 men I handed off left.
- **Build.** The hand-off sheet offers the aims that are real for that kind of meeting. For a stay-or-go talk: keep him, let him go, or find out what he wants. Each aim has its own projection and its own line in "Lately: what came of it". "Find out" comes back with J1's read. Other kinds get aims only where there is a real choice. The routine-meetings button uses the same aims as standing orders.
- **Realism.** The result comes from the coach's Relationships rating and his bond with the man, as today. The aim only picks which of his moves he makes.
- **Proof.** A test: the same handed talk with "let him go" leaves his lean alone and says so; "find out" returns his reason.
- **Built** 2026-12-03 (`world/folk/aim.rs`, `handoff::aim_views`, `talks::hand`, `stay_seen::found_out`, the sheet in `app/ui/screens/handoff.js`, `tests/hand_aim.rs`; how it works in `docs/reference/how-it-works/people.md`, "Hand-off projections"). The trace: `talks::hand` called `position_coach_word` for every man who asked to leave, and the sheet had no place for an aim. Keep him is that talk; let him go and find out leave his lean alone, and find out brings back his reason and J1's read. A hand-off without the sheet carries a standing order the sheet sets (keep him until you change it); no routine kind has more than one real aim today, so the routine button's meetings carry none. The sheet's keep line also showed a coach under 8 Relationships as easing the lean by 0, where he makes the man likelier to go; it now says so. Picks proposed, not confirmed: the three aims' words, a clean "lean alone" for let him go, one standing order for every unsheeted hand-off.

### J13. "Leave it to..." does the work

- **Cause.** Three mail answers are worded as a hand-off and wired to the act that does nothing (`act::ACK`): "Leave it to the staff" on the draft-day memo, "Leave it to the position coaches" on the morale memo, "Leave it to the trainers" on the injury memo. A fourth, "Leave it to the recruiting staff" on a commitment letter, is honest: the staff's welcome has already gone out.
- **Build.** Each of the three becomes a real hand-off through the engine that runs a handed meeting: the man's position coach sits down with him, calls him, or checks in with the head trainer. The answer says who does it and what it tends to do, the result lands by that coach's rating and bond, and it is written to J10's store. The lane lists every answer wired to `act::ACK` and rewords any that names people and does nothing.
- **Realism.** A position coach's word lands differently from yours: better with a man close to him, worse with a man who wanted to hear it from the head coach.
- **Proof.** A test: the morale memo's hand-off moves each named man's mood by his position coach's size, not yours, and writes a line for the morning report.
- **Built** 2026-12-04 (`world/folk/leave_it.rs`, `act::LEAVE_SIT`, `LEAVE_CALL`, `LEAVE_HURT` in `lane_core/mail.rs`, `report::players` with `Duty::Players`, `Reason::StaffWord`, `tests/leave_it.rs`, `lane_core/leave_tests.rs`; how it works in `docs/reference/how-it-works/people.md`, "Leave it to... from a letter"). Each man the letter names gets his own coach's word: the handed talk's step for the coach's Relationships, more with a man close to the coach, less with a man closer to you, and a line in the next morning's report. Away from college the coordinator does it, since NFL clubs and high schools keep no position coaches. Of the other answers wired to nothing, only "Go see him this week" on the boss's letter named something that didn't happen (a logged meeting); it is reworded. Picks proposed, not confirmed: the two bond sizes (0.04 for closeness to the coach, 0.03 for closeness to you), the coordinator away from college, "Your players" as the report's group, the why line "wanted to hear it from you, not his coach" (also used now for a handed one-on-one's coach part).

### J14. One scoreboard for the job

- **Cause.** What I am judged by sits in four places, and none shows a standing: the boss's goals (`w.folk.goals`; the AD's goals come the day after signing day and are judged in late August), the boss's and the president's patience, my ambitions (a next step, no standing) and the five chases (`lane_legacy.rs`). Each is judged by a function that runs on its verdict day. Nothing runs it early.
- **Build.** One mock-up for Cain's yes first (confirmed 2026-12-02). Proposed: one panel on Home and at the top of the Legacy screen, no new sidebar row. Each goal has a light (on course, at risk, off course, decided), its number against its mark, the day it is judged and a door to the screen where I can act on it. The light comes from running the goal's own verdict function on today's world, so the scoreboard and the verdict cannot disagree.
- **Realism.** Goals with public numbers show exactly. A boss's patience shows as his last word to you, never as a hidden meter.
- **Proof.** A test for each kind of goal: the standing on the verdict day equals the verdict. A screen test.
- **Mock-up (2026-12-02).** https://claude.ai/artifact/XA9T9cXSfsyj7k2rQuuVQh, sources in the project folder at `afm/sanity-check-402/j14-mockup/`. January as the save stands (Tue 26 Jan 2027, 15 goals: the AD's four for 2027, his class goals due 4 February, three ambitions, the five, the family's and the fans'), the Recruiting board's strip, the help card and a made-up November. Decided under Cain's proxy on the night of 2026-12-02 (yes to all six of its picks; his to change in the morning): the board as drawn; Home shows only what is off course, at risk or coming; at risk means one result from flipping, either way; each goal's own screen carries its strip; "fill the stadium" is judged by home attendance, met at 90% of capacity across the home games; the week naming the goal it serves (report 7.2) gets its own lane after J14. Writing the standings found three verdicts that don't judge their own words (`GAPS.md`, "Three boss goals don't judge their own words"); the build fixes them where it writes each goal kind's standing.

## Order

- J1 → J2, J12, J8.
- J4 → J3 → J9.
- J11 → J10 → J13.
- T5 → J8. The routine-meetings lane and J12 run one after the other.
- J6 and J7 share one file: J6 first (it is small), then J7.
- J14 → the week names the goal it serves (report 7.2), its own small lane (the mock-up's pick 6). Built 2026-12-03 for Ground's Monday letter: a "Serves:" line read off the scoreboard (`world/scoreboard.rs`, `serves_lines`); the other weekly plans in `GAPS.md`. Which goals each beat serves is proposed, not confirmed.

## Waves

Rolling, as in the fix plan: start the next lane the hour its "Needs" is merged and its "Don't run with" is not running.

| Wave | Lanes | Why they fit together | What Cain sees in play when it lands |
|---|---|---|---|
| 1 | **J1**, **J4**, **J5**, **J6**, **J11**, and J14's mock-up | The talk page, the exit function, the ledger, the race words and the scouting side share no functions | A stay-or-go talk says why he is looking and how set he is. A man who left is gone from every list. The ledger says "behind" and "owed". The daily list says "16th of 232". The portal memo's "Fits what we need" fills. |
| 2 | **J2**, **J3**, **J7**, **J10**, **J12** | Each waits on one lane of wave 1. J2 and J10 both edit `mail.rs` in different places: watch them, and J10 goes a wave later if they clash | The leavers' memo says what might have kept each man. A ruling moves the story. The board explains every place the class lost. A morning letter says what my staff did and why. A hand-off carries my aim. |
| 3 | **J9**, **J13**, **J14**, **J8** | J9 after J3, J13 after J10, J14 after its mock-up, J8 after T5, J1 and J11 | A private move is a talk. "Leave it to the position coaches" sends them. One scoreboard for the job. The portal's opening day is a day I play. |

Fourteen lanes, one thread each: four small, six medium, four large. No lane needs a world run beyond a small test world (J11's measure).

## Picks taken for Cain in this plan

Confirmed by Cain on 2026-12-02 ("yes" to both questions put to him in the thread):

1. **J8, one live day per window.** The opening day is live. The later days keep the daily memo.
2. **J8 and J14 start with one page for his yes** (a design note for J8, a mock-up for J14). The other twelve build straight from this plan.

Proposed, not confirmed (his to change):

3. **J14 has no new sidebar row.** It sits on Home and at the top of Legacy. Decided under Cain's proxy on the night of 2026-12-02, with the mock-up's picks.
4. **J10 is one letter a morning**, only when something was done, not one per duty.
5. **J7's warning comes once**, on the day the class can no longer take every yes you are waiting on, and again only when it gets worse.
6. **J4 treats a man in the portal as still yours** until he lands, as the roster count does (PR 719).
7. **J13 leaves "Leave it to the recruiting staff" as it is**, since it is true.

## Gaps noticed

None new. The three things already agreed and not in the game as played (people coming to you, letters with doors, signing day hour by hour) are in `GAPS.md` and the fix plan, and are not lanes here.

## Part 2: the big stretches, lanes J15 to J24 (2026-12-06)

Source: "Proposals for Cain" in `sanity-check-seed402-hands-on-part2.md`, numbered 15 to 24. Cain agreed to all ten on 2026-12-06 ("agree onall"). This part cuts them into lanes the same way as the 14 above, under the same rules. A lane carries its proposal's number: proposal 15 is lane J15. Planning only: nothing here is built, and passing a lane to a build thread is the coordinator's job with Cain's message attached.

Code pointers were read on main `2abcd73`. A lane checks them again before it builds.

### What moved on main since the stretches were played

The stretches were played on `762dd6b`. All fourteen lanes above have merged since, and so have T2 to T6. These change where the ten builds start:

- **J7** (PR 781) built a ledger of what moved the class's places and a warning the day they run short. J16 reads what that warning does once the class is over, and starts there.
- **T5** (the signing day board, `lane_signing.rs`, `app/ui/screens/signingday.js`). What J15, J16 and J17 change shows there too.
- **T3 and T4** (PRs 774 and 755): holiday stops for your huge moments only, and what happened while you were away comes as one recap. J18 and J19 read both.
- **J10** (PR 778): one record of what your staff did in your name. J16, J18 and J19 write to it.
- **J3** (PR 749): your rulings are beats in the stories they touch. J19's ruling goes the same way.
- **T2** (`lane_core/for_you.rs`, PR 769): "Next for you". J23 sits beside it and must not repeat it.

### The lanes

One lane per agreed item, under Cain's name for it. Size is a guess: S small, M medium, L large.

| Lane | Item | Scope in one line | Starts at | Needs | Don't run with | Size |
|---|---|---|---|---|---|---|
| **J15** | One count for signing day | The signing stage counts the class's places on the same read of the roster as the board, for you and for every AI program | `recruiting.rs` (`run_signing_stage` with `RosterRead::new(w, stage, sign_year)`, against `class_outlook` with `RosterRead::today`), `world/counts.rs` (`places_left`, `left_of`) | Cain's yes to the measure's cost | J16 | M |
| **J16** | A class over its places is mine to settle | The day the class goes over, the commitments without a place are named and stay on the list of what needs you until you settle it; left alone, your recruiting coordinator tells the last men on your board and the news says so | J7's warning (PR 781), `world/counts.rs` (`left_of`: the count is cut off at zero), `world/decisions.rs` (`Source::ClassPlace`, the item for a yes that waits for a place: the model), `front_office/college.rs` (the "flipped and signed with" line, `after_stage`), `lane_signing.rs` | J15 | J15, J17 (the board) | M |
| **J17** | A mark on a recruit who cannot sign as things stand | A pill with its reason wherever you act on a recruit the NCAA would not qualify today | `front_office/college.rs` (`Eligibility::NonQualifier`, "Not qualified yet"), `app/ui/screens/fo-college.js` (the "Past the class" pill, `committable`), the dialog before an offer, a visit, a promise or a call (A1), the reveal | none | J16 (the board) | S |
| **J18** | The spring install comes to me first | A staff meeting before spring practice opens: what each coordinator would install and why, what your own choice costs, and its date on the list of what needs you | `world/clock.rs` (the call of `systems::spring_install`), `world/systems.rs` (`spring_install`, `nfl_install`), `folk/dialogue.rs` (`staff_meeting_day`, the model), `world/decisions.rs` | none | none | M |
| **J19** | A discipline ruling made while I am away is interim | While you are away your staff holds an arrested man out, and the ruling is your first open decision when you are back | `folk/arrests.rs` (`staff_arrest`, `rule` with `staff`, `due`), `world/decisions.rs`, T3's huge moments, J10's record | none | none | M |
| **J20** | What I change on the call sheet holds in any weather | Your additions, cuts and order carry into the dry and the wet version unless you take them off one | `world/plans.rs` (`add_to_box`, the `YOURS`, `CUT` and `WET` marks, the draft's wet entries), `game/sheet.rs` (`off_call`, `def_call`), `app/ui/screens/gameplan.js` (the Dry and Wet switch) | none | J21 (`plans.rs`) | S |
| **J21** | My plan changes come back after the game | After the game each change you made to the week's plan or sheet gets a line: how often it came up, what it did, and your coordinator's view where you overruled him | `world/plans.rs` (the `YOURS` and `CUT` marks, the if-thens, the instructions, the game rules), the play log, `app/ui/screens/gameday.js` ("Your calls and your staff's") | J20 | J20 (`plans.rs`), J22 (`gameday.js`) | M |
| **J22** | The morning after a game is one page | The first stop after a game opens one page with what the game left behind, each part with its door | `app/ui/screens/gameplan.js` ("Keys to the game", "checked after the final whistle"), `lane_stories.rs` ("Your fourth downs as the bots read them"), `gameday.js` (the final screen and the game page), `people.js` (the team talk's button), the trainers' table | Cain's yes to one mock-up, J21 | J21 (`gameday.js`) | L |
| **J23** | This week's unused levers, on Home | One row on Home with what is yours to do this week and not yet done, each with its door; it stops nothing | Home's page and rows (`app/ui/app.js`; the game side in `views.rs` and `lane_core/for_you.rs`), the team talk, the film hours, the plan's parts and game rules, the wet sheet | Cain's yes to one mock-up | other lanes on Home | M |
| **J24** | Sideline words never stack | At most one word per stoppage comes to you, the costliest; his position coach says the others and the feed shows what he said | `game/flow.rs` (`scan_mistakes`, `word_due`), `game/talk.rs` (`Mistake`), the word's card in `app/ui/screens/talk.js` | none | engine lanes in `game/flow.rs` | S |

### Each lane: the cause, the build, the proof

#### J15. One count for signing day

- **The cause** (traced in lane O4, seen in play, report 2.1). The board and your staff's commitments read the class plan on today's roster (`class_outlook`, `RosterRead::today`). The signing stage matches the class against a plan on its own read (`run_signing_stage`, `RosterRead::new(w, stage, sign_year)`). Where the two differ on who leaves, a commitment the board had a place for falls through. In run B the board said "1 place left" and the day's letter "19 of the 16 places" on the same morning.
- **The build.** One read for both, the board's, as Cain picked. The signing stage takes the class's places from the same function as the board, for every program, yours and the AI's. The lane also lists the other numbers seen that morning (the roster chip, the class plan's room, the news line, the day's letter; report 2.1) and says for each what it counts. Making those one is in this lane only where it is the same read.
- **The proof.** A test that the board's places and the signing stage's are the same number on the morning of each signing day, for every FBS program of a small world. A measure on that world before and after: signees by program and class, classes over their places, commitments that fall through at signing. It changes the AI's signings, so the lane says the run's cost first and waits for Cain's yes. `GAPS.md`'s entry "The signing stage reads its class plan on another roster read than the board's" goes when this is built.

- **Built (2026-12-06).** Every signing stage takes its class plans from `stage_plans` on the board's read (`RosterRead::today`); the stages' own read (`RosterRead::new`) is gone. Traced first: on today's calendar the two reads already agreed on December's and February's signing days (the January window and the early-entry deadline fall between them, and January 2 settles every count before February). They differed in the summer weeks after fall camp, where the stage counted a season for every man and the board only where it counts (redshirts before 2026 at Division I, still below it), and on the January enrollees' day of the history eras before the early period. So the run B gap was mostly not the read. What each number that morning counts:
  - **The board, "1 place left"**: the class plan's places (the room under the limit less the specialists' walk-on places, capped by the signee limit, already less earlier signees and the men on campus) less the class's scholarship commitments (`counts::places_left`). An estimate, and it says so. The signing stage now fills the same places.
  - **The day's letter, "19 of the 16 places"**: counted every commitment and signature in the class, walk-ons in, against the scholarship places plus the scholarship signees. Fixed in this lane: it counts scholarship commitments and signees only (`counts::class`), so it reads over only when the board reads 0 (`lane_core/mail/signing.rs`, `college_class`).
  - **The class plan, "room for 8"**: the places under the roster limit next fall before the class (the plan's `room`): walk-ons and the specialists' places in, commitments not taken off. Same read, another count, and labelled as room.
  - **The roster chip, "5 to spare"**: next fall's roster against the limit (`counts::places_next`), the men expected back and the signees; not the class's places.
  - **The news, "6 places left"**: not found in today's code by its words; the played build (`762dd6b`) predates T5 and J7's counts.
  - The men without a place on signing day, and the "flipped" line for them, are lane J16.
  - **The measure** (Cain's yes, 2026-12-06; `sign_check 0.05 3 401` on main `dd30b10` and on the lane; the two histories part from the first fall week, so every program's class differs and only the totals compare). December's morning: 13 FBS classes over their places by 15 on main, 5 by 6 with J15; 75 and 82 scholarship commitments signed elsewhere (13 and 9 from a class over its places); 3,422 and 3,375 signees, median 26 in both. February's morning: 98 and 104 classes over by 351 and 350; 333 of 421 and 337 of 452 commitments signed elsewhere, nearly all from a class over its places; 3,556 and 3,634 signees for the class. So J15 leaves the size of the classes where it was. The February loss is the same on both builds, and it is not the read: the January portal fills the places the commitments held (`GAPS.md`, "The January portal fills places a school's own commitments hold"). Measured again at full size after the fix (PR 848) and PR 852's pushes: `docs/trials/january-portal-commitments.md`.

#### J16. A class over its places is mine to settle

- **Built** 2026-12-07 (thread "Build hands-on lane J16"; how it works in `docs/reference/how-it-works/counts.md`, "A class over its places"). The day the class goes over, one item on the list of what needs you names the last of your commitments on your board, as many as the class is over; it lapses as signing day begins. Pulling such a man's offer is telling him there is no place (board, file or a live talk). Left alone, your recruiting coordinator tells them that signing morning, the morning report and inbox say so, and their letters elsewhere are no flips. Every other staff tells, inside the stage, a commitment it never came to with a scholarship that day. Picks taken under Cain's proxy (proposed, not confirmed): the costs with his family and high school coach (half a broken word told by you, a broken word on signing day; the pipeline 0.92 against 0.85); telling is a call to him and his family from the board, his file or a live talk, not a scene of its own; AI staffs tell only on signing day. The world count by cause (chose another school or no place) needs a world run and was not run; `sign_check` prints the `no_place` column for it. Grayshirting is not in the game (`GAPS.md`).

- **The cause** (seen in play, report 2.1; code read). The count of places is cut off at zero (`world/counts.rs`, `left_of`), so no screen shows that the class is over or which commitment has no place. The room is a sum of each man's chance to be back, and it moves overnight: 8 to spare to none on 1 Feb, with five commitments held. On signing day a man without a place signs elsewhere and the news says he "flipped" (`front_office/college.rs`), the same words as for a man who chose another school.
- **The build.** The day the class goes over, the commitments without a place are named, in one item on the list of what needs you (`world/decisions.rs`, beside `Source::ClassPlace`, which holds a yes that waits for a place). It stays until you make room or tell a man there is no place. Telling him is a talk with him and his family, and it counts with them and with his high school coach through the built stores. Left alone to signing day, your recruiting coordinator tells the last men on your board, the morning report (J10) says so, and the news says the school had no place for him. AI programs run on the same rule, and the world's news uses the same words for them.
- **The proof.** A career test: a class one over opens the item with the right man named; making room closes it; left alone, the coordinator's act is in the morning report and no news line calls it a flip. A count on J15's small world of signing-day lines by cause: chose another school, or no place.
- Real life has more ways to settle it (a grayshirt, a walk-on place). Where the game has one built, it is an answer on the item. Where not, the lane adds it to `GAPS.md`.

#### J17. A mark on a recruit who cannot sign as things stand

- **Built** 2026-12-06 (thread "Mark recruits who can't sign yet"): the pill reads "Can't sign yet" with your staff's reason (`front_office::college::short_of_line`); the visit, promise and own-time asks are `big::HEEDS`. How it works: `docs/reference/how-it-works/recruiting.md`, "What does Can't sign yet mean?".
- **The cause** (report 2.2; code read). The signing stage skips an offer to a man the NCAA would not qualify (`run_signing_stage`). The game says so once, in the toast when you make the offer yourself, and in one line among his file's details ("1.98 core GPA · Not qualified yet"). A man your coordinator offered never shows it where you act on him.
- **The build.** A pill with its reason, in the look of "Past the class", on the board's row, the file's head, Find, the signing day board and the reveal, and one line in the dialog before an offer, a visit, a promise or your own time goes to him. The words are your staff's and name what he needs, as his file shows it. The pill goes the day he qualifies.
- **The proof.** A screen test for each place the pill shows, and one that it clears when his grades clear.
- Not in this lane: a real recruit under the line signs and has until he enrolls to qualify (`GAPS.md`). It is real life, so it needs no question, only its own lane. If it is built first, the pill names the risk instead. Either order works.

#### J18. The spring install comes to me first

**Built 2026-12-06** (`world/folk/install_meet.rs`; how it works in `docs/reference/how-it-works/staff-and-coaches.md`, "Systems"; tests in `crates/afm-engine/src/tests/install_meet.rs`). Identity is not checked in a screen test: the tests check what Identity reads (the installed systems and your guideline).


- **The cause** (report 2.3; code read). The install runs once, on the morning spring practice opens (`world/clock.rs` calls `systems::spring_install`), from your guidelines as they stand. With none set, your staff's choice goes in. No meeting, letter or date names that morning, and a change after it counts next spring. The only staff meeting in the game is the one after a game.
- **The build.** A staff meeting before spring practice opens, in the form of the built one (`folk/dialogue.rs`, `staff_meeting_day`): each coordinator says what he would install and why, from the game's own read of your men by job (`world/systems.rs`, as your staff's words and ranges), and what your own choice would cost in fit and in what your staff and players know. Your answer sets the guideline the install reads. The meeting's date is on the list of what needs you and among holiday's huge dates. Handed to your staff or left alone, the install runs as today and the morning report says what went in and why. The same meeting comes at every seat before its own install (the NFL's is `nfl_install`; the lane reads where high school's runs). AI head coaches choose by the same function as today.
- **The proof.** A career test: the meeting opens before the first spring practice, each answer installs what it says, and Identity shows the same system and the same cost before and after. No world measure: the AI's installs do not change.

#### J19. A discipline ruling made while I am away is interim

- **The cause** (report 4.5; code read). While you are away an arrest is handed to your staff, and they rule by their own standard: indefinitely for violence, else the charge's game (`folk/arrests.rs`, `staff_arrest`, `rule` with `staff`). The game's own measure for the charge in play was two games (`due`). A ruling cannot be taken back, and the only "Reinstate him" picks are in the court-day scene.
- **The build.** While you are away your staff holds the man out of practice and games and rules nothing. A matter you hand to your staff yourself is still theirs to rule, as today. The ruling is your first open decision when you are back, with your staff's recommendation and the usual measure for the charge in their words. The hold and your ruling are beats in his story (J3) and lines in the morning report (J10). AI programs' rulings do not change.
- **The proof.** A career test: an arrest during a holiday leaves the man held with no ruling; the return opens the decision first; the ruling you make is the one in force.
- **Built** 2026-12-06 (`world/folk/arrests.rs`, `hold`, `held_since`, `usual`; `world/folk/scene.rs`, `sweep`, `loud`; `world/decisions.rs`, `RULING_WAITS`; `rules::carry_out` with `Over::Arrest::held`; `storylines::decided::held`; four tests in `tests/discipline.rs`; how it works in `docs/reference/how-it-works/people.md`, "A ruling while you are away is interim"). Away means any sweep of the clock past an arrest meeting you did not hold or hand on (a holiday, a day finished from the live game, a jump). The court day comes into it too: a case settled while he is still held closes the arrest meeting and counts the hold as time out. The hold keeps him out of games only, as a suspension does; neither reaches the practice week (`GAPS.md`). Picks proposed, not confirmed: a starter is last season's starter, sits and suspensions count the held games as served, a lighter ruling is weighed as at least the games he sat, the hold's words.
- Beside this lane, not in it: a suspension you made indefinite yourself has no way back before the court day, though the pick's own hint promises one (`GAPS.md`, high). It is real life and sits in the same file. It is its own item unless it turns out to be a small fix inside this lane's code.

#### J20. What I change on the call sheet holds in any weather

- **The cause** (report 1.3; code read). A play you add goes on the version on screen only (`world/plans.rs`, `add_to_box`, the `WET` mark). The wet version is a copy of your coordinator's calls in the downs and red zone boxes, with no opening script. In rain, snow or wind of 15 mph or more both callers read the wet version (`game/sheet.rs`, `off_call`, `def_call`). So your script is not read, and a call of yours that is only on the dry version plays as barely practised (0.35 more plan load; `game/flow.rs`, `run_scrimmage_call`).
- **The build.** Your additions, cuts and order apply to both versions, with a switch on each of them for a change you want on one sheet only. The wet version gets an opening script: yours when you set one, with your coordinator's cut mark on a play he would not call in the wet. AI staffs' drafts do not change.
- **The proof.** Unit tests: an addition on the dry version is on the wet one with your mark; a cut on one is a cut on both; a game in rain opens with your script; your added play carries no extra plan load. `engine_hash` shows AI games play the same.
- Not in this lane: the forecast in the plan, which would tell you which version is up. It is designed and not built (`docs/design/plays-and-tactics.md`, topic 5).
- **Built** 2026-12-06 (`world/plans.rs`, `edit_line`, `add_line`, `twin`, `follow`, `wet_script`, `sync`; `game/sheet.rs`, `Card::practised`, `Card::dpractised`; `game/flow.rs`, the off-sheet read; the switch and each line's "on both" in `app/ui/screens/gameplan.js`; tests `tests/wet_sheet.rs`; how it works in `docs/reference/how-it-works/play-calling.md`, "Your changes on the call sheet"). A second cause found on the way: a call of yours was read as "off this week's sheet" against the staff's likely calls only, never the card, so a play you added read as barely practised even in dry weather; it now reads the whole card, dry and wet. Under the lane's brief, proposed, not confirmed: the defense's wet version gets the script too; "a play he would not call in the wet" is one nowhere on his own wet calls (the same play, or on defense the same coverage); the wet version of a new draft always has the script (his until you change it, then yours). `engine_hash` (600 games, three levels) gives the same fingerprints as main.

#### J21. My plan changes come back after the game

- **The cause** (report 1.2). The plan keeps your marks (`world/plans.rs`, `YOURS`, your coordinator's `CUT`), your if-thens, your instructions and your game rules, and the play log has every call. Nothing joins them after the game. Of five changes that week one came back by name, an if-then in the live feed. The keys check covers your staff's four keys only.
- **The build.** After the game each change you made to the week's plan or sheet gets one line from the play log: how often it came up and what it did, in the numbers the game page already uses, and your coordinator's view in his own words where you overruled him. A change that never came up says so. The lines sit on the game page beside "Your calls and your staff's", and on J22's page once it is in. Nothing in the world changes.
- **The proof.** A game test with a play kept against a cut mark, an added play, an if-then and an instruction, each line checked against the play log.
- **Built** 2026-12-06 (`world/plan_back.rs`, `capture`, `keep`, `lines`; the `KEPT` and `MOVED` marks and `Draft::cut` in `world/plans.rs`; `GameStats::fired` and `plan_trigger` in `game/flow.rs`; "Your changes to the plan" on the game page and the final screen, `lane_gameday/page.rs`, `app/ui/screens/gameday.js`; tests `tests/plan_back.rs`; how it works in `docs/reference/how-it-works/play-calling.md`, "Your changes come back after the game"). The cause had two parts: nothing joined the plan to the play log, and three of the seven changes left no trace to join (a keep cleared the cut mark, a cut removed the line, a move up left no mark), so the plan now keeps them. Under the lane's brief, proposed, not confirmed: a play counts on the snaps in its box's situations that ran it, from any look; a cut play's line counts its box without it; a line you took off is read against the whole game; the coordinator's words. AI games keep nothing new and play the same.

#### J22. The morning after a game is one page

- **The cause** (report 6.2). What a game leaves behind is on four screens and nothing points to them: the keys check under the next opponent's plan (`gameplan.js`), your fourth downs on Media (`lane_stories.rs`), the team talk behind a button on People, your calls against your staff's on the game page. "Finish the day" went from Saturday evening to Monday.
- **The build.** The first stop after a game is the morning after, and it opens one page: the keys check, your calls against your staff's, J21's lines, your fourth downs, the trainers, and the door to the team talk. Every part is the built view with a door to its full screen. Full screens stay full. The page leaves room for the two designed parts that are not built: the postgame talk and the next day's position grades (`docs/design/game-day.md`, topic 11).
- **The proof.** A screen test after a win and after a loss, at each seat, and after a game your staff ran.
- Starts with one mock-up for Cain's yes, as J14 did.
- **Mock-up (2026-12-06).** https://claude.ai/artifact/N44zLPCSfWqLPj9KPdrUbs, sources in the project folder at `afm/sanity-check-402/j22-j23-mockup/`. The morning after the UConn win you called (Sun 29 Aug 2027) and after the Michigan State loss your staff ran (Sun 12 Sep 2027, numbers read from the save), with J23's row on Home and its states through the week. Cain agreed to the mock-up and its six picks on 2026-12-06 ("agreed"): 1. **When it opens.** Finishing game day stops at 8 AM the next morning, once the trainers' list is in (Sunday in college, Saturday in high school, Monday in the NFL), not on Monday. 2. **Where it lives.** The first tab on Game day until the next kickoff; Home's "Last game" panel links to it; no new sidebar row. 3. **Still open from the game.** The press conference and the postgame notes show on the page too, and stay in the inbox. 4. **Where J23's row sits.** Full width on Home, under the Go to buttons, above the cards. 5. **Film.** It shows only while there is tape not yet studied. 6. **Bye weeks.** The row shows only what exists that week (the team talk); the plan, game rules and the wet sheet come back on plan day. The made-up values (dashed gold underline) are only there to show the shape; the build reads the game.
- **Built** 2026-12-07 (`crates/afm-game/src/lane_gameday/after.rs`, `open`, `page`, command `gameday_after`; the tab in `app/ui/screens/gameday.js`, `morningAfter`; `world/clock.rs`, `on_to_morning_after`; Home's last game slide in `lane_core/pages.rs`; tests in `tests/gameday.rs`, `check_morning_after`, after a game you called and one your staff ran, and `tests/seats.rs`, `morning_after`, at a high school and a CFL club; how it works in `docs/reference/how-it-works/clock.md`, "What is the morning after?"). The cause: nothing gathered what a game leaves, and "Finish the day" played to the next morning's first stop, so the morning had no page of its own. Taken under Cain's proxy, proposed, not confirmed: the page opens on its own once a game, then the tab you pick stays; with no next game on the schedule it stays 14 days; the calls that decided it are the four biggest swings; the trainers show six rows and "+N more"; "still open" is the postgame press conference, the staff meeting of the morning after and the postgame notes until read; the team talk counts a talk given since the game; the 8 AM stop plays through the 5 AM stop and leaves a 7 AM meeting open, since meetings wait until the office hour. The DC's "wants a change" panel of the loss mock-up shows as the staff meeting in "still open" with its first line. Left in `GAPS.md`.

#### J23. This week's unused levers, on Home

- **The cause** (report 6.2). Some levers are yours every week, and nothing says when one is untouched: the team talk (found in the third week), the four-minute rule at the bottom of the plan's third column, the wet sheet. Home shows what needs you (T1) and what comes next (T2). Neither lists what you could still do.
- **The build.** One row on Home: what is yours to do this week and not yet done, each with its door. The report's five: the team talk, film hours left, plan parts not yet looked at, game rules still on "Staff", a wet sheet never opened. It is not the list of what needs you: nothing on it stops Continue.
- **The proof.** A screen test: each lever shows while unused and goes when used or handed to your staff.
- Starts with one mock-up for Cain's yes. It can share J22's canvas.
- **Built (2026-12-06)** after Cain's yes to the mock-up ("agreed", 2026-12-06): `crates/afm-game/src/lane_core/levers.rs`, Home's row in `app/ui/screens/core.js` (`leversHtml`), the marks in `world/plans.rs` (`Levers`); how it works in `docs/reference/how-it-works/clock.md`, "What is 'Yours this week' on Home?". Picks taken in the build, proposed, not confirmed: the row shows from 14 days before your next game; in a week without a game only the team talk shows; the plan counts as used once game day's Game plan tab is opened, the rules while any of the five is on Staff, film once every opponent tape is studied or fewer than a tape's 3 hours are left; the team talk's menu reads "Not this week" and "Leave it off the row this season" (nobody gives it in your place, `GAPS.md`); a lever handed for the week shows dimmed as your staff's.

#### J24. Sideline words never stack

- **The cause** (report 3.6; code read). A word is due after a costly mistake, or once for each player at his third small one (`game/flow.rs`, `scan_mistakes`, `word_due`). Nothing limits how many come at one stoppage: eight in one game, three before one snap with 2:34 left. The card does not name the mistakes.
- **The build.** At most one word per stoppage comes to you: the one for the costliest mistake. His position coach says the others, and the feed shows what he said. The lane reads what a word does today in a game your staff runs, and the position coach's word works that way. In the same code, the card names the mistakes it counts. Simmed games and AI games do not change.
- **The proof.** A live game test with three words due at one stoppage: one card and two feed lines. `engine_hash` on simmed games.

### Order

- J15 before J16.
- J16 and J17 both change the board: one after the other, J17 first since it is small and needs nothing.
- J20 before J21 (both in `plans.rs`).
- J21 before J22 (both in `gameday.js`, and J22 waits for its mock-up anyway).
- J22 and J23 each wait for Cain's yes to a mock-up. One mock-up thread can draw both.

### Waves

Rolling, as above: start a lane the hour its "Needs" is merged and its "Don't run with" is not running.

| Wave | Lanes | Why they fit together | What Cain sees in play when it lands |
|---|---|---|---|
| 1 | **J15**, **J17**, **J18**, **J19**, **J20**, **J24**, and the mock-up for J22 and J23 | The signing stage, the recruit's pill, the install, the arrest ruling, the call sheet and the live game's stops share no functions | Signing day and the board count the same places. A recruit who cannot sign says so wherever I act on him. A staff meeting asks me what to install before spring practice. A man arrested while I am away waits for my ruling. My script is called in the rain. One word per stoppage. |
| 2 | **J16**, **J21** | J16 after J15 and J17, J21 after J20 | The men my class has no place for are named, and it is mine to settle. Each change I made to the plan comes back after the game. |
| 3 | **J22**, **J23** | Each after its mock-up; J22 after J21 | The morning after a game is one page. Home says what I have not used this week. |

Ten lanes, one thread each, and one mock-up thread: three small, six medium, one large. Only J15 needs a world run, on a small test world.

### Picks taken for Cain in this part

The ten proposals are agreed as written. Everything below is proposed, not confirmed (his to change):

1. **J22 and J23 start with one mock-up for his yes**, as J14 did. The other eight build straight from this plan.
2. **J15's measure runs on a small test world.** The lane says its cost and waits for his yes.
3. **J16 names the last of your commitments on your board** as the men without a place.
4. **J18's meeting comes seven days before spring practice opens**, at every seat before its own install.
5. **J19: an arrest of a starter is among holiday's huge moments.** Games a man misses while held count toward the ruling.
6. **J21 counts these changes:** a play added, a play kept against a cut mark, a play you cut, the script's order, an if-then, a player instruction, a game rule.
7. **J23 shows the report's five levers**, and one you leave to your staff on purpose can be hidden for the season.
8. **J24: the costliest mistake is the one whose play lost the most**, as the game page counts a play's worth.

### Not lanes here

Already designed or agreed, and missing in the game as played (the report's own list): what a practice gives back, game morning, the forecast in the plan, halftime changes, the postgame talk and the next day's grades. Each needs a place in the build order, not a decision. The report's gaps are in `GAPS.md` under "the big stretches by hand".
