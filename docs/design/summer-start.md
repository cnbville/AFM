# The summer start (the rebrand patch)

Design only, 2026-12-18 with Cain (thread "Design the summer-start rebrand"). Cain agreed to all thirteen questions on 2026-12-18 (section 6). Sizes the build picks are proposed, not confirmed. SS1 built 2026-12-19 (section 7), the World step's Summer 2025 default the same day (section 8), SS2 on 2026-12-19 and 20 (sections 10 and 11), and SS3, SS4 and SS5 on 2026-12-22 (sections 15 to 17), so every lane is built; the NFL's winter start (question 4) followed on 2026-12-24 (section 18). Cain is still adding start changes, so this file may grow.

## Cain's words

- "every single time the first few months are overwhelming. Or not even the first few months, it's the first few days. It's just meeting after meeting after meeting, unhappy players ... you barely even feel like you're playing a game and more like you're doing a job."
- "start off the first season in like summer camp, a point of time where you've basically already have your coaches locked in, a point of time where you've already had your portal stuff, your previous recruitment stuff. You know, you can judge the new incoming players."
- "postponing the ground ... to like the first winter after you take the job, so that it isn't something that immediately happens, and it's something you gradually fall into after you've already made yourself familiar with the way of talking, how you bond, and all that stuff."
- "having gameplay start in the summer camp of 2025, then postponing the first possible ground until the first of January, or after the first season ends."
- "a big cinematic lock on the page ... you are basically wondering, oh, when is this going to release? ... it gives you something to look forward to."
- "January would still be very busy, but it would be very busy with your mind made up. ... I'm supposed to know which players are worth keeping ... which players I'm able to sign in the portal without really having a history ... I'm not able to scout."
- "add a ability where we can basically cut a player in advance ... right-click on this profile page, select cut after season or cut at a certain date, and then it should automatically cut that player unless I take him off ... it's also something that I should be able to do with coaches."

## 1. The problem

**What he sees.** A new career starts on 1 January (Cain's pick of 2026-11-08, `docs/reference/how-it-works/clock.md`, "Where does a Jan 1 world stand?"). That morning sits in the middle of everything at once: the welcome meetings packed into two days (`world/folk/takeover.rs`, `rush_schedule`), the holdover staff to keep or let go, the December signees who ask out, the January portal opening the next day, the coaching-change window on day six, and the commits and boosters. The thread "Spread out the first days' talks" counts about 25 meetings in two days before the extra calls.

**Why it can't be fixed by spreading alone.** The load is not only the count. Every January choice (keep this coordinator, cut this player, sign this transfer) needs a read of men you have never seen play or coach. On 1 January you have no season of your own behind any of them, so each choice is a guess. Spreading the meetings makes the guesses slower, not better.

**The cause.** The start date. 1 January is the busiest decision point of the football year, and a new coach arrives there with no history. A coach who arrives in summer gets a season of his own before the same January.

**Real life backs it.** Summer takeovers happen at FBS about once a year, almost always after a scandal or a sudden exit, and the new man inherits a staff and a roster that are set: Ohio State 2011 (Tressel resigned 30 May, Fickell interim), North Carolina 2011 (Davis fired 27 July, Withers interim), Arkansas 2012 (Petrino fired 10 April, John L. Smith on a 10-month deal), Illinois 2015 (Beckman fired 28 August, Cubit interim), Baylor 2016 (Briles fired 26 May, Grobe for one season), Ole Miss 2017 (Freeze resigned 20 July, Luke interim, then the job in November), Northwestern 2023 (Fitzgerald fired 10 July, Braun interim on 13 July, then the job in November). High school coaches are hired in spring and summer as a rule. Football Manager starts in preseason too.

## 2. What it changes

### 2a. The career starts in summer 2025

- The world's history stops before the 2025 season, and the 2025 season is your first (Cain's "summer camp of 2025"). Your first winter is 1 January 2026, the moment today's careers start on, but with a season of your own behind it.
- The world is built as a 1 January 2025 world (one history season fewer than today's 2026 worlds) and played on to the start day with the game's own day step, as `afm_dated summer` already does for the test worlds (`crates/afm-game/src/bin/afm_dated.rs`). So it is about five months shorter to build than today's worlds, not longer.
- Today's library worlds (seeds 421, 431, 451) stand on 1 January 2026 and can't be rewound, so the summer start needs new worlds on new seeds. That is a world run, with its cost asked first.

### 2b. How you arrive

- Your team's head coach leaves after spring ball. The reason comes from the real mix of summer exits by his makeup and record (fired for cause most often, then a resignation, health or family), through the systems that already read an exit: the press, the commits' reopen chance (`world/recruiting.rs`, `decommit_after_firing`), the players' "coach gone" lean (`world/college.rs`, `coach_gone`) and his buyout.
- His staff stays. The men he hired in the winter coached spring ball with the players: they are the holdovers you keep or let go, as at any takeover.
- The welcome fortnight runs the non-rush schedule (`takeover::schedule`, two weeks), spread the way the first-days thread spreads the winter's (captains a few a morning, one booster a day, the press and tour later).
- There are no December signees to ask out: the 2025 class enrolled in June and is on your roster. The 2026 class's commits get their calls, since a commit reopens on a coaching change.
- NIL for 2025-26 was paid on 1 July (`front_office/college.rs`, `payday`), so the money is set when you arrive, as Cain wants.

### 2c. Ground waits for your first winter

- Ground's pages show a lock page until it opens. What opens when is item 6.
- Under the lock your staff works your ground as an AI staff does (the race's same rules), so the map you open holds real standing, people and leads, not an empty or faded one.
- Recruiting itself is not locked: the board, Find, offers, visits and calls stay, because the 2026 class signs in December.

### 2d. Planned moves

- **A player:** on his move list (right-click) and his page, "Cut after the season" or "Cut on a date". It goes on a list of planned moves and lands on its day unless you take it off. It can be turned off and on again.
- **A coach:** "Let go after our last regular-season game" (the real norm: the carousel opens that Sunday, so he can find a job), "after our last game", "when his contract ends" (no money owed) or "on a date".
- It is the same shape as the NFL's existing "cut at the cutdown" plan (`fo_plan`, `docs/reference/how-it-works/big-actions.md`, "Does a plan that lands later ask?"): it asks once when you file it, with what it will do and the day it lands, and lands through the move's own command (`front_office/college.rs`, `cut`; the firing talk, `staffing::start_firing`).
- "After the season" for a college player lands the day after your last game, so he can enter the January window (real: the exit meetings). A playoff team's player lands the day after its last game, inside the real five-day playoff extension.
- A planned cut that would break one of your promises says so when you file it and again before it lands (`big::word`).
- High schools have no cuts (`clock.md`, "Which dates move a roster"), so only coach releases apply there.

## 3. Logic gaps the changes create (fixed with the build)

These follow from logic or realism, so they are not questions. Impact in brackets.

1. **Jobs held for you would strip the staff you inherit** (high). `staff::held_for_you` lets go every man who joined after the team's last season (`joined_since_the_season`). In summer that is the whole staff the old coach hired in the winter, the opposite of "coaches locked in". Fix: a seat is held only for hires made after the head job emptied. In summer that is nobody.
2. **The coaching-change window follows the real rule of the day** (high). Your hire always opens a window today (`takeover.rs`, `coach_change_window`). The real rule changed in autumn 2025: from the 2026 cycle a hire gets a window only between 2 January and 30 June ([On3](https://www.on3.com/news/more-details-emerge-rules-around-coaching-changes-college-football-transfer-portal)). A July 2025 hire still fell under the old rule. The build reads the rule in force on the hire date.
3. **Your staff must keep your ground alive under the lock** (high). Standing fades from 60 days without contact (`ground/standing.rs`, `month`). Seven months of a locked, idle seat would hand you a faded map. Fix: your coordinator plans and works your week as an AI staff does.
4. **Ground's calls to you need a home under the lock** (medium). Tree calls (NR3), junior college coaches (NR4, from 1 September), the circuit's sheets (NR6) and your players' names from home (NR5) ring you today. Under the lock they go to your recruiting coordinator, whose Monday memo says what he did with them; the leads wait for you on the map.
5. **The carousel warning lives on a Ground page** (medium). "Your men" (`groundstaff`) is where an assistant courted by another school shows, and that comes in your first December, under the lock. It moves to the Staff screen for the lock's months.
6. **The career's first season label** (medium). `cycle_year` counts the old season until fall camp opens (`world/staff.rs`), so a July hire's job starts in the 2024 cycle. Your job, tenure and record must count from the 2025 season.
7. **Seasons left** (low). The class labels moved on 2 January in the history (`college::settle_eligibility`), and `settle_for_new_career` only runs from 31 December to 2 January, so a summer start needs nothing new. The build checks it on the summer test world.
8. **Tests and test worlds** (medium). The screen tests' world cache and the first-morning check stand on 1 January worlds. The summer start needs its own small test world and a first-morning check of its own (the dated worlds' smoke job is the start).
9. **The first-days thread** (low). Its spreading is in `rush_schedule`, the winter one. The summer fortnight is `schedule`; it gets the same caps. The winter one still matters for a later job taken in December and for the 1 January option.
10. **Planned moves and the roster count** (medium). The House limit and scholarships count a planned exit until it lands. The roster page and the recruiting board show places "after planned exits", so you can recruit into them, as real staffs plan.
11. **Planned coach releases and the carousel** (medium). If another school hires a man you planned to let go, the plan drops with a line, and nothing is owed. If he is courted first, the warning says you planned to let him go, so you can let him leave for nothing.

## 4. Gaps in today's systems (Cain: fix in the build, items 12 and 13)

- **AI programs never lose a head coach in summer** (low). Firings happen only at the December review (`world/staff.rs`, `college_review`). Real FBS loses about one a year between spring ball and the season. Raised in the thread.
- **The window rule from 2026 for the AI side** (medium). AI programs' late window runs to fall camp (`late_window_due`); the real rule ends hires' windows on 30 June. Raised in the thread with gap 2.

## 5. Lanes (agreed with the design, 2026-12-18)

- **SS1, the summer world:** the start day in `afm_dated`, the workflow, and new seeds (a world run, cost asked first).
- **SS2, the summer takeover:** the old coach's exit and its reason, your interim job and the athletic director's November decision (item 2), gap 1, gap 2, gap 6, the fortnight's spread, AI summer exits at the real rate (item 12), the 2026 window rule for everyone (item 13), and the setup page's line on why you're there.
- **SS3, Ground waits:** the lock page, your staff's ground under the lock, gaps 3 to 5.
- **SS4, planned moves:** players and coaches, the list, the reminders, gaps 10 and 11.
- **SS5, tests:** the summer test world and its first-morning check.

## 6. Questions and Cain's answers

Cain agreed to all thirteen on 2026-12-18 at 23:43 UTC ("agreed to all"). Every size the build picks stays proposed, not confirmed.

1. **The first season is 2025 and the first winter is 1 January 2026.** The world's history ends with spring ball 2025.
2. **You arrive as the interim head coach.** That is the real norm for a summer takeover. The athletic director decides in late November from your season, the room and the donors, and he may hire someone else, as with Fickell and Withers (Braun and Luke got the job).
3. **You start in mid-July, three weeks before fall camp.** The welcome fortnight ends as the players report, and the first team meeting is on report day.
4. **The NFL seat keeps its winter start.** NFL head coaches are not hired in summer. (Built 2026-12-24, section 18: until then an NFL job in a summer world started in July.)
5. **The 1 January start stays available** on the World step, beside "Summer 2025", which is the default.
6. **Ground opens on January 16** of the first winter after a July college head coach start. Its first full visit on or after that date plays the opening once per career. The February campaign meeting stays on its own date.
7. **The lock page shows the date Ground opens and what your staff has built so far** (people met, areas worked), with the map dimmed behind it and no ticking countdown.
8. **Assistant careers keep Ground open**, since recruiting on the road is an assistant's job and his start has no takeover.
9. **When a planned cut lands, his position coach tells him** and you get a line. A "tell him myself" switch on the plan makes it a meeting of yours.
10. **A planned move is kept from the player until it lands.** Your staff knows, so its roster meetings stop flagging him; he doesn't, so his mood doesn't move early.
11. **Planned moves warn you without stopping you:** a line in the inbox 7 days ahead and on the morning it lands, Continue not stopped. A plan that would break a promise warns when you file it.
12. **AI programs lose a head coach between spring ball and the season at the real rate** (about one a year at FBS), fixed in the build (lane SS2).
13. **AI programs' coaching-change windows follow the real rule from 2026** (a hire's window only between 2 January and 30 June), fixed in the build with the same fix for your own hire (lane SS2).

What item 2 adds to the build: the interim tag on your job, the athletic director's November decision read through the built review, and recruits and players reading an interim coach's security through the systems that read a coach's standing today. It goes in lane SS2.

## 7. SS1 built (2026-12-19)

- **The world's first season.** `afm_world` reads `AFM_START` (default 2026) into `WorldOptions::start_year` (`jobs::build_world_in_parts`, `world_name_from`). A summer world is `AFM_START=2025`, 29 years of history (1996 on, as a 2026 world's 30), `AFM_STOP=jan1`: it stands on 1 January 2025 with the 2025 season to play.
- **The start day.** `afm_dated <world> takeover <out>` plays it on with the game's own day step to `fall_camp` minus 21 days (`TAKEOVER_LEAD`, question 3) and writes `world-2025-seed<N>-29y-takeover.afmworld` with its card and tallies.
- **On GitHub.** Build a world has a `start` input; Dated worlds has the `takeover` kind, and its smoke job builds a small 2025 world for it.
- **Seeds.** 653, 659 and 661, new (proposed, not confirmed).
- **Left for later lanes.** The old coach still holds the job on the start day (SS2 makes his exit).

## 8. The World step's Summer 2025 default (question 5, built 2026-12-19)

- **The default.** The World step's "When you start" panel opens on "Summer 2025 · before fall camp", beside "1 January · before the portal" and "9 February · after signing day" (`app/ui/pregame.js`, `stepWorld`).
- **Which world gives which start.** A summer world (`afm_dated takeover`'s `...-takeover` file, SUMMER 2025 in the list) gives only the summer start, a 1 January world only 1 January, a world after signing day 1 January (played on once) or 9 February (`startKind`, `startFor`). A card for a start the picked world can't give takes the library's newest full world that gives it (`libraryWorld`), real names first; with none, it says so, or that the summer world on the worlds page needs downloading. A dated test world (spring, fall camp, week 1) shows only its own morning.
- **Career worlds, not test worlds.** A world is full when its history starts in 1996 (`FIRST_HISTORY`), so the 29-year summer worlds count as the 30-year 2026 ones do. The recommended world is a summer world first (library, then the worlds page), then the newest full world for 1 January.
- **Left for later lanes.** The summer card's words describe the takeover as SS2 will make it. The old staff's seats follow gap 1 since SS2's first part (section 10).

## 9. The planned NIL cut (thread "Plan a quiet NIL cut before the portal", 2026-12-19)

Asked by Cain 2026-12-19: a backup quarterback on $2.5M; he won't cut the man but wants the money off his books at once to spend on recruits, then the player told before the portal. He took the cap's risk on himself ("my responsibility to stay under the limit"). Cain said "yes to all" the same day to the ten items below. It joins lane SS4's planned moves (2d, items 9 to 11). Sizes are proposed, not confirmed.

Facts it rests on: the FBS window opens Friday 2 January 2026 and closes 16 January (`calendar/anchors.rs`, `january_window`; from the 2026 season it opens on the first weekday on or after 2 January for ten days). Today `front_office::college::set_deal` frees the budget at once, the player answers by the next section stop and the stay read already uses the number for next July (`stay_read.rs`, `next_year_pay`), so the backlash is immediate. A raise or offer past what is left is refused (`Budget::fits`). A multi-year guaranteed deal can be raised, never lowered.

1. **What it sets.** His deal for next July, a number you choose per pot (revenue share and collective), $0 by default.
2. **Your money.** The budget reads him at the new number from the day you file; recruit and portal offers spend the freed room at once.
3. **When he is told.** The day after his team's last game, never later than 26 December (a week before the window); a playoff team's player is told on 26 December.
4. **What he knows until then.** His own reads (mood, portal lean, the stay read) keep his old deal; your staff and roster meetings see the new one.
5. **Who tells him.** His position coach, with a line to you; a "tell him myself" switch makes it your meeting (item 9 above).
6. **His reaction.** `deal_reaction` fires when he is told, not before. A promise he holds (usage, school pay) warns when you file the plan and the morning before he is told.
7. **Staying under the limit.** You can never spend money that is not on the books. Taking the plan off needs the room back, the same test as a raise; if it is spent you are refused and shown where it went. A guaranteed multi-year deal can't be planned down.
8. **Teammates** hear only through him, one hop on the grapevine, after he is told.
9. **His agent and family** are told the day he is, not earlier, unless a leak.
10. **Leaks.** Your staff who know (position coach, NIL desk, director) keep it by their loyalty (`persona/stores.rs`, `test_secret`); each week it can get out. If it does he and his family hear early, his reaction fires then and he trusts you a little less ("heard it from someone else").

**Built 2026-12-20** on its own (Cain: "i want that pushed"), ahead of SS4: `world/front_office/quiet_cut.rs`, the NIL desk's Quiet cut column, the commands `nil_quiet` and `nil_quiet_off` with the game's question; how it works in `docs/reference/how-it-works/recruiting.md`, "A quiet NIL cut". The root cause: the desk held one number, read alike by your staff and by him, so a cut set in the fall was heard at once (`set_deal`'s answer and `next_year_pay` in the stay read). The plan keeps the number he knows beside the desk's. The build's picks, proposed, not confirmed:
- A team's season is over when no game is left on its schedule and none can still come: after selection day, or under six wins before it.
- A plan can be filed only once 1 July's payday has passed (a plan before it would cut a deal paid before he is told) and while his season is still on.
- The personnel director and the NIL desk are drawn as your staff for the leak read; only the position coach is a stored coach.
- Leaks: each Monday, 0.015 × each man's odds of not keeping a secret (`LEAK_WEEK`); a leak costs 0.04 trust (`LEAK_TRUST`).
- Telling him yourself or by his coach changes who tells him and nothing else; no inbox line about a plan stops Continue.
- Cut quietly takes the boxes you changed as the plan's numbers and the rest as $0.

## 10. SS2's first part built (2026-12-19)

The thread's brief was gap 1, gap 2 with question 13, and question 12. Sizes proposed, not confirmed.

- **Gap 1, the staff you inherit.** A start from this football year's spring practice to the end of its regular season is no season's change (`staff::after_spring_ball`): every man on the staff stays as a holdover, the winter's hires included, and only the old coach's searches end (`held_for_you`). A winter start (1 January, 9 February) holds the jobs filled since the last season as before.
- **The old coach's exit.** A college head coach you replace between the spring game and fall camp leaves for a summer exit's reason (`summer_why`, the AI's mix below), with the news and the commits' reopen chance; a man fired for cause or who walked away is owed no buyout.
- **Gap 2 and question 13, the window by the rule of its day.** One function reads the window a head coach hired today opens (`staff::hire_window_days`), by the rule of the hire's own cycle: the windows era's 30 days through the 2024 season's offseason, so a July 2025 hire gets 30 days five days after the hire; from the 2026 cycle 15 days, only for a hire between 2 January and 30 June (On3, "New details emerge on rules surrounding transfer portal during coaching changes", October 2025). Your takeover's window, every AI hire's late window and the carousel's December window read it, so from the 2026 cycle the carousel opens no December window, every head change waits for its hire, and a hire on any other day (a 1 January career start too) leaves his players to the January window.
- **Question 12, AI summer exits.** From the day after the spring game to six days before fall camp each college head coach has one keyed day and a chance of 1 in 130 (`SUMMER_EXIT`), more for a poor sport. Why: fired for cause, resigned, retired, his health or his family, with weights in `summer_why` and the reference. The staff's best coordinator is the interim head coach for the season (`programs[p].sideline`, kept through fall camp while the head job is empty), the news names him, and the search decides after the regular season, so fall camp's forced searches leave it alone. In the windows era his players' window opens five days after the change; from 2026 they wait for the hire. All levels at the same rate.
- **Gap 6, checked.** A July hire's job reads `since` the cycle before and `first` the season he coaches, as any offseason hire's, so tenure and the review count from 2025 (`tests/summer_takeover.rs`).
- **Built in SS2's second part (section 11).** Your interim job and the athletic director's November decision (question 2), the welcome fortnight's spread (gap 9) and the setup page's line on why you're there.
- **Tests.** `crates/afm-engine/src/tests/summer_takeover.rs`.

## 11. SS2's second part built (2026-12-20)

Sizes proposed, not confirmed. How it works: `docs/reference/how-it-works/staff-and-coaches.md`, "Your interim job", and `clock.md` for the welcome days.

- **Your interim job (question 2).** A college head job taken between the spring game and fall camp is an interim's (`staff/interim.rs`, `summer_takeover`, `start`): the tag on your career (`Career::interim`), a deal through the season at an interim's pay (at most 1.15 × the offensive coordinator's, as the NFL's interims are paid), and the news naming you interim head coach for the season.
- **Your security in doubt.** Until the call, the readers of a head coach's security read an interim as they read a hot seat (`hot_seat::unsure`): a recruit's "your job" point and your years here ("I'm the interim head coach. I'm coaching for this job..."), your players' "Are you going to be here next year?", a long promise's doubt ("you're the interim"), the staff's win-now lean, the S7a desperation signs and your own pressure in a talk. The hot seat itself stays cold: its story, the in-season firings and the stakes read only `on`.
- **The athletic director's call.** In the carousel's review the Sunday after rivalry week (late November), from your season against what the roster should have won, your win share, the room's trust in you, the boosters', his own and the program's prestige (`keep_chance`, base 0.35 at a season that meets the roster; real summer interims 3 of 7 kept). Kept: a head coach's contract from the same season label, and the tag gone. Let go: "not kept on after his interim spell", the search opens, the commits weigh reopening. The no-fire override keeps you.
- **Gap 9 and question 3, the welcome days.** The summer's two weeks keep the winter rush's caps (the captains a few a day over three days) and the first team meeting moves to report day, the evening the players come in for fall camp.
- **The setup page's line.** A college job's file in the summer says why the man you'd replace is gone ("He was fired for cause after spring ball.", read on the world's own seed so the takeover says the same), that the job is an interim's for the season with the athletic director's call after it, the summary reads "interim head coach", and the calendar line reads report day and the first Saturday. The season label on the file is the last season's (it was fixed at 2025).
- **AI interims on the same call** (Cain "yes", 2026-12-20; built in section 12).
- **Tests.** `crates/afm-engine/src/tests/summer_takeover.rs` (the interim's job and its security, the welcome days to report day, the call both ways and the override) and the keep chance's unit test in `staff/interim.rs`.

## 12. AI interims get the athletic director's call (2026-12-20)

Cain said yes on 2026-12-20. Sizes proposed, not confirmed; not measured on a world.

- **The cause.** Your summer interim held the head job with a tag and got the athletic director's review (`interim::review`). An AI program's interim was only its sideline coach, and its head search ran the outside list as any search does: he got the job only in the last fallback, when every outside name said no, and then only if he was the better-regarded coordinator (`fill_opening`). No AI athletic director ever weighed an interim's season.
- **The fix.** A summer exit marks its interim on the program (`Program::summer_interim`). The day the head search comes due, before the list, the athletic director decides on him on the same keep chance as yours (`interim::ai_review`, `ai_read`, `keep_chance`, the same keyed roll): his season against what the roster should have won, read through the athletic director's judgement as the head coach review reads it (a read error of 0.02 to 0.1 of a season); his win share; the room's mood (which his makeup and the season moved) in place of your players' trust; the donors and the athletic director's own trust at the middle, since the world keeps those only for you; the program's prestige and the title chase as yours. Kept, the tag comes off: he is promoted from his own staff with a head coach's contract and picks his staff as any promoted head coach does, and his coordinator seat opens. Passed over, the news says so, he goes back to coordinating and the search goes outside without him; only if every outside name then says no can the school still fall back on him, as a school with nobody better in reach does.
- **Other systems touched.** The carousel (fewer outside hires, one less coordinator seat opened elsewhere when an interim is kept), recruiting (a kept interim is no head change for the commits, a passed one leaves the change already made), the news. Saves carry the new field (empty in older files).
- **In-season interims** (after a firing during the season) got the job only in the fallback until section 13 gave them their own keep chance.
- **Tests.** `crates/afm-engine/src/tests/summer_takeover.rs`, `the_athletic_director_decides_on_ai_interims`.

## 13. In-season interims get their own keep chance (2026-12-20)

Cain said yes on 2026-12-20. Sizes proposed, not confirmed; not measured on a world.

- **The cause.** Section 12 marked only a summer exit's interim on the program (`Program::summer_interim`), so the athletic director's call (`interim::ai_review`) never reached the interim named after an in-season firing (`fire_in_season`). That man was the program's sideline coach and nothing more: the search ran its outside list and he could get the job only in the last fallback, when every outside name said no, and only as the better-regarded coordinator. Nothing read the games he coached.
- **Real.** From 2010 to 2025, 88 FBS interims coached games after an in-season firing or resignation and 8 were kept, about 1 in 10 (Claeys at Minnesota and Helton at USC 2015, Orgeron at LSU 2016, Lunsford at Georgia Southern 2017, Dickert at Washington State 2021, Key at Georgia Tech 2022, Danielson at Boise State 2023, Harrell at East Carolina 2024; Swinney at Clemson 2008 before them), against about 3 in 7 summer interims. Each kept man had a run past what the team had shown; none with a game or two left was kept. The cases are in `data/real-world/in_season_interims.json`: the in-season events of `coach_firings.json` (from Wikipedia's coaching changes tables), with each interim and outcome written from the public record; the Wikipedia API was rate limited from the thread, so they were not checked against the pages again and a case or two may be off.
- **The fix.** The firing marks its interim with the team's record that day (`Program::fired_interim`, `FiredInterim`: the man, the season, wins, losses and expected wins). When the head search comes due the athletic director decides on him on a keep chance of his own (`fired_read`, `fired_keep_chance`, the same keyed roll): the same parts as a summer interim's read on his own games, his games over what the team should have won and his win share's distance from even counted at games / (games + 3) (`FIRED_GAMES`), from a base of 0.02 (`FIRED_BASE`) held to 0.02-0.9 (`FIRED_FLOOR`). A run like Danielson's (3-0 where the team should have won about 2) reads about 0.5; one who loses out stays at 0.02. On a rough draw of the world's in-season firings (losing teams, one to seven games left) the chance averages about 0.1. Kept, the tag comes off as a summer interim's; passed over, the news reads his own games ("after going 2-3 in his games as the interim") and the search goes outside without him. A record from another season is never read.
- **Other systems touched.** The carousel (a few fewer outside head hires; a kept interim's coordinator seat opens), recruiting (a kept interim is no second head change for the commits), the news, saves (the new field, empty in older files). Not touched: your own interim job (its call is `review`, as before) and the NFL's in-season interims (Black Monday's `interim_review`, its own size); high school's got their call in section 14.
- **Tests.** `crates/afm-engine/src/tests/summer_takeover.rs`, `the_athletic_director_decides_on_in_season_interims` and `an_in_season_interim_needs_a_run`.

## 14. High school in-season interims get the principal's call (2026-12-20)

A gap from section 13, started by the coordinator under Cain's standing rule that gaps are fixed at once. Sizes proposed, not confirmed; not measured on a world.

- **The cause.** A high school's in-season firing (`midseason::hs_week`) hired the fired man's better-regarded coordinator as the head coach outright. Nothing marked him as an interim, so in the January carousel the principal's review (`hs_review`) read him as a new head coach in his first season (tenure 0, a tenth of the firing chance, halved): he was kept nearly every time, on the whole season's record, his predecessor's losses included. The same missing mark gave him the fired man's wins and losses and reputation at the season's end, and the fired man none.
- **Real.** A high school that fires in season names an assistant interim for the rest of the season and posts the job after it; the principal and athletic director, often with a committee, interview, and the principal's pick goes to the superintendent and the board (Judson in Texas, Lely in Florida, Española Valley in New Mexico). The interim is usually a teacher in the building and may apply; Hoover in Alabama and Permian in Texas removed the interim tag after the season, other schools hired from outside. No count of kept high school interims exists, since districts post and fill the job without a central record.
- **The fix.** `hs_fire` (the firing, from `hs_week`) credits the fired man with the season so far and marks the interim with the team's record that day (`HighSchool::fired_interim`); the season's end credits the interim with only his own games (`interim::own_games`). In the January review the principal decides on him first (`interim::hs_call`, `hs_read`, `hs_keep_chance`): the college in-season read on his own games, counted at games / (games + 3), through a read error of 0.06 of a season, the room, the booster club and the principal's trust at the middle (the world keeps them only for you), the school's prestige (a powerhouse reaches outside), a state title under him as a title chase, from a base of 0.2 (`HS_FIRED_BASE`) held to 0.03-0.9: about twice a college's 0.02 for the same run, since he teaches in the building and a small school's posting draws few men. A run of 3-2 where the team should have won 2 reads about 0.4 at a middle school; one who loses out stays near 0.03. Kept, he coaches next season as the head coach; passed over, he goes ("not kept on after his interim spell") and the job opens for the carousel.
- **Other systems touched.** High school coaches' records, reputations and hiring buzz (the fired man's games now his, the interim's his own), the high school carousel (more openings after a fall firing), saves (the new field, empty in older files). Not touched: your own seat (you are never the interim), college and NFL interims.
- **Tests.** `crates/afm-engine/src/tests/summer_takeover.rs`, `the_principal_decides_on_high_school_interims` and `a_high_school_interim_is_kept_more_often_than_a_colleges`.

## 15. SS3 built (2026-12-22)

Most of it was on main since 2026-12-19 (PR 1213): the lock page with the date and what your staff has built, the staff working your ground under the lock (gap 3), assistants and January starts left alone, the coaches other schools want on the Staff screen (gap 5). That PR also set the opening to 16 January in place of the day after signing day (item 6 above). The rest was built on 2026-12-22; the picks are Claude's, proposed, not confirmed.

- **Calls that were for you (gap 4).** While Ground is locked your recruiting coordinator takes them: your coaching tree's calls (NR3), junior college and prep coaches' (NR4), 7v7 directors' and trainers' sheets and what your staff flags off them (NR6), your players' names from home (NR5) and a Home coach's call about a kid. One memo from him each Monday, "What came in for you", has a line for each: who it was, who he is to you, the kids (linked) and what was done with them. He is the man on the lead, he asks for the tape on every kid a caller names, and a Trusted man tells him, not you, about the kid's character.
- **Moving up and slipping.** A person who reaches a new level, or a town about to drop one, is a line of the recruiting office's weekly digest, not a letter to you.
- **What still reaches you directly:** a wavering commit, a rumor, the clock on a kid's choice, a coach another school wants, and the call from a person whose find bloomed.
- **The leads wait.** A lead that came in that way doesn't go cold (60 days without work) before you can open the map: its clock starts on 16 January.
- **The guide.** Your coordinator's "Our ground" memo and the first-offseason guide come on 16 January. Before, a July start got them in July, to a locked map, and never again.
- **The Staff line** in the sidebar carries the count of your men other schools want while Ground is locked (it sat on Ground's own hidden line).
- **Tests.** `crates/afm-engine/src/tests/ground_winter.rs`; the lock itself in `crates/afm-game/src/lane_ground_winter.rs`.

## 16. SS4 built: planned cuts and planned releases (2026-12-22)

Everything in 2d, gaps 10 and 11 and questions 9 to 11. The quiet NIL cut (section 9) was built before it and is untouched. How it works: `docs/reference/how-it-works/recruiting.md`, "Planned cuts", and `staff-and-coaches.md`, "Planned releases".

Claude's picks (proposed, not confirmed):

- The reminders come at 10 AM and the move is made at 5 PM, so you can still take it off that day.
- A date is within a year. "After the season" is refused once your season is over, and for a man in his last season.
- "When his contract ends" lands the day after the Super Bowl of its last season.
- A coach's firing talk is set for that morning and doesn't stop Continue. Unheld, he is let go at 5 PM anyway; changing your mind in it takes the plan off.
- Graduate assistants, analysts and quality-control coaches can be planned too.
- A plan turned off drops when its day passes. Taking another job ends your plans.
- The list is its own screen, Your team, Planned moves, with a switch for each plan.

Fixed with it, at the root: a player cut while the transfer window was already open waited for the next window, a year away under the single January window. He now enters the day you cut him, or within five days of his team's last postseason game (`recruiting::cut_enters`).

## 17. SS5 built: the summer test world and the first morning's check (2026-12-22)

- **The test world.** `summer_world` in `crates/afm-game/tests/common/mod.rs`: seed 31, scale 0.04, first season 2025, one year of history to 1 January 2025, then played on to three weeks before fall camp the way a library world is. It is kept in the Full tests' world cache like the others. The day itself is one function now, `afm_game::dated::day`, read by `afm_dated` and the tests.
- **The check.** `crates/afm-game/tests/summer_start.rs` takes a college job on that morning and reads: why the job is open, the staff he left (gap 1), the interim tag, title and deal through 2025, the 30-day window (gap 2), Ground's lock (gaps 3 to 5), 2025 as your first season (gap 6), every man with a season left (gap 7), the welcome's order and caps with the team meeting on report day (gap 9), a planned cut and a planned release (gaps 10 and 11), and every screen. Then it plays on to report day, saves, loads and reads every screen again. Full tests' shard screens-4 runs it.

What the first look found, fixed at its source:

- **"Interim head coach" was missing everywhere but the takeover note.** Your title on the sidebar, the job market, your career and life pages, your coach page, your save's card and your letters' To line, the press day's title, the boss's letter and the news all said head coach. One function names your job now (`front_office::market::title_of`).
- **The list of what's due said the coaching-change window is 15 days** while July 2025's runs 30. It counts the real one.
- **The coach before you had one season too many** from February to the first game, on the job's file and on Ground's area page: the season not yet played was counted (`Job::seasons_coached`).
- **The news said "The search is on" the day you took the job.** The desk looked at the team between the old coach leaving and you arriving. Now it looks once, when your seat is set (`Watch::held`): no search story opens, and the news says he is out and you are in.
- **Your boss's goal showed twice** on People and the NIL desk, once above the tabs and once on the page. It shows once, on the page.
- **The boss's letter** spoke of March and of meeting the team first. In summer it speaks of August, and of the team on report day.

Claude's picks (proposed, not confirmed): the wording above, and the title going back to "Head coach" the day the athletic director keeps you.

## 18. A pro job starts on 1 January (question 4, built 2026-12-24)

Cain, 2026-12-23: "it was only meant to have NCAA on summer, NFL still in 1 januari".

- **The cause.** SS1 gave the summer start to the world, not to the job: every career starts on its world's own day (`setup::start`), and no step after the World step knew that question 4 keeps the NFL in winter.
- **The fix.** In a summer world the setup names the day a pro job starts (`setup::pro_start`), and the Job step plays the world on to it first, the same way a 9 February world already plays on to 1 January (`jobs::play_on`). It happens once per world and stays in the library as `<name>-jan2026`; the 2025 season is then its history's last and 2026 your first. The game refuses a pro job on a summer morning from any screen.
- **You pick from January's list.** The summer's list shows last season's record and the coach of the day, so the Job step comes back to it after the play-on, with everything you filled in kept, and you take the job there. On 1 January the NFL file reads the season under way (its record so far, "Season not over") and the offseason ahead; it had set last year's playoffs and last spring's dates beside this season's record.
- **Which jobs.** The NFL and the other pro leagues (the CFL hires from November, the spring leagues before March), a head or an assistant's job, and an expansion club (the Panthers, Jaguars, Browns and Texans all named their first head coach in January or February). College and high school jobs and a career with no job yet stay in the summer.
- **Left as they are.** The dated test worlds (spring, fall camp, week 1) start every job on their own morning.
