# Sanity check seed 402, a month by hand: the build plan for the 14 (2026-12-02)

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
