# Game sanity check, seed 402: a month played by hand (system improvements)

2026-12-02. Report only. Nothing here is built. **Update, 2026-12-02:** Cain agreed to all 14 proposals ("agree on all, build propasal to start asap"). The lanes are in `sanity-check-seed402-hands-on-plan.md` (J1 to J14). **Part 2, 2026-12-03:** the big stretches played by hand (signing day, spring practice, a game week with a live game, the week after the first loss) are in `sanity-check-seed402-hands-on-part2.md`, with proposals numbered from 15.

Cain asked for system improvements that lift the game to triple-A, found by playing and looking forward, not a bug list read back from memory. This is that pass.

## What was played

- One career at Louisville on the small seed 402 world (5% size, 3 history years), game `6390c74`, in the cloud.
- New head coach Dan Mercer, hired 1 January 2027. Played to Tuesday 26 January 2027: 26 game days.
- No holiday. Every decision made on the screens. Every letter and headline read. 76 decisions logged with what I expected. About 45 of them came back and were checked.
- Talks ran on the game's own moves (no API key). Nothing here judges live talks.
- **Not reached:** signing day (3 February), spring practice, any game, the season, the postseason. A month of January cost about 170 million tokens at this depth. See "What is left".
- **Checked before sending.** On 2 December every proposal was read against the design docs, the code and the saved game. Six of the first fourteen changed and four claims of mine were wrong. See "The review of 2 December".

How to read it. **Logged** means I saw it on screen at the time, with the date and a picture. **Looked** means I searched for something and say where. **Code** means read from the code or the docs, not seen in play. **Impression** means a judgment. The baseline is `sanity-check-seed402-all-findings.md`; nothing from it is reported again. Comparisons with Football Manager, EA's dynasty mode and Out of the Park are from my knowledge of those games and were not checked in this run.

Evidence: `afm/sanity-check-402/hands-on/` in the project folder: `notes.md` (about 260 dated notes), `decisions.md` (D1 to D76 with what came back), `screenshots/` (222 pictures, numbers below), `save/` (the career on 26 January), `review-0212.md` (the review), `letters-without-doors.json` (the count in 6.1).

## The short version

The game already has more living detail than Football Manager in many places. What holds it under triple-A is not missing content. It is that the content does not travel.

1. **The game works out the answer and tells me a mood.** 36 of my players asked to talk about leaving. 32 left. Each talk ended on a line like "left in a better place than he came in". The next morning my staff's memo said why he went. The read exists. It comes a day late.
2. **What I do stays in the system where I did it.** I suspended a player on 2 January. On 21 January his story still waited for "the decision on his status", and on the 24th my screens still carried his suspension, a promise and a story after he had enrolled at Cincinnati.
3. **A consequence is announced, then nothing shows.** "Every arrest is now a broken promise" (a booster, 2 January). Two arrests and a charge later: nothing from him. The game judges that promise once, at the end of the season.
4. **My staff works and never reports.** They signed four transfers in six days. Each reached me as a line in a list of other schools' news.
5. **The game knows I am losing and shows it where I am not looking.** "Behind Clemson, for now" on the daily list for a man with whom I was 58th of 252.
6. **Big days pass as rows.** The portal's opening day, the draft deadline, my first three signings, a three-day coaches' convention, the title game.
7. **The goals exist and never reach the working week.** A superb legacy screen, a boss with four goals, three ambitions of my own. None shows where I stand today, and no weekly choice says which one it serves.
8. **Three fixes are already agreed and are not in the game.** People who come to me with their own business: written, tested, and called by no screen. Letters with doors: a decided rule that 95 of my 328 letters miss. Signing day hour by hour: decided, and the baseline saw a stop with no action.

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

**1.1 The staff's read comes a day late (logged; high).** 4 to 11 January. 36 players asked to talk about their future. Final count: 32 gone, 4 stayed. The letter that brings each talk says "Ibrahim Fuller asked for time with you" and no more. The talk ends on a mood: "left in a better place than he came in", "No more doubts from me", "Trusts you". Five of Monday's six were in the portal the next morning (5 Jan). That morning's memo then told me why, in a column "Why, as we hear it": "coaching change" for Fuller, my best player, whom I had just given a raise. In the talk, "What would make you stay?" had returned "My brain's just loud right now". The one move that worked was a promised starting job (7 made, 4 held the man), which I cannot give to everyone. Talks handed to position coaches: 7 of 7 left. A raise above market, listening, straight talk, silence: all left. The docs (`recruiting.md`, "The day's read") show the game holds his lean and its parts: his place next fall, how far he believes my promise, trust, mood, pay against the going rate, a multi-year deal. The quick "Talk about staying" answer "wants to finish what he started here" is a 60 in 100 draw in code (`front_office/college.rs`, `keep_talk`); one such man entered two days later.
- *Not seen:* this pass had no key. With a key, each talk has a left panel "What he's after" that sharpens as he opens up (talk replies item 14, built; `live_talk/persona/view.rs`). The talk lines quoted here are the game's own, without a key. The counts and the memo are the same either way.
- *Top games:* EA's dynasty names each player's dealbreaker and how my program grades on it before he leaves. Football Manager's unhappy player states what he wants and accepts a promise with a deadline.
- *Improvement:* the staff's read comes with the talk: why he is looking and how set he is (proposal 1). The memo on those who went says what might have kept each, as the lost-transfer letter does (proposal 2). Today it gives one word a man and a line of detail for the first three only (`lane_core/mail.rs`, `.take(3)`; 14 entered on 4 Jan).

**1.2 What I do does not leave its own system (logged; high).** One event, several books:
- Lazarre: suspended 2 Jan, in the portal 4 Jan, charged 21 Jan, at Cincinnati 23 Jan. His story never got my ruling as a beat; on 21 Jan it still offered me "is suspended indefinitely" as a line to say, and after I said it on the record it still read "Next: the decision on his status". On 24 Jan my Rules tab still had him "Sitting now, to Sun 6 Feb 2028" and my ledger a promise to him due 1 Dec 2027 (shots 0543, 0555, 0563). *Code:* a story's next step is one fixed line for its family (`storylines/view.rs`, `Family::OffField => "the decision on his status"`), so no ruling can move it. A promise to a man who left does close quietly, but only on its due day (`folk/talks.rs`, `check_promises`).
- Boosters: the donors screen says "Timothy Wessling: Not met · Never"; I sat with him on 2 Jan and gave him my word. The week's plan books "Dinner with Timothy Wessling (you haven't met him)" (shots 0566, 0568).
- One coach, one recruit, three reads in six days: "Bangs the table for him", 45-56 (20 Jan); "Your staff: a small-college player" on his reveal (21 Jan); "40-44, a small-college player", same coach (26 Jan).
- A commit is "wavering" in the office's letter and "He sounds settled" on his file the same day (26 Jan).
- A home visit booked in Lexington for a day the plan has me in Houston by plane. Neither screen sees the other.
- My three signings, twelve cuts, a suspension: not in the clips, the fans' show or any story (looked 3, 11 and 13 Jan). Only what I *say* in a story scene becomes a beat.
- *Top games:* in Football Manager a fine, a signing or a sale shows up in the news, the player's history, the squad's mood and the next press conference.
- *Improvement:* my decisions count as beats in the stories they touch (proposal 3). When a man leaves, what is open about him closes that day (proposal 4).

**1.3 A consequence is announced, then nothing shows (logged; high).**
- Wessling, 2 Jan: "He's with you. Every arrest is now a broken promise." Since then a formal charge and two arrests. His page on 25 Jan: "Waiting to see". No letter, no call. *Code:* the promise is stored, and its test already reads broken (`folk/backers.rs`, `clean_since`: any arrest since the promise). It is judged once, on its due day at the end of the season (`folk/talks.rs`, `check_promises`). So the consequence lands in about ten months, and nothing marks it before.
- The ledger (25 Jan, shot 0567): twelve promises, all "Open", eleven due the same day (1 Dec 2027), four to men who have left. *Code:* the game keeps a state for each open promise (on track, behind, owed, missed: `docs/design/promises.md`, built). The ledger shows only Open, Kept, Broken or Closed (`app/ui/screens/people.js`). It also lists the newest twelve and no more (`lane_people.rs`, `.take(12)`): I had made sixteen or more, so my two oldest, both to boosters, were off the screen.
- I ruled softer on the second arrest on purpose ("Light for what he did and his record"). The game recorded "sat out a game" on 24 January, seven months before a game. One day later that soft ruling was "your staff's standard" for a theft, and the harder ruling for the same offence was gone from the page. The Rules tab's "Your rulings, for consistency" still says "No rulings yet". The player's mood line was the same as after the hard ruling: "Thinks he was treated unfairly".
- Three high school coaches wrote "I'll give you my list" / "I'll tell you what I really think of my kids". None did by 26 January.
- *Top games:* Football Manager's promises screen shows each promise, its time left and its state, and the player comes to the office when it is broken or kept.
- *Improvement:* the ledger shows where each promise stands (proposal 5). Already agreed and not asked again: a player comes to me when his promise slips (promises design, item 7). That reads practices and games, so January could not show it.

**1.4 An honest line cannot be told from a sales line (logged; medium).** 22 Jan: "I can't give you a starting job, Treyvon. I can give you a fair shot." Staff note: "you'd be overselling it." Result: "he didn't believe you could back it up." The move is judged by its topic, not its words. Same family: listening filed as "a talk with you went badly"; a promise of fair competition logged as "more snaps". No question to Cain: this belongs to the talk-replies design (`docs/design/talk-replies.md`) and to live talks, which this pass did not run.

## Q2. Did I see it coming?

**2.1 My place in a race is shown where I am not looking (logged; high).** Six transfers chased where another school had a head start: six lost. To the end each daily row said "Behind X, for now". The real place sat low on the man's file, after an offer: "16th of 232", and for another I was 58th of 252 (8 Jan). Michigan was "not among his top schools when we last read him: something moved late" (5 Jan letter). The letter with the reason came a day and a half after the result; the first word was a line in a general memo. *Code:* the row's words come from the gap to the leader only (`lane_frontoffice/college.rs`).
- *Top games:* EA's dynasty board shows my rank among his schools and who is rising, every week. Football Manager tells me the day a rival bids.
- *Improvement:* the daily lists show my place in each race (proposal 6).

**2.2 The number that rules the fortnight moved in silence (logged; high).** 20 Jan: "room for 24 more. The class can take 18 more commitments." 24 Jan: "room for 7 more. The class can take 0 more commitments: new yeses wait for a place", with 14 offers out and ten days to signing day. Four staff transfers and two commitments explain six. Nothing I could find explains the rest, and nothing warned me. The mechanic is already in `GAPS.md` ("Your board's daily commitments ignore the class's places"); what is new is that the count has no ledger and no alarm.
- *Improvement:* a warning the day the class's places run short, with what took them (proposal 7).

**2.3 Money answers come after the commitment (logged; no proposal).** Three transfers signed on my first number, each "more than he expected" (9 Jan). A recruit chose "the NIL money at Louisville" from an offer list with no money column (21 Jan). A three-year guarantee signed by changing a dropdown. No proposal: Cain's rule is that the game never names money for me (2026-11-08; the going rate beside each box is only an estimate). Logged for the record.

**2.4 Warnings that work, as the standard (logged).** "Quincy Moses is wavering. East Tennessee State is working him... One call to his family this week is your chance to hold him." The second arrest's precedent. The president read "Losing patience" on my first day and still on day 20, with no reason and no way to meet him; that is his starting value on a scale written for a boss who has watched me (`folk/boss.rs`, `trust_short`), so it warns of nothing.

## Q3. Was that day worth playing?

Logged, for the days this month held:

| Day | What the game gave |
|---|---|
| Takeover day (1 Jan) | Eight chained meetings, about 25 minutes of real choices. Good. |
| Portal opens (4 Jan) | "The transfer portal opens today." 36 letters from my own players, one a minute. At 7:05 PM the staff's memo: 1,404 entered, one who "fits what we need": the man whose tape I had watched myself an hour before. |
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
- *Already decided, not asked again:* signing day hour by hour, with draft night, cutdown day, the deadline and the playoff bracket (`docs/design/screens.md`, the big moments). The baseline saw signing day as a stop with no action. This pass did not reach it.
- *Improvement:* portal opening day is not on that list (proposal 8). A private move in a story opens the talk with that man (proposal 9).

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
- *Already agreed, not asked again:* people coming to you is part of live talks v3 (agreed 2026-11-15). The rule for who comes is written and tested (`world/folk/persona/coming.rs`, `comes`): a buried player, a pay gap, a man who asked to see me about the portal, a death or a sick parent, a family about playing time, an agent's deadline, a recruit whose rival moved ahead. Only a test calls it; `GAPS.md` already says it is not wired. Staff and boosters coming to me are listed as not built (`docs/reference/how-it-works/live-talks.md`). The month shows what that costs.

**4.2 Reactions come from a short list (logged; medium).** "Thinks he was treated unfairly" after a hard ruling and after the lightest one. "A close friend left the team" three times in one cell. "The draft is on his mind" for a backup tight end and a punter. No question: this is content depth, to weigh when people come to me.

## Q5. Can I play at the height I want?

The hand-off sheets, "Who runs what" and "Your staff's word" are the right design. Four things are missing around them.

**5.1 The staff works and never reports (logged; high).** I handed over the portal on 5 Jan. On 13 Jan I noted that the staff showed no work. Wrong: they signed Abel Sandoval (18 Jan), William Cossey (20 Jan), Colby Mayberry (22 Jan) and tight end Maison Davis-Brown (23 Jan; 50-53, near a typical starter). Each reached me as one line under "Starters and 4 or 5 stars elsewhere" in the day's portal memo, among other schools' moves (read again from the letters on 2 Dec). The portal desk lists my ten targets and none of theirs. The welcome letter had promised: "Anything you can't get to, they will cover and tell you how it went."
- *Top games:* Football Manager's inbox reports each thing a delegated staff member did. Out of the Park lists who controls what, task by task.
- *Improvement:* a morning report of what my staff did in my name yesterday (signed, offered, ruled, called), each with its reason (proposal 10).

**5.2 On portal days nobody on my staff watches the tape (logged; high).** The daily memo says "Your staff sorted out the ones that matter, with its read of each" and has a section "Fits what we need". In 17 daily memos (1 to 25 Jan) it named one man out of 5,418 entrants: the one whose tape I had watched myself (4 Jan). In those weeks 32 of my players left, the punter and the kicker among them. *Code:* a man can fit only if my staff already has a read of him (`lane_core/mail/portal.rs`, `day_messages`), and the read column is a dash for most entrants. "Your staff's word" brings me recruits with a read and a reason every Monday. Transfers get nothing like it.
- *Improvement:* on portal days my staff watches the entrants at positions we need, so the list fills (proposal 11). The money stays my number (Cain, 2026-11-07).

**5.3 A hand-off cannot carry what I want (logged; medium).** A position coach sent to a stay-or-go talk "can only ask him to stay" (5 Jan); 7 of 7 left. Handed family calls come back as "He made the case for playing time and the school". A booster handed to my chief of staff: "took the meeting... and noticed", not a word of what he asked.
- *Improvement:* a hand-off carries what I want from it: keep him, let him go, or find out what he wants (proposal 12).

**5.4 The same choice every morning (logged).** Wednesday's 24 offers came back as family calls: two, two, two, three, then five in one morning, each pinned and blocking Continue until held or handed. There is no standing order by kind. No new question: this is the baseline's open item on routine meetings.

**5.5 "Leave it to..." that does nothing (logged and code; medium).** The morale memo's own words (25 Jan): "Leave it to the position coaches: Nothing more is done." The other answer is one click: "You sit down with each. Their mood rises." Three mail answers are worded as a hand-off and do nothing: "Leave it to the staff" (`lane_core/mail.rs:976`), "Leave it to the position coaches" (`:2005`), "Leave it to the trainers" (`mail/trainer.rs:158`).
- *Improvement:* a "Leave it to..." answer makes those people do the work, at their own skill (proposal 13).

## Q6. Do I know what matters right now?

The baseline's four lists of "needs you" (T1) are being fixed. New here:

**6.1 Letters without a door (logged and counted; high for its cost).** "One call to his family this week is your chance to hold him": "Add a note" only; reaching the man took me six tries, and his file has no call move (26 Jan, shot 0577). High school coaches' letters ("Call me any time") have no call button and no link to the boy. Story letters have no door to the story. The live stop "ROBERT DEAN IS CALLING BACK" has no way to take the call, two weeks running (shot 0571).
- *Counted on 2 Dec, from the saved game's own letter data:* 95 of the 328 letters in my inbox carry no link, no subject page and no answer. By kind: 23 "moves on", 22 "New coach at" a school, 19 "Call me any time", 9 compliance notices, 5 "is slipping", 3 story letters, 3 morning clips, 3 ground memos, 2 warnings from the recruiting office, 2 "a 4-star now", 4 others. Most are letters from the Ground side about people and schools on my map.
- *Top games:* Football Manager's inbox items carry their action buttons.
- *Already decided, not asked again:* every noun is a link, inbox text included; an inbox mail opens its subject beside it; answers are buttons (`docs/design/screens.md`, topic 17, rules 1 and 8 and the Inbox row).

**6.2 Things I found late, because nothing points to them (logged).** The fresh-start rule for inherited offers (day 5). "Who runs what" (day 5). A multi-year deal holds a man (found in the docs, day 7). "Talk about staying" (a row menu, day 7). Nine scenes waiting on the People hub's agenda, most of them seniors' exit meetings (day 13). The stories screen (day 13). The Draft view. My three ambitions, picked on day one and never kept because of a second confirm I missed; the legacy page said "0 of 3 of your own" for 26 days.

**6.3 A talk about a man's future does not show the man (logged; no question).** No role, no read of him, no stats, no money, no seasons left, no coaches' call on the talk screen (4 Jan). I kept a table beside the game. This is the talk without a key; with a key the talk has a left panel I could not see.

**6.4 Costs that are not shown (logged).** My week's hours fell from 28 to 16 across two talks, one film and 22 quick talks, with no cost shown at the click (8 Jan). The dinner cost no hours; the convention cost twelve and said so.

## Q7. What am I chasing?

**7.1 Goals without a standing (logged; high).** The boss: "Sign a top-6 class in the conference", "Not yet". The board: "112th, public rank of 142" (20 Jan), then 75th (24 Jan), no reason for the jump, no conference place, no gap to sixth, and 0 places left. I cannot tell if the goal is alive. My ambitions' ladders show a next step and no standing. "Conference climb: Slipping" sits on its own screen. Not reached: the athletic director's own goals come the day after signing day, with a verdict in late August (`docs/design/ground/goals.md`).
- *Top games:* Football Manager's club vision grades each objective as the season runs. EA's dynasty shows contract goals with progress. Out of the Park shows owner goals with a status.
- *Improvement:* one scoreboard for the job: the boss's goals, my ambitions and the five chases, each with a light and the number behind it (proposal 14).

**7.2 The week does not know the goals (logged; medium).** "At stake: the class" in a week whose class has no places. A donor dinner before any drive can exist. "Last week bought" lists the staff's totals and nothing of my own four scenes. Training gives no block goal and no reason to change a period (12 Jan). Inside proposal 14 if agreed: each weekly plan says which goal it serves.

## The seven guesses, tested

| # | Guess | What the month showed |
|---|---|---|
| 1 | Decisions never come back with a face | Half wrong. Inside one system they do: a pay cut answered in three hours with a row per man; a precedent in the next arrest; families calling after a signing. Across systems they do not (1.2, 1.3). |
| 2 | A season doesn't build to anything | Not tested in season. In January the goals exist and show no standing (7.1). |
| 3 | The big days aren't events | Logged for six days (Q3). Wrong for visits, the takeover day and reveals. Signing day and game days not reached. |
| 4 | Staff don't run what you hand them | Wrong. They do the work and never report it (5.1), cannot carry my intent (5.3), and nobody watches portal tape (5.2). |
| 5 | You can't tell why you won or lost | No game played. For a lost transfer the "why" is the best letter in the game. For a player who leaves, the why is one word in the next morning's memo (1.1). |
| 6 | Out of work is a waiting room | Not tested. |
| 7 | The world doesn't talk about you | It does, on its own screens, and quotes what I say the next morning. It does not register what I do (1.2). |

## Already agreed or decided, and not in the game as played

I first wrote these as proposals. Cain has already said yes to each, so they are not asked again. They need a place in the build order, not a decision.

- **People coming to you** (live talks v3, agreed 2026-11-15). The rule is written and tested, and no screen calls it (`world/folk/persona/coming.rs`, `comes`; `GAPS.md`, "A man who held back asks for a scene, not through the people-coming store"). Staff and boosters coming to you: listed as not built. Seen in play: 4.1.
- **Letters with doors** (`docs/design/screens.md`, topic 17). 95 of 328 letters miss the rule; the kinds are listed in 6.1.
- **Signing day hour by hour** (`docs/design/screens.md`, the big moments). The baseline saw a stop with no action. Not reached here.

Built, and January could not show it: a player comes to you when his promise slips (promises design, item 7), and "What he's after" in a live talk (talk replies, item 14; needs a key).

## Proposals for Cain

Each is one build. **Cain agreed to all 14 on 2026-12-02** ("agree on all, build propasal to start asap"). They are lanes J1 to J14 in `sanity-check-seed402-hands-on-plan.md`. The picks taken for him there are marked proposed, not confirmed.

1. My staff's read comes with a stay-or-go talk: why he is looking and how set he is. Today the why comes the next morning, in the memo that says he is gone. **My pick: yes.**
2. That memo says what might have kept each man, as the lost-transfer letter does. **My pick: yes.**
3. My decisions count as beats in a story: a ruling, a signing, a cut. Today only my words do. **My pick: yes.**
4. When a man leaves, everything open about him closes that day: his promise, his suspension, his story. **My pick: yes.**
5. The promises ledger shows where each promise stands: on track, behind, owed, missed. The game keeps these already. **My pick: yes.**
6. The daily lists show my place in each race ("16th of 232"), not only "Behind X, for now". **My pick: yes.**
7. A warning the day my class's places run short, with what took them. **My pick: yes.**
8. Portal opening day becomes a live day, like the signing day already decided. **My pick: yes.**
9. A private move in a story opens the talk with that man. Today it is a confirm box. **My pick: yes.**
10. A morning report of what my staff did in my name yesterday, with reasons. **My pick: yes.**
11. On portal days my staff watches the entrants at positions we need, so "Fits what we need" fills. Today: one name of 5,418 in 17 days. **My pick: yes.**
12. A hand-off carries what I want from it: keep him, let him go, or find out what he wants. **My pick: yes.**
13. A "Leave it to..." answer makes those people do the work. Today three such answers do nothing. **My pick: yes.**
14. One scoreboard for the job: the boss's goals, my ambitions and the five chases, each with a light and its number. **My pick: yes.**

## Corrections

Kept here so the record can be trusted.

During play:
- "The place in a race is not shown": it is, on the file, after an offer (8 Jan).
- "Exit meetings never came": they were on the People hub's agenda (13 Jan).
- "The staff shows no portal work": the work was done and not shown (24 Jan).
- "The staff proposal would not drop": I had not confirmed on its sheet (21 Jan).
- "My ambitions were lost": I had missed the second confirm (26 Jan).
- A promise I meant to make to one player was never made: my script ended the talk first (7 Jan).
- On 26 Jan a recruit asked "How much are we talking about?" and my next pick was already set; I did not look at whether a money answer was offered.

In the first version of this report, found in the review of 2 December:
- "No board from the staff on portal opening day": wrong. The staff's memo came at 7:05 PM with one fit. My own note of 5 Jan had already corrected this, and I wrote the report from the older note.
- "For a player who leaves there is no why": wrong. The next morning's memo gives one word a man, and a line for the first three.
- "The booster's promise is not in the ledger": it is stored. The ledger shows the newest twelve.
- "Consequences never arrive": too strong. The booster's promise is judged at the end of the season; what is missing is any sign before that.

## The review of 2 December

After the first version was pushed I read each of its fourteen proposals against the design docs, the code and the saved game. Eight stood, some narrowed to one aspect. Six changed:

| First proposal | What I found | What became of it |
|---|---|---|
| My word to boosters goes in the ledger | It is stored already; the ledger lists the newest twelve (`lane_people.rs`) | Dropped. Side list. |
| A kept or broken promise gets its moment | Agreed already for players (promises design, item 7); a booster's lands at the season's end | Dropped. |
| People with a stake come to me | Agreed in live talks v3; written, tested, not wired | Not asked again. |
| Every letter that asks me to act carries the door | Decided in screens topic 17 | Not asked again; counted instead (95 of 328). |
| Big days get a day sheet, signing day first | Signing day hour by hour is decided | Narrowed to portal opening day. |
| The staff brings transfer finds, with the money it would take | The game never names money for me (Cain, 2026-11-08); the memo's "Fits what we need" exists and is empty | Reworded: the staff watches portal tape. |

Four proposals are new: 4, 7, 9 and 13. Each comes from a finding that was already in the report (1.2, 2.2, Q3, 5.5). The full table with file and line is `review-0212.md` in the project folder.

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
- The promises ledger lists the newest twelve and does not say there are more.
- The memo on players who enter the portal gives a line of detail for the first three men only.
- The transfer file's guide number is the same for a punter and a corner.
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

The save is in the project folder (`hands-on/save/`, 26 January 2027) with the driver and the two logs; a next thread can pick up from `hands-on-handoff.md`.

Open traces, with dates: the home visit with Moses (27 Jan); the fresh start ends (30 Jan); signing day (3 Feb): Moses, Brown and Pepe, the class against "top 6", whether 0 places blocks a yes; the dinner with Wessling; Souther after "takes it badly"; the convention's four names; Fitzgerald's and the other start promises; the three "sat out a game" rulings; next Monday's morale memo after "leave it to the position coaches"; the Adam Kye story after the sit-down; the find at Lumberton and its four blanks; the first step of each ambition in the fall.

Never reached: spring practice, a game week, a live game, a loss, the rivalry game, the end of the season. Guesses 2, 5 and 6 need them. Also never seen: any talk with a key.

Cost, plainly: January took one thread and about 170 million tokens of play, about 190 million with the report and the review. A whole season at this depth would be ten threads or more. A cheaper way to cover what is left: one more thread that plays only the big stretches by hand (signing day, the first week of spring, one game week with a live game, the week after a loss) and lets the staff carry the weeks between. That is Cain's call.

## Gaps noticed

Added to `GAPS.md` as two entries (Logic, UI) pointing here. Engine: none; no game was played.
