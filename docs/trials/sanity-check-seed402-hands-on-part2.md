# Game sanity check, seed 402: the big stretches played by hand (part 2, system improvements)

2026-12-03. Report only. Nothing here is built. Part 1 is `sanity-check-seed402-hands-on.md` (January by hand, 14 proposals, all agreed, lanes J1 to J14). This part numbers its proposals from 15, so answers by number never collide. Cain agreed to all ten on 2026-12-06 ("agree onall"); they are lanes J15 to J24 in `sanity-check-seed402-hands-on-plan.md`, "Part 2".

Cain chose "Big stretches only, one thread": signing day, the first week of spring practice, one game week with a live game, and the week after the first loss. The staff carries everything between.

## What was played

- The same career: head coach Dan Mercer at Louisville on the small seed 402 world (5% size, 3 history years), from the save of Tue 26 Jan 2027.
- **Build: main `762dd6b` (2 December 2026).** The January save loaded on it at the first try. That build has the merged fixes T1 (one list of what needs you), O4 (no commitments past the class), A1 (big actions ask first) and the short sidebar. It does not have T2 to T6, the routine-meetings button, or any of J1 to J14. Three of those merged on main on 3 December, after the play: T5 (signing day's board, the postgame press conference that night or not at all, "Finish the day" asking first), J4 (a leaver's file closes) and J5 (where a promise stands). Where this report touches them (3.3, 3.4 and the promises in 1.8) it describes the played build, not today's main.
- **Stretch 1, signing day:** 26 Jan to 4 Feb 2027, played twice. Run A as it came. A meeting that died on 4 Feb (bug) sent me back to my save of 27 Jan. Run B used what run A had taught me, as a player who reloads would.
- **Stretch 2, spring practice:** Mon 1 Mar to Sun 7 Mar 2027, the first seven days: two practices and the first scrimmage.
- **Stretch 3, a game week and a live game:** Mon 23 Aug to Sat 28 Aug 2027, the opener at home against UConn, called by hand: Louisville 10, UConn 6. Then the Monday after.
- **Stretch 4, after the first loss:** Sun 12 to Sat 18 Sep 2027. The loss was Michigan State 44, Louisville 38 in overtime on 11 Sep, played by my staff while I was away. A bye week followed.
- Between the stretches the game's holiday carried the team (4 Feb to 1 Mar, 8 Mar to 23 Aug, 30 Aug to 12 Sep).
- Talks ran on the game's own moves (no API key). Nothing here judges live talks.
- 69 decisions logged (D77 to D145), 142 dated notes, 166 new pictures (0600 to 0770).
- **Not reached:** a road game, a rivalry game, the early signing period, the end of the season, a bowl, being out of work.
- **Checked before writing.** Every proposal was read against `docs/handoff/decisions.md`, the design docs, the how-it-works pages, `GAPS.md`, the two earlier reports and the code. Fourteen first drafts changed or went. See "What the check changed".

How to read it. **Logged** means I saw it on screen at the time, with the date and a picture. **Looked** means I searched for something and say where. **Code** means read from the code or the docs, not seen in play. **Impression** means a judgment. The baselines are `sanity-check-seed402-all-findings.md` and part 1; where something from them showed again it is marked "seen again" and not counted as new.

Evidence: `afm/sanity-check-402/hands-on/` in the project folder: `notes.md` (part 2 starts at "Part 2"), `decisions.md` (D77 to D145), `screenshots/` (numbers below), `save/` (26 Jan, 4 Feb, the morning of the opener, and Sun 12 Sep, each with its folders).

## The short version

1. **Game day is the best part of the game.** I see a decision before I make it (the talk builder, nine calls with what each has done today, the fourth-down numbers) and what it did afterwards (my calls against my staff's, the plays that decided it, a table of all nine fourth downs the next morning). This is the standard for the rest.
2. **The days around the game are silent.** None of the eight practices or the scrimmage across three stretches gave anything back on its day: no line, no score, no standout. What came was weekly: staff notes dated Monday and one table from the trainers. In the first week of spring I pressed Continue 45 times, 27 of them for nothing, and no stop was about my own team's football. The design already says what a practice gives back. It is not in the game.
3. **The game decides without me where the decision is most mine.** The system for the season went in on the morning spring practice opened, from guidelines nobody had asked me for. In the rain my staff called from another sheet than the one I had worked on all week. While I was away my staff suspended my best front player indefinitely, and no screen lets me lift it.
4. **A loss is told as someone else's choice.** Commitments my class had no place for, and one who could not qualify, all read "flipped and signed with ...".
5. **One thing, several numbers.** The class's places: five numbers on one morning. The man coverage my coordinator and I agreed on: "40% to 30%" in the meeting, "expect 42%" on Identity, 57% in the week's plan. One suspension: "indefinitely", "through Thu 7 Sep 2028", "11 games". One fourth down: "go 91%" on the card, on a board that read 86% before the play and 44% after it failed.
6. **What a game leaves behind is good and scattered.** The check of the game's keys sits under the next opponent's plan. The fourth-down table is on the Media page. The team talk about the game is behind a small button on People. "Finish the day" took me from Saturday evening to Monday.
7. **People know less than the screens do.** A donor I gave my word to in January: "You've never met." A recruit who committed an hour ago is pitched and told to "think it over". The press asks about a ruling served three weeks ago. A high school coach thanks me for a kid I cut.
8. **January's findings hold, and its fixes are not in this build.** Rulings are still not story beats, six of twelve open promises are to men at other schools, and my staff still acts in my name without a word. Lanes J1 to J14 are agreed; none was in the game as played.

## What already plays at triple-A level

All logged. Each improvement below asks another part of the game to work like one of these.

- **The pregame talk** (28 Aug, shots 0728 to 0730). "TEAM TALK · THE WHOLE ROOM · 105 DRESSED". My move, tone and subject change the line I will say, both coordinators' read, the risk and the likely response unit by unit, before I say it (calm on the plan: "Flat"; firm on the plan: "Locked in").
- **A stop in the live game** (28 Aug). Nine calls for the situation, each with what it has done today ("Outside Zone Right ... 13 today, 7.6 yds a play"), the staff's call marked, the full sheet behind one key. After the snap the feed says "YOUR CALL", my call, the staff's call and the play's worth.
- **The plan showing up in the game by name.** "The plan's line: they are running for 5.5 a carry, so a safety down in the box." An if-then I switched on Monday fired in the first quarter and said so.
- **The final screen and the game page** (shots 0743, 0748). "Your calls and your staff's: You 24 snaps, +0.27 EPA a play, 54%. Your staff 90 snaps, −0.03, 50%. 1 of your calls was off the week's sheet." "The plays that decided it", each with both calls. The game page adds the flow, the box, snaps by personnel and the line battles rep by rep.
- **The morning after** (30 Aug, shot 0752). The Media page lists all nine of my fourth downs: my choice, the bots' choice, agreed or not, the cost, what happened. "Talk radio, which had been rough on Dan Mercer, spent Monday morning praising his decisions."
- **The opponent report and the film room** (23 Aug, shots 0681 to 0684). A report from 395 tagged snaps: tendencies by down, named matchups, "Runs against them: 7.6 yards a carry". Each tape gives hints with counts ("QB power gained 10.8 yards a carry against them (4 runs)").
- **The call sheet and the week's plan** (shots 0685 to 0692). A reason on every play, the quarterback's favourites, the plays "your coordinator would cut", a part sent back with a note and redrafted at once; six if-then switches, player instructions, four keys "checked after the final whistle".
- **"Staff meeting: your DC wants a change"** (12 Sep, shot 0757). His case in the game's own numbers (44 allowed, passers pressured 31%, 11 explosive plays) and seven answers, each saying what it changes before I say it.
- **The team talk after the loss** (14 Sep, shots 0763, 0764). "Tuesday, three days after the 38-44 loss to Michigan State. The room is quiet. Half of them are still replaying the last drive." Five lines worded for this week. "75 lifted, 8 cooled."
- **A recruit's home visit** (27 Jan, shots 0615, 0616). He opens with his own state, asks three questions of his own and checks my lines against his other schools ("That's what Eastern Kentucky is selling too"). The summary grades each point.
- **The reveal** (29 Jan, shot 0642). "HE IS DECIDING · 4 hats on the table", then "WHY HE CHOSE IT".
- **People with their own business.** A grandmother about her grandson's place (2 Feb, shot 0625). A mother who knows the ruling: "Sebastian told me he's sitting for a DUI. Is that the whole story?" (24 Aug, shot 0724). My press answer back as a dated line on the player's file: "You praised him in public".
- **The athletic director the day after signing day** (4 Feb, shot 0633). What he wants from the next class as a table with Goal, Why and Whose ("Beat Kentucky's class. Michael hears about the rival every Saturday").
- **The recruiting desk's Monday letter** (13 Sep, shot 0760). Last week in counts, "28 of 33 road days left this fall", four calls that are mine with reasons, and the campaign's goals with a standing each ("A top-6 class in the conference: 4th").
- **Training's week page and a player's Focus tab** (1 Mar, shots 0655 to 0664). Hours against the 20-hour rule, contact minutes, who runs each period, the staff's reasons in words. A flaw with a projection before I pick ("Now 38-46, Fixed 39-47 ... How sure: Not sure yet").
- **The depth chart's "Why is he here?"** (shot 0657). "A close call at the spot: Bernard 51-55 here; John Hard, the next healthy man, 48-53 ... In practice: Winning most of his reps this block".
- New since January and working: the "Past the class" pill (O4); the inbox head "6 NEED YOU" (T1); my own press line of 1 January back as two stories that ask me to stand by it (26 Jan, shots 0601 to 0604); recruits' calls that say what changed ("Amare Miller is coming to play safety. Is there still a place for him?").

## Q1. Did that matter?

**1.1 On game day, yes, and the game shows it (logged).** My outside zone on third and goal against the staff's draw was the touchdown. My Cover 1 robber on their third and fourth and 6 inside two minutes ended the game. My QB power on fourth and 2 nearly lost it. The final screen put all three in front of me with both calls on each.

**1.2 What I change in the week does not come back (logged; proposal 21).** I kept the zone read against my coordinator's cut mark. It was called four times: losses of 3, 2 and 3, and a no gain wiped out by a flag. Nothing said afterwards "this is the one I wanted cut". I added QB power, set fourth downs to "Numbers", told the quarterback to protect the ball (0 turnovers) and switched on two if-thens. One of those came back by name, during the game. The keys check covers the staff's four keys only.

**1.3 The rain undid a week of sheet work in silence (logged and code; proposal 20).** All week I worked on the Dry sheet: the script's order, three added calls, parts sent back, both sheets approved. It rained. The staff called from the Wet sheet ("Wet · 406"), their first drive used none of my script, and my QB power on first down read "(off the sheet)". Code: bad weather is rain, snow or wind of 15 mph or more (`game/flow.rs`, `bad_weather`); then both callers read the wet version (`game/sheet.rs`, `off_call`, `def_call`); the wet version is a copy of the coordinator's own calls in the downs and red zone boxes, with no opening script (`world/plans.rs`, the draft's `wet` entries); a play I add goes on the version on screen (`add_to_box`); a call of mine that is not among the staff's likely calls plays with 0.35 more plan load, "barely practiced: more mental errors" (`flow.rs`, `run_scrimmage_call`). So a call I added and approved on Wednesday played on Saturday as one the team had not practised.

**1.4 Twenty-one cuts and four days moved the class from 127th to 70th, and my boss said the same words (logged and code).** Run A: "17 signed, 15th in the conference." Run B: "22 signed, 10th in the conference." Both times he said "We'll talk about that class another day", and the screen added "He is losing patience, and the people around him know it." Code: the line has two values, pleased or not (`ground/campaign/talk.rs`, `pleased = rank <= bar`).

**1.5 A week of spring practice changed nothing I could see (logged).** After two practices and a scrimmage: "No changes this week" on the depth chart, one trainer's note and one position coach's line (both in the weekly staff notes, dated Monday), unit grades that moved in silence (QB B+ 53 to A- 54). A man's tab read "Practice: Winning most of his reps · 71" at the top and "No practice reps logged yet" at the bottom.

**1.6 I agreed a change with my coordinator and could not find it (logged and code).** The meeting: "Man coverage in the plan goes from 40% to 30%." Identity afterwards: "agreed with Kye ... expect 42% man · SET SUN 12 SEP". The week's plan for Iowa: "57% man" in every row. Code: with no guideline of mine set, the meeting's "now" is a stand-in of 40% (`folk/dialogue.rs`, `plan_step`), not his own 57%. The answer set my guideline to 30% as a lean, and a lean pulls his habit 0.55 of the way (`shift_plan`; `game/guide.rs`, `Firm::pull`, `steer_man`). His 57% pulled 0.55 of the way to 30% is 42%, the number on Identity. So the true sentence was "from 57% to about 42%", and no screen said it. I did not follow it to plan day (Sun 19 Sep).

**1.7 I cannot say what the first loss cost (logged).** Home on Monday: "The room's mood: steady, neither up nor down at 1-1", 10 unhappy (11 at 1-0), the athletic director "is watching how it goes". "Where we stand: unranked, 1-1" is the record and two polls. Not looked: the Fans feed, which the reference says moves after a loss.

**1.8 Seen again from January.** My rulings are not beats in the stories about those men (J3): six weeks on, all three arrest stories read "Next: the decision on his status; no date set. You: decider". Six of twelve open promises are to men now at other schools (J4), and every row reads "Wed 1 Dec 2027" with no standing (J5). Nine days after I promised a bowl in public, the press had me say "I'll let somebody else write that part of the story".

## Q2. Did I see it coming?

**2.1 The class's places, again, and deeper (logged and code; proposals 15 and 16; J7 seen again).** In run A all four commitments I held signed elsewhere on signing day. The first number that showed the class was over came that morning, in a letter with no door: "18 of the 14 places in the class of 2027 are committed or signed to us." In run B I cut 21 men to make room. On signing day morning the board said "1 place left", the roster chip "5 to spare", the class plan "room for 8", the news "6 places left" and the day's letter "19 of the 16 places". Three of the same four commitments signed.
- The board shows 0 when the class is over. No screen shows the minus or says which of my commitments has no place (`world/counts.rs`, `left_of`: the count is cut off at zero).
- The room is a sum of each man's chance to be back, shown as a head count. It moved overnight more than once with no word: 3 places to 1 on 28 Jan, 8 to spare to none on 1 Feb. In February the count stops taking off the men my staff expected to leave (`recruiting.rs`, `gone`), so the plan closed over commitments I already held.
- Signing day counts the places on its own read of the roster, not the board's. This is a known gap that waits for Cain (`GAPS.md`, "The signing stage reads its class plan on another roster read than the board's", found in lane O4).
- The place goes by my board's order, and the board never says whose yes it is holding a place for. An offer that cannot land itself still takes the place from the men below it.

**2.2 A recruit who could never sign (logged and code; proposal 17).** Michael Pepe: "Leaning your way", Louisville first of seven. In run A I gave him my own time and an NIL promise. In run B I moved him up my board, went to his home and set an official visit. His file said "There: he'd say yes". In run B he committed with a full-screen reveal and called me: "I'm coming to Louisville." In both runs he signed with Cisco, a junior college, on signing day, and run B's news read "flipped and signed with Cisco". His core GPA was 1.98, under the NCAA's 2.0, and the signing stage skips an offer to a man the NCAA would not qualify (`recruiting.rs`, `run_signing_stage`). A three-star or better just under the line gets one summer-school chance at that stage (`recruiting.md`, "Academics and eligibility"). The game says so once, in the toast when I make an offer myself. My coordinator had made this one. Only one line among his file's details said it: "1.98 core GPA · Not qualified yet". The official visit I set from his file landed on the weekend after signing day, without a word.

**2.3 The biggest football decision of the spring was taken without me (logged and code; proposal 18).** On 2 Mar, Identity read "System: Nothing said: Wide zone is installed" and "You barely know the Wide zone", beside "Knows the Spread option best, inside out" about me. I asked for the Spread option, firm: "This season's install: Wide zone ... your call · next spring". Code: the install runs once, on the morning spring practice opens (`world/clock.rs`, `systems::spring_install`), from the guidelines as they stand. Mine stood empty. No meeting, letter or calendar date named that morning, and the holiday's preview listed meetings and games only. The only staff meeting in the game is the one after a game (`folk/dialogue.rs`).

**2.4 The rain (logged).** Nothing in the week showed a forecast, and nothing on game morning said which sheet was up. The header carried "90°F, wind 11 mph, rain" in small print. See 1.3.

**2.5 Four suspensions and three strains waited for me after the holiday (logged).** On 3 Aug three starters were arrested. All three were "HANDED TO YOUR STAFF". On 16 Aug the trainers wrote "load is up sharply this week (1.5 times his usual): watch his reps" for about 40 men; hamstring strains followed on 16, 20 and 21 Aug and the plan stayed. Not traced: whether an AI staff ever changes a plan after its trainers' warning.

**2.6 A fourth-down card that the board beside it contradicts (logged and code; a gap, not a question).** Q4 2:37, up 10-6, fourth and 2 at my 43. The card: "Analytics, win chance: go 91%, punt 82%. Teams convert 4th and 2 about 63% of the time." I went and was stopped. The board fell from 86% to 44%. With 63% to convert and 44% after a stop, going cannot be worth more than about 79% on the board's scale, whatever a conversion is worth. Code: the card reads the coaches' quick curve on the lead and the expected points (`game/flow.rs`, the fourth-down advice; `game/live.rs`, `win_prob`), and so does my own fourth-down chart on "Numbers" (`chart_fourth`). The board is the screens' own model (`game/win_chance.rs`); the reference says the two differ (`match-engine.md`, "Is the win chance on screen what the coaches read? No"). The morning-after table uses the board's model with the level's rates and called my choice "Agreed +7.4". Both models said go here. Only the sizes differ.

**2.7 One warning was right and I could not weigh it (logged; impression).** The coordinator's cut mark on the zone read. The reference says the mark follows "a poor week of reps" (`docs/game.md`, the call sheet). That is the one place in four stretches where practice reached a decision of mine. The mark does not say which reps, and my film note on the same play ("21.8 yards a carry on tape") sat on another screen.

**2.8 A good warning with no door (logged).** "Ian Wenke is wavering. Eastern Illinois is working him", with two dated visits and "One call to his family this week is your chance to hold him." Letters with doors: agreed, seen again.

## Q3. Was that day worth playing?

**3.1 Game day: yes (logged).** From the talk at 3:10 PM to the final screen it was a day with a place, people, decisions and a result.

**3.2 Game morning: three stops, none about the game (logged; designed, not in the game).** 5 AM, 8 AM ("nothing new"), 1 PM. No inactives, no game-time decisions, no warmup report, no word on the rain.

**3.3 The day after my first game never happened (logged and code; baseline T5 second half, seen again and larger).** "Finish the day and open the game page" put me on Monday 30 Aug, 5 AM. Code: the button runs the whole-day command, which plays to the next stop (`app/ui/screens/gameday.js`; `world/clock.rs`, `next_day`). Saturday evening and all of Sunday had no stop. The press conference "fifteen minutes after the final whistle" was still open on Monday.

**3.4 Signing day (logged; baseline T5, seen again).** "LIVE · SIGNING DAY OPENS · 7 AM": two letters and three chips, no board, nothing to do. At 10 AM the whole class came as news rows. The eve's letter from the recruiting desk said nothing of who signs, who wavers or the places. The same evening the game offered me "Senior Bowl week in Mobile".

**3.5 Practice days: no (logged; designed, not in the game).**
- Spring, 1 to 7 Mar: 45 presses of Continue, 27 with nothing new. The first practice of my time here, the first day in pads and the first scrimmage each passed between two presses. Stops about my own team's football: 0.
- Game week: 30 presses. Four practices, Thursday's "Game plan test" among them, and "Your players' prep" read the same all week (23 Sharp, 12 Prepared, 2 Patchy). The one football letter was the trainers' Wednesday table.
- The week after the loss: about 45 presses, 24 of the Monday to Saturday stops "nothing new". Two practices in pads, nothing back.
- A period I click after it has been run shows what it was. Staff notes are weekly, dated Monday.

**3.6 A word on the sideline: the first two felt like coaching, the eighth was a stop (logged and code; proposal 24).** Eight players came to me in one game. By the fourth "his third small mistake today" it was routine. Three stood in line before one defensive snap with 2:34 left and the game on it. Code: a word is due after a costly mistake, or once for each player at his third small one: a drop, a missed tackle, a small foul, a bust (`game/flow.rs`, `scan_mistakes`). The card does not say what the three were.

**3.7 Recruits' calls (logged; the routine-meetings button is agreed, seen again).** 13 calls in game week and 16 in the week after the loss, each one open, one sheet and one confirm to hand on. One safety's commitment set off nine of them. The chain is real and good. The same six callers rang on the same weekdays three weeks apart.

**3.8 Days my staff planned for me (logged; January 7.2 seen again).** A dinner with a donor when no drive exists to give to, twice; the second sat over my first padded practice.

## Q4. Who is alive in here?

**4.1 More people than in January came with their own business (logged).** The grandmother, the Parker family, my defensive coordinator after the loss, a team room that was "still replaying the last drive", recruits who watch each other's commitments.

**4.2 Nobody on my team came to me in spring (logged; people coming to you is agreed, seen again).** In seven days of spring practice no player came about his reps, no coach about a job, no captain. Five people did call: four recruits' families or trainers and a donor. A captain's page read "On board: Not really" with the fix his coach wants, no reason, and only the general "Talk to him" to ask about it.

**4.3 People who know less than my screens (logged and code).**
- The donor. Timothy Wessling came to my office on 2 Jan and I gave him my word. On 28 Jan: "Dinner with Timothy Wessling ... You've never met." The dinner reads only the donor's own record (`capital/scenes.rs`, `open_donor`), which the January meeting never wrote. January's side list had the symptom; this is the cause.
- The commit. An hour after Pepe's call ("I'm coming to Louisville") the home visit played as a pitch. My closing line was "Think it over", and he answered "I can't say much yet, but I'm warm on you". Nothing about signing on Wednesday or his transcript.
- The high school coaches. The map's "Lately": "I heard what you did for Anderson." Anderson is the early enrollee I cut on 2 Feb. Code: on 1 Feb the game tells old coaches whose kids "started for you" from each man's last role, which for a January enrollee is his high school role (`ground/standing.rs`, `kids`). How a kid fared has four values, started, graduated, drafted and buried (`ground/memory.rs`), so a cut the next day sends no word.
- The boss. The same words for 10th and 15th (1.4).

**4.4 The press room (logged; a known gap, seen in play).** Every room opened with one question that knew the game ("You won, but it wasn't always pretty. What do you need to clean up?"; "If you had the lead, did you start protecting it too early?"). Then the same three as every time since 23 Aug: Brooks, Parker Jr., the quarterback. In game week, not one question on UConn or the opener. After the loss, nothing on the 44 points, the kick on fourth and goal, the timeout or the missed kick, which the Media page had in full. The cause is known: `GAPS.md`, "About 4,100 press and boss questions have no answer written yet". New here: a false statement is offered as mine (side list).

**4.5 A suspended man I can talk to and do nothing for (logged and code; a gap; proposal 19).** Nathaniel Brooks, my best front player, was arrested after a fight on 3 Aug and suspended indefinitely by my staff while I was away. His talk has five good moves and nothing to decide. It offers "You keep working, and the way back is open. I give you my word on that", logged as a promise. No screen and no command opens the way back before his court day (`folk/arrests.rs`: the only "Reinstate him" picks are in the court-day scene), though the option's own hint reads "He's out until you reinstate him or the court is done with it."

**4.6 My staff, in small things (logged).** The line coach proposed twice to start the suspended man ("has the practice tape cued up"). Coordinators filed "From the road" at the hours they ran practice, and one at 5:12 PM on game day, during the game he was calling. Half my starters read "slipping" with no reason; the word leans on a position coach's eye that my own read calls weak (`lane_training.rs`, `growth_words`).

## Q5. Can I play at the height I want?

**5.1 On game day, yes (logged).** I chose which snaps stop for me, took any other snap with one key, and could hand the rest to the staff at any time. The clock for a call is my choice.

**5.2 In the week, yes, with friction (logged).** The call sheet and the plan let me go as deep as a coordinator. Moving a play up the script took 13 presses, one place a press. Moving a recruit up my board took eight. The keys to the game are the staff's; I cannot set one.

**5.3 At halftime I can talk and nothing else (logged; agreed, not in the game).** "Your coordinators want no change: the plan holds", with UConn at 6.1 a carry against my key of 4.6. No adjustment is mine to make. The talk's subjects are the pregame ones; none is the half just played.

**5.4 Time away (logged; baseline T3 and T4, seen again).** The holiday offers a week, two weeks, a month or three months. I wanted the eve of signing day. I came back in August to a queue of 81 recruits' decisions to click through, and to a class of 27 commitments I had chosen none of.

**5.5 In practice I can change any period and learn nothing from one (logged).** See 3.5.

## Q6. Do I know what matters right now?

**6.1 In game week the opponent report told me (logged).** It is the best "what matters now" page I have met in the game.

**6.2 Four things that mattered were where I was not looking (logged; proposals 22 and 23).**
- The team talk. It exists, it knows the game, and one small button on People opens it (`app/ui/screens/people.js`). No card, pin or letter named it after either game. I found it in the third week by reading the reference page.
- The "Four-minute" rule. With the lead late my staff threw on second and 10 with 3:22 left (incomplete, the clock stopped), and its call on first down with 1:53 left was a screen. The rule is mine to set, at the bottom of the plan's third column. The screens' own review named that spot on 13 November (`docs/reference/ux-pass/leads-2026-11-13.md`).
- The Wet tab on the call sheet.
- The check of the game's keys: "Last game's keys · UConn · 2 of 4 met", under the next opponent's plan.
- Code, not looked at in play: Home's turning hero has a "Last game" slide with a door to the game page.

**6.3 Marks that say the same of everyone (logged and code).** After camp every one of 116 men read "Limited · load management · heavy · Watch" and every starter carried a "Q". The tag shows when this week's load is over 1.45 times his four-week load (`lane_training.rs`, `practice_status`). After camp that is everybody, the kicker included.

**6.4 The game week did not know it was a game week (logged).** Every stop card ended "NEXT Wed 1 Dec 2027: The early signing period". The talk's stakes read "a regular week. No more than any other week" for my first game and the home opener (`game/talk.rs`, `stakes`: playoffs, a race, a grudge, a hot seat, a bowl push, a rival).

**6.5 In spring the install had no screen (logged; designed, not in the game).** Playbook, Installs, in March: "the UConn plan goes in the week of the game", 179 days away. Nothing showed how far the new system was. Identity showed the trade of a system change only after I had saved it (side list).

**6.6 Open things with nothing to open (logged; J3 seen again).** Three "formally charged" rows on the stop card on 23 Aug with nothing behind them.

## Q7. What am I chasing?

**7.1 The recruiting campaign now reports its standing every week (logged).** "A top-6 class in the conference: 4th." This is what January asked for (J14), for one of the goals.

**7.2 The season does not (logged; J14 seen again).** "Where we stand: unranked, 1-1". The story on my bowl promise read "It's even. What you do this week matters" and did not say what I could do. After a win and a loss nothing told me where I stand against "Contend for the conference title and reach the playoff within two years".

**7.3 A game has four keys, and I learn the score late (logged).** "2 of 4 met" (first downs 15 of 25 ✓, 0 turnovers ✓, 4.9 a carry ✗, 3 of 12 on third down ✗). It is the right idea in the wrong place (6.2).

**7.4 Spring practice had no aim I could see (logged).** Home: "Sat 17 Apr · Spring game · 47 d". Training said in one line what the spring is for ("the install goes in and the depth chart is open"). No job was named as open and nothing said what the 15 practices should settle. Not looked: whether a position-battle story was open (the story engine has that family).

**7.5 What the class chase paid (logged).** The class's public rank was 127th of 142 in run A and 70th in run B. Its place in the conference, which is what my boss judges, showed for the first time the day after signing day.

## The seven guesses, tested again

| # | Guess | What the four stretches showed |
|---|---|---|
| 1 | Decisions never come back with a face | On game day they do, at once and by name. In the week they do not: sheet and plan changes (1.2), an agreed change I could not find (1.6). |
| 2 | A season doesn't build to anything | Two games in, the season's goals show no standing (7.2). The recruiting campaign does (7.1). Not tested past week three. |
| 3 | The big days aren't events | Game day is. Signing day, the first practice, the first scrimmage, game morning and the day after a game are not (Q3). |
| 4 | Staff don't run what you hand them | They run it. On holiday they also made a ruling I cannot take back (4.5) and built a class I chose none of (5.4). |
| 5 | You can't tell why you won or lost | Wrong for a game I play, and mostly wrong for one my staff plays: the game page, the fourth-down table and my coordinator's case say why. What is missing is my own staff's review the next day, and one place to find it all. |
| 6 | Out of work is a waiting room | Not tested. |
| 7 | The world doesn't talk about you | It does, and it judged calls my staff made while I was away under my name (the kick on fourth and goal, a timeout). It still does not register what I rule (1.8). |

## Already agreed or designed, and not in the game as played

Not asked again. Each needs a place in the build order, not a decision.

- **What a practice gives back** (`docs/design/training.md`, the practice day, "The design": "You can watch any period in the 2D view (section 10) or read its summary: the period's reps, who won the one-on-ones, the coach's notes, the injuries"; topic 13, "What you see": "Install progress per concept family"). Seen missing in all three stretches with practices (3.5, 6.5).
- **Game morning** (`docs/design/game-day.md`, topic 3): game-time decisions from warmups, inactives, the other side's inactives, the kicking line. Seen missing on 28 Aug (3.2).
- **The forecast in the plan** (`docs/design/plays-and-tactics.md`, topic 5, the weekly game plan, confirmed: "Weather and venue. The forecast ... shape the plan"; `docs/game.md`: "The wet version is used when the forecast turns"). No screen shows a forecast (looked: the screens' and the game crate's code).
- **Halftime changes** (`game-day.md`, topic 9: each coordinator's adjustments with reasons, changes to any part of the plan, a second-half script; `docs/design/game-planning.md`, topic 12, agreed: "You pick the changes, or you let the staff do it"). Seen missing (5.3).
- **After the game** (`game-day.md`, topic 11): the postgame talk in the locker room, and the next day's grades by position coaches that feed the depth chart and my talks. Seen missing (3.3).
- **From the baseline, not merged in the played build:** signing day's board and "Finish the day" naming what it skips (T5, merged on main on 3 December, after the play), the second gear and the empty stop that names what comes next (T2), holiday returns with reasons and a switch per huge date (T3), one recap after time away (T4), one digest per desk (T6: 167 letters in 25 days away, 87 of them "From the road"), the routine-meetings button.
- **From January:** people coming to you (4.2), letters with doors (2.8, and the signing-day letter), and lanes J1 to J14. Seen again in this pass: J3 (1.8, 6.6), J4 and J5 (1.8; both merged on main on 3 December, after the play), J7 (2.1), J9 (a private story move on Brooks opened no talk, 23 Aug), J10 ("Dan Mercer, again: 'The program has no comment'", the rulings, a beat writer whose standing fell over an availability held while I was away), J14 (7.2).
- **One thing J1 does not cover as written:** it gives my staff's read in a stay-or-go talk with one of my players. The same hole showed with a wavering commit: the home visit of 27 Jan ended "Polite. He'll think it over", the same words as the phone call five days before, and "WHERE THIS TALK STANDS: Steady" never moved. For the lane to weigh when it builds.

## Proposals for Cain

Each is one build and one aspect. Numbered from 15. Each was checked against the decisions, the designs, the reference pages, `GAPS.md` and the code before it was written.

**Cain's answer, 2026-12-06: "agree onall".** All ten are agreed as written, each with its pick (`docs/handoff/decisions.md`, section 43). The build plan is `sanity-check-seed402-hands-on-plan.md`, "Part 2": one lane per proposal, J15 to J24. Nothing is built yet.

15. **One count for signing day.** Signing day counts my class's places on another read of the roster than my board does. Run B, signing day, 7 AM: the board said "1 place left", the day's letter "19 of the 16 places". In run A all four commitments fell through; with room made in run B three of the same four signed. This is the open question lane O4 left (`GAPS.md`). It changes my signings and the AI's. **My pick: yes, one read for both, the board's.**
16. **A class over its places is mine to settle.** When the room shrinks under commitments I already hold, nothing names the men without a place, and on signing day they go as "flipped". On 1 Feb the room went from 8 to none overnight with five commitments held, and no letter came. The proposal: the day it happens the commitments without a place are named, and they stay on the list of what needs me until I make room or tell a man there is no place. Left alone, my recruiting coordinator tells the last men on my board, and the news says so in those words. **My pick: yes.**
17. **A mark on a recruit who cannot sign as things stand.** Pepe could never sign in February (2.2). Across the two runs I spent my own time, a promise, a home visit and an official visit on him, and only one line among his file's details said so. The proposal: a pill like "Past the class", with its reason, on every screen where I act on him. **My pick: yes.**
18. **The spring install comes to me first.** The season's system went in on the morning practice opened, from guidelines that stood empty (2.3). The proposal: before spring practice opens, a staff meeting like the one after a loss: what each coordinator would install and why, what my own choice would cost in fit and learning, and the date on the list of what needs me. **My pick: yes.**
19. **A discipline ruling made while I am away is interim.** On holiday my staff suspended my best front player indefinitely for a fight. The game's own measure for that charge is two games (`folk/arrests.rs`, `due`), a ruling "cannot be taken back", and he is out "through Thu 7 Sep 2028". The proposal: while I am away my staff holds an arrested man out, and the ruling is the first open decision on my return. **My pick: yes.**
20. **What I change on the call sheet holds in any weather.** Today a change applies only to the version on screen, and the wet version has no opening script (1.3). The proposal: my additions, cuts and order carry into both versions unless I take them off one. **My pick: yes.**
21. **My plan changes come back after the game.** One of five changes I made that week came back by name (1.2). The proposal: after the game each change I made to the week's plan or sheet gets a line: how often it came up and what it did, beside my coordinator's view where I overruled him. **My pick: yes.**
22. **The morning after a game is one page.** The keys check, the fourth-down table, my calls against my staff's, the trainers and the door to the team talk exist on four screens (6.2). The proposal: the first stop after a game opens one page that holds them, each with its door. **My pick: yes.**
23. **This week's unused levers, on Home.** The team talk, film hours left, plan parts not yet looked at, game rules still on "Staff", a wet sheet never opened. The proposal: one row on Home with what is mine to do this week and not yet done, each with its door. It is not the list of what needs me: nothing on it stops Continue. **My pick: yes.**
24. **Sideline words never stack.** Eight in one game, three before one snap with the game on it (3.6). The proposal: at most one word per stoppage comes to me, the costliest; his position coach says the others and the feed shows what he said. **My pick: yes.**

## What the check changed

Done before writing this time. First drafts that changed or went:

| First draft | What I found | What became of it |
|---|---|---|
| A warning when the class runs short | Agreed as J7; `GAPS.md` has the waiting yes | Not asked again. Narrowed to 15 and 16. |
| The class of 31 in September is over-full again | 14 places were still left on 23 Aug with 27 committed: inside the game's own count | Wrong. Dropped. |
| My staff's signing-day offers ignore my bar | A switch exists, on by default: "Your coordinator fills the gaps" (the board's Class plan and staff tab) | Dropped. One bug kept: the fill offered again a man whose offer I had pulled. |
| Holiday until a date | T3's agreed switch per huge date | Dropped. One line in 5.4. |
| Practice days give a report | Designed in `training.md` | Moved to "designed, not in the game". |
| Game-morning decisions; halftime adjustments; the next day's grades | Designed in `game-day.md`; halftime agreed in `game-planning.md` | Same list. |
| The week shows the forecast | Designed in `plays-and-tactics.md` and named in `docs/game.md` | Same list. 20 narrowed to my own changes. |
| The press reads the game | `GAPS.md`: 4,100 questions were removed for lack of answers | Not asked. The false statement is a bug. |
| An indefinite suspension is mine to end | Real life settles it, and the game's own hint promises it | A gap (high), not a question. 19 narrowed to rulings made while I am away. |
| The fourth-down card and the board on one model | The reference states the two models | A gap, not a question. |
| One memory for the donor and the booster | January's side list had the symptom | Side list, now with the cause. |
| "Finish the day" skipped Sunday | Baseline T5, second half | Seen again. |
| Position battles are never named in spring | The story engine has that family and I did not look for one | Not claimed (7.4). |
| Hunter was lost because the plan wanted no defensive tackle | The signing stage honors a held commitment past a position's need (`recruiting.rs`, `run_signing_stage`) | My note was a guess. Not traced. |

Corrected during play: which snaps stop the live game, and how often the zone read was called (two notes written from memory, fixed from the pictures). A save made by hand under the wrong name overwrote my local copy of the 4 Feb save; the project folder's copy was untouched.

## Side list: bugs, one line each

All logged. Not the point of this pass.

Signing day:
- The athletic director's talk: asking "Why that one?" removes every other move and leaves "Skip it". The scene clears the moves before the handler keeps them (`folk/scene.rs`, `ground/campaign/talk.rs`). It blocks play.
- "Flipped and signed with ..." for commitments the class had no place for and for a man who could not qualify.
- Five numbers for the class's places on one morning; the board said 5 offers out and the news 42.
- The roster chip rose from 100 to 101 after I cut four men.
- An official visit set for the weekend after signing day, with no word.
- The coordinator's gap fill offered again, and signed, a man whose offer I had pulled (`front_office/college.rs`, `after_stage`).
- The "Needs you" list holds letters whose question is dead: portal letters of 4 and 5 Jan and two commitment letters, three weeks on.
- A recruit's call "before I post it" a day after his reveal (29 and 30 Jan); again in September, ten hours after the reveal.
- "Jaden's parents calls: Something changed", about a junior I had never looked at, with no word on what.
- "I heard what you did for Anderson" in the map's "Lately", two days after I cut him; his school still lists him as "Yours from here".
- "Dinner with Timothy Wessling ... You've never met", 26 days after he came to my office.
- "'I'll let somebody else write that part of the story,' Mercer said", twice, after my public promise.
- "be here in about 1 hours". "A close friend left the team" two or three times in one cell of the morale memo.
- The holiday came back three times on one Sunday for the NFL's conference title games (baseline T3).

Spring practice:
- Identity's panel reads the saved system until Save: with the Spread option picked it still said "good fit for the Wide zone" and "Nothing to learn".
- Playbook, Installs, in March reads the opener's game plan.
- "From the road" reports from coaches at the hours they run practice, in a quiet period; again in game week; again from the coordinator during the game he was calling.
- The day card says "Next: practice at 3:45 PM" on the day of a 10:25 AM scrimmage.
- "Winning most of his reps · 71" and "No practice reps logged yet" on one tab.
- A position coach's note in March says a fix "is holding up in games".

Game week and game day:
- A suspended man on the depth chart as second defensive tackle, "Limited: load management".
- "Michael Cobb wants to start Nathaniel Brooks", twice, for a suspended man; a yes changes the depth chart.
- One suspension read three ways: "indefinitely", "through Thu 7 Sep 2028", "You're missing 11 games".
- "Dustin Thomas is suspended indefinitely" and "Sebastian Parker Jr. is suspended indefinitely" offered as my statement for men who sat one game.
- Press: "Does Malachi Bernard own his mistakes in front of the team?" at 0-0; "How do you keep Malachi Bernard away from the Heisman talk?" after 5 of 13 for 58 yards; "How much of the blame do you take for that one?" on the Monday after a win; the answer "That's on the players. They earned it." to "What do you need to clean up?"; "Criticize" always names the quarterback; the reporter's card shows the athletic director's "what people say" lines.
- "Status is the question nobody wants to answer on the record", three days after I answered it on the record.
- A five-star "Committed to Ohio State, firm" calls to ask where a safety's commitment leaves him, twice; a cornerback asks how many safeties I take.
- All twelve promises read "Wed 1 Dec 2027"; the "by week 4" I answered one of them in January is nowhere.
- The halftime talk's result card is headed "THE FIRST QUARTER"; the board says "About even: the room played as it came in" beside seven units "Locked in".
- A man out for the game listed under "who stood out".
- A false start and a delay of game counted against my calls ("YOUR CALL ... −0.7"); the number beside my defensive call is the offense's, so a sack on my call reads "−1.8".
- Sideline lines: "It's a conference game, Justin" (it was not); "Fix it, and the bowl chase stays alive" in game one.
- "Open the game page" on the postgame notes letter goes nowhere.
- The opponent's late touchdown reads "+20% your win chance" on the game page and the extra point "−44%".

After the loss:
- Possession "16666694:34" in the postgame notes of the overtime game.
- The fourth-down text says "fourth-and-goal from the 2"; its table says "4th and 4 at the opponent's 13".
- My coordinator's reply to "more zone": "Good. I'll walk through the new tempo rules with the offense."
- The meeting says man coverage "goes from 40% to 30%"; his own share is 57% and the agreed change takes it to about 42% (1.6).
- The same apology line for three players ("posted a short apology, then deleted it, then posted it again").
- "Dan Mercer, again: 'The program has no comment.'" put out while I sat at my desk.

## What is left

The saves, the driver and both logs are in the project folder; `hands-on-handoff.md` says how to start again. The newest save is Sun 12 Sep 2027, 5 AM. The week after it is logged and was not saved: the machine restarted during the last save.

Never reached by hand: a road game, a rivalry game, the early signing period, the end of the season, a bowl, a firing, being out of work (guess 6). Also never seen: any talk with a key.

Open traces: whether the agreed "more zone" reaches the Iowa plan on plan day; Brooks's court day and whether "the way back is open" is judged as a promise; the booster's "clean program" promise after five arrests; the bowl promise at the season's end; the class of 2028 against "top 6 in the conference" in December; what the first loss did to the fans.

Cost, plainly: the four stretches, the checks and this report took one thread. My estimate is between 170 and 210 million tokens; I cannot read the exact count from here.

## Gaps noticed

Added to `GAPS.md` as two entries (Logic, UI) that point here.

**Engine**
- None traced. One impression from a single game, not sized and not added to `GAPS.md`: on their fourth and 1 and on two third and inches my staff's defensive call was a Cover 0 blitz, and on my third and 12 its offensive call was inside zone.

**Logic**
- An indefinite suspension has no way back before the court day (4.5). Impact: high.
- The fourth-down card, and my own fourth-down chart on "Numbers", read the coaches' quick win-chance curve; the board beside the card and the morning-after table read the screens' model. Late with a small lead the two were more than ten points apart (2.6). Which one is nearer the truth was not measured. Impact: medium.
- A recruit under the academic line on signing day cannot sign, and signs elsewhere the same morning; a real one signs and has until he enrolls to qualify (2.2). Impact: medium.
- A visit or call with a man already committed to me plays as a pitch (4.3). Impact: medium.
- How a kid fared has no value for a kid I cut, so his high school coach hears nothing, and a January enrollee's high school role counts as "started for you" (4.3). Impact: medium.
- My boss's word on a class has two values (1.4). Impact: low.
- The stakes do not know an opener or a coach's first game (6.4). Impact: low.
- The staff meeting's "now" is a stand-in when I have set no guideline, so its sentence names two numbers that are not the plan's (1.6). Impact: low.
- Not traced: on signing day four men my screens showed "behind" a named school signed with schools that were not on their own lists (a three-star with Georgia Tech, Clemson and Alabama on his list signed with South Alabama in both runs). Impact: medium if it holds.

**UI**
- What a game left behind is on four screens and nothing points to them (6.2). Impact: medium.
- Nothing on Home says what a result moved (1.7). Impact: medium.
- The load tag reads the same on all 116 men after camp (6.3). Impact: medium.
- A growth word has no reason and does not say it is one coach's eye (4.6). Impact: medium.
- Identity shows the trade of a system change only after saving (6.5). Impact: medium.
- The sideline card does not name the mistakes (3.6). Impact: low.
- The number beside my defensive call is the offense's (side list). Impact: low.
- Moving a play or a recruit is one press per place (5.2). Impact: low.
