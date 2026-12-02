# Game sanity check, seed 402: a month played by hand (system improvements)

2026-12-02. Report only. Nothing here is built and nothing is agreed until Cain says yes.

Cain asked for system improvements that lift the game to triple-A, found by playing and looking forward, not a bug list read back from memory. This is that pass.

## What was played

- One career at Louisville on the small seed 402 world (5% size, 3 history years), game `6390c74`, in the cloud.
- New head coach Dan Mercer, hired 1 January 2027. Played to Tuesday 26 January 2027: 26 game days.
- No holiday. Every decision made on the screens. Every letter and headline read. 76 decisions logged with what I expected. About 45 of them came back and were checked.
- Talks ran on the game's own moves (no API key). Nothing here judges live talks.
- **Not reached:** signing day (3 February), spring practice, any game, the season, the postseason. A month of January cost about 170 million tokens at this depth. See "What is left".

How to read it. **Logged** means I saw it on screen at the time, with the date and a picture. **Looked** means I searched for something and say where. **Impression** means a judgment. The baseline is `sanity-check-seed402-all-findings.md`; nothing from it is reported again. Comparisons with Football Manager, EA's dynasty mode and Out of the Park are from my knowledge of those games and were not checked in this run.

Evidence: `afm/sanity-check-402/hands-on/` in the project folder: `notes.md` (about 260 dated notes), `decisions.md` (D1 to D76 with what came back), `screenshots/` (220 pictures, numbers below), `save/` (the career on 26 January).

## The short version

The game already has more living detail than Football Manager in many places. What holds it under triple-A is not missing content. It is that the content does not travel.

1. **The game works out an answer and tells me a mood.** 36 of my players asked to talk about leaving. 32 left. The talks' summaries ("left in a better place than he came in") predicted nothing. The game holds his real lean and every part of it and shows none.
2. **What I do stays in the system where I did it.** I suspended a player on 2 January. On 21 January his story still waited for "the decision on his status", and on the 24th my screens still carried his suspension, a promise and a story after he had enrolled at Cincinnati.
3. **Consequences are announced and do not arrive.** "Every arrest is now a broken promise" (a booster, 2 January). Two arrests and a charge later: nothing from him.
4. **My staff works and never reports.** They signed four transfers in six days. Each reached me as a line in a list of other schools' news.
5. **The game knows I am losing and shows it where I am not looking.** "Behind Clemson, for now" on the daily list for a man with whom I was 58th of 252.
6. **Big days pass as rows.** The portal's opening day, the draft deadline, my first three signings, a three-day coaches' convention, the title game.
7. **The goals exist and never reach the working week.** A superb legacy screen, a boss with four goals, three ambitions of my own. None shows where I stand today, and no weekly choice says which one it serves.

## What already plays at triple-A level

These are the standard. Each improvement below asks another part of the game to work like one of these. All logged.

- **The school visit** (26 Jan, shot 0570). A sign-in sheet tied to my own chase ("Arkansas State was here yesterday (offered Grenier)"), where the school's players went, a coach who keeps what I did ("Asked about my kids before anything else"), what the next standing buys ("Known: His real list of prospects, the same day"), and a find in the weight room with "FIVE BLANKS · 1 FILLED" and a named step for each blank. A day with a place, people, a result and a road ahead.
- **The lost-transfer letter** (6 Jan, shot 0524). "Clayton Hayes chose Arizona over your offer... In his words: 'I trust those coaches. They were on me every day.'" Reason, rank, lesson.
- **"Where you stand"** on a transfer's file (8 Jan, shot 0526): my place of 232, his reasons against his top three, my coordinator's advice.
- **"Your staff's word"** (11 and 20 Jan, shots 0528, 0544). Each position coach brings recruits with his read against mine and how hard he pushes. Declining answers in kind: "He argued hard for him and takes it badly." Kept on his record for a look-back three years on.
- **The meeting at the map** (18 and 25 Jan, shots 0537, 0566). A finished week, last week's results, my own short list, one move.
- **Hand-off sheets** (many). What happens, what I give up, in numbers: "Michael Cobb sees through a polite answer 61 to 82 times in 100. You, 77."
- **The second arrest** (24 Jan, shot 0560). "When Anthony Lazarre Jr. was arrested, you had him suspended indefinitely. Your staff's standard: suspended indefinitely." Each ruling graded before I say it. My own precedent put in front of me.
- **The recruit's file and promise menu** (14 and 26 Jan, shot 0569). "What pulls him: what you have seen from him, not his numbers", each line with its proof and my school's grade. Five promises, each with its test.
- **Story pages** (19 Jan, shot 0540). Beats with heat, what the staff knows against what the public believes, sides by group, my moves with their price.
- **"Your legacy"** (26 Jan, shots 0573, 0574). Five standing chases with what holds, loses and pays each; a coaching tree; a Hall of Fame bar; ambitions as ladders.
- Also: the film room (shot 0236), the Needs map (0222), Training's finished week (0529), the Network tab (0559), the search box, the recruiting office's warning that a commit is wavering, a high school coach who is in class when I phone, "Everybody's calling about Kearny now. You were first."

## Q1. Did that matter?

Every decision was logged with what I expected, then checked.

**1.1 Stay-or-go talks give a mood, not an answer (logged; high).** 4 to 11 January. 36 players asked to talk about their future. Final count: 32 gone, 4 stayed. Summaries: "left in a better place than he came in", "No more doubts from me", "Trusts you". Five of Monday's six were in the portal the next morning (5 Jan). "What would make you stay?" returned "My brain's just loud right now" and once "Told you more than I planned" with nothing told (6 Jan). The one move that worked was a promised starting job (7 made, 4 held the man), which I cannot give to everyone. Talks handed to position coaches: 7 of 7 left. A raise above market, listening, straight talk, silence: all left. The docs (`recruiting.md`, "The day's read") show the game holds his lean and its parts: his place next fall, how far he believes my promise, trust, mood, pay against the going rate, a multi-year deal. None is shown. The quick "Talk about staying" answer "wants to finish what he started here" is a 60 in 100 draw in code (`front_office/college.rs`, `keep_talk`); one such man entered two days later.
- *Top games:* EA's dynasty names each player's dealbreaker and how my program grades on it before he leaves. Football Manager's unhappy player states what he wants and accepts a promise with a deadline.
- *Improvement:* every stay-or-go talk ends with a read my staff stands behind: how set he is, and the one or two things that would move him, drawn from the real parts. When he leaves, I get the letter a lost transfer already gets.

**1.2 What I do does not leave its own system (logged; high).** One event, several books:
- Lazarre: suspended 2 Jan, in the portal 4 Jan, charged 21 Jan, at Cincinnati 23 Jan. His story never got my ruling as a beat; on 21 Jan it still offered me "is suspended indefinitely" as a line to say, and after I said it on the record it still read "Next: the decision on his status". On 24 Jan my Rules tab still had him "Sitting now, to Sun 6 Feb 2028" and my ledger a promise to him due 1 Dec 2027 (shots 0543, 0555, 0563).
- Boosters: the donors screen says "Timothy Wessling: Not met · Never"; I sat with him on 2 Jan and gave him my word. The week's plan books "Dinner with Timothy Wessling (you haven't met him)" (shots 0566, 0568).
- One coach, one recruit, three reads in six days: "Bangs the table for him", 45-56 (20 Jan); "Your staff: a small-college player" on his reveal (21 Jan); "40-44, a small-college player", same coach (26 Jan).
- A commit is "wavering" in the office's letter and "He sounds settled" on his file the same day (26 Jan).
- A home visit booked in Lexington for a day the plan has me in Houston by plane. Neither screen sees the other.
- My three signings, twelve cuts, a suspension: not in the clips, the fans' show or any story (looked 3, 11 and 13 Jan). Only what I *say* in a story scene becomes a beat.
- *Top games:* in Football Manager a fine, a signing or a sale shows up in the news, the player's history, the squad's mood and the next press conference.
- *Improvement:* each decision writes one event that every screen about that person or case reads. Stories take my actions as beats. When a man leaves, what is open about him closes everywhere.

**1.3 Consequences are announced, then never arrive (logged; high).**
- Wessling, 2 Jan: "He's with you. Every arrest is now a broken promise." Since then a formal charge and two arrests. His page on 25 Jan: "Waiting to see". No letter, no call. The promise is not in the ledger.
- The ledger (25 Jan, shot 0567): twelve promises, all "Open", eleven due the same day (1 Dec 2027), four to men who have left. None shows whether I am on course.
- I ruled softer on the second arrest on purpose ("Light for what he did and his record"). The game recorded "sat out a game" on 24 January, seven months before a game. One day later that soft ruling was "your staff's standard" for a theft, and the harder ruling for the same offence was gone from the page. The Rules tab's "Your rulings, for consistency" still says "No rulings yet". The player's mood line was the same as after the hard ruling: "Thinks he was treated unfairly".
- Three high school coaches wrote "I'll give you my list" / "I'll tell you what I really think of my kids". None did.
- *Top games:* Football Manager's promises screen shows each promise, its time left and its state, and the player comes to the office when it is broken or kept.
- *Improvement:* a ledger that shows each promise's test and standing today, includes my word to boosters, the boss and recruits, and gives a kept or broken promise its moment with the person.

**1.4 An honest line cannot be told from a sales line (logged; medium).** 22 Jan: "I can't give you a starting job, Treyvon. I can give you a fair shot." Staff note: "you'd be overselling it." Result: "he didn't believe you could back it up." The move is judged by its topic, not its words. Same family: listening filed as "a talk with you went badly"; a promise of fair competition logged as "more snaps". No question to Cain: this belongs to the talk-replies design (`docs/design/talk-replies.md`) and to live talks, which this pass did not run.

## Q2. Did I see it coming?

**2.1 My place in a race is shown where I am not looking (logged; high).** Six transfers chased where another school had a head start: six lost. To the end each daily row said "Behind X, for now". The real place sat low on the man's file, after an offer: "16th of 232", and for another I was 58th of 252 (8 Jan). Michigan was "not among his top schools when we last read him: something moved late" (5 Jan letter). The letter with the reason came a day and a half after the result; the first word was a line in a general memo.
- *Top games:* EA's dynasty board shows my rank among his schools and who is rising, every week. Football Manager tells me the day a rival bids.
- *Improvement:* the daily lists and the day card show my place and its direction for every race, and say the day a new school comes in.

**2.2 The number that rules the fortnight moved in silence (logged; high).** 20 Jan: "room for 24 more. The class can take 18 more commitments." 24 Jan: "room for 7 more. The class can take 0 more commitments: new yeses wait for a place", with 14 offers out and ten days to signing day. Four staff transfers and two commitments explain six. Nothing I could find explains the rest, and nothing warned me. The mechanic is already in `GAPS.md` ("Your board's daily commitments ignore the class's places"); what is new is that the count has no ledger and no alarm.

**2.3 Money answers come after the commitment (logged; medium).** Three transfers signed on my first number, each "more than he expected" (9 Jan). A recruit chose "the NIL money at Louisville" from an offer list with no money column (21 Jan). One price guide for a punter and a corner. A three-year guarantee signed by changing a dropdown.
- *Top games:* Football Manager lets me ask the agent what it will take before I bid.
- *Improvement (no question yet):* a price read before I commit: what he expects and what my staff thinks he is worth to us.

**2.4 Warnings that work, as the standard (logged).** "Quincy Moses is wavering. East Tennessee State is working him... One call to his family this week is your chance to hold him." The second arrest's precedent. The president read "Losing patience" on my first day and still on day 20, with no reason and no way to meet him; that is his starting value on a scale written for a boss who has watched me (`folk/boss.rs`, `trust_short`), so it warns of nothing.

## Q3. Was that day worth playing?

Logged, for the days this month held:

| Day | What the game gave |
|---|---|
| Takeover day (1 Jan) | Eight chained meetings, about 25 minutes of real choices. Good. |
| Portal opens (4 Jan) | "The transfer portal opens today." 36 letters, one a minute. No board from the staff. |
| My first three signings (9 Jan) | Three toasts. |
| Draft deadline (15 Jan) | Flagged on its last day: "talk to your 55 underclassmen". |
| A private sit-down with my coordinator about his job (19 Jan) | A confirm box and a toast. No talk, no tape (`storylines/moves.rs`: a private move is a beat only). |
| Donor dinner (21 Jan) | Good moves with previews, a real read of the man, then "There's no drive to give to." A dead end my staff booked. |
| A commit's hat reveal and his call (21, 22 Jan) | Good. The reveal played a day before the call that says "before I post it". |
| Coaches' convention (22 Jan) | "Half the hiring of the year happens here, at the bar." 12 of my 16 hours. Result: "You met 4 coaches", four small-college assistants I did not choose. |
| Testing day (25 Jan) | Never appeared, though day one said "every job is open until testing day". |
| Title game (25 Jan) | A result row. A Louisville single-season rushing record the same night: a news row at 1 AM. |
| School visits (19, 26 Jan) | The best days of the month. |

- *Top games:* Football Manager's deadline day (a live day with a clock, rumours and late calls). Out of the Park's draft day.
- *Improvement:* a day sheet for each big day: the staff's morning board (who decides today, where I stand, what I can still do), the day's changes as they land, an evening wrap of what the day changed. Signing day and portal opening day first. Signing day itself was not reached in this pass; the baseline has it as a live stop with no action.

## Q4. Who is alive in here?

Many people are (see the standard above). The gap is that they act when a script fires and stay silent when they have a stake.

**4.1 People with a stake do not come to me (logged; high).**
- My defensive coordinator's job is a public story for nine days. He never says a word. I found the story by chance.
- The booster with my word says nothing after two arrests.
- "William Askins: away: he lost someone close to him" and the same for Chase Fraser: two bereaved players, shown as lines on the tab about suspensions (24 Jan). No letter, no choice.
- The coaches who signed four transfers never told me.
- The president "doubts" me and cannot be met.
- Family calls open "Something changed, and he wants to hear it from you" and do not say what (22 Jan). One did: "Maryland came in yesterday" (26 Jan). The game knows the trigger each time.
- *Top games:* in Football Manager people knock: "X wants a word", and an ignored concern grows.
- *Improvement:* anyone with a stake in something I did, or that happened to him, gets one scene or letter in his own voice within days.

**4.2 Reactions come from a short list (logged; medium).** "Thinks he was treated unfairly" after a hard ruling and after the lightest one. "A close friend left the team" three times in one cell. "The draft is on his mind" for a backup tight end and a punter. No question: this is content depth, to weigh when 4.1 is built.

## Q5. Can I play at the height I want?

The hand-off sheets, "Who runs what" and "Your staff's word" are the right design. Three things are missing around them.

**5.1 The staff works and never reports (logged; high).** I handed over the portal on 5 Jan. On 13 Jan I noted that the staff showed no work. Wrong: they signed Abel Sandoval (18 Jan), William Cossey (20 Jan), Colby Mayberry (22 Jan) and tight end Maison Davis-Brown (23 Jan; 50-53, near a typical starter). Each reached me as a line under "Starters and 4 or 5 stars elsewhere". The portal desk lists my ten targets and none of theirs. The welcome letter had promised: "Anything you can't get to, they will cover and tell you how it went."
- *Top games:* Football Manager's inbox reports each thing a delegated staff member did. Out of the Park lists who controls what, task by task.
- *Improvement:* a morning report of what my staff did in my name yesterday (signed, offered, ruled, called), each with its reason.

**5.2 The best loop stops at recruits (logged; medium).** "Your staff's word" brings me recruits with a read and a reason. Transfers get nothing like it; the staff may offer a place alone and no money, since every NIL dollar is mine (Cain, 2026-11-07).
- *Improvement:* the staff brings transfer finds the same way, with the money it would take as an ask. The dollars stay mine.

**5.3 A hand-off cannot carry what I want (logged; medium).** A position coach sent to a stay-or-go talk "can only ask him to stay" (5 Jan); 7 of 7 left. Handed family calls come back as "He made the case for playing time and the school". A booster handed to my chief of staff: "took the meeting... and noticed", not a word of what he asked.
- *Improvement:* a hand-off carries my intent (keep him, let him go, find out what he wants) and comes back with what was said.

**5.4 The same choice every morning (logged).** Wednesday's 24 offers came back as family calls: two, two, two, three, then five in one morning, each pinned and blocking Continue until held or handed. There is no standing order by kind. No new question: this is the baseline's open item on routine meetings.

**5.5 "Leave it to the position coaches: Nothing more is done" (logged; medium).** The morale memo's own words (25 Jan). The other answer is one click: "You sit down with each. Their mood rises." Handing morale down does nothing, and doing it myself is a button with the result promised.

## Q6. Do I know what matters right now?

The baseline's four lists of "needs you" (T1) are being fixed. New here:

**6.1 Letters that ask me to act have no door (logged; high for its cost).** "One call to his family this week is your chance to hold him": "Add a note" only; reaching the man took me six tries, and his file has no call move (26 Jan). High school coaches' letters ("Call me any time") have no call button and no link to the boy. Story letters have no door to the story. The live stop "ROBERT DEAN IS CALLING BACK" has no way to take the call, two weeks running (shot 0571).
- *Top games:* Football Manager's inbox items carry their action buttons.
- *Improvement:* every letter or card line that asks for an action carries the door to it.

**6.2 Things I found late, because nothing points to them (logged).** The fresh-start rule for inherited offers (day 5). "Who runs what" (day 5). A multi-year deal holds a man (found in the docs, day 7). "Talk about staying" (a row menu, day 7). Nine scenes waiting on the People hub's agenda, most of them seniors' exit meetings (day 13). The stories screen (day 13). The Draft view. My three ambitions, picked on day one and never kept because of a second confirm I missed; the legacy page said "0 of 3 of your own" for 26 days.

**6.3 A talk about a man's future does not show the man (logged; medium).** No role, no read of him, no stats, no money, no seasons left, no coaches' call on the talk screen (4 Jan). I kept a table beside the game.
- *Improvement (no question yet):* the man's card in a talk shows those six things.

**6.4 Costs that are not shown (logged).** My week's hours fell from 28 to 16 across two talks, one film and 22 quick talks, with no cost shown at the click (8 Jan). The dinner cost no hours; the convention cost twelve and said so.

## Q7. What am I chasing?

**7.1 Goals without a standing (logged; high).** The boss: "Sign a top-6 class in the conference", "Not yet". The board: "112th, public rank of 142" (20 Jan), then 75th (24 Jan), no reason for the jump, no conference place, no gap to sixth, and 0 places left. I cannot tell if the goal is alive. My ambitions' ladders show a next step and no standing. "Conference climb: Slipping" sits on its own screen.
- *Top games:* Football Manager's club vision grades each objective as the season runs. EA's dynasty shows contract goals with progress. Out of the Park shows owner goals with a status.
- *Improvement:* one scoreboard for the job: the boss's goals, my ambitions and the five chases, each with a light and the number behind it.

**7.2 The week does not know the goals (logged; medium).** "At stake: the class" in a week whose class has no places. A donor dinner before any drive can exist. "Last week bought" lists the staff's totals and nothing of my own four scenes. Training gives no block goal and no reason to change a period (12 Jan).
- *Improvement (inside 7.1 if agreed):* each weekly plan says which goal it serves.

## The seven guesses, tested

| # | Guess | What the month showed |
|---|---|---|
| 1 | Decisions never come back with a face | Half wrong. Inside one system they do: a pay cut answered in three hours with a row per man; a precedent in the next arrest; families calling after a signing. Across systems they do not (1.2, 1.3). |
| 2 | A season doesn't build to anything | Not tested in season. In January the goals exist and show no standing (7.1). |
| 3 | The big days aren't events | Logged for six days (Q3). Wrong for visits, the takeover day and reveals. Signing day and game days not reached. |
| 4 | Staff don't run what you hand them | Wrong. They do the work and never report it (5.1), and cannot carry my intent (5.3). |
| 5 | You can't tell why you won or lost | No game played. For a lost transfer the "why" is the best letter in the game. For a player who leaves there is none (1.1). |
| 6 | Out of work is a waiting room | Not tested. |
| 7 | The world doesn't talk about you | It does, on its own screens, and quotes what I say the next morning. It does not register what I do (1.2). |

## Corrections I made to my own notes

Kept here so the record can be trusted.
- "The place in a race is not shown": it is, on the file, after an offer (8 Jan).
- "Exit meetings never came": they were on the People hub's agenda (13 Jan).
- "The staff shows no portal work": the work was done and not shown (24 Jan).
- "The staff proposal would not drop": I had not confirmed on its sheet (21 Jan).
- "My ambitions were lost": I had missed the second confirm (26 Jan).
- A promise I meant to make to one player was never made: my script ended the talk first (7 Jan).
- On 26 Jan a recruit asked "How much are we talking about?" and my next pick was already set; I did not look at whether a money answer was offered.

## Proposals for Cain

Each is one build, yes or no. Sizes and details would come in a design round. None is on any list.

1. Stay-or-go talks end with my staff's read: how set he is, and what would move him. **My pick: yes.**
2. A player who leaves gets a "why he left" letter like the lost-transfer letter. **My pick: yes.**
3. What I do (a ruling, a signing, a cut) becomes a beat in the stories it touches. **My pick: yes.**
4. The promises ledger shows each promise's test and where it stands today. **My pick: yes.**
5. My word to boosters, the boss and recruits goes in that ledger too. **My pick: yes.**
6. A kept or broken promise gets its moment: the person comes to me. **My pick: yes.**
7. Daily lists show my place in each race and its direction, and say the day a new school comes in. **My pick: yes.**
8. A morning report of what my staff did in my name yesterday, with reasons. **My pick: yes.**
9. The staff brings transfer finds like "Your staff's word", with the money it would take as an ask. **My pick: yes.**
10. A hand-off carries my intent and comes back with what was said. **My pick: yes.**
11. Big days get a day sheet (morning board, changes as they land, evening wrap), signing day and portal opening day first. **My pick: yes.**
12. People with a stake come to me in their own voice (the coordinator under fire, the booster after an arrest, a bereaved player's coach). **My pick: yes.**
13. One scoreboard for the job: boss's goals, my ambitions, the five chases, each with a light and its number. **My pick: yes.**
14. Every letter or card line that asks me to act carries the door to that act. **My pick: yes.**

Noted without a question yet: a price read before I commit money (2.3); the man's card in a talk (6.3); when a man leaves, everything open about him closes on every screen (1.2).

## Side list: bugs, one line each

All logged. Not the point of this pass.

- Autosave fails with small red text only ("Autosave failed 12:27 AM: save by hand"); saving by hand works.
- The coaching-change portal window's end is given as 15, 17, 20, 23, 25, 30 and 31 January in successive notices.
- A live stop "Call: Robert Dean is calling back" with nothing to press; the call never happens.
- "Sat out a game" recorded in January; the ruling menu assumes a game week ("Sit him for the next game", "He plays").
- "Your rulings: No rulings yet" after two rulings of mine.
- The staff's code for a theft is taken from my last ruling on a fight.
- The president reads "Losing patience" on the Boss tab and "Doubts you" on his page; both from day one.
- "Your meetings: You haven't met yet" above the log of our meeting (Wessling).
- Donors list shows Terry Bodenhamer and Michael Bradford twice each.
- Name suffixes as people ("Saw III", "II to Miami-Dade", "Jr. to Orlando").
- Seniors out of eligibility as captains, in the two-deep, in a "start him this week" proposal, and "getting the reps" in a talk.
- "+ Period" adds "Film: the opponent" with no game ahead; "Next: practice at 3:45 PM" in the first week of January.
- "Suspended indefinitely (through Sun 6 Feb 2028)".
- A handed talk logged as "A talk with you went well"; "you had him sat out a game"; "louisville" in a letter.
- New transfers down because "A close friend left the team".
- "Your calls" empty after my draft advice; the card says 55 men, the view lists 46.
- "Met at afca convention 2026" in January 2027; the default save name "Louisville 2026" in 2027.
- "L7 Conference climb: 17th of 17... the climb now is staying on top"; "Playoff résumé: Inside" at rank 0.
- A recruit 60 miles away asks "how long is the haul?"; the old head coach "also in the room" as offensive coordinator.
- The board's step strip shows places open at eight positions while the class has 0 places left.
- News said 20 recruits to offer and the tab held 6; on 25 Jan it said 9 and the tab held 0.

## What is left

The save is in the project folder (`hands-on/save/`, 26 January 2027) with the driver and the two logs; a next thread can pick up from them.

Open traces, with dates: the home visit with Moses (27 Jan); the fresh start ends (30 Jan); signing day (3 Feb): Moses, Brown and Pepe, the class against "top 6", whether 0 places blocks a yes; the dinner with Wessling; Souther after "takes it badly"; the convention's four names; Fitzgerald's and the other start promises; the three "sat out a game" rulings; next Monday's morale memo after "leave it to the position coaches"; the Adam Kye story after the sit-down; the find at Lumberton and its four blanks; the first step of each ambition in the fall.

Never reached: spring practice, a game week, a live game, a loss, the rivalry game, the end of the season. Guesses 2, 5 and 6 need them.

Cost, plainly: January took one thread and about 170 million tokens. A whole season at this depth would be ten threads or more. A cheaper way to cover what is left: one more thread that plays only the big stretches by hand (signing day, the first week of spring, one game week with a live game, the week after a loss) and lets the staff carry the weeks between. That is Cain's call.

## Gaps noticed

Added to `GAPS.md` as two entries (Logic, UI) pointing here. Engine: none; no game was played.
