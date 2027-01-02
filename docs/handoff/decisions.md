# Every decision Raichel made

Written 2026-10-14 from the word-for-word transcripts in `transcripts/`, for the move to the new account. It lists every decision Raichel made in the old project, by section and topic, with Raichel's own words, the date and where to find it.

How to read it:
- **Quotes are copied exactly**, typos included. Times are UTC.
- **Pointers** like ([T13] 2026-10-13 17:08) mean: open that transcript and find the message at that time. [RM] is `raichel-messages.md`, which lists every message Raichel wrote, oldest first.
- **Superseded** marks a decision that a later one replaced. The table at the end lists them all.
- A plain "yes" from Raichel accepts Claude's proposal just above it. Those proposals are summed up here, and the full wording is in the spec named in each section.
- Claude's own picks that Raichel never answered are **not** in this file. They are in `open-questions.md`.

The specs in the repo hold the full detail and Raichel's wording. This file is the index and the record of who decided what, and when.

| Section | Full spec in the repo |
|---|---|
| Vision, the 50 roadmap answers, build order | `docs/roadmap.md` |
| 1. Player model | `docs/decisions.md`, `docs/design/player-model-decisions.md`, `docs/design/trial6-fix-list.md` |
| 2. The world | `docs/design/world.md`, `docs/world-model.md` |
| 3. Match engine and stats | `docs/design/match-engine.md`, `docs/match-engine.md` |
| Engine physics fixes | `docs/design/engine-physics-fixes.md` |
| 4. Calendar | `docs/design/calendar.md` |
| Plays and tactics | `docs/design/plays-and-tactics.md` |

---

## 1. Vision, platform and how the game looks

- **The brief (2026-10-10, the project description).** "Create an equivalent game to football manager 27 but then focused on American Football. Realism, stats and dynamic potential is extremely important. It should have an patient flow that doesn't rush climaxes. It should have everything from player cards, High school players that have realistic improvements upto the NFL."
- **Visuals don't decide anything (2026-10-10).** Raichel asked what visuals do to realism ("So for me ultra realism is important but i like the ida of having visuals. What effect will thais have on my realism ?"). Answer: the sim decides, visuals only replay it. Raichel picked "A mix between A & C": text and stats as the main view, plus a 2D view. "Then the highlight aspects inspired by next-gen visulaizations like this one" (a Next Gen Stats pass chart, saved in `uploads/c2625333-...png`). ([T02] 2026-10-10 20:15)
- **Stack, first round (2026-10-10).** Claude's default was a TypeScript web app ([T01] 19:43). Raichel asked about Godot and Unity ("expand on what you mean about "real game" with godot/unityy", [T01] 19:46) but never picked a stack then. **Superseded** by the Rust desktop app below.
- **Platform (Q49, 2026-10-11).** "Whatever allows me to run the most realistic dense game engine (discuss your answer with me first)", then "Okay you can rewrite into rust, do this in a new thread and immeidately push to git" ([T00] 2026-10-11 19:19, 19:26). A desktop app with a Rust engine. The UI technology is not chosen yet.
- **Build order (Q50, 2026-10-11).** Playable early with plain screens, then add depth: "Ahhhh okay, damn bruh you had me confused.. hahhahah yeah A. Smart" ([T00] 19:28).
- **Better visuals later (2026-10-13).** "I am potentially intrested in better visuals so leave room for htat ." The engine outputs full player positions so a nicer 2D or a 3D view can come later. ([T13] 17:50)
- **Personal use only (Q6).** "FOr now it's just meant for me personally on my computer, no itention of releasing it as an steam game" ([T00] 2026-10-11 18:42).

## 2. The 50 roadmap answers (2026-10-11)

All in `docs/roadmap.md` section 3, with Raichel's words. Asked in five batches of ten in the project chat ([T00] 2026-10-11 18:42 to 19:31). The ones with Raichel's own wording:

- **Q1 role:** "C", both GM and head coach, like FM.
- **Q2 career:** "Absolutely, the game starts in 2026 then could go on for 50 years if needed, switching teams".
- **Q3 teams:** "Any teams, again it's based on real life and a comprehensive simulation game."
- **Q4 levels you coach:** "NFL for now, leave room for updates". **Superseded** on 2026-10-18 by the coaching career at every level (section 12 below).
- **Q5 names:** "A, realistic names". **Superseded** by Q11.
- **Q6:** personal use (above). **Q7:** "One realistic mode". **Q8:** "Yes, changeble starting stats".
- **Q9 levels simulated:** "All 3 with extreme detail, i want every part to matter, stats in highschool should translate to NFL (i mean this nuanced)".
- **Q10 league setup:** "A, -> same goes for FBS, FCS, D2 they should all have real life aspects."
- Raichel added: "make sure the questions in batch 2 take these answers into account" ([T00] 18:42).
- **Q11 names:** "I changed my mind, i want NFL to have real names too, but add an toggle when starting new game that allows you to choose before you start a save" ([T00] 18:50).
- **Q12-Q17:** A (real towns with generated high schools; every high school plays full games; one engine adjusted for opponent strength; real rules per level; real calendar per level; real recruiting geography).
- **Q18 what you see:** "A -> add an small hint/tip when you have high scouting skills. For example if a smaller edge in HS has a High QB pressure rate and the GM's scouting skills are high, he gets a small hint "this player is probably gonna grow in size or a hint that says the opposite"".
- **Q19 personality:** "Absolutely 10000% yes, ultra-realism". **Q20** manager ratings grow: "Yes."
- **Q21-Q30:** "yes to all" ([T00] 18:51): off-field events, morale and chemistry, the full cap, agents, rookie scale and fifth-year option, trades including AI to AI, roster limits, owner budgets (full finances later), rated staff, schemes.
- **Q31 scouting:** "A yes but i'm curious what you think scouting as an NFL GM/HC is right now ? how do you currently treat it." ([T00] 19:07)
- **Q32 combine:** "A) Yes but with insane detail, did the player show up early or  late, are his parents loudmouths that yell at every game or are they social media happy ?  how did he seem to the scouts ?"
- **Q33-Q39:** A (live draft with trades, UDFA rush, game plan plus live calling, real schemes with adjustable tendencies, in-game decisions with staff advice, weather and travel modestly, in-game injuries).
  - Q36 said "not a play-drawing editor". **Superseded** on 2026-10-14 by plays and tactics topic 8, a full play designer.
- **Q40 game length:** "Game time on paper should always be 15 minutes, when live play calling it's play by play".
- **Q41-Q45:** A ([T00] 19:19): save starts mid-February; weekly training; news inbox now, press conferences later; owner goals; dense FM look.
- **Q46 potential:** "Potential should pretty much be hidden, like the suggestion i gave earlier the better your scouting you'll receive small important hints and i agree there should be a small idea of potential but i absolutely don't want the "this is the players ceiling exactly" that defeats the entire point of the game and is also what i mentioned in the beginning. This is extremely pivotal to understand". Then "46. agreed." ([T00] 19:26)
- **Q47 stats:** "Yes, i want every possible stat, i want to be an huge stat nerd". **Q48** history and Hall of Fame: "yes".
- **Depth comes later, per section (2026-10-11):** "obviously i want waaaaay more control of the details for example in the training aspect i see sooooo much realism, potential in there." ([T00] 19:31). Training became its own section, 6b.

## 3. Project process decisions

- **Ask first (2026-10-10).** "I need you to calm down with the freestyling. I need you to run aspect through me because you're making a lot of decisions without me right now" ([T00] 20:01).
- **Ultra realism by default (2026-10-11).** "so i'm noticing you ask me a lot of questions that you already know the answer too, i've told you multiple times i want yltra realism so your questions are arbitrary." Plus the example of good questions: "lets talk about the ranking of coaches, if a school is in a crime/low income zone how does that effect as opposed to a matter dei. That's the real shit i want to. get into." ([T00] 19:35)
- **Section order, the section loop, and four other items: "ok to all" (2026-10-11 20:03).** The six were: the section order (world, match engine, calendar, team management, people, training, scouting and draft, first playable, game day, screens); the loop per section; the scouting-staff design; the college grade categories; 30 years of hidden history; the topic 1 leftovers (personality and the powerhouse flip side). ([T00] 20:03)
- **Everything in git (2026-10-11).** "push to an full spec in repo - i want everything we roadmapped and build so far uploaded to github in extensive detail. I work outside of this chat too so anywone not using this chat should be able to read it too" ([T00] 19:56).
- **Trial 6 setup (2026-10-11 17:53-17:56).** A fresh thread, 20 players, no hunting for bugs, read GitHub, push at once. Q1 "B random but realisitc scenarios that show the full range of possible outcomes", Q2 "A", Q3 "B" (merge into main). ([T00])
- **Gameplay finds the bugs from here (2026-10-11).** "These will be the final fixes until we're in the game, we'll debug from there." ([T04] 17:21) and "Don't find/search calls/bugs, that's up to me to find out when eventually in gameplay." ([T00] 17:53)
- **Build order after section 3 design (2026-10-13).** "yes to both, but first we also had fixes for world-trial 3, i propose we first build section 3 into the engine, then we fix the the list into the engine and then we run a World Trial 3 with an increased dashboard so i can deepdive/debug." ([T00] 18:22)
- **Parallel work (2026-10-13/14).** Section 4 design: "Let's work section 4 in the mean time" ([T00] 18:27). Plays and tactics: "let's do that in the mean time or will that distort the progress ?" ([T00] 2026-10-14 11:08).
- **Design topics answered in the project chat (2026-10-13).** "i'm answeringing topics here to save tokens ->" ([T00] 05:49).
- **PRs merge (2026-10-13).** "do PR and merge ofcourse" ([T11] 16:39).
- **Physics fix: spec only (2026-10-14).** "don't build push spec to  to git as next needed fix," ([T17] 12:20).
- **The account move (2026-10-14).** "I have two claude accounts, this one which has this project is going to close and i want to continue on a different one." Then "wait till i finish the other threads so there is full context and only one pass", and "can't harp enough that this handoff needs to include all the possible context so that nothing we spoke about gets left behind...nothing". ([T00] 11:43-12:22)

## 4. Section 1: the player model (2026-10-10 to 2026-10-11)

Thread [T02] unless noted. Details: `docs/decisions.md`, `docs/design/player-model-decisions.md`.

### Ratings, attributes, positions
- **1-99 scale:** "A." ([T02] 2026-10-10 20:16). "I want the scale to be to 99, so an elite player like an Prime tom brady is 99" (20:52).
- **Deeper attributes, about 35-40 FM-style:** "B" (20:17). The exact list was promised for sign-off and never sent (see open questions). The code still has 25.
- **Positions: about 20, every player rated at every spot:** "C, but use realistiac and dynamic reasoning as to why. Speed for an CB playing as an FS is more useful  then run support skills and FS with bad run support isn't as good at SS. Returning opinion is that every thing needs to be realistic" (20:21). The code still has 13.
- **Level-relative rating on cards:** "Q1: Yes" (20:59).

### Potential and breakouts
- **Hidden ceiling per attribute, never a hard wall:** "A. but i have a very important addition. I absolutely hated in in football manager when i had an Striker score me 35 goals but his potential limited him to 11 finishing. I understand that there is an ceiling but certain break out seasons should be able to break it open." (20:23)
- **Breakouts lift a ceiling up to about 10 a year, at any age, less when older:** "B on both" (20:25).
- **Original vs boosted potential:** "Q2: both" (20:59). **Superseded** by Q46: shown on trial and debug pages only, never in the game.
- **Potential hidden in the game:** Q46 above, "extremely pivotal".

### Development and volatility
- **More volatility (2026-10-10 20:52):** "The improvements are way too linear, i'm not seeing enough volatiltity, Sophomore slumps in the Pro League, True freshman instantly rising, or redshirting. It's too perfect. One single season can make a bigger jump then what i'm seeing."
- **Reaching potential:** "I'm not seeing anyone actually hitting their full hidden potential." Then "Q4: Try that, we'll do more trials to see ooutcome" (20:59): about a third reach it.
- **99s too easy:** "it's too easy to be 99 rated HS and NCAA" (21:25).
- **First-year adjustment, dynamic (2026-10-11 12:53):** "add an dynamic aspect, Players like an Jax Smith-Njigba or Malik Nabers immediately proved to be able to handle, certain UDFA thrive due to x or y. Just don't make it stact, make it dynamic". This came after Raichel questioned the FCS edge rusher (81 in college to 72 as a rookie) against the FBS safety (95 to 76): "let me clarify, i'm happy with the safety, suspicious of the edge" (12:31-12:38). The drivers Claude listed are still unconfirmed.

### Stars, busts, the draft
- **NFL tiers are guidance only; teams draft badly sometimes:** "make the tiers a suggestion. Teams have stats like how good they draft (linked to GM stats and Owner stats)" (20:59).
- **D2 and below:** "D2 rarely or never gets drafter (UDFA) and if they do it's day 3 max." (21:25)
- **Five-stars must dominate high school:** "Q1: Agree with fix 1, can't be 5 star without being dominant, in those cases the drop of can't begin until FBS" (23:07).
- **Misjudging is a small bust cause (2026-10-11).** Raichel first read the rule as busts only after signing, then: "okay then i misunderstood originally, obviously misjuding should be an aspect, albe it small. Plenty off hard working QB's don't make it to the nfl, so it'd be dumb to ignore that." ([T04] 14:42). **Supersedes** the earlier rule that busts only start after signing.
- **Calls 1-7 after trial 4: all A, with context (2026-10-11 12:27):**
  1. Freshmen and the HS-to-college gap. Raichel: "Feel like we're missing an dynamic layer... the gap between HS and NCAA you have is too little... tell me what before you adjust anything".
  2. Declaring early. Arch Manning, Dante Moore and the Jets, Sam Darnold: "(we'll talk before we implement.)"
  3. Careers. "make sure there is an free agent market that tracks those players so they'll be able to resigned just like the current NFL and also the NCAA portal."
  4. Injuries cost games: A.
  5. Depth charts: A.
  6. Position value. "also add an dynamic where an team that has a veeeeery good defense but is missing an generational CB or OLB reaches for the player for that position. So positional and situational weights."
  7. Sideways and down transfers: A.
  - Plus: "let's maybe build 30 player trial before we go make big decisions." and "let's talk first".
- **Fix the coachability bug and stars on upside:** "Fix both" (card, 13:57).
- **Trial 5 as a league sim with real teams:** "League sim" (card, 13:48). Filled with generated players: "Generated" (card, [T04] 14:02). Trial 5 in a new thread: "Do trial 5 on a new thread" ([T00] 13:58).
- **Trial 5 review ([T04], 2026-10-11):**
  - Retirement by position: "I agree that retirement should start to take into account position but leave room for outliers like Derrick Henry" (14:37).
  - Dismissal severity: "no i meant the 83... dismissed at 19, doesn't quanitfy to dropping to fcs does it ? he can transfer to a smaller FBS school depeniding on how sever the cause of dismasall was", then "A" (14:47-14:50).
  - Career length: "Certian players play longer, certain players can play shorter. Mental stuff, also players that rely on their legs lika an Jayden Daniels can opt out way faster than a true pocket passer" (14:55).
  - Cuts: "It's indeed a cut too early, so let's look at lowering the odds, as long as there is an free agency/ practice squad itmakes sense." (15:00)
  - Urgency to declare: "someone that's unranked might be scared that he'll drop off next year, so let's add an dynamic that calculates urgency to declare, either financial (small schools barely have NIL) or opportunity (RB's have a short shelf live...)" (15:00).
  - In-season changes: "add the dynamic of in-season upgrades and downgrades, players can make a good impressioni n pre-season. Outperform statwise, that combined with bad judgment i can see a 62 rated pro perhaps make the roster at the worst team in the NFL" (17:21).
  - "I also agree with all the other calls and bugs." All of it became `docs/design/trial6-fix-list.md`, built in trial 6.
- **Film line for stars and FBS offers:** "C" ([T00] 17:48), the strict line.
- **Drafting team matters (Darnold, Dante Moore):** in call 2's context above, built as the landing-spot score in trial 6.

### Season calendar draft (thread [T03], 2026-10-10/11)
- **What you control:** "NFL team only" (card, [T03] 2026-10-11 14:00).
- The rest of that draft (`docs/design/season-calendar-and-pacing.md`) is **superseded** by `docs/design/calendar.md` wherever they differ. Its "one step per checkpoint" rule was already replaced by the breakout rule on 2026-10-10.

## 5. Real-world data

- **Five-star draft target 63%, and research freely (2026-10-13):** "1. 63 2. YOU RESEARCH WHATEVER YOU NEED TO" ([T08] 06:01).
- Raichel supplied two data files (2026-10-11): `uploads/907dfe5e-...json` and `uploads/128d811e-...zip`. Then: "it seems you're still not happy with the data, you go ahead and do the search in a fresh thread then push it to git" ([T00] 22:42). Result: `data/real-world/` (PRs #7-#12).

## 6. Section 2: the world

Spec `docs/design/world.md`. Design in the project chat [T00]; the spec thread is [T10]; the build is [T11].

### Topics
1. **Hidden background (2026-10-11 19:52):**
   1. "I don't like the nutrition aspect but i do like the rest, also make it incidentally effect certain aspects like grittyness, tendency to YAC... do not make this a driving factor".
   2. "high potential +  bad surroundings + bad family structure + is a recipe for disaster but i repeat don't make this overly powerful... Perfect family/surrounding and low ambition can hurt someone that is gifted."
   3. "yes but don't make it overly important... noteworthy influence on potential, not driving factor."
   4. "someone from mater dei should have less untapped potential then a gritty kid... I repeat, don't make this a driving factor... players like Amon-Ra St. Brown exceeded excpetions".
   5. "make the exposure network extremely dynamic and long lasting, so that schools in lower divisions feel incentivized to hire coaches with network over ability... a mater dei doesn't need a coach with a lot of exposure since the school itself is exposure."
   6. "Definitely an aspect, should also impact scholarships to ivy like schools, use a similar rating system as EA CFB27 use for colleges".
   - Follow-ups (19:54): "1. Yes, a bit more then rarely 2.  Yes and Yes 3. Mental health a big part,  religion not."
2. **Powerhouses (2026-10-11 23:30):** "1. Yes, it happens a lot so it's more then realistic 2. no, it's gonna be too hard to regulate" (local coaches keep stars; no penalties for powerhouses).
3. **Coaches rated (2026-10-13 05:41):** "1. Yes 2. Yes": hidden ability and lagging reputation; ability grows and declines; coaching trees.
4. **Exposure (05:45):** "1. Yes 2. Yes but only if those player signed leave an impact, so leaders in stat for,s, winning awards, being drafted in Day 1/2. Give that pipeline a  reason in stead of just signing 20 players to force a pipeline to exist".
5. **Family (05:49):** "1. Yes 2. Yes, this recently hhappened with that kid who was forced to sign to Tenesse by his mom then immeidately transfered when he was 18."
6. **JUCO (05:51):** "1. Yes since everything is realistic those should be too, do remember the toggle we have in the start set-up 2. Yes".
7. **Prestige (06:02):** "1.  it's delicate since it'll be hard to consistently push nfl talent while having subpar coaching hires. Sure one or two drafts could happen that way but not over 10-2o years 2. Yes, if anything this is what pisses me offin the EA CFB game... Certain aspects should upgrade lineaery but certain aspect should volatily".
8. **NIL (07:34):** "1. follow state rules 2. Yes, but give clear warnings in game".

### Follow-up answers ([T10] 2026-10-13 07:37-07:56)
- 1 mental health "Yes"; 2 coach reputation: "Yes, big results like state titles or conference wins should have a maaaaassive boost. Think of Kirk Cignetti with JMU. But then signing bad players, having bad locker room should visibly but slowly chip away at that reputation realisticy.  A lot of bad coaches get hired and fired because of recency bias"; 3-6 "Yes"; "7. yes, 8 yes"; 9 "yes".
- "where do yu want me to answer those questions /" was answered: right in the thread.

### Build questions ([T11])
- **Realism Q1, all real programs:** "Agree buddy" (2026-10-13 08:03). Claude's proposal: all 426 real FBS, FCS and D2 schools, plus D3, NAIA and the real JUCO programs in a data pass. Questions 2-7 were never asked (see open questions).
- **A mock GUI:** "can you visiualize the trial for me so i get an idea, a mock gui" (10:15).

### World trial 1 list ([T11] 2026-10-13 11:35-12:39), all built 2026-10-13
Kept in `project-files/design/world-trial1-feedback.md`.
1. **Prove-it extension:** "IF a succesfull coach with 6 titles that has been there a long while has two bad seasons... there should be something inbetween where the sucess gives him an extension... Only in case of loyal coaches and sucessful coaches" (11:35), then "Agree." (11:41).
2. **Race disparity in coach hiring:** "There is an race bias in coaching, it's a senstive but realistic aspect... especially pre-2026 there was a disparity of caucasion coaches. I want that realized in the game, it's senstive but neseccary for immersion" (11:41).
3. **Names by ethnicity:** "yes on all , ad it to list but make sure there is an link to crating names. There is no white guy that is called Jalen or Trey or Kobe  like in this trial run" (11:43).
4. **Pipelines:** "despite the prestige increasing pretty heavily, there is no new pipeline. There should be realistic pipelines links" (11:51), "agree" (11:55).
5. **Coach buzz from stats:** "i like the overrating of the East Michigan coach, it's realistic... make more stuff reason for hiring. Like breaking an all-time record of highest PPG, or an absurd amount of EPA % make it relative to level" (11:58). Then "agree, also add the same dynamic to HS coach to and NCAA OC/DC, not just jumping from HC to HC, even HS to QB coach." (11:59)
6. **Academics:** the Kendrick Lewis GPA case (12:02). Then "why i mentioned party school is that a RICE/UCLA won't take that risk unless they fully believe the player can outrgrow it" (12:04), "agree" (12:06).
7. **Draft value:** "a cornerback is rarely drafted top 5, let alone top 3, let alone first pick" (12:18), "agree" (12:21). Then "don't just check #1 check the entire first round, the logic needs to be bound to every draft pick but still be intertwined with team need" (16:23).
8. **Measurables and fuller pages:** "i want more player details being shown, combine stats" (12:18), "where is the fuller page we discussed ?" (12:22).
9. **Hidden-gem stat footprint:** "the something in the stats should really show up that make me go " oh damn"  so you can scout it." (12:35). Then "Agree, okay i've debugged enough for trial one." (12:39). Waits for the career stats record.

### After world trial 2 ([T11] 2026-10-13)
- **Refresh both pages each trial:** "why did you only give me a players page trial 2 ? and not the mock up you gave me the first time as well ?" (14:49).
- **Park trial 2's flags:** "no list them up for potential trial 3. I wanna get moving on the rest" (15:16). They went to `project-files/design/world-trial3-candidates.md`.
- **NIL per player (item 13):** "but he ranked it on the NIL rating of tthe school and not his individual offer ? that's a major let down" (15:54). Then "1. Position value is a huge aspect, use realistic data 2. Yes and add an dynamic where a lower tier school with a good NIL can reach in order to try to bring a new era to the school. Think Colorado Buffaloes or Texas Tech or Indinaa hoosiers... This is situational though not permant" (15:58), and "it should differ based family money... A delicate dynamic" (16:00).
- **Pick 1 QB share:** "I'm still noticing the #1 QB is below real life percentage... Even this year with Jeremiah Smith, which is a sure fire generational WR he's probably not going first due to teams needing a QB. Same goes for edge rusher. so do a doublep pass on this" (16:10).
- **No re-measuring after tuning:** "no need to re-messure after tuning. Note it as an worry/potential fix in the list so we can trial it after words" (16:38).

### Coach promotions and team growth ([T12] 2026-10-13)
- Raichel's ask ([T00] 16:30): "what was the reason for DB coach ? i want to make sure you're not just promoting on prestige in general but speciliaztion", and "i don't want the bar to rise, teams that rise should have reasoning so that players who play the game can pick a strategy".
- Fixes A, B and C: "agree on all three, at them to the list. Probably run the fix after section 3" ([T12] 16:55). Built as trial 3 item 15.

### World trial 3 fix list ([T15] 2026-10-14)
- **Build it right after the engine:** "no the agreement was to do the world trial 3 fix after the engine ? is there something blocking you from doing this ?" (06:46).
- **All college games on the engine, history included:** "but how can we trust the data output if the engine is not kept the same" (08:05), then "Since i'm just playing it myself i want the final game version to include the last 30 years so that the current players are as realistic as possible. Just for this specific test, run 15 years instead... As simillar to the final game as possible otherwise i'll find compounding bugs later on" (08:07). **Supersedes** Claude's proposal of the quick model for history (08:03-08:04).
- **Dynasty fix:** "B- but check linked positions too. A QB won't like having horrible receivers. A corner won't like playing with back D-line. The nuances are important and just B is too plain" (08:14). B was "room plus portal".
- **World Trial 3 in a fresh thread:** "start it in a cresh thread please" (08:33).

## 7. Section 3: the match engine and stats database

Spec `docs/design/match-engine.md`. Design in [T13], 2026-10-13.

- **HS stats belong here:** Raichel asked "in a different thread you mentioned we'll track hs stats in this section, is that coming ?" ([T00] 16:57). Yes.
- **Topic 1, how a play is decided:** "I agree wiht your proposal and both questions, it's so extremely important that we make it realistic, unless it breaks the game or the possibility of the game you'll always match ultra realism" (17:00).
- **Topic 2, movement:** vision tied to recognition: "Yes and it should partially be linked to play recognizatiion skills, someone with hight play recoconition or FILM-IQ could  potentially "see" more. But offensively and defensly. Still an element of luck/physics. If someone falls he shouldn't be able to then tackle... i just want to reward smart players over "dumb,lazy" ones" (17:07). Tackles step by step: "2. yes" (17:08).
- **Topic 3, calls and schemes:** "Yes but also link it to a coach stat- Strictness, certain coaches are just dicks that don't trust their players, make it dynamic... wr's can run to an open field to bail their QB out... DB's brekaing assignments, that's what partially seperates the good players from system players." and "2. Obviously and i expect you to research substantial information and data base" (17:12). Then "about topic 3 no need to be made hidden, if anything coaches build up a reputation for it." (17:18). **Supersedes** strictness as hidden.
- **Topic 4, momentum:** "it's defitenely an intangible but how do you presume it can be measured ?" (17:20), then "Okay sounds good 2. Oviously" (17:21).
- **Topic 5, levels in one engine:** two-way players "1. Yes". Raichel raised player creation: "are you building palyers with randomized/controlled stats and THEN assisgnming a position ?" (17:28), "do a swot analyse of that potential fix" (17:29), "yes definitely it'll definitely help with creating athletic specimens. A wide receiver who has high play recognization but bad hands could be a 4.2 40-yard safety" (17:31). Schemes: "yes but also link it to coach level and available players. I don't want a highschool to run an 3-4 okie if the edge sucks but they have great DT's." (17:32)
- **Build order:** athlete-first creation first, then the engine, then the dev checks.
- **Topic 6, injuries and subs:** "yes on both" (17:33).
- **Topic 7, special teams:** "yes" (17:36). Then: "i don't agree on a small part, it's what seperates the best kickers from a okay kicker. Anyone can kick a ball 50 yards. the mental is the rest. So make those intangibles way bigger for kickers/punters, also give them specilaiton stats, one kicker can be lethal within 30 yards but struggle with power and one could blast a ball from 55 but be inconsistent from 20-40" (17:37). **Supersedes** Claude's proposal that the mental side is a small factor for kickers.
- **Topic 8, stats:**
  - "expand your proposal on section 8, since i'm a stats fetiscist" (17:39); the full proposal is `project-files/design/section3-topic8-stats-proposal.md`.
  - "So this is more about the logging of stats, not how the GUI displays it right ?" (17:41); "please compress it a bit" (17:42).
  - "1. Yes, keep playerstats forever (i assume you delete the ones that won't go to NCAA or don't go pro...) 2. yes but don't make school data so distorted that scouts consitently show up to "lies"" (17:44).
  - "basically as much logging as possible" (17:44).
- **Topic 9, watching and calling:** "1. As an HC i can always chose to take over a play or i can allow the OC/DC to choose. When i don't choose to pick, the game should show me the play/visualazed and then i can accept or deny. THe quality of the playcal is depend on the quality of the coach and how well you researched plays and what counters what 2. No but i should be able to wathc back and visualisation if i chose to, so no live sim but afterwards" (17:50).
- **Topic 10, real-data checks:** "i understand the idea.... but are you treating it as an safe guard or as an in-game fix ?" (18:11); "okay becuase i'm very insistant of having outliers be present, a derrick henry type of situation where he scored 153 touchdowns in higschool should be a ble to happen" (18:12); "as long as it's in development, yes" (18:13).
- **Next step is the build:** "i assume next step is building section 3 into the engine ? or not" ([T00] 18:20).
- **The spec's two unconfirmed items: "yes to both"** ([T00] 18:22). (1) For high school players who never make college, keep season totals, awards and records, and trim only their game-by-game detail. (2) A player who keeps beating expectations in the stats gets higher hidden ceilings; this is how the breakout rule triggers.

## 8. The engine physics fixes (World Trial 3, [T17], 2026-10-14)

- **The question:** "Let's start with the first dynasties. I'm worried what causes the dynasty. It's too much but isn't the issue more the physics of the simulated games ?" (09:16). "3 years is fine for this specific test" (09:27).
- In the project chat: "World trial 3 is making me nervous about the engine, earlier we discussed how we wanted the outcome of plays to manifest right ? remember ?" ([T00] 10:55).
- **Trace first:** "trace tenessee first so we can fix borth" (10:57).
- **The coaching rule ([T00] 11:03):** "i can partially understand the coaching part, it still needs to have better affect but in the long scheme it should only heavily influence the outcome of a play when the user-player doesn't pick. Hopefully this will be a game where if you chose a play that objectively is wrong (running my RB against +2 defense) it punishes that and not solely if the HC. So the HC qualitity should be incombant on that."
- **The five fixes as a spec:** "yes" (12:14). They are QB play, line play, depth and rotation, the RB bug, and coaching by the rule above.
- **Don't build yet:** "don't build push spec to  to git as next needed fix," (12:20). The spec is `docs/design/engine-physics-fixes.md`.

## 9. Section 4: the calendar

Spec `docs/design/calendar.md`. Design in [T16], 2026-10-13/14. Topic order: "yes" (2026-10-13 21:17).

1. **The clock:** confirmed (one-day steps; one real clock; dates from real anchors; save starts the day after the Super Bowl; big days hour by hour).
2. **The NFL year (08:40):** "1. yes but i'm interested in building an creative way wherre we can see and montiors player work in the off-season. We'll come to that later though. I just wanted to mention it so you leave room for that". Then "yes" (08:40): year one uses the real 2026 schedule.
3. **The college year and the portal:**
   - "When does the official cutt-off date happen ? after January right ?" (08:44). "how sure are you of that ?i  believe i received  different info. Source check please" (08:45).
   - "No i trust your second research, what about transferportal ? i'm trying to find an dynamic edge to it where they choose based on real life events" (08:48). **Supersedes** Claude's first, partly wrong dates.
   - "yes definitely get whispers, it should be part of the game just like lockerroom vibe. Coaches should also have a recruiting skill that influences outcomes or can sway players" (08:50).
   - "1. Yes, 2. Yes" (08:51): one January choice per player; bowl opt-outs.
4. **The high school year (08:56):**
   - "1. yes, make spring ball a place where if a (RS) freshman or sophomore (at max) has all the right combinations he can get like an instant ability boost... "GIve players a notice ->" if player so and so keeps mainainting x and y. He'll likely make huge steps"".
   - "2. but be careful with the pulling since we already had a lot of trouble calibrating dynasties in NCAA," (about IMG-type independents).
   - Corrections: "redshirt freshman or true freshman ofcourse." (09:03), "botj" (09:03), "use common sense, redshirt, true freshman AND sophomore" (09:04). The rule: true freshmen, redshirt freshmen and sophomores. **Supersedes** Claude's two wrong restatements (redshirt freshmen and sophomores only; true and redshirt freshmen only).
5. **Recruiting (11:55):** "yes but add aspects, like if a player is already commited and from a local school. I'll be able to do more then in the offical week days. visit HS practice etc". Then "you're instinction is right but i want to build the dynamics into the game for realism and potentially a feature where i become an NCAA coach." (11:57)
6. **The in-season week:** "yes yes" (11:58).
7. **Training slots:** "yes yes" (11:59).
8. **Pacing:** "you're wording is confusing" (12:03), then "yes and no" (12:03): regular-season climaxes only with real stakes; no holding events back. **Supersedes** the old draft's climax cap of 2 and its 5-day news hold.
9. **How long things take:** "yes and yes" (12:05).
10. **Time controls and delegation:** "yes yes" (12:07).
11. **Rule changes:** "1. no because it may cause engine breaking aspects that i can't fix in game" (12:08). "yes but make fixed possibilities that we agree upon before" (12:09). The fixed list of 12 off-field changes: "sure" (12:14).
- **Merge the spec:** "merg" ([T19] 12:21).
- **World trial 6 (2026-10-16, thread "Section 4 calendar build"):** list in `docs/trials/world-trial6-proposals.md`.
  - Part A, 17 fixes: "yes for all, continue with the situation" (11:33). Built and merged (PR #33); the next trial measures them.
  - Part B, 38 items, and 9 findings from building part A: re-checked under the two rules of 2026-10-16 (real life is the default; never ask what is already decided). 45 are settled by an earlier decision or by real life and go to the build list; the proposals file names what settles each.
  - Spring steps per player (part B 43): "2" (15:04). A player makes at most two spring steps.
  - Spring step size (part B 44): "unless i encounter unusual steps in the future, keep it as is" (15:04). Steps stay sized from the gap to the hidden ceiling.
  - Part D, 44 Debug Lab findings that had no item (2026-10-16, thread on trial 6 leftovers): 41 settled by real life or an earlier decision, listed in the proposals file. Cain's answers (23:21), and "add those to the plan as well" (23:21):
    - Spin-up before history: "agreed": 12 years instead of 6.
    - Story hooks alone lifting another team's result into the inbox: "No.". They only colour the text.
    - Continue: "Yes, anything that'd be of importance to me". It stops on Big moments that matter to the manager and on Huge moments anywhere.

## 10. Plays and tactics database

Spec `docs/design/plays-and-tactics.md`. Design in [T18], 2026-10-14.

- **Start it now:** "i assume later in the process you'll need an extremely extensive database for plays and tactics, is that right ?" ([T00] 11:08). "let's do that in the mean time or will that distort the progress ?" (11:08).
- **Topic 1, what a play is made of:** "anyway to make it more realistic ?" (11:10). Then "I do but i'm wondering why you didn't propose this initially ?" (11:12). All five additions confirmed: size from real playbooks, rule-based reactive jobs, real techniques and gap fits, play-calling languages, plays and rules per level.
- **Topic 2, counters:** "any ways to make it more realitisct >" (11:18), then "yes but i'm once again not happy that i had to give you an extra prompt before you considered those changes" (11:25). Geometry and battles decide, never a counter table.
- **Topic 3, pre-snap:** "yes" (11:25). **Topic 4, playbooks and learning:** "yes" (11:27).
- **Topic 5, the game plan (11:30):** "Yes, and it's important to me that the weights of this are rewarding good plans. Like earlier you had the issue with the HC, that it didn't have a lot off effect on the outcome. Twhen buulding this topic it's imperal that it effects get rewarded without being broken so that it incentivises learning objective knowledge of the game". A rule for the whole design.
- **Topic 6, who calls:** "Agree" (11:47). **Topics 7, 8 and 9:** "yes" (11:49, 11:49, 11:50).

## 11. Player faces (section 10, thread "Regen faces", 2026-10-16)

Spec `docs/design/faces.md`. Cain asked how AFM will make faces for fictional players (20:39). Answers at 22:04:

- **Style: GAN photo faces with a stored recipe.** "GAN-> make sure it's somehow ethnetically accurate with the names". A face's dominant heritage matches the ethnicity his name comes from.
- **New headshot every 4 years on media day:** "Once per 4 years on media day". (Asked: also on a team change; proposed, not confirmed.)
- **Mixed ancestry for faces, names keep the main group:** "yes".
- **Face recipe added at player creation on its own random stream (identical results per seed), pictures in section 10:** "yes".
- **Silhouette with initials on plain screens before section 10:** "yes".
- **Looks in the sim:** "elaborate please". Proposal 6a-6c open (appeal measured from the face; small input to social following, NIL and endorsements; small QB pay premium; never ratings or the draft).
- **Proof of concept:** "yes immediately".
- Cain's computers: a MacBook M1 and an Intel Mac (22:00). The face model must run on both.
- **Proof sample size:** "current amount is enough, just need to see a baseline" (22:43): the random pool stopped at 900 faces. Results in `docs/design/faces.md`, "Proof".
- **3D baseline for now (2026-10-19 14:12, thread "3D face model"):** "still too far from realistic but for now i'm to tired of fixing this that i'm accepting this": the ten v7 3D heads in the approved light. Face work paused.
- **Your own photos (2026-10-19, same thread):** an upload button on the player page. Any player ("Any"); media day keeps your photo ("Keep yours" on the card); a "Copy AI prompt" button ("yes but include random aspects, like bleached dreads, scar above temple, fat."); a folder import later ("agreed"). Spec `docs/design/faces.md`, "Your own photos".
- **Appearance (2026-10-19 17:00):** "yes" to a per-player list (hair and dye, facial hair, scars and a broken nose, neck and forearm tattoos, earrings, a gap in the teeth, freckles, build from weight, frame and position, changes over a career, rates from real roster headshots). Spec `docs/design/faces.md`, "Appearance".

## 12. Your career: coach at high school, college and the NFL (2026-10-18)

Cain asked in the project chat (20:55): "is it to late to pivot to an game where i can play as a CFB and HS coach ?" The coordinator answered that it is not too late (the world already simulates every level, and none of the player's own career screens exist yet) and asked on a decision card whether the coaching modes replace the NFL career or come alongside it. Cain tapped **"Alongside"** (20:56).

- **One career at every level.** A career can start at a high school, a college or an NFL team, and climb (or fall) between them the way real coaches do. The NFL mode stays as it was agreed (Q1: GM and head coach in one).
- **The college coaching mode moves out of section 11 ("Later")** into the main build. High school coaching is new.
- What it builds on, so none of it is asked again: Q2 (fired, hired elsewhere, 50+ years), Q3 (any team), Q8 (your background sets your starting reputation), Q20 (your ratings grow), Q41 (a save starts mid-February), and the coach ladder of section 2 (high school, position coach, coordinator, head coach, with buzz from titles and records). Your own moves between levels follow the same real market the AI coaches use.
- **The first playable opens all three levels at once** (21:07). Claude asked whether to open NFL and college first and add high school once its games run on the engine; Cain asked how much longer all three would take (about one more build step and two short design rounds, Claude's reading from past builds), then: "okay then we'll do all at once, update the existing roadmap".
- What it touches: sections 5 to 10 of `docs/roadmap.md` (each says how), and the gaps listed there under "What a coach career at high school and college still needs".

---

## 13. Section 6: people (thread "make new thread for designing section 6", 2026-10-18 and 19)

The design is in `docs/design/people.md`, all 15 topics.

- **The topic list** (2026-10-18 22:17): Cain asked to "redo the topic list with your new find logical thinking which should've been happening from the start", so every topic was checked against the code and the docs first (Built, Decided, New; audit in the project folder at `afm/section6/existing.md`).
- **Real life goes straight into the spec** (2026-10-19): "are you just asking me stuff to show me you did a good job ? because you know i want ultra realism and these all just feel like stuff you should know". Only choices real life can't settle are asked; unpublished numbers are marked "proposed, not confirmed".
- **Talks are picked moves and tones (A), with a huge line bank** (2026-10-19): "A, but make sure conversations-messages has a uge database so it doesn't get stale, which is one fo my hatrets of FM, been seing the same shit for 5 years". The bank covers all text: talks, media, news and fans (topic 5).
- **Your health never ends your career for you** (2026-10-19): "nah, imaging spending months on a save and it gets ripped from you". Health can force a leave, and your doctor and family push you to step down, but only you end the career (topic 13).
- **Your background gives a pool of points for your starting ratings, like FM** (2026-10-19): "A" (topic 15, settling how Q8's "changeable starting stats" works).

## 14. Section 7: scouting, recruiting and the draft (thread "start new thread to design section 7", 2026-10-19)

The design is in `docs/design/scouting.md`, 18 topics in five parts (how anyone judges a player; the NFL draft; college recruiting; the high school seat; following players). Audit in the project folder at `afm/section7/existing.md`. Cain asked for the thread on 2026-10-19 20:05: "start new thread to design section 7".

- **Built on earlier decisions, not re-asked:** Q18 and Q46 (ranges that sharpen, hints, never an exact ceiling), Q31 (director, area scouts and cross-checkers; boards only from your own reports; AI boards the same way; pro scouting the same), Q32 (insane character detail), Q33 (live draft with trades), Q34 (the undrafted rush), Q28 and Q29 (budgets, rated staff), calendar topics 5, 9 and 10, section 6's traits, trouble, media and line bank, and the career at every level (section 12).
- **Real life went straight in,** per section 13's rule. No open choices: unpublished numbers are marked "proposed, not confirmed" for the next trial.
- **Parked trial 7 items** (round 1 positions, the 5-star draft rate, trade volume) are measured after section 7 is built, not tuned in the design.

## 15. Section 8: the first playable (thread "let's get started planning section 8", 2026-10-20)

The design is in `docs/design/first-playable.md`.

- **A world library** (choice 1, 08:51: "A"): the game keeps ready-built worlds saved at February 2026; a career loads one, and new worlds build in the background or overnight. Asked whether every world would then have the same results ("it sounds to me like you're expecting every world to have the same individual game results ?"), the answer: no, each seed is a different world, and each career gets fresh randomness from its first day.
- **Section 8 builds everything your seat touches in a first season** (choice 4, 08:51: "Yes"), including build 9's later-build parts listed in topic 11.
- **High school history on the engine for the last 12 years** (choice 2, 09:00: "12 (for neow)"), after asking "7 HOURS ?" about all 36 (a one-time build per library world). Cain asked whether coaching ratings still develop in the earlier years: yes, only high school box scores and stat lines are missing there.
- **The app on Tauri** (choice 3, 09:00: "If that's truly the best option and won't lag due to rust engine"), after asking what Football Manager runs on (Sports Interactive's own C++; FM26's front end on Unity).
- Cain asked for a fresh thread to run a world with high school on the engine for 12 years once the trial 9 fixes thread is done.

## 16. Section 6b: training (thread "Section 6b design: training", 2026-10-20)

The design is in `docs/design/training.md`. Cain said "okay let's go" (09:04, in the section 8 thread) to designing 6b next. Written the section 6-8 way: real life is the default, built on Q42, calendar topics 2, 6 and 7, plays and tactics topics 4, 5 and 8, the tendencies' "work on a habit" and practice contact, people topics 1-3, 6, 8, 10 and 15, scouting topic 1 and section 8 topic 6. Cain agreed to all three choices of topic 15 (10:31: "agree to all"): growth lands every block and every week of the season for every player; a plan moves a young player's year by at most about 15% either way, and a main focus grows up to 1.5 times its share; practice snaps of your team and every college and NFL team run on the match engine, other high schools on a fitted model. Design done. Calendar parked item 1 (watching offseason work) is designed in topic 9. A fact to correct in the build: college camp is up to 25 practices in 29 days (2021 model), not 29 practices.

## 17. Section 10: screens and the 2D view (thread "Design the UI", 2026-10-20)

The design is in `docs/design/screens.md`, with a mock-up canvas of the key screens. Cain asked (10:41): "wanna design the UI while we wait for trial 9 fixes are complete ?". Written on top of section 8 (Tauri, the screen list) without re-asking it. Real life is read as how football staffs see their information (depth boards, call sheets, the All-22, Next Gen Stats, the war room) plus FM's conventions. Found in the audit: the scouting doc wrote attribute ranges on a 1-20 scale; attributes are 1-99 (2026-10-10), so ranges are on 1-99, corrected there. Five taste choices went to Cain (navigation, default theme, team colours, dots in the 2D view, section 8 building on this frame).
- **The look is Cain's own Showtime design system** (11:08, round 1 "i feel severly underwhelmed", with the system attached): "a streaming TV app: a dark room, the subject's own colors as light, frosted glass, huge outlined numbers and one big moment at a time". It lives in `ui/showtime/`. It settles choice 2 (dark main, light opt-in) and choice 3 (the subject's colours light the screen). Round 2 of the mock redraws eight screens on it.
- **Your own notes on players** (Cain, 12:55, a comment on the mock's player page: "Need a notes button so i can manually write notes"): a Notes button on every player's page opens a side panel where you write plain-text notes, saved with the game's date, private to you and kept for the whole save. Built into the mock's player page. Claude's extensions in `screens.md` topic 5 (notes on coaches, teams and games, a note mark in tables, search and a filter) are proposed, not confirmed.
- **Four more comments on the mock's player page** (Cain, 12:56-13:00):
  - Range bars: "the lower, the whiter it is, the higher the redder it is". Claude's reading (proposed, not confirmed): one fixed rating red on every page, not the team's colour.
  - "make a dropdown menu so that the other stats show to": a group panel with a dropdown for every other attribute group.
  - The reader line becomes "Opinion: Andre Lyle, WR Coach". Cain wrote "Andrew"; the mock keeps Andre, his name on the other screens.
  - "add a Dynamic Links button, i'll explain it's intentions later": the button is in the mock as a placeholder, and its purpose waits for Cain. Asked again at 19:04, he said "keep it aplaceholder now".
- **Three comments on the mock's Home** (Cain, 13:04-13:05). They are written into `screens.md` topic 8, and the parts marked there are Claude's proposals, not confirmed.
  - The hero becomes a revolving slide of recent things: this week, a short opponent report, the last game, a player of the week, recruiting.
  - The inbox box becomes tracked player results, the "my players" list with each player's latest game.
  - The storyline posters keep their structure but get immersive drawn scenes in place of the big numbers.
- **Two comments on the mock's roster** (Cain, 13:09-13:11): "This page feels like it's lacking so much information for a game. Spacing between columns feels off, and it's unclear what column fits in where, i'm seeing filter system so i can quickly check all freshhman or seniors." and "make it look like it belongs in a warm room, not a cheap mobile game". Written into `screens.md` topics 2, 3 and 7: a group row over the headers saying what each block is and whose opinion, class and unit quick filters, six views, a warm film-room look. The look's details and the six views are Claude's reading, proposed, not confirmed.
- **A pass-over with depth, especially scouting** (Cain, 13:32: "do a pass-over, i want ultra depth in certain aspects, especially scouting"). Every screen of the mock got deeper (Game Center with eight tabs from one play log, the 2D replay's read step by step, signing day hour by hour, the talk's move previews and promises), and three scouting screens were added: a recruit's full scouting file, the scouting department, and the NFL seat's draft board. The design behind them is section 7's (`scouting.md`); how they lay it out is in `screens.md` topics 7, 8, 9, 10 and 12, with Claude's picks marked proposed, not confirmed. The real 2026 NCAA rules the screens use were checked on the web: 33 fall evaluation days for a whole FBS staff, only the head coach and 10 assistants off campus, the July 2026 plan for 17 recruiters and 50 days still pending.
- **Choices 1, 4 and 5** (19:07, "agree on all", answering the three picks as listed in the thread at 19:05): a left sidebar in Showtime's frosted chrome, not Showtime's top bar with tabs; numbered dots in the 2D view, not top-down figures; and section 8 builds its screens on Showtime from day one. All five of round 1's choices are now decided.

## 18. Section 9: game day control (thread "Section 9 design: game day control", 2026-10-21)

The design is in `docs/design/game-day.md`: 12 topics, written as the real-life design on top of match engine topic 9 (9.1 live calling, 9.2 replays), plays and tactics topics 3 to 7, Q33-Q40, tendencies, people topics 5, 10 and 15, scouting (advance scouting was left to section 9), training topic 2 and screens topic 12. Topics without an open question were posted for Cain to flag; he raised nothing on them.
- **Other teams' games show only what film shows** (question 1, 19:33: "Yes and since this is still a a game despite the ultra-realism the tape should provide some hints/tips despite scouting ranking."): the dots, the results and your staff's tags with their mistakes; true calls and reasons only on your own games and in debug tools. The tape gives its own hints and tips whatever the staff's (or your own) rating. Claude then asked how many hints per tape (question 2) and which first (question 3); Cain, 20:01: "i already answered those and you mentioned agreeing". So the 19:33 answer covers both: some hints, the strongest on the tape, the same whatever the staff (three per tape to start is proposed, not confirmed).
- **Cain, 19:44: "why aren't you contuining if you hve no questions"**: topics with no open question go straight on to the next, in the same reply.
- **Which snaps stop for you is a choice** (question 4, 19:55: "agreed in general, but also allow a mode where this is not the case so that players feel incentivised to try to clall plays and learn. It should be a choose"): your situations (3rd down, 4th down, red zone, goal line, two-minute, plus a take-over key) or every snap. This answers the game view thread's item 4.
- **The time for your call is a choice** (question 5, 19:55: "Also a choice, if i want realism mode i get 25 secs, if i want learning i should be able to pause as long as i want").
- **Your own ratings call the snaps that don't stop for you on a side you call** (question 6, 19:55: "my ratings"), as AFM 0.2.23 built.

---

## 17b. Section 10 follow-up (thread "Section 10: UI and screens", 2026-10-21)

- **Claude's picks in `screens.md` confirmed** (Cain, 20:18, "yes"): every item marked "proposed, not confirmed" there is now confirmed (one rating red, notes beyond players, six squad views, stale after 1 September, made-up service names, tier names, the talk screen's tabs, the success rule, the speed targets and the rest).
- **Linking** (Cain, 20:18): "What seperates a game from a excel sheet into a a game is intuitiveness, it should be extremely calming and soothing navigating through the UI. Calming doesn't mean barebones... i want intuitive linking, i should be able to somehow go from depth chart to a progress screen back to the chart. I want you to make sure that every page has relevant hyperlinks, without becoming chaotic." Written up as `screens.md` topic 17 (rules and a link map per screen) and a Development tab on the player page (training topic 13's content).
- **Full screens** (Cain, 20:20): "i still want the screens filled, it just has to be intuitive, aeshetical and luxury. Don't take this as an excuse to add less feature or data into screens." Topic 17's rule 0.

## 19. Dynamic Links (thread "Section 10: UI and screens", 2026-10-21)

The design is in `docs/design/dynamic-links.md`. Design only; Cain: "dynamic links is an new feature i want to implement later" (20:26).
- **What it is** (20:26): "I want to make Geneticall traits important in this game, it's what could give a 2* a serious scholarship to a SEC Team because they see a physical freak." (20:32): "I just want to add a realistic dynamic to the gamne where people who are genetically gifted do get an edge."
- **No limits** (20:36, "you're not thinking of placing limits right ?"): links cap nothing; the hidden ceilings that move every year stay as they are.
- **Many small links that stack** (20:40): "instead having one genetic freak trait, i want to have multiple smaller ones, which could be stacked up on each other... size, reach, jumping could get like a Highpointer trait".
- **Agreed on all** (20:47): how a link works (2-4 body traits against the position's combine numbers, the weakest part sets its strength, smooth from about the top 30% to full near the top 5%, an edge only in its own situations, links stack, they change over a career, staffs name and value them, opponents plan for them); the 12 links (Highpointer, Burner, Sudden, Low center of gravity, Battering ram, Length, Big man who moves, Anchor, Get-off, Bend, Lungs, Pocket frame); 13 a full link is worth about 5 rating points in its situations; 14 body traits only, skills decide how well he uses the gift; 15 two links in the same situation: the stronger in full, the other at half. Built later, after the physics gaps the doc lists (then moved into the final build, 2026-10-21 20:57: "i want all features applied as we designed").

## 20. The 2026-11-07/08 night's picks (confirmed 2026-11-08)

Cain was asleep that night, so the threads made their own picks and marked them "proposed, not confirmed" (the full list, section by section, is `afm/overnight-choices.md` in the project folder). On 2026-11-08 14:21 UTC the coordinator listed 24 of them; Cain answered at 14:25: "agree on all propasals".
- **Confirmed:** Claude's own picks in the film overhaul (PR #265; `docs/game.md`, "The film overhaul"), growth from game reps and results (PR #259; `docs/game.md`, "Growth from game reps and results"), Lane A's Jan 1 takeover start, the line bank run's tooling and the run itself (PRs #260 and #268), the spring and summer roster moves (lane B, PR #270) and the minor bugs batch before the rebuild.
- **Not covered:** item 16 of growth from results (practice snaps counted as results) stays off until Cain says otherwise.

## 21. Promises he judges for himself (thread "Design conditional promises in talks", 2026-11-13)

Cain, 2026-11-13 10:09 UTC: players never see the depth chart; a promise can carry follow-up conditions ("ahead of X as long as you get 3 tackles a game"); whether he believes it is dynamic, not one trust rating. Live talks pick 7 is rejected. At 16:29 UTC he agreed to all 15 questions of the design (`docs/design/promises.md`, section 15). Its sizes (section 14) were confirmed 2026-11-14 ("agree on all").
- **Built:** lane P1 (sections 2-9, 11, 12), 2026-11-14, overnight under the coordinator's proxy for Cain (`docs/reference/how-it-works/people.md`, "Promises he judges for himself"). Its 16 picks (week-4 start judging, fallback rates, 1.1x fair bar with 0.85x/1.7x offers, deliver to top of chart, real reason at half cost, help-find-place 1.5x, midseason deadline 1.5x, named teammate 1.15x, names carry to a new job, names fade weekly, NFL check on game totals, 16-day claim, lie cost scales with belief, follow-up sizes, 14 held chart lines, 3-week mood drop) were confirmed by Cain 2026-11-14 ("agree on all").
- **Lane P2 built 2026-11-14:** AI staffs make and break promises (section 10; `world/folk/ai_promise.rs`, on the rebuild gate). Its sizes and picks are Claude's, proposed, not confirmed. The 49 new line parts go in the talk facts L12 run.

## 22. Live talks rebuilt: everyone you talk to is a real person (thread "Rework live talks so the AI plays the player", 2026-11-14)

Cain, 2026-11-14 20:22 UTC: the AI should play the person, never steer him to options already on screen, never be tied to the line bank. 20:24: "I want a architectural overhaul". 22:32: "You're proposal doesn't feel exhaustive enough", so version 3 covers every person, every talk of the year, football talk from the play log (his idea), every term, request and measure, and the rules around talking. Spec: `docs/design/live-talks-persona.md` (version 3).
- **Agreed 22:02 UTC:** a typed line is never mapped onto a chip (rule LT1 dropped); two calls a line (the ear reads, the game decides, the voice answers as him).
- **Agreed 22:12 UTC:** asking gets real information from what he knows, gated by his trust and honesty ("This has always been my fucking intent with this live feature"); deals you build from real game actions, which he weighs and counters ("good"); asking people to do things that become real actions ("good"); and all of it in every facet: "recruiting, player relationship, negotiating. Everything".
- **His ideas (20:19 UTC):** custom football promises judged on the play log, and football knowledge in talks.
- **Agreed 23:08 UTC (promises thread):** the 9 football promise items, as "a baseline for every position with their own promises, don't treat it like a kicker or edge fix". The spec's section 8.4 reads that for every position (proposed, not confirmed), and the promises thread builds from it.
- **Go-ahead 23:27 UTC:** "18 hours it is": build lanes N0-N8 on the 18-hour plan (the shared types first, then N1, N3 and N4 side by side). The 14 questions are still unanswered, so the lanes follow Claude's picks in section 17 (proposed, not confirmed) until Cain answers.
- **N0 mock-ups (23:34 UTC):** the first board, in plain Press Box panels, was "chaotic and no eye candy. Feels like letters thrown on a page". All six boards were redone in the look agreed for section 10 talks (the team's light behind glass, drawn heads, charts from the play log): https://claude.ai/artifact/9EPFSfZ8ysBHkZBwzEjAgj, sources in the project folder at `afm/live-talks/v3-mockups/`.
- **N0 agreed (2026-11-15, 03:17 UTC):** "mock ups are agreed". The six boards are the look for N6, the screens lane. The 14 questions in section 17 are not answered by this; the lanes still follow Claude's picks there (proposed, not confirmed).
- **Agreed (2026-11-15, 03:22 UTC):** "yes to all, hurry up and build": all 14 questions in the spec's section 17 at Claude's picks. Your words land on his real things, sized by the game inside today's caps. "Heard as" names only what you already know about him. The game builds his asks and counters. Anything real waits for your confirm, and a promise counts when said. The voice's colour is kept in its own notebook. Pick lists without a key, an Ideas list with one. Press conferences come in; social media and fans stay out. 14 of the 15 items turned down on 11-07 come back (the typed notes graded by look-backs stay out). AI coaches, GMs and agents use the same logic without the API (lane N8). Urgent people stop Continue. Haiku 5.5 for both calls. The build runs in lanes N0 to N8.
- **Agreed (2026-11-15, 15:21 UTC, N7 finding 2):** a question he dodges, or one you already asked, gets nowhere, so his patience wears down. Tied to your Relationships (Cain 15:16: "perhaps we could link it to one of my coach skills"): repeats wear half as fast at the top, twice as fast at the bottom, no change in the middle. 15:21: "Sounds good for now, we'll review the numbers later": the 0.5, 2 and the middle at 10.5 are proposed, not confirmed. Built in `talk/feel.rs` (`Progress`, `repeat_wear`).
- **Agreed (2026-11-15, 15:21 UTC, N7 finding 1):** "i'd really like the players to rate my promise ... 'You're my guy, you're going to break records for us.' Should be weighed way if said once. Then 3 or 4 'You're a good addition to our room.'" A stake on a man, said straight, counts as a commitment weighed by his belief in you (his trust, the promises you kept or broke with him, where he sees himself); generic praise counts a little and stops adding up after 3 or 4 lines; a stake said again right away doesn't double. 15:23: "add it to a 'Review this later' list". Built 2026-11-15; sizes proposed, not confirmed (`docs/reference/how-it-works/live-talks.md`, "One strong line against generic praise").
- **Open:** none. Sizes the lanes set stay proposed, not confirmed, as each lane marks them.

## 23. The progression update: projects, the body limit and the knack (thread "Design the progression update", 2026-11-14)

Cain, 15:22 UTC: "Making it worth taking risks". Spec: `docs/design/progression.md`, 17 items, all Cain's yes the same day (17:41 to 22:26 UTC).
- **Agreed:** physical ceilings move on their own leashes with a hidden body knack (strength about +7 typical, +14 big responder; speed 1 at most, pounds cost speed at the combine's rate); vague clues only; technique room from his tools' rank plus 4 plus the tools-ahead gap; technique knack 1 in 5 / half / 1 in 3, one per kind of skill; each limit reads makeup too (toughness for tackling, hands for contested catch); body and skill projects can stack for extra wear; projects per room QB 1, RB 1, WR 2, TE 2, OL 2, DL 2, LB 1, CB 2, S 1; a quarter of the room a year with the knack; the click; no age rule through the senior or redshirt senior year; the focus's cost; AI staffs run projects by style (no sandbox switch, 21:47: "i just want a teeny tiny edge"); high school projects; your edge (AI reads clues less sharply, keeps dead ends a year longer); pro projects by pro season; converts keep their limits.
- **Settled in section 24:** the trims and everyday growth.

## 24. The split ceiling in all growth (thread "Design split ceilings for all progression", 2026-11-14/15)

Cain, 2026-11-14 18:27 UTC: "i was hoping to have it be for everything". Spec: `docs/design/progression-everyday.md`, 12 items, Cain's "yes to all" on 2026-11-15 00:02 UTC, after the per-position test he asked for (21:37).
- **Agreed:** everyday coaching closes room every year (a third of a project year, times knack, coach and snaps; no age rule in school); the limit lifts with natural rises (holding them back cut 80+ cover men 49 to 14); neglect lowers the everyday ceiling, never the limit; a falling limit never takes ratings away; a breakout closes room at the click's size; the normal weight room inside the leashes by the body knack; bug 385 fixed in the same build; gifts and the mental reads have no limit; limits for leg drive, pursuit, blitzing and throw on the move; makeup in the limit grows with him; one trim per skill family (2 to 5 points), sized again on a world; the build checks that a hit project moves draft stock, else scouts lean more on a position's key skills.
- **Proposed, not confirmed:** everyday closing in the pros on the pro-season curve.

## 25. How you talk: your coaching voice (thread "Design coach talk styles and reactions", 2026-11-16/17)

Cain, 2026-11-16 23:41 UTC: "I'm naturaly a very intense guy, cursing and intense... i want to fucking destroy the SEC conference." Spec: `docs/design/coach-voice.md`, Cain's "yes to all" on 2026-11-17 00:44 UTC.
- **Agreed:** the ear reads five dials on every line (heat, language, aim at the job or the man, care, tell or ask); each person keeps what he has seen of you and what he heard; eight prototype words; aim matters most and the relationship buffers it; players, staff, trainers and doctors, bosses, boosters, press and recruits each react by their makeup, role and level; firing for cause only after a pattern of abuse, complaints and a review; no new on-field bonus, only built channels; wear on typed lines; your starting reputation picked in your profile; AI coaches on the same rules (measured on one small world); one Opus build lane after the relationship layer thread merges.
- **Proposed, not confirmed:** every size (fades, weights, the rival's fire lift).

## 26. Coach fire on the field (thread "Let coach fire carry onto the field", 2026-11-17)

Cain, 2026-11-17 01:01 UTC: "if i'm a fired up coach, playing with a fired up safety, it should cause a pivotal play. Like a strong safety taking the head of a tight end i.e Brian Branch"; 01:02 UTC: "it could have a negative effect on a pocket passer, who'd be better of with an patient gentle coach". Spec: `docs/design/coach-fire.md`, Cain's "yes" on 01:11 UTC.
- **Agreed:** each player's own best pitch of fire (position plus makeup); fire works by the kind of work (power and effort up, fine and thinking work down past his pitch) in place of the flat lift on every rating; caps of 3 points of power, 3 tendency points and 3 points of fine work; fire raises the BigHit, Strip, Downhill, Contact, SnapTiming and JumpRoutes leans; targeting and ejections added; a research-sized spark from big hits, forced fumbles and 4th down stops, shown on screen; one engine lane after the coach-voice lane and the world rebuild. Amends section 25's "no new on-field bonus": still no flat bonus, the built fire channel now reaches the field through the battles.
- **Proposed, not confirmed:** every other size (sweet-spot shifts, the big-hit threshold, the spark's share and fade, targeting chances).

## 27. Capital: the facilities layer (thread "Design Capital, the facilities layer", 2026-11-16/17)

Cain, 2026-11-16 23:50 UTC: "Perfoming well, like coaching a top 10 pick, should get more NIL, not just for the team but to build a funding pool that buys a entirely new lockerroom." Two smaller versions "feel lackluster"; the size "just below" Ground (00:35 UTC). Spec: `docs/design/capital.md`; scope yes 00:37 UTC, eight rounds each "yes" 00:43 to 01:28 UTC (CP1-CP40; round log in the project folder at `afm/capital/list.md`).
- **Agreed:** donors (week slots, wealth as a range, grudges through circles, pledges tied to you, ex-pros at their second contract); the money (a top-10 pick lifts the fever like a conference title, the fever stacks and fades over about two years, the NIL-or-buildings split donor by donor, hidden strings, borrowing against the staff pool); the drive (its name, all year and light in season, a development office autopilot, a bold public goal, going public early); rooms (13 with their tools, renovations, sharing out today's facilities effect, the visit tour, a stylized campus map); setbacks (a level lost about every 10 years, read against the conference, overrun choices, name removal, temporary space); the race (the AI on your odds, two-school donors, rival rooms on why-lines, rumors, the July pecking order); high school bond night, booster builds and shared stadiums; NFL asks by room and leverage; six screens, full-screen moments, the Press Box look, mock-ups first.
- **Proposed, not confirmed:** every size (gifts by moment, fade, level ages, room shares of the facilities effect, donor counts by level).

## 28. Coach and player bonds (thread "Design coach and player bonds", 2026-11-17)

Cain, 2026-11-17 19:58 UTC: "I want the players to have a more real life connection to the coach, i want the oppurtunity to build up to a father figure, everything should count, age difference, matching personalities." Spec: `docs/design/coach-bonds.md` (PR #537), Cain's "yes to all" at 20:13 UTC.
- **Agreed:** the bond design as written (closeness beside the built trust, a bond with every coach who works with him, the stages in words, growth from time, fit, what they share, need and hard moments, what it does through built channels, favoritism, betrayal and leaving costs), and its seven questions: 1 the age gap sets the kind (big brother under 12 years, father figure 12 to 40, grandfather past 40); 2 need up to 1.5 times as fast, a close father at home tops out at "Like family"; 3 no flat bonus on the field (instructions, talks and pregame fire only); 4 at most +3 coachability points with that coach; 5 a room that loved its old coach starts up to 0.15 colder with the new one, fading over a season; 6 AI coaches on the same rules (measured on a small world); 7 shared heritage as one small part of what they share.
- **Proposed, not confirmed:** every other size (the weekly growth rule, contact shares, fit range, moment sizes, the read multipliers, the favoritism costs, fading) and the build order (two world lanes after the world rebuild).
- **Agreed, 2026-12-09** (the coordinator's list of new lanes, item 2: "Drop "Just met" bonds when a player and coach part. It halves the bonds store left, and results change slightly. My pick: yes, with a world measure."; Cain: "do it"): a bond still at Just met is let go once the pair parts, with its moments; if they work together again they start fresh. **Proposed, not confirmed:** when (each July 1, once the year's partings have been read: the carousel, the portal windows, a coach's followers, the draft and free agency) and what parting means (the coach no longer works for his program, club or high school; a coach moved to another room on the same staff is still with him). Built the same day (thread "Drop bonds when people part"; how it works in `docs/reference/how-it-works/people.md`, "Coach and player bonds").

## 29. Engine gaps beyond scheme fit (thread "Find engine gaps beyond scheme fit", 2026-11-17)

Cain, 2026-11-17 19:49 UTC: "what other engine parts might need to get improved other then the update we already have running?" Report: the project folder's `afm/engine-gaps/report.md` (30 items, measured with `match_check` against nflverse 2021-25 and the repo's college targets). Spec: `docs/design/engine-gaps.md`. Cain answered "agreed" at 22:09 UTC to: "Should all 30 go on the engine fix list as lanes EG1-EG7? Say 'yes to all', or the numbers to leave out. My pick: yes to all, with EG1-EG5 beside the scheme-fit chain and EG6 and EG7 after their SF lanes."
- **Agreed:** all 30 items with their real targets, and the lanes: EG1 injuries (items 1-3), EG2 ball security (4-7), EG3 the kicking game (11-14), EG4 the end of halves and game management (15-22, item 18 with S6.2) and EG5 each level's rule book and the flags (23-28) beside the scheme-fit chain; EG6 the red zone (8) after SF7; EG7 the quarterback off script (9) after SF4 and SF8; item 10 in SF10; items 29 and 30 as small fixes.
- **Decided under Cain's proxy, 2026-11-18** (Cain asleep: "you have full proxy and are expected to push forward, when given a chose make the most realistic choice"; for his morning look): EG1-EG5 and the small fixes start at once, with the hand-offs between lanes named in the spec (items 12 and 16 build on EG2's loose ball; items 20 and 22 read EG5's rules); bug 403 joins EG3 (return fouls enforced, sized to real kicks by kind); EG4 tunes the rest of S6.2 (the wide run's path toward the sideline and the short outs) with item 18; bug 407 joins EG4; illegal blocks in the back (about ten times real on scrimmage plays, found in the last review) join EG5, which also moves `match_check`'s penalty column to the real kinds; the shared measure is `AFM_GAPS=1 match_check`, and a lane adds a count it lacks first; lanes take the most realistic option at night and list it in their final reply.
- **Items 29 and 30 built under Cain's proxy, 2026-11-18** (thread "Fix DL rotation and weather size"; `docs/match-engine.md`, "The inside line's rotation and the weather's size"): the inside line rotates by the staff's plan in waves, not by fatigue (fatigue tuning could not move it, bug 368); the target is real's per-game ranks, read on 4-3 teams too since a 3-4 end is listed DE; the wind's miss grows with its square and levels off past 20 mph; a wet ball misses more the farther it flies; footing, a slower step after a wet catch, heat and ball placement after the catch left for later (`GAPS.md`). Sizes proposed, not confirmed.
- **Proposed, not confirmed:** every mechanic and size beyond the real targets and the rule books.

## 30. Group talks as a room (thread "Make group talks feel like a room", 2026-11-17)

Cain, 2026-11-17 23:35 UTC: "the game understands groups talks better, right now it treats group talks a bit individually". Nine items proposed at 23:39 UTC, Cain "yes" at 23:40 UTC.
- **Agreed:** 1 each man takes a room line his own way (by his group, role, class and what he wants); 2 leaders pull the room (up to 30% of the way); 3 a promise to the room is a promise to every man it covers; 4 calling a man out in front of the room (1.5 times, his friends take a share); 5 who speaks depends on the room (few in a team meeting, each for himself in a small room, up to two replies); 6 the room has its own patience (one hothead walks out alone); 7 asking the room (a big room stays quiet, a man who held back may come to your office); 8 the room's read by groups; 9 position room meetings (weekly, half an hour, the position coach there).
- **Proposed, not confirmed:** every other size (`crowd.rs`: the group weight for ambition, closeness and sway, the speaking bars, boldness, the drift line, the worry bar). Built 2026-11-18 (`docs/reference/how-it-works/live-talks.md`, "Group talks as a room").

## 31. Captain promises (thread "Make captain promises count", 2026-11-18)

- **Asked:** the coordinator, from GAPS ("You'll be a captain" bound you to nothing), Opus, with Cain asleep on full proxy ("make the most realistic choice").
- **Decided under Cain's proxy, 2026-11-18** (for his morning look; every size proposed, not confirmed): "You'll be a captain" is a promise, judged the day your room names its captains (college fall camp, the NFL's veterans report), never on games. The vote runs as always; voted in, kept. Left out, you name him beside the vote (a head coach has the last say), and the room pays by how far down its vote he was: your name with the room, and the first men passed over lose a little trust and mood; half for a coach who picks his own. The agenda's promise plan turns that off, and then the vote stands and breaks it. A missed condition releases you. His belief reads the vote as he sees it. The room can hear you promised it before the vote. Only at college and in the NFL (the world names no high school captains).
- **Built:** the same night (`world/folk/captain.rs`; how it works in `docs/reference/how-it-works/people.md`, "Captain promises").

## 32. Talk replies that match the game, and talks as a shortcut (thread "Diagnose why talks feel off", 2026-11-19)

Cain shared five odd talks and asked what feels off. Diagnosis and items: `docs/design/talk-replies.md`. Cain, 13:07 UTC: "agree on all but i'm missing some" (items 1-10), then 13:26 UTC on the five additions: "1. Yes, not just for this, but for all possible actions. Live talks needs to devlop into a sophisticated short cut / yes to the rest".
- **Agreed, lane A (after PR #575):** the voice knows how the line landed; a promise releases his take on it; accepting, refusing or countering his ask counts; his counter names his number; this talk stays this talk; contradicting an open promise breaks it; wants follow the talk (a candidate's wants in an interview, a high school coach sells his players); his own way of talking; the voice thinks a little; a shorter "Heard as"; the whole talk remembered; End always closes the talk and moves an open decision to its screen.
- **Agreed, lane B (after lane A):** every action a screen can do runs from a talk after one confirm card ("a sophisticated short cut"); a "What he's after" read and Ideas for every person; real haggling round by round, for coaches, agents and your own players.
- **Proposed, not confirmed:** every size and wording beyond the spec's text.

## 33. NIL money only for next July's paid set (thread "Pay only next year's paid recruits", 2026-11-19)

- **Asked:** the coordinator, from `GAPS.md` (Group of 5 signees under real because every recruit got a small deal): "Should schools offer money only to recruits who'll be in next July's paid set? My pick: yes." Cain, 13:42 UTC: "yes".
- **Agreed:** a school offers NIL money only to a recruit its next July paid set would take (75% of the roster it expects at a Power 4 school, 29% elsewhere, filled on merit, never a walk-on); the rest sign for the scholarship.
- **Agreed, 15:22 UTC** (decision card: "Should a paid Group of 5 signee get at least his July paid place's money?", Cain chose "Yes, floor at his place's pay", told first that it raises Power 4 class money too): the offer is never under what his place in that set pays, the school's July revenue share × his first role's weight over the set's.
- **Built:** the same day (`world/recruiting.rs`, `PaidLine`; how it works and the seed 1 measure in `docs/reference/how-it-works/recruiting.md`, "Who does a school offer money at all?").
- **Proposed, not confirmed:** how the staff reads the set (the men it expects back by `gone`, its signees, its plan's open places), a recruit's first role from his depth (starter, two deep, else a backup), a keep-him offer's holder ranked by his role, and the floor's sum.

## 34. Personal talk (thread "Let talks get personal", 2026-11-17)

Cain, 2026-11-17 23:15 UTC: "let's add a little bit of personal talk to convo's when i ask about families i keep getting 'They're good, but let's talk about football'. Multiple personal questions just get the same few lines, there needs to be more interpersonal guidelines." Spec: `docs/design/personal-talk.md`; Cain's "yes to all" at 23:25 UTC.
- **Agreed:** all nine items: his people on the card; small details drawn, not stored; layers, not a secret (a Home topic beside Life); openness from his makeup and your bond; he answers and stays on it; you opening up counts; he remembers, both ways; a good personal talk feeds the bond; the same for coaches, staff, bosses and parents.
- **First meetings (Cain, 2026-11-17 23:56 UTC, with a screenshot of a first meeting where the player opened on his pay and the coach's "nice to meet you" read as not answering him):** "also this ruins all personal feleing you get to players, there needs to be more personal conversations". Built with the nine items: the first sit-down opens on his own hello, your hello is never a dodge, and he stays on it.
- **Not agreed:** the two gaps raised with it (the voice's colour notes touching family and feeding something; the major, girlfriends and breakups, and a second sport as real life parts). They are in `GAPS.md`.
- **Proposed, not confirmed:** every size (openness, the depth bars, how many things an answer, the drawn shares, the hits, the hello's 0.3, the 14 days, the extra week).

## 35. Scheme sequencing, coordinator-grade game planning and the API research (thread "Plan scheme sequencing research with API credits", 2026-11-22 to 24)

Cain, 2026-11-22 21:02 UTC: "I want to massively improve the games understanding of schemes, counter schemes. Setting up schemes, going left twice then going stretch right to really fuck over the defense." 2026-11-22 23:13 UTC: "my intention is not just to have the knowledge but also make the game react on it ... if i completely outscheme a oponnent my 2 star should be able to win against an 5 star, not always. But i want to refrain that a team that just has good scouting always win or that their losses are forced by RNG." He gets $200 of API credit a month from December, a part kept for live talk. 2026-11-24 17:39 UTC: "go ahead, i removed api limit" (yes to all 16 items). Plan: `/mnt/project-files/afm/scheme-sequencing/proposal.md`; research: `docs/research/sequencing.md`.
- **Agreed (research):** 1 real sequencing measured from nflverse first; 2 a series and counters library (Sonnet reads with web search, Opus merges); 3 Opus reviews the engine's play logs as a coach, before and after the build; 4 a blind test (Opus picks the real drive from a real and an engine drive) after every engine lane; 5 tracking calibration on the Big Data Bowl samples if their terms allow; 6 the engine's plays against coverages checked against real snaps; 7 from December $50 a month for live talk, $150 for research; 8 November's credit capped at $90; 9 a new roadmap section, coordinator-grade game planning.
- **Agreed (the game reacts):** 10 the ground rule now reads "outscheming can beat a more talented team sometimes, only through what happens on the field" (it replaces "never so big that calls beat talent", Claude's wording of Cain's 2026-10-14 "rewarded without being broken", which Cain said he never meant); 11 the edge only through where men stand, who is free and who is out of position, never a bonus on ratings; 12 its size set from real upset rates; 13 scouting is a read with errors, AI coordinators break their own tendencies by creativity, defenders cheat by belief and Discipline; 14 an answer called too often becomes the tendency the AI reads; 15 luck's share of results held to real football's, a reason for every loss; 16 a scheme duel test (a sharp caller against a poor one, on even and uneven rosters) every lane of the new section must pass.
- **Design rounds (2026-11-25 to 27, spec `docs/design/game-planning.md`):** topic 1, the defense remembers runs by side (strength and field) from the game and film, each defender cheating by his Discipline and his read, at the real average (about +0.03 EPA a play) with a wide swing by opponent; a pattern repeated too often gets read (Cain, 2026-11-27: "agree"). Then Cain, 2026-11-27: "any topics that simulate realism agreed": topic 2 (keys as each coordinator's choice and yours, shown on film, changed at halftime; false steps that cost ground recovered by speed) and topics 3-13 as the spec writes them.
- **The college long runs go into GP1 (Cain, 2026-12-08: "agree"):** the realism audit's college long runs item stopped after two trial threads (the engine stops runs between 10 and 15 yards at both levels, and no tuning was real at both). GP1 measures the backs' runs by length at both levels with and without its false steps, and the audit's fight read lands with whatever fixes them (`docs/design/game-planning.md`, topic 2).
- **Proposed, not confirmed:** every size; the lanes GP0-GP7 and their order (engine lanes one at a time after the realism audit's engine chain, GP0 beside it).

## 36. The NFL head coach's hot seat before an in-season firing (thread "Stop NFL owners firing coaches at 1-3", 2026-11-25)

- **Asked:** the coordinator, from GAPS (three test careers in a row fired on 6 October at 1-3 with no warning; a January hire in his "2nd season" by October), with Cain asleep on full proxy (2026-11-24 22:54 UTC: "i'm giving you permission to make decisions for me als long as you note them down").
- **Root causes:** `staff/midseason.rs` read `season - since` as seasons completed, but `since` is the carousel's label, the season before his first for an offseason hire, so every first-year coach had the second-year patience; and the owner's in-season draw had no link to the public hot seat, so a firing could come before any talk of one. All three careers went the same day because a world's draws are the world's: every career from one world file sees the same roll until your choices change something.
- **Decided under Cain's proxy** (for his morning look; every size proposed, not confirmed):
  1. An owner fires his head coach in season only from a hot seat that has been public for a week. Every club and your own coach are on the same rule.
  2. The owner's read gives a coach he hired the benefit of the doubt: 12 games of .500 football beside the record in his first season, 8 in his second, 3 after, less for an owner in a hurry. Tenure works through this, not through a flat factor.
  3. Last season counts only when it was his: not in his first season, and in his second as softly as it read then.
  4. The seat goes hot at a read of 0.25 and cools at 0.12; from a hot seat the chance is 0.035 a Monday at the base heat.
  5. A coach kept on Black Monday after a chance of 0.2 or more starts the next season on the hot seat, in public that day.
  6. The firing Mondays run from week 4 through the next-to-last week (they stopped after week 15; Kelly, Ryan and Hackett went with one or two games left).
  7. You hear it from the owner as a line in your inbox that stops your day, with the news and the hot-seat story beside it. A real talk with the owner about your seat would be a design of its own: not built.
  8. A career that takes an NFL club on 1 January with an interim for its last games counts the next season as its first.
  9. The same count fixed where it was read the same way: coordinators' first-season factor (NFL and college), the high school head coach "in his third season or later", the late-season hot-seat games.
  10. Not changed: Black Monday's sizes, the college AD's in-season firings (no public seat first there yet, in `GAPS.md`).
- **Measured** (seed 391, scale 0.02, 20 seasons played on, `seat_check`): 30 head coaches fired in season, 1.5 a season (real 2.1); 3 in a first season (0-7, 3-11, 1-10), 2 in a second, 25 later. The same Mondays replayed 200 times give 2.0 a season and 2.5% / 5.0% / 7.6% of first-, second- and later-season coaches (real 2.7 / 7.0 / 7.7). Every firing came from a seat public for a week or more (median 28 days). The first sizing (0.06 a Monday, 12 / 12 / 1.5 games) played 3.2 a season, so pick 2 and pick 4 were sized a second time. Still off: too few firings after four or five games (10%, real 25%) and too few second-year coaches in the played world (2 of 30).
- How it works: `docs/reference/how-it-works/staff-and-coaches.md`, "Firings during the season".

## 37. Hidden learning aptitude (thread "Build hidden learning aptitude", 2026-12-04)

- **Asked:** from the development reference's gap (PR #806): a player's GPA had no link to how fast he learns the game, and nothing else stood for book smarts.
- **Agreed (Cain, 2026-12-04: "agree"):**
  1. Every player gets a hidden learning aptitude, set at 14 and fixed for life. His GPA and test score partly reflect it, with noise: a bright boy at a struggling school can carry a 2.8.
  2. It speeds the growth of Football IQ, Play Recognition, Anticipation, Decisions and Communication toward their ceilings by up to about 10% either way. It never raises a ceiling: two freshmen at 50 with a ceiling of 75 might reach 62 and 60 by their junior year, and both can still reach 75.
- **Built 2026-12-04** (`player.rs`, `Traits::aptitude`, `draw_aptitude`; `development.rs`, `aptitude_lean`, `aptitude_mult`, `LEARNED`; `world/background.rs`, `GPA_APTITUDE`; `world/hs_year.rs`, `TEST_APTITUDE`). Results per seed change. Measured (`tests::aptitude`): 400 college freshmen through three FBS years gained +8.19 a read at aptitude 1, +8.82 at 10, +9.45 at 20, with the same ceilings; GPA at 14 reads aptitude at 0.45 with mean 3.10 and sd 0.45. No world run.
- **Proposed, not confirmed** (the sizes): aptitude 1-20, 10 + 3.5 z, tied to no other trait, home or school; the growth lean (aptitude - 10) / 10, so 20 is +10% and 1 is -9%; GPA 0.21 a standard deviation of aptitude with its luck cut from 0.44 to 0.39, so grades read aptitude at about 0.45 (Roth et al. 2015: 0.44 observed) and keep their spread; SAT 40 points a standard deviation beyond the grades with a sitting's luck cut from 90 to 60 (the spread of scores about 3% wider). An older file's people get an aptitude on load; their grades stay as they were.
- How it works: `docs/reference/how-it-works/development.md`, "Does his GPA speed his learning?".
- **Reworked 2026-12-06 (thread "Build learning aptitude into growth")**, on Cain's two answers: "Yes but make sure real life stuff impacts. A player with bad GPA but good mindset can overcome it" and "yeah but there is s a difference in logic and instinct, make sure we don't rule out bad gpa's with good intincts (the dumb jocks)". Growth reads aptitude, never GPA; his work ethic (up to 25% either way on every skill) stays bigger than aptitude's 10%. Built: Football IQ and Communication take aptitude's whole lean, Decisions half, Play Recognition and Anticipation none (they stay on his instinct leanings and snaps) (`development.rs`, `LEARNED`, `aptitude_share`); GPA reads aptitude at about 0.5, 0.23 a standard deviation with the luck cut to 0.375 (`world/background.rs`). Ceilings unchanged. Results per seed change. Measured in `tests::aptitude`: Football IQ and Communication +8.82, +9.49, +10.17 at aptitude 1, 10, 20; Decisions +5.54, +5.74, +5.96; Play Recognition and Anticipation +9.68 at all three; a poor student with a work ethic of 17 +10.86 against +8.96 as himself; GPA reads aptitude at 0.50, sd 0.45. Cain agreed to the split's shares (1, 1, 0.5, 0, 0) the same day ("agree"). **Proposed, not confirmed:** the GPA sizes.

## 38. Your coach's life (thread "Design a personal player HUD", 2026-12-05)

- **Asked (Cain, 2026-12-05):** "this is about making me, the HC feel like a human. Meeting my future wife, going on dates. Have it gently influence how i coach, behind every great person is a good partner type of intention." Spec: `docs/design/coach-life.md`.
- **Agreed:** the problem ("i agree on principle"), the three deeper layers ("agree": you aren't a person in the game, home and the program aren't separate, no people of your own outside the job), and the design with all five answers ("agree on all"): dates as live talks with a written fallback; your evenings as one pool; home moves your stress and energy, and through them film and road tiredness and health scares, but not how you come across in talks your staff gives; her evening with a recruit's family counts on the visit; AI coaches keep drawn families with only world-changing parts on the same rules.
- **Never:** touching your coach's ratings (Cain designs those himself).
- **Lanes agreed** (Cain, 2026-12-05: "agreed, start building when it's the right time"): CL1-CL7 and CS1, each in its own thread.
- **Proposed, not confirmed:** every size but CL7's family pull, and the You page's look (Claude's pick).
- **Built** 2026-12-07 and 08: CL1-CL7, then CS1 (the You page as the Your life tab of Your career, and Home's strip; its picks under CS1 in the spec).
- **CL7 measured, five answers** (Cain, 2026-12-10: "agreed"; thread "Measure CL7 coach moves on a world", `docs/trials/cl7-family-moves.md`): the family pull's sizes are confirmed (CL7 picks 9, 11 and 12). Four new lanes, one thread each: searches that weigh coaches already in the state, sized to real FBS hires; a trace of FBS coordinator turnover, on the seed 321 world's book first; a trace of why so few new FBS head coaches were sitting head coaches; and a smooth fall in place of the offer bar's cliff, measured on a world.
- **Sitting head coaches traced, four answers** (Cain, 2026-12-10: "agree on all 4"; thread "Trace why sitting head coaches rarely move", `docs/trials/sitting-head-coaches.md`): the cause is searches that never read whether a job is a step up for the man they call. One new lane: a search reads each man's likely interest before it calls him (level, prestige, pay, his seat, his age) and skips a clear step down unless his seat is hot or he is out of work; a head job's short list takes its hottest names from the men the job is a step up for; the same read in every college search and the NFL's; built after the offer bar lane and measured with `family_check` on seed 529 against real. Sizes proposed, not confirmed.
- **Searches that read interest measured, one answer** (Cain, 2026-12-13: "okay"; thread "Make coach searches read interest", PR 1047, `docs/trials/searches-read-interest.md`): sitting head coaches went from 28% to 31% of new FBS head coaches on seed 529 (real 49%). One new lane: a head search weighs each man's record as a head coach, so a winning head coach comes before a coordinator with the same buzz; its own thread, free to run beside the program's bar lanes. The searches' sizes stay proposed, not confirmed.
- **Head coaching experience built** (2026-12-13, thread "Rank head coaches by their record", `docs/trials/head-coaching-experience.md`): every college and NFL head search adds each man's record as a head coach (`staff::head_record`: 3 points for having run a program and 10 a win share above .500, fading by 0.85 a year, a lower level's record at the square of the share the trade sees of it, an NFL owner reading only pro head jobs). On seed 529 head coaches went from 33% to 40% of new FBS head coaches (real 49%) and FCS ones from 9.3% to 10.4% (real 9.2%). Sizes proposed, not confirmed.

## 39. The coach's day as a building (thread "Make the coach's day feel like mentoring", 2026-12-05/06)

- **Asked (Cain, 2026-12-05):** "i'm not feeling the immersion, the immersion that would trigger me to have a informal talk with the player to see how he's doing long term. Right now i only feel prompted to do that whenever i want something out of the player or situation". Spec: `docs/design/coach-day.md`.
- **Agreed:** the problem ("agree", 2026-12-05: the day is a clock, players come only with problems, quiet trouble is hidden, talks are priced like deals, the bond's payoff is unseen) and all eight items ("agreed", 2026-12-06): where you are, moments from what's true, who notices, free but placed, what it builds, your word on class, they drop by, walked past.
- **Kept:** the six stops and Next for you. The personal HUD is its own design (Cain, 2026-12-05: "no seperate from that").
- **Proposed, not confirmed:** every size, the places by seat and hour, the screen calls (the stop card shows who's around; Next for you stops only for a close man's hard moment) and lanes CD1-CD3.
- **Built** 2026-12-09: CD1, CD2 and CD3. CD3's own picks (every stop's card shows where you are; Next for you stops for a hard moment until you have been there for it, once a stop; the date opens a closed card again) are under "Screen calls" in the spec, proposed, not confirmed.

## 40. Talks that weigh what you say (thread "Find the root problem in recruit talks", 2026-12-06)

- **Asked (Cain, 2026-12-06):** "this talk is showing me a root problem i can't put my finger on" (a family call with Andreas Jones, an unranked recruit). Spec: `docs/design/talk-arguments.md`.
- **Agreed:** the problem ("yeah that feels like the rootcause": people answer the label the game puts on a line, not what it says) and all eight items ("1. Yes" to "8. yes"): the ear reads what a line argues for, every claim is checked against what he knows, a true argument counts at the size the facts support, a jab costs trust beside the argument, the voice gets the verdict and its reason, everyone who speaks is played as themselves, cards carry real standing, honesty that costs you builds a recruit's trust.
- **Builds on:** a claim is checked against the world (v3, 5.1), your words land on his real things inside today's caps (section 22), the landing read (2026-11-17), no line beats the best chip (lane 9) and true points take a man to his market (`docs/design/negotiation-arguments.md`).
- **Fixed along the way, no question:** every family call says why, "Heard as" shows a recruit's promise, "unranked" is read as his ranking, one name for one speaker.
- **Elsewhere:** a conditional promise ("if you play well in camp, you'll get a chance") is the custom promises design's.
- **Proposed, not confirmed:** every size and lanes WA1-WA5.
- **Built:** WA1 (items 1 to 5 and the four fixes, for a recruit's talks) on 2026-12-09; the choices the build made are in the spec's section 11, proposed, not confirmed. WA2 (items 6 and 7: parents, guardians, the caller on the line and agents speak as themselves; real standing on every card) on 2026-12-10; its choices in the spec's section 13, proposed, not confirmed. WA4 (items 1 to 5 for your players, one on one and in a room of them) on 2026-12-10; its choices in the spec's section 12, proposed, not confirmed. WA3 (item 8: honesty that costs you builds a recruit's trust) on 2026-12-11; its choices in the spec's section 14, proposed, not confirmed. WA5 (items 1 to 5 for staff, bosses, boosters, agents, GMs and the press) on 2026-12-24; its choices in the spec's section 15, proposed, not confirmed. Every lane is built.

## 41. Promises in your own words (thread "Design free-form custom promises", 2026-12-05/06)

- **Asked (Cain, 2026-12-05):** "Instead of adding promises, is there a way we build a tool that can convert and maintain custom promises without forcing it into a already excisitng generalisation". Spec: `docs/design/custom-promises.md`.
- **Agreed (Cain, 2026-12-06):** question 3 at 13:44 UTC ("Not just a little ... BUUUT it depedns on the reasoing"), then all three at 14:30 UTC ("agreed", after more examples for 1 and a plainer 2):
  1. Every promise is built from facts the world keeps: a few parts (what it's about, the fact, the mark, when it's judged, his side, what pauses it, in writing, public, your own words) over one catalogue of facts. A new promise needs at most a new fact, never a new kind.
  2. One machine for every promise: the built kinds become catalogue entries, proven by a test that judges every built promise the same both ways, so a change is built once for all. The college money promise becomes what the school pays him next season, so it can be kept.
  3. Vague words ("we'll take care of him") are a promise of care: going plainly against them with no reason costs what a broken promise costs. A reason counts person by person: he, his family, the room and the trail each weigh it by what they can see and who they are, so a cut for his behavior, effort or no progress is "somewhat justified in her eyes even if the son doesn't agree". An unwritten "as long as you do your part" rides on every promise.
- **Changes:** live talks' agreed item 9 (2026-11-14, `docs/design/live-talks-persona.md`): only a promise on a fact the world doesn't keep stays a talking point, counted on a list of missing facts; vague words now cost when you go against them.
- **Builds on:** P1's belief and costs, the usage and season terms, P2's AI promises, where a promise stands (J5) and staff urgency's portal total. Talks that weigh what you say (40) owns arguments and this design owns promises; its ear lane PW2 comes after WA1.
- **Proposed, not confirmed:** every size (how savvy a man is about what's likely, blame by who controls the fact, a good reason's 0.8 at most) and lanes PW1-PW5.
- **Built:** Cain's go 2026-12-09 23:08 UTC ("start with PW1-PW5"). PW1 built 2026-12-10 (`world/folk/parts/`; the picks taken for him in the spec's section 17, proposed, not confirmed). PW2-PW5 not built.

## 42. The developer's loop and national recruiting (thread "Gap test: rewarding the developer mindset", 2026-12-06)

- **Asked (Cain):** "it's pivotal that mindset rewards you in recruiting": hidden gems, seeing what no one else sees, paying early, building a unit. Gap test: `docs/trials/gap-test-developer-loop.md`.
- **Agreed (Cain, 2026-12-06):** the 12 problems ("i like it, build a propasal to implement it asap"); problem 13, out of state ("i don't want it to only show up during ground it needs a place in manual scouting searching too otherwise i'm at a severe dissavantage for out of state"; "It needs to be equally detailed and exhaustive"); then the national proposal at its depth ("agreed", 17:04 UTC).
- **Specs:** `docs/design/developer-loop.md` (DL1-DL12) and `docs/design/national-recruiting.md` (NR1-NR15, replacing DL13 and DL14).
- **Order:** wave 1 now, each lane in its own thread: DL11, DL5, DL8, DL10, DL2, DL7, NR13, NR14 (read as his go: "build ... asap", then "agreed" to the depth and to the desk lanes starting with wave 1). Later waves as each spec's lane table says; the world measure (DL6, NR15) needs his yes on its cost.
- **Elsewhere:** what a player is worth is the value model's (`docs/design/value-model.md`); credit for your own coaching career is the new coach design's.
- **Proposed, not confirmed:** every size. Not built.

## 43. The big stretches by hand: ten system improvements (thread "Play big stretches of the season by hand", 2026-12-03 to 06)

- **Asked (Cain, 2026-12-02):** "Big stretches only, one thread": the Louisville career played by hand through signing day, the first week of spring practice, a game week with the opener called live and the week after the first loss. System improvements only, numbered on from the first part's 14. Report: `docs/trials/sanity-check-seed402-hands-on-part2.md`.
- **Agreed (Cain, 2026-12-06, "agree onall"):** all ten proposals, each as written in the report with its pick:
  - **15. One count for signing day.** The signing stage and the board count the class's places on one read of the roster, the board's. It changes your signings and the AI's.
  - **16. A class over its places is mine to settle.** The day the class goes over, the commitments without a place are named and stay on the list of what needs you until you make room or tell a man. Left alone, your recruiting coordinator tells the last men on your board and the news says so.
  - **17. A mark on a recruit who cannot sign as things stand.** A pill like "Past the class", with its reason, on every screen where you act on him.
  - **18. The spring install comes to me first.** A staff meeting before spring practice opens: what each coordinator would install and why, what your own choice costs, and its date on the list of what needs you.
  - **19. A discipline ruling made while I am away is interim.** While you are away your staff holds an arrested man out, and the ruling is your first open decision when you are back.
  - **20. What I change on the call sheet holds in any weather.** Your additions, cuts and order carry into the dry and the wet version unless you take them off one.
  - **21. My plan changes come back after the game.** Each change you made to the week's plan or sheet gets a line after the game: how often it came up, what it did, and your coordinator's view where you overruled him.
  - **22. The morning after a game is one page.** The first stop after a game opens one page with the keys check, the fourth-down table, your calls against your staff's, the trainers and the door to the team talk, each with its door.
  - **23. This week's unused levers, on Home.** One row with what is yours to do this week and not yet done, each with its door. Nothing on it stops Continue.
  - **24. Sideline words never stack.** At most one word per stoppage comes to you, the costliest. His position coach says the others and the feed shows what he said.
- **Plan:** one lane per proposal, J15 to J24, in `docs/trials/sanity-check-seed402-hands-on-plan.md`, "Part 2". The first part's 14 (lanes J1 to J14, agreed 2026-12-02, all built) are in the same file.
- **Not asked:** what is already designed or agreed and was missing in the game as played (what a practice gives back, game morning, the forecast in the plan, halftime changes, the postgame talk and the next day's grades), and the report's gaps (`GAPS.md`).
- **Proposed, not confirmed:** the lane cut, the order, every size and the eight picks at the end of the plan's part 2. Not built.
- **Agreed (Cain, 2026-12-06, "agreed"):** the J22 and J23 mock-up (https://claude.ai/artifact/N44zLPCSfWqLPj9KPdrUbs) as drawn, with its six picks: 1. **When it opens.** Finishing game day stops at 8 AM the next morning, once the trainers' list is in (Sunday in college, Saturday in high school, Monday in the NFL), not on Monday. 2. **Where it lives.** The first tab on Game day until the next kickoff; Home's "Last game" panel links to it; no new sidebar row. 3. **Still open from the game.** The press conference and the postgame notes show on the page too, and stay in the inbox. 4. **Where J23's row sits.** Full width on Home, under the Go to buttons, above the cards. 5. **Film.** It shows only while there is tape not yet studied. 6. **Bye weeks.** The row shows only what exists that week (the team talk); the plan, game rules and the wet sheet come back on plan day. Recorded under J22 in the plan.
- **January portal fixes measured, two answers** (Cain, 2026-12-10; thread "Measure the January portal fixes", `docs/trials/january-portal-commitments.md`): 1. **January room**, agreed with his condition ("as long as its not forcing them to skip on players good enough to then later on sign worse/equal players fine"): each AI class plan keeps places open for the January window, and a place is held only when the staff expects a transfer there who is better than the best high schooler it could sign for that place now; a high schooler as good or better gets the place (the research's item 4, `docs/research/fbs-classes-and-portal-real.md`). 2. **Push by read** ("yes agreed"): the staff picks which commitment to push off for a transfer by its own read of the kids, the one it reads lowest at that spot and only when his read sits well below the rest of his class, not by recruiting stars. Two lanes, one fresh thread each; sizes proposed, not confirmed.

## 44. Infractions: rules broken, found out and punished (thread "Design the NCAA infractions layer", 2026-12-09)

- **Asked:** logic gap lane L9 (Cain said yes to lanes L1-L9 on 2026-12-08: "ask me questions that are genuinely need my attention"). Spec: `docs/design/infractions.md`.
- **Agreed (Cain, 2026-12-09, 12:43 UTC, "agree"):** the one question, with its pick: three pending real changes join calendar topic 11's fixed list as items 13-15 (the College Sports Commission's participation agreement takes effect, an engagement period before each portal window, the reasonable-person standard in tampering cases), each through its real process with a yearly chance set when built. The same reply told him the layer replaces world topics 2 and 8; he kept neither.
- **Changes:** world topic 2 ("no consequences for powerhouses") and topic 8 (tampering "never punished"), both marked in `docs/design/world.md`; calendar topic 11's list (`docs/design/calendar.md`).
- **Not asked (real life settles it):** every rule, step and penalty as the NCAA, the Commission, the state associations and the NFL run them in December 2026, head coach responsibility, show-cause effects, the AI on the same rules.
- **Proposed, not confirmed:** every size (act rates, a knower's chance to tell, office sizes, the share never found, penalty sizes inside the real ranges), lanes IF0-IF9 and screens IS1-IS3. Not built.

## 45. Leverage and respect in talks (thread "Make holdover coaches talk from weak leverage", 2026-12-09/10)

- **Asked (Cain, 2026-12-09, 23:41 UTC),** after a holdover defensive coordinator (two seasons, the team 9-16, his defense 38 points a game, his deal ending) answered vaguely and told the new head coach he was judging the room wrong: "Any coach in this position should offer their first born to stay or at least give me a damn good reason". Spec: `docs/design/leverage.md`.
- **Agreed:** the root ("people don't understand the position or the leverage they hold", 23:54 UTC). One shared leverage read every talk goes through, every kind of person in its own fresh thread after this lane merges, recruits and parents after WA1 ("1. agreed", 23:58 UTC). "make the leverage read exhaustive" (23:58 UTC). "make sure there is an innate tone of respect towards the HC while keeping it organic and natural, especially in NCAA unless the relationship is bordering 'nasty'" (2026-12-10, 00:01 UTC, edited 00:03).
- **Changes:** a coach on trial no longer gets his record as "what you can point to" or the order to fight with reasons; a fair challenge on a man's work is no longer sized like a jab; the voice no longer argues every point put to it; live talks' "every person's own goals" (2026-11-15) keeps its stakes, with the case moved into the leverage read.
- **Not asked (real life settles it):** what each kind of person holds (the spec's "Factors by kind"), that a weak hand owns its record and would take less to stay, that a fair question isn't an insult, that respect wears only when the relationship has.
- **Proposed, not confirmed:** every size (the spec's "Sizes"), the respect bands by level and the trust for "nasty" (0.2), lanes LV2-LV9.
- **Built** 2026-12-10: LV1 (the shared read, a coach on your staff, respect for every kind); LV2 (your players, under Cain's proxy: who decides what, the factors and a player's stance in the spec's "Your players", sizes proposed, not confirmed; PR 976); LV9 (everyone else, under Cain's proxy: who decides each kind's talk, the frame that words his stance by what the stake is to him and each kind's factors in the spec's "Everyone else", sizes proposed, not confirmed; PR 973); LV7 (boosters and a high school's booster club president, under Cain's proxy: his money his to decide and his pass in the locker room test yours, the factors and a booster's stance in the spec's "A booster", a college or high school booster's respect as the college game's, sizes proposed, not confirmed; PR 970); LV5 (your boss: his read of your record, your hot seat, the hotter names he could hire, your buyout, your market, the clock to the world's review, who else has a say, and your hand on his yes to your asks; Claude's picks under the coordinator's brief, proposed, not confirmed: no extension while your job is on the line unless you hold the better hand, "you hired him" only from the boss who did; PR 974); LV3 and LV4 (recruits, transfers and their families, under Cain's proxy: who decides each stake, the factors and a recruit's and a family's stance in the spec's "Recruits and transfers" and "Parents", a question to a recruit stays a question and only a hard truth said outright hits home (Cain 2026-11-22), his money giving way when your offer rides on it, sizes proposed, not confirmed; PR 1013); LV6 (agents and other clubs' GMs on a negotiation call, under Cain's proxy: every factor read from the desk's own deal math, a deal frame and a trade frame for their stances, sizes in the spec's "Agents and GMs", proposed, not confirmed; PR 977); LV8 (the press; PR 965).

## 46. Group meetings that feel alive (thread "Make group meetings feel alive", 2026-12-10)

- **Asked (Cain, 2026-12-10, 21:07 UTC),** with a screenshot of his first team meeting at South Carolina (every player "Nodding", "Nobody says a word" twice, a second speaker who misread the first): "build me a proposal to make group meetings feel more responsive, immersive and meaningfull". Spec: `docs/design/group-meetings.md`.
- **Agreed:** the problem, traced to six causes ("partially, i'm reserving judgment until you give me a proposal", 21:28 UTC), then "agree on all" (21:47 UTC): items 1-10 (questions from what's at stake; an answer counts for everyone who shares the question; a question left open stays open; body language that tells the truth with noise; the spokesman speaks from his own story; a typed meeting moves the portal lean as the five messages do; everyone who held back comes to you; the word gets out; the men who weren't there hear it secondhand; your position coach speaks in his room), Claude's fixes and screen picks, and lanes GM1-GM5 in that order.
- **Changes:** section 30's item 7 ("a big room stays quiet"; "a man who held back may come to your office") becomes "a big room asks little, and its seniors ask" and every man who held back; the talks audit's spokesman card (2026-11-16) gets his own standing and history back, keeping its guard against asking for his own role.
- **Not asked (real life settles it):** that players ask what the change means for them and keep their own business for the office, that a room answers together, that a pro hides what he feels, that the word gets out the same day.
- **Proposed, not confirmed:** every size (the spec's "Sizes"), Claude's screen picks.
- **Proxy picks, GM5 (2026-12-11, Cain asleep, Cain to confirm):** the spec's "Proxy picks, GM5": the position coach speaks on a line to the room that moved it, first, with one man after him; a holdover who came up under the old coach stays silent while his trust in you is under 0.5; against you only when it's nasty; his backing (bond x 0.2) on the lines he speaks; never his own job in front of his players; a question to "Coach" is his; the coordinators and position coaches along the wall at a full team meeting; their faces; a line about them counts as in your office.
- **Proxy picks, GM2 (2026-12-11, Cain asleep, Cain to confirm):** the spec's "GM2 built" note: the room's own stakes and their sizes (a coach you took over and haven't decided on, you as the new head coach for 45 days, the NIL money under a new staff, a game lost, a teammate in trouble, the depth chart as a whole, never a man's own job, pay or portal in front of the team); a captain or a senior stands up first in a full room; a man asks again at half; his tone; the floor closes on a line that moves the meeting on; a dodge costs each man who shares the question half a dodge to his face; a question left open weighs -0.01 mood a week for up to 8 weeks and is on his card in a one-on-one; "Anything else?" answers nothing; an answer for the whole staff answers every man's coach; a man never asks about his coach in front of him (with the staff along the wall, one question about the staff as a whole); a line to one man by name is his.
- **Proxy picks, GM3 (2026-12-11, Cain asleep, Cain to confirm):** the spec's "GM3 built" note: the signs in their order (phone out, hood up only for a guarded man well under the middle in professionalism, arms folded or eyes on the floor, leaning in, nodding only to something said, gives you nothing, a freshman watching the captain, still) with a look at a teammate; what goes into a sign and how much each man hides; a man you speak to by name puts his phone away; at most two men a line in the scene, a held sign said once; the captain's opening sign; the spokesman's own sign on his card; the summary's guess from what you saw; a player's years here and his coaches in every talk; a man named in the read only for what he shows; a man who answers a line looks up.
- **Proxy picks, GM4 (2026-12-11, Cain to confirm):** the spec's "Proxy picks, GM4": items 6 to 9 run once when a typed meeting ends; a position room and the council at the team talk's weight, the first meeting in full; "some of you won't be here" is an ultimatum, your word that a man's future isn't here or a threat on the room or a group; the most bothered man who held back first, five at most over three days, the rest in their position coach's memo at 8:05 the next morning; families at half his take; a recruit from his school or with a brother here or a visit within a week; the press only from a full meeting or a team talk, a loud one recorded 5% of the time; "win now" raises the bar by 0.25 once it's out; who isn't in the room; secondhand at half the closest teammate's take. Built 2026-12-11 (PR 1103; thread "Build group meetings lane GM4").

## 47. Coach standing reads the résumé, and its words by place (threads "Make coach standing read real résumés" and "Rank coach standing words by place", 2026-12-09/10)

- **Asked (Cain, 2026-12-09):** a 57-year-old high school coach who never coached a college game was hired as an SEC offensive coordinator, "best in the game", at $1.5M. Built as PR 953 (standing as the trade's one scale, each reader's own view; `docs/reference/how-it-works/staff-and-coaches.md`, "Standing reads the résumé"), its gaps in PR 998.
- **Agreed (Cain, 2026-12-10, 21:01 UTC, "agree"):** PR 953's first gap: standing crowds the top at FBS and the NFL, so the words read a man's place among the men at his job, "One of the best in the game" only for the top handful across FBS and the NFL, one word scale on every screen, and PR 953's per-level view kept. 21:09 UTC: yes to its world measure on GitHub after the merge (seed 557, scale 0.1, 30 years, about 3.5 hours), which also gives PR 953's after numbers.
- **Not asked (real life settles it):** that the trade's best is a handful of men, that a state's best high school coach is one of the best in his state's high school football and not in the game, and that a word says whose view it is.
- **Proposed, not confirmed:** the handful (5 head coaches, 10 coordinators a side and 5 coaches a room at the trade; a smaller field the same share of its men, at least one), the bands below it by the share of the men at his job above him (20%, 45%, 75%, 95%), the field a reader places a man in (the higher of his own and the man's), the ratings page's market read on the words. Built 2026-12-10 (`world/staff/place.rs`).

## 48. Talks with a person, not a checklist (thread "Make talks human, not checklists", 2026-12-10)

- **Asked (Cain, 2026-12-10, 21:44 UTC),** with a screenshot of his offensive coordinator interview with Malcolm Finley, a receivers coach at Kentucky: "so why does he think or talk about receiver room ?"; "when i clearly ask him about his private life and he lists of some shit then immediately goes to "The scheme and room" in the same breath means that you've only patched the symptons and not the root cause of the AI having human interactions". 21:45 UTC: "it's why he talks about scheme after i specifically told him i want to focus on private first". 22:47 UTC, with a second screenshot: "it feels inhumane". Spec: `docs/design/talk-direction.md`.
- **Agreed:** the problem ("it does", 22:43 UTC): the man across the table is built as goals and facts to deliver, not as a person; nothing reads or keeps where you take a talk or who leads it, the card tells every man to push his goals whatever the power between you, he doesn't feel what you said, and he recites the game's list. After "is this fix a root cause fix that also includes other power dynamics/talks ?" (22:48 UTC) the list was rebuilt, and Cain said "agreed" (23:20 UTC) to all fourteen: your direction is heard; your direction is kept; power sets who leads; power sets how he speaks; he calls you what he'd really call you; his concerns wait for their moment; his card follows the talk, not his goals; he feels what you just said; he chooses what to say; he asks you back; the job is on his card; his wants are read against the job; he knows you're the head coach hiring him; a coach knows his own coaching.
- **Changes:** talk replies item 8's address rule (2026-11-19: no title most common for staff and bosses, never "Coach," by habit) becomes address by who you are to him (item 5); his own ask from your second line on (live talks v3 5.4, question 3) waits for its moment (item 6); "What this talk is to you (play toward it)" and "Play toward ... Push for it" (2026-11-15) become what the talk is to him, with his wants raised when the talk gets there (item 7); "say all of it, add nothing" holds only for the game's decisions, not for what he shares (item 9).
- **Not asked (real life settles it):** a head coach leads an interview and opens it; a candidate calls the head coach "Coach"; a man asks back when it's natural; a coach knows what he's good and bad at.
- **Agreed (Cain, 2026-12-11, 11:16 UTC, "it's fine"), the night's proxy picks:** fifteen questions from three more screenshots (the captains' room, the respect that feels fake, Sarah Robinson's academic report), taken under his night rule (the most realistic option) and confirmed in the morning: a plan isn't a promise; what he'll do comes from the man; your word is a yes from your own people; a deal can ask something back; recruits follow their recruiter; ask him to bring them; football's respect; his fire comes through; a threat to her job is heard as one; the head coach's reach; a short answer is an answer; grades can cost practice; the time of year comes from the calendar; captains one at a time (items 15 to 28, the spec's section 12, lanes TD7-TD15); and a line to one man is his (`docs/design/group-meetings.md`, built in GM2). Items 16, 17 and 21 replace earlier rules (the superseded table).
- **Built** 2026-12-11: TD7 (items 16 and 17: what he'll do comes from the man, your own people say yes; PR 1113; `persona::asks`, `base`, `put_up`, `effort`, `Acting::willing_given`; how it works: `docs/reference/how-it-works/live-talks.md`, "What he'll do for you"; Claude's picks in the spec's "TD7 built", proposed, not confirmed).
- **Built** 2026-12-11: TD12 (items 15 and 25: a plan isn't a promise, a short answer is an answer; the ear's `plan` act and SHORT REPLIES; how it works: `docs/reference/how-it-works/live-talks.md`, "Plans and short answers"; its picks in the spec's "TD12 built", proposed, not confirmed).
- **Built** 2026-12-11: TD3 (items 1, 2, 6 and 7: the ear hears your direction, the talk keeps it, his asks and what he came in with wait for their moment, his card follows the talk; `persona::talk::direction`; how it works: `docs/reference/how-it-works/live-talks.md`, "Your lead"; its picks in the spec's "TD3 built", proposed, not confirmed).
- **Built** 2026-12-11: TD2 (items 11 to 13 and the screen picks; PR 1090; `persona::talk::job`, `view::meeting_ideas`; how it works: `docs/reference/how-it-works/live-talks.md`, "The interview knows its job"; its picks in the spec's "TD2 built", proposed, not confirmed); TD4 (item 8; PR 1100; `talk::feel::felt`, `cards::felt`; how it works: `docs/reference/how-it-works/live-talks.md`, "He feels what you just said"; its picks in the spec's "TD4 built", proposed, not confirmed); TD6 (item 14; PR 1101; `persona::talk::own_coaching`; how it works: `docs/reference/how-it-works/live-talks.md`, "A coach knows his own coaching"; its picks in the spec's "TD6 built", proposed, not confirmed); TD5 (items 9 and 10; `home::answer`, `store::tell`, `Open.asked_back`; how it works: `docs/reference/how-it-works/live-talks.md`, "He chooses what to say, and asks you back"; its picks in the spec's "TD5 built", proposed, not confirmed); TD10 (items 21 and 22; `speech::yes_sir`, `leverage::owns_words`, the fire lines in `talk/who.rs`, `VOICE_RULES`; how it works: `docs/reference/how-it-works/live-talks.md`, "Football's voice"; its picks in the spec's "TD10 built", proposed, not confirmed).
- **Built** 2026-12-11: TD8 (items 18 and 20: a deal that asks something back weighed as one and kept as his word on its fact, ask a coach you're hiring to bring his recruits and his push on each; `persona::his_word`, `talk::back_weighed`; how it works: `docs/reference/how-it-works/live-talks.md`, "A deal that asks something back, and his word"; its picks in the spec's "TD8 built", proposed, not confirmed).
- **Built** 2026-12-11: TD13 (item 26; PR 1118; `world/folk/grades_rule.rs`; how it works: `docs/reference/how-it-works/people.md`, "Grades and practice"; its picks in the spec's "TD13 built", proposed, not confirmed).
- **Built** 2026-12-11: TD9 (item 19; PR 1115; `world/follow_recruiter.rs`; how it works: `docs/reference/how-it-works/recruiting.md`, "Recruits follow their recruiter"; its picks in the spec's "TD9 built", proposed, not confirmed).
- **Built** 2026-12-11: TD11 (items 23 and 24; PR 1114; `persona::talk::reach`, `everyone::support`, `wanting::raw`; how it works: `docs/reference/how-it-works/live-talks.md`, "Threats and reach"; its picks in the spec's "TD11 built", proposed, not confirmed).
- **Built** 2026-12-11: TD15 (item 28, captains one at a time: one takeover meeting a captain, him alone in your office or on the phone at a club, his own talk, card and picks; the high school seniors stay together in the weight room; PR 1112; `takeover::one_by_one`, `leader_one`, `one_leader`; how it works: `docs/reference/how-it-works/live-talks.md`, "Captains one at a time"; its 5 picks under item 28 in the spec, proposed, not confirmed).
- **Built** 2026-12-11: TD1 (items 3 to 5: who leads, how he speaks by power, what he calls you, an interview opens with you; PR 1091; `persona::talk::lead`, `persona::speech::call`; how it works: `docs/reference/how-it-works/live-talks.md`, "Who leads a talk"; its picks in the spec's section 13, proposed, not confirmed).
- **Proposed, not confirmed:** the screen picks (What he's after and the ideas follow the job), every size (the spec's sections 11 and 12), lanes TD1-TD15.

## 49. The program's bar and the hot seat (thread "Trace coordinator job turnover", then "Design the program's bar and hot seat", 2026-12-10)

- **Asked (Cain, 2026-12-10):** why coordinators are fired more than real ("there is a root cause instead of lowering the firing bar"); program expectation ("a JMU or Boise state [...] 8-4 is a 'bad' season"; "a bad school in a good conference that went 1-11 and now is 4-8 or 5-7 can be concidered improving"; "a formula that calculates intangible improvements"); the bar ("syncs with long term success and gradually lowers or increases"; three good years then pressure in year four, but three good and a bad fourth not punished "toooooo harshly"; "not [...] just a 'firability meter' but [...] a system to keep a player on his toes/engaged"; Swinney at Clemson). Spec: `docs/design/program-bar.md`.
- **Agreed ("agreed", 18:30 UTC):** (A) a bar per program as a slow average of milestones (bowl, winning season, title game, conference title, playoff, playoff win, national title), moving up 40% and down 20% a season; a goodwill bank from seasons above it that fades over about three years and absorbs a bad year first; success lifts the bar past the conference so a dominant team always has a next step; shown before each season as the boss's goals with a reason, read by the L3 goals and the hot-seat stories; the same for every seat and AI coach. (B) The season judged against the bar in milestones; the roster's expected wins kept only as "coached up what he had"; a progress read (margin against the schedule, close losses, classes, young players, who stayed) weighted in years 1-3. (C) Coordinators judged on their own side (EPA against the roster, two seasons, no flat base), only on what the head coach sees, the hot seat and the bond still counting; position coaches sized on their own; after the offer bar lane.
- **Agreed ("agreed", 2026-12-20 13:49 UTC), the spec's four questions:** 1 milestones worth how rare they are by level and era; 2 heat and firing as two reads (legacy, buyout, tenure and the boss only on firing); 3 the record against ranked teams and the rival in the heat; 4 lane order (PB0-PB4 in order, PB5 after PB2; the offer bar merged 2026-12-10).
- **Proposed, not confirmed:** every size (the 40/20 moves, the bank keeping two thirds a year, the 10% drift toward the program's means, progress at full, two thirds and a third in years 1-3). Lanes PB0-PB5 agreed in that order 2026-12-20, one fresh thread each.

## 50. The fastest 1 in 1,000 owed 3 stars, not 4 (thread "Lower the speed-only star floor to 3", 2026-12-11)

- **Asked:** the trace "FBS classes lean on 2-stars" (`docs/trials/fbs-two-stars-trace.md`, PR 1064) asked Cain: "Should the fastest 1 in 1,000 at a position be owed 3 stars instead of 4? My pick: yes." S5 as Cain worded it (2026-10-26): "a 2-star whose timed mix is the fastest 1 in 100 at his position becomes a 3 or 4-star, and the fastest 1 in 1,000 becomes a 4-star".
- **Proxy pick (2026-12-11, Cain asleep; his night rule, the most realistic option):** yes. The fastest 1 in 100 timed at a position are owed 3 stars, the fastest 1 in 1,000 the same (`times::SPEED_FLOOR`); a fourth star comes from the services' own score, where a timed gift counts. Why: owed 4, about 235 kids a class against a 4-star tier of 257 to 372, so speed alone picked 143 of the class of 2027's 257 4-stars (56%) on the seed 411 world, and as many of the services' own 4-stars stepped down; real 4-star lists are led by film and offers. Read on the same rows, labels alone: 0 4-stars by a floor, the FBS mix unchanged (32.0% 2-stars or fewer). It replaces S5's "the fastest 1 in 1,000 becomes a 4-star" (in the superseded table).
- **Confirmed (Cain, 2026-12-11, 14:05 UTC, in the trace's thread):** "yes". Built in PR 1072 (`times::SPEED_FLOOR`).

## 51. One talk with a man at a time (Cain's ask, 2026-12-10)

- **Asked (Cain, 2026-12-10, 20:55 UTC):** "if i start a second convo with the same person, the first should be wrapped up, it breaks the immersion of the players/me being somewhere specific".
- **Changes:** when a talk begins, every other talk under way with someone in its room wraps up the way a goodbye ends it, with what it came to kept (a recruit's talk by its own rule from before: your case stands as you left it). A check-in no longer reopens the one-on-one in your office, and a talk from his page no longer reopens a check-in held at a stop.
- **Not asked (real life settles it):** a man is in one conversation at a time; a talk you spoke in counts when it ends, one you never spoke in lands nothing; Talk again on the office talk under way is that same talk; a talk set for later hasn't begun and stays.
- **Proposed, not confirmed:** a room of people (the team, a position room, the council, your staff, the parents, a camp's coaches) is no one man's talk, so it neither wraps up nor is wrapped up by a talk with one of them.
- **Built** 2026-12-10, merged 2026-12-11 (PR 1033; `persona::talk::wrap::for_new`, `wrap::up`; how it works: `docs/reference/how-it-works/live-talks.md`, "One talk with a man at a time").

## 52. Promises believed in good faith (thread "Make players believe promises like real", 2026-12-12)

- **Asked (Cain, 2026-12-12, 20:37 UTC):** "9/10 when i promise it's \"I've heard that promise a lot, i'll believe it when i see it.\" ... let's change not believing it only when i have a bad reputation or if you have a nother way to finetune it"; 20:39: "it happens in all talks, team talks, recruiting talks".
- **Cause:** P1's belief started a coach with no record at 0.625, under the 0.65 his word is taken at (0.6 for a recruit), and every other part only cut it; on 110 players at 6 new FBS jobs, 0% took a start and 17% a role at your word, and 0% a start even with a good name. Promises to a coach or your boss, and a kind the game couldn't read, used his bare trust (about 0.5).
- **Confirmed (Cain, 2026-12-12, 21:16 UTC, "1-5 - agreed"):** 1, good faith 0.75 for a coach with no record; 2, your record counts more (0.8 x its distance from neutral; his trust the same 0.8, so a man with no trust left in you doubts out loud); 3, how likely it looks costs only under 0.7; 4, the new coach's cut on a bare start is gone; 5, a promise with no odds from the field reads the same math (`belief_word`, `belief_plain`). Sizes proposed, not confirmed. Item 6 (a room's take on the card) confirmed 2026-12-13 ("agreed"): a promise to a room is taken man by man on the same belief and the room's real take goes on the card (`talk::room_take`, `room_words`; the bands proposed, not confirmed).
- **Built** 2026-12-12 (`promise::Parts::belief`, `GOOD_FAITH`, `RECORD_WEIGHT`, `FAR_FETCHED`; how it works: `docs/reference/how-it-works/people.md`, "Belief"). The same formula is every promise's in the world, so AI staffs' promises, recruit pulls and broken-promise costs rise with it.

## 53. The coach system is Cain's own design (thread "Design a new coach ratings system", 2026-12-02 to 2026-12-04; filed 2026-12-15)

- **Decided (Cain, 2026-12-03 and 2026-12-04):** the old coach rating system (`docs/design/coach-ratings-earned.md`, version 5, and `docs/coach-check.md`) is rejected. Never build on it or refer to it. On 2026-12-04 Cain took the design into his own hands: he sets every effect himself.
- **His guidelines:** four, word for word, in `docs/design/coach-system-guidelines.md` (customability with real pros and cons, punishing and rewarding school choice, a cut and dry first-year payoff, recruits reading position groups and not only the record).
- **Attributes:** Recruiting and Relationships are his. Ten more names were proposed by Claude, **not confirmed**: Development, Evaluation, Scheme, Preparation, Game day, Discipline, Motivation, Staff, Roster management, Program building (Health possible). Nothing is built.

## 54. Live talks with people who think (thread "Redesign live talks to understand meaning", 2026-12-17)

- **Asked (Cain, 2026-12-17, UTC):** 12:01: "A promise should be something that I give when I'm absolutely sure." 12:08: "The live talk was always supposed to be a engine that basically turns my words into an action or a thought into the game." "What do you see as a AI? Because right now it's just filling in blanks." 13:44: "It just needs to have a thinking aspect"; "You don't get rewarded for actually talking to it, which makes it actually useless."; "I don't want a branch tree of decisions."
- **Cause:** nobody in a talk thinks. The ear labels your line, formulas decide and the voice acts it out, by the rule of 2026-11-07 ("the AI only reads your words and writes theirs; the game decides every outcome") that section 22 was built on. So every talk runs to a promise, and talking isn't rewarded.
- **Direction (Cain, 2026-12-17, 13:44 UTC):** the person across the table thinks and decides for himself, from what you said, with baselines against people-pleasing ("yeah, that brings it closer to the actual point I wanted to").
- **Agreed (Cain, 2026-12-17, 18:16 UTC "agreed on 7", then 18:48 UTC "all 7"):** the seven items put to him with the final proposal (`docs/design/talk-understanding.md`, version 3; Codex's review of it is `docs/design/codex-second-opinion.md`):
  1. A reload and a new try can get a different answer. A finished turn loads exactly as saved, and a retry never books anything twice.
  2. No second model checks big decisions in the first build.
  3. AI coaches keep the formulas. So do play with no key and the tests.
  4. Order: your players first (lane MT2), then donors (MT1), and Cain plays both before anything else moves.
  5. A man who waits thinks again on his own at the real moment: one AI call outside a talk, only for people you talked to.
  6. The meter (how each man takes your way of talking) stays private, with no number on screen.
  7. The faults found in today's game while checking (a stay word undone by the next decision day, a practice promise judged without the work, a booster's money in a talk with no terms) are fixed with the build, not earlier.
- **The rule now, for typed talks with a key:** "He thinks and decides as himself. The game keeps him true to the world." One AI call a line plays the whole man. The game gives him facts only, checks what he decides before it shows and books it once. What he decided stands until something real changes. A promise is born only from your own quoted words. The agreed rules this changes are in the spec's section 20 and in the table below.
- **Proposed, not confirmed:** every size. **Not built:** lanes MT0, MT2, MT1, then Cain plays both, MT3, MT4 onward, each in its own thread.

## 55. The summer start (thread "Design the summer-start rebrand", 2026-12-18)

- **Asked (Cain, 2026-12-18, 19:15 UTC):** "every single time the first few months are overwhelming. Or not even the first few months, it's the first few days." "start off the first season in like summer camp ... you've basically already have your coaches locked in ... your portal stuff, your previous recruitment stuff." "having gameplay start in the summer camp of 2025, then postponing the first possible ground until the first of January, or after the first season ends." 19:18 UTC: "cut a player in advance ... cut after season or cut at a certain date ... unless I take him off ... also something that I should be able to do with coaches."
- **Agreed (Cain, 2026-12-18, 23:43 UTC, "agreed to all"):** all thirteen items in `docs/design/summer-start.md`, section 6: the first season 2025 and the first winter 1 January 2026; you arrive as the interim head coach, the athletic director deciding in late November; the start in mid-July, three weeks before fall camp; the NFL seat keeps its winter start; the 1 January start stays an option; Ground opens the day after national signing day; the lock page shows the date and what your staff has built; assistant careers keep Ground open; a planned cut is told by his position coach unless you switch on "tell him myself"; planned moves are kept from the player; planned moves warn 7 days ahead and on the morning without stopping Continue; AI programs lose head coaches in summer at the real rate; the 2026 coaching-change window rule (hires 2 January to 30 June) for every program.
- **Proposed, not confirmed:** every size. **Built:** SS1, SS2 and SS3 (2026-12-19 to 22). PR 1213 (merged 2026-12-19) moved Ground's opening from the day after signing day to 16 January. **Not built:** SS4 and SS5.

- **The planned NIL cut (thread "Plan a quiet NIL cut before the portal", Cain, 2026-12-19, "yes to all"):** a planned move that sets next July's deal (per pot, $0 default), frees your budget at once and tells the player the day after his team's last game and no later than 26 December; ten items in `docs/design/summer-start.md`, section 9; built in lane SS4. Sizes proposed, not confirmed.

## 56. The ear hears what a line is for (thread "Find why the team room turns negative", 2026-12-20)

- **Asked (Cain, 2026-12-20, 18:52 UTC):** "I am a fire breather coach ... I'm motivating them that last season made me sick. That should be a sign of, oh shit, we're going to do this differently. And that is a nuance that I feel like the game doesn't pick up." 19:02 UTC: "do this with all types of nuanced talks, being gloom etc. I want a exhaustive read for the ear."
- **Agreed (Cain, 2026-12-20, 20:01 UTC, "then continue"):** all 24 items in `docs/design/ear-purpose.md`: the ear reads each line's purpose (rally, dare, challenge with belief, a standard, honest gloom, own it, console, apologize, tease, joke, brush off outsiders, warn, inform, sell, ask) and the coach's style, on the team card and in the player's mind; each purpose lands by each man's makeup; the delivery fixes (effort fire isn't abuse, cursing about the work doesn't offend a room, a losing room wants change, your reputation from the first line); the room's own words; two bugs (a true point beside a sting, badge and words matching); game day reads the purpose; a check set run twice.
- **Proposed, not confirmed:** every size. **Building:** lane EP1 (items 1-15, 20, 24); EP2 (16-19, 21-23) after it.

## 57. Starters leave for money or a bigger stage when that is who they are (thread "Let good college starters transfer up", 2026-12-22)

The question, from the comparison of the game with 20 years of real stats: should good Power 4 starters also transfer for money and a bigger stage? Cain, 2026-12-22: "yes if their personlitly inclues them so".

1. It changes his decision of 2026-11-13 (playtest bug 15, item 9: a Power 4 starter gets no push for being good, he starts already). That push stays gone: being good alone still moves nobody. What is new is what waits for him elsewhere, and only his own makeup and wants make it a reason to go.
2. No flat rate and no push for every good starter. Greed sizes the money, ambition and ego the stage, loyalty what it takes to leave at all, on his own wants in a school. A starter whose makeup doesn't lift the best place past what holds him has no pull at all.
3. It holds for every FBS starter; below FBS the standouts' own way up stays. The real rates are in the project's private notes.
4. If makeup alone couldn't reach the real rate, the thread was to report it, not force it (the coordinator's brief). Measured on two played years: outside the Power 4 it reaches the real rate; at the Power 4 it doubles the rate (3-4% to 7-8% a year) and stays short of real, and it was not pushed further.

The Power 4 part (2026-12-23): Power 4 starters moved half as often as real ones, and the reason first given, that their schools match every offer, didn't hold when tested. Five causes fixed where they start: what holds a starter leaves with the coaches he played for, and a coach who wants him along calls; his school's keep-him offer follows its own staff's calls and its own eye; those calls read next fall's room without the men who are done; a man's last year before January 2 is counted once; and once a keep-him offer is made, last year's one-year pay no longer stands under it. No flat rate and no push for being good alone, by Cain's answer.

Every size is Claude's: proposed, not confirmed. How it works: `docs/reference/how-it-works/recruiting.md`, "What waits for a starter elsewhere".

## 58. A broken plan costs trust (thread "Make broken plans cost a player's trust", 2026-12-22)

- Cain, on the coordinator's list ("agreed on all"): breaking a plan you agreed with a player costs you his trust. A plan counts as broken when you break it, not when something outside your control stops it, such as his injury.
- Built 2026-12-22 (`world/folk/plans.rs`; `docs/reference/how-it-works/live-talks.md`, "Plans he counts on"). Claude's picks, proposed, not confirmed: a third of a broken promise's cost (`PLAN_SHARE` 0.35), half of that when you tell him to his face it has changed (`CHANGED_SHARE`), his own trust and mood only, nothing gained when a plan happens, a hope or a maybe never judged, a plan about something you don't decide only remembered.

- 2026-12-23, the first gap from it (thread "Keep the promise when a player switches position"): a promised move is kept by making it and broken by not making it, a promise that he stays the other way round, and his other promises follow him to the new spot (`people.md`, "Your word on where he plays"). Claude's picks, proposed, not confirmed: due by the next opener, or the season's end when it's under three weeks off; a move under way on its day waits; a stay promise breaks only on a move he didn't want.

## 59. Staffs hold January places for transfers by their head coach's habit (thread "Hold January places for transfers", 2026-12-23)

The question, from the gap read on recruiting: may staffs hold some January places back for transfers, depending on the head coach's habits? Cain, 2026-12-23: "yes".

1. It changes how the January room of 2026-12-10 sizes its places: not only the men a staff expects to lose, but the share of its class its head coach means to take from the portal.
2. No flat quota. The share comes from the real count by level and season, the real program, the head coach's time there and the man himself.
3. His condition of 2026-12-10 stands (never pass on a high schooler good enough and later sign a worse or equal player), read on the day the transfer would play: next fall, not the kid's average over four years.
4. Your own board stays yours: it holds nothing unless you leave places open.

What comes from the count and what is Claude's (proposed, not confirmed): `docs/reference/how-it-works/recruiting.md`, "The January room".

## 60. Force Sign, and the plan by position as guidance (thread "Let ready recruits commit while places remain", 2026-12-23)

- Your staff's plan at a position never keeps a ready recruit out of a class with places: it is guidance, and the head coach decides. On its own your staff goes up to two men past it for one above everyone still open on your board, as AI staffs do; the size is proposed, not confirmed.
- Cain, 2026-12-23: "make it so that i cna press "More -> Force Sign" so i can immedaitely open up a spot irregardless of the other persons "wait"". It takes a ready recruit's yes at once, past the plan or a full class, never a man who isn't ready. The man keeps his place through signing day, nobody else loses his for him, and the roster limit still binds in the season.
- The rule of 2026-12-01 stands for your staff on its own: no commitment past the class.
- 2026-12-25 (thread "Fix signing day and the class page", under the night's proxy): the rule holds on signing day too, a 5-star included; Force Sign works for a transfer past a full roster; a man your coordinator first offers on signing morning signs on a later signing day at the soonest (proposed, not confirmed).

## 61. The option offense (thread "Make service academies run the option", 2026-12-24)

- Cain, 2026-12-24: "agree on all", to the design in `docs/design/option-offense.md` and its two questions.
- Build it as described, in three steps in order: the plays (OP1), coaches and recruiting (OP2), the screens (OP3).
- The service academies in existing saves switch too, at the next spring install, with the players they have.
- Sizes are proposed, not confirmed, until measured.

## 62. The spring game (thread "Design a real spring game", 2026-12-24)

- Cain, 2026-12-24, 19:12 UTC: "agree on all" to the design in `docs/design/spring-game.md` and its three questions: a real game on the engine with your own split, rules and held-out men, a crowd, recruits and standouts, and every FBS and FCS program on its own date.
- You can skip it from 2026. This replaces GR55's 2027 for the spring game.
- An FBS spring game against another school joins the calendar's fixed list as item 16, by a yearly vote from 2028.
- It is built after Gen 2 (PR 1483) and after the two-period spring practice fix. A snap counts like any scrimmage snap, with no extra growth. Sizes proposed, not confirmed.

## 63. The NFL scouting season (thread "Design the NFL scouting season", 2026-12-24)

Cain, 2026-12-24, to all four: "agree on all". The design is `docs/design/nfl-ground.md`; sizes are proposed, not confirmed.

1. NFL scouting gets its own Ground, laid out like college's: map, weekly meeting, leads, goals.
2. You always make the pick, also at a club where the GM has the final say (Q1 of 2026-10-10 stands: GM and head coach in one). His line on day one gets corrected.
3. Your scouting season is judged at the final cuts. The three-year look-back stays.
4. You argue your case live in the April meeting, with the one or two men most against it.
5. The screens are Cain's own Detroit mock-ups as they are ("there should already be mock ups"); only what they don't show gets drawn. Each build lane gets its own thread.

## 64. The coordinator's desk (thread "Design the coordinator's desk", 2026-12-24)

Cain, 2026-12-24, 20:01 UTC, to all four: "yes". The design is `docs/design/coordinator-desk.md`; sizes are proposed, not confirmed.

1. A head coach who calls your side himself keeps the calls when you are his coordinator. You build the plan. Until now a coordinator seat always called its side.
2. NFL coordinators get the desk in the same build, without recruiting.
3. College position coaches get it too: their room, numbers and goals, no call sheet.
4. The screen follows the mock-up (https://claude.ai/artifact/KkuyhU4xZ8V4ecacAqzH75).

## 65. Exploding offers (thread "Add commit-by deadlines to offers", 2026-12-25)

Cain asked for it as its own update on 2026-12-05. Built on the night of 2026-12-25 under Cain's proxy ("You get proxy over everything in order to keep stuff running"). The design is `docs/design/exploding-offers.md`. Every pick and size is Claude's: proposed, not confirmed.

1. A date ends his place, or only what was added for it (a bigger number, a promise on his role).
2. He never says yes to a school that isn't first with him. A date lowers the lead that school needs; pride, short notice, a family that wants time and the visits he hasn't had raise it.
3. On the day the offer really ends, unless you gave more time. He or his family may ask for it once, and you answer.
4. Your class holds his place while the day runs.
5. A yes he was pushed into is softer for two months.
6. AI staffs set, move, keep and let slide their own on the same rules, and you hear of a rival's date in time to act.
7. High school recruits only: a transfer's window is his clock.

## 66. The coach system: ten attributes and the Headhunter (threads "Design the Headhunter coach's attributes", 2026-12-26, and "Build the Headhunter coach system", 2026-12-30)

Cain, 2026-12-30, 20:53 UTC: "I like the idea and i'm fine with implementing it now and removing the old [...] however i'll eventually finetune it or change it. Just make sure the old structure is removed and the headhunter is in, we'll eventually add different archetypes." The design is `docs/design/headhunter.md`; sizes are proposed, not confirmed, all in `crates/afm-engine/src/world/ten/sizes.rs`.

1. Your coach, and no other, has ten attributes, 1 to 20, and each moves one direct thing. 5 is weak, 10 ordinary, 16 overpowered and a few years away.
2. They grow by doing. The archetype sets only where you start and which two abilities you have.
3. Recruiting is no attribute. The Headhunter's First Call and Not Signed Yet are abilities, each with two upgrades you earn.
4. Your coach's ratings before it are gone. An older career's coach is turned into the ten on the first load.
5. The other five archetypes come later, one at a time.
6. Cain, 2027-01-01: "my new coach system was only meant for me, the user player. Never for the coaches in the game". The first build (PR #1760) had given the ten to every coach; the correction of 2027-01-01 gives the others back the ratings they had. What a coach you might hire shows is your staff's read of how well he teaches each room, recruits and runs a scheme, as before 31 December (Cain on a decision card the same day: "Your staff's read, as before").

## 67. A staff that carries the load (thread "Make delegating to coaches worth it", 2026-12-26 and 2027-01-01)

The spec is `docs/design/delegation.md`. Cain, 2026-12-26: no daily limit on his own talks, since near the portal it "could cause a player to leave"; yes to a grace month; "maybe we have been underestimating just how much delegation a head coach does", in scouting too; yes to a Calm or Full switch. Cain, 2027-01-01, on the eight questions:

1. The men who may leave come on one page: "agreed".
2. A coach you send never says yes on his own: "a quick text message pops up un screen, with the conditions and a button for me to say yes or no." Built 2027-01-02.
3. Your Negotiation and the sent coach's multiply: "Yes". His is an ordinary coach rating. The ten attributes stay Cain's alone (section 66, item 6). Built 2027-01-02 for every other program, and the same day for the coaches you send.
4. Your talk weighs less when repeated, more when rare: "Yes".
5. A man you never stop for loses nothing when his position coach looks after him: "agreed".
6. Finding out rival offers: "Own errand but a few hours instead". Built 2027-01-02.
7. A cap on errands a coach: "perphaps later for now no limit."
8. The calm first month first: "Yes" (built 2026-12-31).

## 68. Ask anyone anything and he tells you (thread "Get a straight answer from everyone", 2027-01-02)

Cain, as the Lions' head coach with no pick in 2026, asked his scouts and his GM whom to trade and got "I don't know. I'm not going to guess.": "if I ask a player something, they just tell me. If I ask a coach something, they just tell me. If I ask someone something, they just tell me, because this is unbearable."

1. Everyone in every live talk answers a direct question straight, with what he knows from the save, names, his own pick and the reason.
2. It replaces every rule that let a man hold back, dodge, lie or charge you for asking on a direct question (the table below).
3. Hidden ratings and potential stay hidden.
4. Two things stay private (Cain, 2027-01-02, "Keep those two private"): the number a man would settle for while a deal with you is open, and the plans of someone who works against you (another club's GM on the draft, an agent's bluff).

Claude's pick, proposed, not confirmed: in front of a room of players nobody says what the staff thinks of a man.

How it works: `docs/reference/how-it-works/live-talks.md`, "Ask anyone anything and he tells you".

## Superseded decisions

| Old | Replaced by | When |
|---|---|---|
| TypeScript web app (Claude's default, never confirmed) | Rust engine in a desktop app (Q49) | 2026-10-11 |
| Season calendar draft `season-calendar-and-pacing.md` ([T03]) | `docs/design/calendar.md` wherever they differ | 2026-10-14 |
| Live talks rule LT1: a typed line becomes one of today's choices (2026-11-07) | Section 22: the ear reads what you did, the game decides, the voice answers as him | 2026-11-14 |
| Q4: you coach the NFL only, college coaching later | One career that can start at a high school, a college or an NFL team | 2026-10-18 |
| Calendar draft: one potential step per checkpoint | Breakouts can lift a ceiling up to ~10 a year | 2026-10-10 |
| Calendar draft: at most 2 climax games, news held back 5 days | Climaxes only with real stakes, nothing held back (topic 8) | 2026-10-14 |
| Talk replies item 8: no title most common for staff and bosses, never open on "Coach," by habit (2026-11-19) | Section 48, item 5: he calls you what he'd really call you | 2026-12-10 |
| Live talks v3 5.4, question 3: his own ask from the coach's second line on (2026-11-15) | Section 48, item 6: his concerns wait for their moment | 2026-12-10 |
| "What this talk is to you (play toward it)" and "Play toward ... Push for it" (2026-11-15) | Section 48, item 7: his card follows the talk, not his goals | 2026-12-10 |
| "Say all of it, add nothing" for what he shares (2026-11-14) | Section 48, item 9: he chooses what to say (the game's decisions are still said in full) | 2026-12-10 |
| Lane N3's flat rule: a coach off your staff always says no to an ask (a build pick, never agreed) | Section 48, item 16: what he'll do comes from the man | 2026-12-11 |
| Lane N3's trust as the base of a player's yes to an ask (a build size, never agreed) | Section 48, item 17: your word is a yes from your own people | 2026-12-11 |
| Leverage and respect, "Respect": never by stock courtesy ("yes sir", "with all due respect") (2026-12-10, Claude's reading of Cain's "organic and natural") | Section 48, item 21: football's respect ("yes sir" and "Coach" as often as real ones say them, never every line) | 2026-12-11 |
| Original vs boosted potential on cards ("Q2: both") | Shown on trial and debug pages only (Q46) | 2026-10-11 |
| Five-star busts only start after signing | Scouts misjudging is also a small cause | 2026-10-11 |
| Q5 "A, realistic names" | Q11: real names everywhere, fictional toggle at new game | 2026-10-11 |
| League sim warm-up of about 15 seasons | 30 years of hidden history | 2026-10-11 |
| Q36 "not a play-drawing editor" | Plays topic 8: a full play designer | 2026-10-14 |
| Coach strictness hidden | Visible, coaches build a reputation for it | 2026-10-13 |
| Kicker and punter mental side small | Big, plus specialization by distance | 2026-10-13 |
| History on the quick model, engine from 2026 (Claude's proposal) | Every college game on the engine, history included | 2026-10-14 |
| World topic 2: no consequences for powerhouses | The infractions layer: state associations' cases (`docs/design/infractions.md`) | 2026-12-09 |
| World topic 8: tampering never punished | The infractions layer: tampering is a case at every level | 2026-12-09 |
| S5: the fastest 1 in 1,000 timed at a position becomes a 4-star (2026-10-26) | Section 50: owed 3 stars like the rest of the fastest 1 in 100; a fourth star comes from the services' own score | 2026-12-11 |
| Trial 3 fix list result "at most 6 titles" (measured on the stand-in) | 9 of 15 titles on the engine; physics fix needed | 2026-10-14 |
| Dynasty fix option B alone | B plus linked units | 2026-10-14 |
| Calendar topic 3, Claude's first deadline dates | The second, source-checked research | 2026-10-14 |
| Spring breakouts for two class years only | True freshmen, redshirt freshmen and sophomores | 2026-10-14 |
| Coach ratings overhaul, version 5 (`docs/design/coach-ratings-earned.md`, 2026-11-24) | Cain's own coach system: `docs/design/coach-system-guidelines.md` | 2026-12-04 |
| Section 22: two calls a line, "the ear reads, the game decides, the voice answers as him" (2026-11-14), on the rule of 2026-11-07 "the AI only reads your words and writes theirs; the game decides every outcome" | Section 54: one call plays the whole man, who thinks and decides as himself; the game keeps him true to the world. For typed talks with a key, kind by kind as each lane is built | 2026-12-17 |
| Live talks version 3, question 1: words land "inside today's caps" (2026-11-15) | Section 54: gone for what a talk decides; the world's own ranges stay | 2026-12-17 |
| Live talks version 3, question 3: his asks "built by the game" (2026-11-15) | Section 54: his concerns are his situation, and he raises them himself | 2026-12-17 |
| Section 25: how a line lands on each man is worked out by the game (2026-11-17) | Section 54: he reacts as himself; the record of how you talk, your reputation and AI coaches' side stay | 2026-12-17 |
| Section 41: "vague words are a promise of care" (2026-12-06) | Section 54: a promise of care only on your clear word | 2026-12-17 |
| "Heard as" reads every line you typed (live talks' core; shortened in section 32, 2026-11-19) | Section 54: it shows only what was booked | 2026-12-17 |
| Sections 40, 45 and 48: the parts that size a line, set his stance or steer him (2026-12-06 to 2026-12-11) | Section 54: what they read stays as his picture; those parts go for each kind as its lane is built | 2026-12-17 |
| Playtest bug 15, item 9: a good Power 4 starter has no reason of his own to leave (2026-11-13) | Section 57: he goes for real money or a bigger stage when his makeup inclines him so; being good alone still gives no push | 2026-12-22 |
| Decided, not yet built: 13 positions, 25 attributes in code | About 20 positions and 35-40 attributes (decided 2026-10-10) | open |
| A man you always walk past loses a little trust (coach's day, 2026-12-06) | Section 67, item 5: not when his position coach looks after him | 2027-01-01 |
| Live talks v3, four ways he tells it: straight, partly, a dodge or a lie, by trust and stake (2026-11-15) | Section 68: he tells you all of it | 2027-01-02 |
| Personal talk: too deep too soon costs trust, and asking again reads as not listening (2026-11-17) | Section 68: what you ask he tells, and tells again | 2027-01-02 |
| Talk direction item 3: pushing past a stronger man's lead costs trust, a question included (2026-12-11) | Section 68: never on a question; a demand still does | 2027-01-02 |
| References: his agenda talks a man up or down (2026-11-17) | Section 68: what he really thinks, only his eye can miss | 2027-01-02 |
| Live talks v3, N7 finding 2: asking again wears his patience, faster or slower by your Relationships (2026-11-15) | Section 68: asking wears nothing | 2027-01-02 |

[T00]: transcripts/00-project-chat.md
[T01]: transcripts/01-map-afm-repo-toward-the-football-sim-goal.md
[T02]: transcripts/02-build-the-player-potential-and-development-model.md
[T03]: transcripts/03-design-the-season-calendar-and-pacing.md
[T04]: transcripts/04-trial-5-league-sim.md
[T05]: transcripts/05-trial-6-final-build.md
[T06]: transcripts/06-rewrite-engine-in-rust.md
[T07]: transcripts/07-full-spec-to-github.md
[T08]: transcripts/08-real-world-dataset-check.md
[T09]: transcripts/09-real-world-data-research.md
[T10]: transcripts/10-world-spec-to-github.md
[T11]: transcripts/11-build-the-world.md
[T12]: transcripts/12-coach-promotions-and-team-growth-check.md
[T13]: transcripts/13-section-3-match-engine-design.md
[T14]: transcripts/14-match-engine-spec-to-github.md
[T15]: transcripts/15-build-the-match-engine.md
[T16]: transcripts/16-section-4-calendar-design.md
[T17]: transcripts/17-world-trial-3.md
[T18]: transcripts/18-plays-and-tactics-design.md
[T19]: transcripts/19-calendar-spec-to-github.md
[T20]: transcripts/20-account-move-handoff.md
[RM]: raichel-messages.md
