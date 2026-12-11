# Group meetings that feel alive

2026-12-10, thread "Make group meetings feel alive", from Cain's first team meeting at South Carolina. Design only; built in lanes GM1-GM5 (below), each in its own thread.

## Why

Cain: "build me a proposal to make group meetings feel more responsive, immersive and meaningfull" (2026-12-10, 21:07 UTC), with a screenshot of his first team meeting at South Carolina. The room was 116 players. He typed three lines: a warm hello that asked how everyone was feeling, a blunt line ("our record the last few years is fucking disgusting. I believe we're gonna turn that the fuck around") and "Any questions for me?".

What the screen showed, and why (traced on main 1ce62bf):

1. **Every player wore the same badge, "Nodding".** TreVaughn Callins wore it too, right after he said "We've heard promises from this building before". The badge reads only the last line (`Open.takes` is replaced on every room line, `talk/store.rs`). "Any questions for me?" warmed everyone by a hair, and `crowd::tag` calls anything over 0.005 "Nodding". The room read (`crowd::read`) needs 0.01 to count a man as moved, so the same hair read "hard to tell how the room took it" in Heard as.
2. **The scene said the opposite of what happened.** On the blunt line Heard as said "the quarterbacks stung; the running backs stung; the room is split". The scene said "The quarterbacks nod along. The running backs nod along. Jesus Ferguson is nodding hard." On balance the room took the line a little badly. But `crowd::read` names a position room only when it went the other way from the room, and it drops the room's own read once it names any group. So every word on the screen was about the men who liked it. Heard as names the kind of hit (`how_word`: "stung") without its direction, so a quarterback a sting fires up reads "stung" too.
3. **The second man didn't know what the first said.** TreVaughn was skeptical. Then PB said "TreVaughn said it first, and I'm saying it too" while agreeing with the coach. The second man's card (`live_talk/persona/talk.rs`, `Second`) carries only "TreVaughn Callins answered the coach first". It is built before the first man's line exists, so it can't carry his words or which way he leaned.
4. **Asking the room got silence, in the same words.** In a full room only a leader may speak, and only out of worry: his mood under water or your line stinging him (`crowd::voices`, `WORRY`, worry x boldness x (0.4 + trust) x 0.35 against a bar of 0.2). A leader in an ordinary mood can't clear it. The open floor never reads what is at stake for the men, and nothing sits between one man speaking and dead silence. The men "with something on their mind" stay nameless, and at most one of them books a talk the next day (`crowd::held`).
5. **116 men, two voices.** A line lets at most two men speak (`voices`, `second`). Everyone else is a group summary and at most one man by name, who can only be "nodding hard" or "staring at the floor". The opening sets the room well (`takeover::team_meeting_open`: the captain front row with his arms folded, the old coach's men together), and nothing after uses it. A leader who speaks for the room is played with nothing of his own: no standing, no history with you, no wants (`cards.rs`, `group`; the talks audit of 2026-11-16 took them off so a spokesman wouldn't ask for his own role).
6. **The meeting left nothing behind.** Picking one of the five messages runs `takeover::team_effect`: each man's trust, mood and lean toward the portal, your boss's bar on "win now" (`mine.expectation`, read by `boss::public_bar`), and a summary ("N players warmed to you, M cooled, and K started looking at the portal", who's with you and who isn't). Typed (with a key, the Ideas list replaces the five messages), the meeting moves trust and mood line by line, which the portal's day read uses later (`stay_read`). It sets none of the meeting's own marks and ends with no summary (`talk::end` closes a group scene with `s.end()`).

## Agreed by Cain

- The problem: "partially, i'm reserving judgment until you give me a proposal" (21:28 UTC).
- The proposal's ten items, Claude's fixes and screen picks, and the build order GM1-GM5: "agree on all" (21:47 UTC).

Two items change earlier agreements: item 1 replaces decisions section 30's item 7 "a big room stays quiet" with "a big room asks little, and its seniors ask", and item 7 replaces "a man who held back may come to your office" with every man who held back. Item 5 changes the spokesman's card from the talks audit of 2026-11-16 and keeps its guard.

Every size below is Claude's: proposed, not confirmed.

## Real life

- Mostly the coach talks. A quarterback said Jim Tressel's first Ohio State meeting in 2001 was "a time to listen" ([ESPN](https://www.espn.com/ncf/news/2001/0118/1024833.html)). At BYU players grabbed for their hats and sat up straighter when Kalani Sitake walked in ([Fox](https://www.foxnews.com/sports/sitake-and-his-staff-set-tone-for-future-in-first-meeting-with-players.amp)).
- The room still answers: a "yes sir", a laugh, a look between teammates, a senior asking what's on everyone's mind. What a player wants to know after a change is what the change means for him: his position coach, the system, his job, the bowl, his money, when work starts. The personal questions wait for the coach's office, and a new head coach meets every player alone in his first weeks.
- The stakes sit around the meeting. When Charles Huff left Marshall for Southern Miss on a Sunday in December 2024, at least 25 Marshall players were in the portal by Thursday ([ESPN](https://global.espn.com/college-football/story/_/id/42938883/new-marshall-coach-tony-gibson-recruiting-own-portal-players)).
- The word gets out the same day. Tennessee's players posted their support for Josh Heupel right after his first team meeting ([SI](https://www.si.com/college/tennessee/football/watch-tennessee-players-share-first-impressions-of-josh-heupel)). The Falcons posted Raheem Morris's day-one speech themselves ([SI](https://www.si.com/nfl/2024/04/03/raheem-morris-falcons-first-team-meeting)).
- High school: coaching guides tell coaches to cover playing time at the first team meeting ([NFHS](https://nfhs.org/stories/playing-time-should-be-addressed-before-start-of-season)).
- NFL: a club with a new head coach starts its voluntary offseason program two weeks before the rest and gets one extra veteran minicamp ([NFL.com](https://www.nfl.com/news/10-teams-with-new-head-coaches-kick-off-voluntary-workouts-this-week)). The game already holds the first full meeting then (`takeover::schedule`, `dates.offseason_new_coach`).

## The ten items

### 1. Questions come from what's at stake

When you open the floor (`crowd::asks_room`), a man asks about what the moment means for him, read from what the game knows about him: his fact sheet (`claims::player`), the points most on his mind first.

- **A room question** is a point several men in the room share: at least 3 men in a full room, 2 in a position room or the council (proposed). The kinds that can be asked in front of others are the team's own: the new head coach and his plans (`NewCoach`), a position coach's future while you haven't decided on him (new: the holdovers you haven't kept or let go, from the takeover file), a new position coach (`RoomChanged`), the system (`NewSystem`), open jobs and the chart (`ChartMove`), the season just ended (`SeasonEnded`), what's next (the bowl or the opener, `team_rooms::arrival`'s `ahead`), when work starts (the calendar's next phase), a promise to the team (`PromiseOpen`, `PromiseBroken` made to the room), a teammate's suspension or a rule broken (`RuleBreak`), last week's game (`BigGame`, `BadGame`), NIL and revenue share at your program (the NIL desk).
- **What stays in your office:** whatever is his alone: his money (`Pay`, `MoneyLost`), the portal and wanting out (`Portal`, `WantsOut`), his body (`Hurt`, `Back`), his grades, his family (`SickParent`, `Death`, `Divorce`, `Birth`, `Homesick`), his own job and snaps. He never asks it in front of the room.
- **Who asks:** among the men who share a question, the one with the most riding on it: his stake (the point's size times its freshness) x his nerve (`crowd::bold`) x his standing in this room x (0.4 + his trust in you). Standing in a full team room: a captain 1.0, a senior or veteran 0.8, a starter 0.6, anyone else 0.3; in a position room or the council, 1.0 for everyone (proposed). The bars stay today's (0.2 in a full room with `BIG_ROOM` 0.35, 0.08 in a small one).
- **How he asks:** his mood and trust set the tone, inside the respect every talk keeps for the head coach (`talk::leverage`, the respect bands). A man who trusts you little asks with an edge; a man past his walk-out point doesn't ask.
- **How many:** the floor stays open while the next question clears the bar, at most 3 in a full room and 5 in a small one (proposed). Each question wears the room's patience like a line. With nothing shared at stake, the room stays quiet, as it should.
- **Example:** today "Any questions for me?" gets silence unless a leader is already miserable. After: Justice Greene, a senior captain whose position coach you haven't decided on: "Coach, is our d-line coach staying? The whole line wants to know."

### 2. An answer counts for everyone who shares the question

The men who share a question become a group for the answer, as `crowd::expand` treats a position room. The ear reads the answer (`ear::Reading`): a straight answer lands on that want for each of them, a dodge costs a little with each, and an answer with a day ("I'll tell you by Friday") is a promise with a date (promises in your own words, `world/folk/parts/`), judged on its day for each man it covers (`crowd::covers`). Each man's share is sized as a line to the whole room on that thing (`group::ROOM_WEIGHT`, 0.5), on his own makeup and inside his chip range (`hits::size`, `hits::cap`).

- **Example:** "He's staying" reaches all nine defensive linemen. Let him go next week and it's a broken promise to all nine.

### 3. A question you leave open stays open

A question dodged or put off is kept with the men who share it and the day it was asked (proposed: on the saved talk's room, `talk/store.rs`, or a small store of its own). Each week it weighs on each of them, -0.01 mood a week for up to 8 weeks (proposed), until it is answered: in another meeting, in a one-on-one (the ear hears the answer), or by the fact changing (keeping or letting go the coach answers "is he staying?"). The mood is what the portal's day read already uses (`stay_read`), so silence counts where it should.

- **Example:** you never answer the d-line. Three weeks on they're still asking each other, and one of them leans toward the portal.

### 4. Body language tells the truth, with some noise

Every man in the room shows how he's taking it. The sign comes from his take on the last line and on the meeting so far, his mood, his trust, his lean toward the portal (`cal.lean`) and his ties to the old coach (`takeover::tie_to_old`). His makeup sets how much shows: each standard deviation of professionalism hides about 30% of it, temper and ego show more (proposed). A roll per man per meeting adds noise (about 0.3 of the signal, proposed). The same sign can have different causes, taken from his sheet: a man on his phone may be checking the portal or texting about a sick parent.

- **The signs** (proposed): leaning in, nodding, still, arms folded, eyes on the floor, a look at a teammate, hood up, phone out, watching the captain. A man who hides it well "gives you nothing", which is a read too.
- **Where it shows:** each man's row in the room list (GM1 leaves a place for it) and, for the men who stand out, the scene's line after each of yours.
- **Example:** a backup safety keeps checking his phone through the meeting; the captain hasn't unfolded his arms.
- Everyone sees the same room: no rating of yours reads it.

### 5. The man who speaks for the room speaks from his own story

A leader answering for the room keeps his own standing (`talk::standing::words`), his history with you (`talk::between`), his makeup and his ties to the old coach on his card, beside the room's history with you (`between::room`). The guard from 2026-11-16 stays: he speaks for the room and never asks about his own role, snaps, money or contract in front of it, so his own wants and his hand (`talk::leverage`) stay off. He stays respectful to you unless what's between you is nasty.

- **Example:** today TreVaughn says "We've heard promises from this building before". After, as a fifth-year senior the old coach recruited: "I've been here five years, Coach. Three coordinators. We've heard it. We'll see who's still here in March."

### 6. The meeting moves who stays, typed or picked

When a typed group meeting ends, each man's take on the whole meeting (the sum of his trust and mood hits over its lines) moves his lean toward the portal the way the five messages do (`takeover::team_effect`). A man who warmed past 0.03 leans x0.95, one who cooled past -0.03 leans x1.08, and a line that tells the room some of them won't be here leans the old coach's men and the unprofessional ones x(1.25 + 0.4 x tie). Only college players with a lean, with each reason in his lean's history (`cal.lean_events`). The first meeting counts in full; any later team meeting at the chips' own weight, 0.5 less 0.22 for each recent talk said the same way (`talks.rs`, the team talk). The trust and mood the chips move are already moved line by line, so only the lean is added. "Win now" raises your boss's bar only once it's public (item 8).

- **Example:** at Marshall in 2024, at least 25 players were in the portal within four days of the change. Your first meeting moves who's in it that week.

### 7. Everyone who held back comes to you

Every man who held back (`Voices.held`, today the top 3) and trusts you at least 0.35 (today's bar) comes by your office over the next 3 days (proposed), with the question he held. He comes through the people-coming store (`persona::coming::comes`) once it's wired, else as today's scene. At most 5 a meeting (proposed). The rest take it to their position coach, whose note reaches your inbox the next day ("Three of my guys asked me about the strength program").

- **Example:** after the meeting, the backup safety on his phone asks to see you tomorrow. He wants to know if there's a place for him.

### 8. The word gets out

After the meeting, how the room felt travels, by each man's take and the meeting's loud moments: a rant (coach voice's heat and language), "some of you won't be here", a walkout, a promise to the room, a room that split.

- **Families:** each man's family hears his version the same day.
- **Recruits:** a recruit who talks with your players (a visit's host, a teammate from home, your players as tellers, `ground/from_away.rs`) hears what the room thinks of you.
- **The press:** the beat writer's sources (leverage lane LV8, `folk/press.rs`) hear the gist when the room felt strongly, and a story can follow. Your exact words get out only now and then: a recording in about 5% of loud meetings (proposed).
- **Your boss:** a public "we win now" raises his bar (the chips' +0.25 on `mine.expectation`), only once it's public.
- **Example:** a meeting the room loved helps your recruiting and your press; one that split the room becomes a story by Friday.

### 9. The men who weren't there hear it secondhand

The room is the men who are really there. A college man in rehab away from the building or already in the portal, a high school kid at another sport's practice (`OtherSport`), an NFL veteran who skips the voluntary program: each hears it from his closest teammate who was in the room (`crowd::closeness`), at half that teammate's take and in its direction (proposed), through item 8's step.

### 10. Your position coach speaks in his room

In a position room meeting the position coach (`Seat::YourStaff`, `crowd::position_coach`) is a voice: he backs you and adds his own detail from his room's facts, or stays cool if he's a holdover still tied to the old coach (his mentor, `takeover::first_impressions`). He never contradicts you in front of his players unless what's between you is nasty. His backing adds his bond with each man x 0.2 to how your line lands with him (proposed; bonds from `folk/bonds.rs`). In the full team meeting your staff stand along the wall, and their faces are part of the read: a holdover's face when you talk about the old coach. This closes the gap "The position coach in a position room doesn't speak".

## At each level

- **High school:** playing time and who starts, the offense, summer workouts and 7-on-7, whether college coaches will come and see them. The first athletics period in the field house bleachers (`takeover::schedule`).
- **College:** the position coaches, the system, open jobs, the bowl game, NIL and revenue share, when workouts start.
- **NFL:** the first full meeting at the start of the offseason program. Veterans ask about the scheme, the schedule and competition; rookies never speak in front of the room.

## Claude's picks (fixes and the screen), Cain's to change

- **One read.** The scene and Heard as always say the same thing. The room's overall read comes first, then the groups that stand out either way. Heard as gives a hit its direction: "stung" when it hurt, "fired up" when a sting fired them up, and the same for each kind.
- **The second man hears the first.** His card is built after the first man's line is in, with his words and which way he leaned, and he backs him or pushes back by his own take. Still at most two replies a line (decisions section 30, item 5).
- **The list becomes the room.** Seated by position room, with leaders and seniors marked and the old coach's men together as the opening describes. Each badge says where he stands after the whole meeting so far, with his body language (item 4). One bar for the list and Heard as.
- **The room answers together.** A line that calls for an answer from the room ("how's everyone feeling?", "you with me?") gets one by how many are with you and the room's heat: a loud "Yes sir!" from the front, a scattered "Good, Coach", mumbles, silence. A joke gets a laugh or groans. Short calls from bold men who feel it ("Let's go!") or a muttered "here we go" from a cold one. These are the room's sounds, not replies.
- **No repeats.** No narration line repeats within a meeting.
- **Ideas fit the moment.** A first meeting suggests who you are, your standards, your staff and when you start; after a loss, other things (`view::room_ideas`).
- **A summary when it ends,** however it ends: who warmed to you, who cooled, who you'd guess is looking at the portal from what you saw, every promise and to whom, the questions left open, who's coming to see you.

## What stays apart

- How a talk ends and one talk at a time: the lane "Wrap up a talk before a new one" (PR 1033). Its rule leaves rooms of people out (its own pick, proposed). GM1's summary runs on the room's own end step, whichever way the meeting ends.
- Staff rooms answer through `coaching::answerer` and are not changed here.
- Talks that weigh what you say, lane WA4 (the weighing in team rooms), changes how a room hears a claim. GM2 and WA4 touch the same ear: never run them side by side.
- Your coach's ratings: nothing here reads them.

## Your meeting, replayed

Names from Cain's screenshot; the details are made up to show the shape.

> **You:** "...how is everyone feeling?"
> A scattered "Good, Coach" from the front rows. The back stays quiet. TreVaughn hasn't unfolded his arms.
> **You:** "...our record the last few years is fucking disgusting..."
> The quarterbacks and backs are fired up. The defense isn't: it was their record too. *Heard as: fired up the quarterbacks and backs; stung the defense; the room is split, leaning against it.*
> **TreVaughn:** "I've been here five years, Coach. Three coordinators. We've heard it."
> **PB:** "Nah, T. He's right. We were bad. Somebody had to say it."
> **You:** "Any questions for me?"
> **Justice Greene:** "Is our d-line coach staying? The line wants to know."
> Two receivers trade a look. A backup safety keeps checking his phone.
> **When it ends:** three men book time with you this week, and by Friday the beat writer hears the new guy came in hot.

## Lanes

One thread each. Every lane replays the team facet on the real model before it merges (`replay_tests.rs`, `AFM_REPLAY=team`, with lines to groups and an open floor) and updates `docs/reference/how-it-works/live-talks.md`, "Group talks as a room".

| Lane | What it builds | Code | After |
|---|---|---|---|
| GM1 | Claude's picks: one read with directions, the second man hears the first, the list as the room with badges for the meeting so far, the room's sounds, no repeats, ideas by moment, the summary | `crowd::read`, `tag`, `talk/store.rs` (`takes`), `live_talk/persona/talk.rs` (`Second`, `voice_step`), `view.rs` (`room_block`, `room_ideas`), the room's end step | Nothing |
| GM2 | Items 1-3: room questions from the fact sheet, the answer for everyone who shares it, open questions that stay open | `crowd::voices`, `claims::player`, `crowd::expand`, `crowd::covers`, the ear's answer read | GM1; never beside WA4 |
| GM3 | Items 4-5: body language, the spokesman's own story | a new `crowd` read for each man's sign, `view.rs`, `cards.rs` (`group`) | GM1 |
| GM4 | Items 6-9: the lean, everyone who held back, the word gets out, the men who weren't there | `takeover::team_effect`'s rule on typed meetings, `crowd::held`, `persona::coming`, `folk/press.rs`, families, recruits' tellers, `group::in_room` | GM2 (the held questions) |
| GM5 | Item 10: your position coach speaks, your staff in the room | `crowd::voices`, `group::room`, `bonds.rs` | GM1 |

**GM1 built 2026-12-11** (PR 1040, thread "Build group meetings lane GM1"; how it works in `docs/reference/how-it-works/live-talks.md`, "Group meetings GM1"). Replayed twice on the real model with Cain's first meeting as its own facet (`first_meeting`) and the team facet. The first run found the second man's card told him the captain "pushed back on the coach" (the room's read) when the captain said "Nobody in here is arguing that, Coach", so the build changed one pick: the second man hears the first man's own words, and the game puts no label of its own on which way he leaned; the first man's lean only picks who speaks second (proposed, not confirmed). An open floor still gets one "Nobody says a word" a meeting until GM2.

**GM3 built 2026-12-11** (PR 1084, thread "Build group meetings lane GM3"; how it works in `docs/reference/how-it-works/live-talks.md`, "Group meetings GM3"). Items 4 and 5 as agreed. The details the items left open were picked under Cain's night proxy (the most realistic option), each proposed, not confirmed:

- **The signs and their order.** Phone out first (his mind elsewhere: the portal for a college player who could still leave, or the life point most on his mind from his fact sheet, whichever weighs more), then hood up (only a guarded man a standard deviation or more under the middle in professionalism, and only when he's strongly cold: one or two in a room; a man a line stung looks at the floor instead), then arms folded or eyes on the floor (guarded, or hurt by a line that stung him or by his own low mood), leaning in, nodding (only to something said: nobody nods before your first word), "gives you nothing" (a man who shows 55% or less of what he feels), watching the captain (a freshman or rookie with nothing of his own to show, one in two), still. A look at a teammate rides on his sign: two men of one position room the line moved the same way, about one line in three, three looks a line at most in a full room.
- **What goes into it.** The meeting so far x 4 and the last line x 2, his trust over the middle, half his mood, his ties to the man you replaced x 0.15; the phone from his portal lean x 0.4 and his life point x 0.3, put away by half of what the meeting warms him. Temper shows 20% more a standard deviation and ego 10% more, beside the spec's 30% hidden for professionalism.
- **Spoken to by name.** A man you speak to by name puts his phone away and his hood down for the rest of the meeting; a line to the room or his group doesn't.
- **The scene.** After the room's read and its sounds, at most two men a line who stand out most (a sign that just showed or just went, one he holds, a look, the freshmen watching the captain; a leader counts half again), never a man who answers the line and never a sentence the meeting has heard. In a full room a man named for the first time comes with who he is ("a backup safety").
- **The opening.** The first meeting's captain sits as his own sign says, the same sign his row shows, in place of the fixed "arms folded".
- **His own card.** The man who answers carries his own sign and its cause, never to describe it, and says why only if you call him on it.
- **The summary's guess** at who could be looking at the portal reads what you saw (men who walked out, phones, hoods, folded arms that showed strongly; eyes on the floor is a man who took it hard, not one on his way out), so it can be wrong as a real coach's guess can.
- **Item 5 in every talk.** A player's history with you now carries his years here, the head coaches, his side's coordinators and the position coaches he has played for, and his ties and bond with the man you replaced, in his one-on-ones as well as in front of the room (one history). The spokesman keeps his standing, closed by one line that it only colors how he speaks for the room (the 2026-11-16 guard), and a stake that he speaks as himself; his wants and his hand stay off.
- **GM1's read names nobody by a hidden take.** GM1 named one man by his hidden take in the read ("Jones folds his arms"); a man by name now comes only from what he shows (GM1's own lesson: never label a man's public stance from hidden hits).

**GM3 on the real model.** Replayed four times (`first_meeting` and the team facet, with lines to the defense, the offense, one man by name, an open floor and an end; the replay's roster now has its seasons under the man you replaced, as a real roster's are). Run 1 put 10 hoods up in a room of 45, said "leans forward" twice on one line, and its summary guessed the men looking at the floor were looking at the portal: the hood now needs a guarded man a full standard deviation under the middle in professionalism and a stronger chill (-0.3), two men on one line are said in two ways, and eyes on the floor are left out of the guess. Run 2 still had 4 hoods after a line that stung the room: a hurt man looks at the floor, only a guarded one shuts you out. Its spokesman's card carried his own story ("3 seasons here, all of them under" the man you replaced, one of his guys, and what the room saw of him: looking at the floor), and the captain who opened with his arms folded unfolded them after a warm hello. Run 3 had no hoods and no words twice, but named one man's eyes on the floor three lines running: a sign a man holds is now said once. Run 4, over main with WA4 merged in, said each held sign once and had 3 hoods after a line that insulted the room, but five men walked out on "Some of you quit in the fourth quarter. If you don't want to be here, the door's right there.": the walk-out read counted the room's own share and how the line was said, against the room's own rule (group talks, item 6) that a hard word to the whole room sends no one out, so now only what hit him himself or his group counts. Left as it was: the second man still often opens "Blake's right" (GM1's gap, the voice's openers rule reads exact words only). Run 5, over main with GM5 in (your staff along the wall), said each held sign once and sent no one out on the door line, and the man asked by name to lead the d-line answered from his own story ("I'm a linebacker, sir, and I've been one for two seasons"); but the next line said he "still hasn't looked up", so a man who answers a line is kept as looking at you after it, and whatever he shows next starts new (`store::advance`). One defensive starter walked out on "every one of you earns his spot back starting Monday", a line to his group: the walk-out reads his group's hits and his boiling point, unchanged by GM3, and one replay can't size it (`GAPS.md`).

**GM5 built 2026-12-11** (PR 1078, thread "Build group meetings lane GM5"; how it works in `docs/reference/how-it-works/live-talks.md`, "Group meetings GM5"). Its open details were taken under Cain's night proxy, listed below as "Proxy picks, GM5". Replayed on the real model (Claude Haiku 5.5) four times, with a new facet, the defensive line's room (`position_room`, and `position_won` once its coach has come round), and the team facet. The first run found the coach never spoke: the ear heard "you got pushed around in the run game" as each man's pride rather than the room's, and "Coach, what did you see from this group last year?" as a question to the room. So a line that reaches more than half the men counts as said to the room, and the ear is told the head coach calls his assistants "Coach" (picks 1 and 7). The third run found his card told him the coach had answered his question (a player's was on the table) and called the meeting a talk alone; both are off his card now.

**GM2 built 2026-12-11** (thread "Build group meetings lane GM2"; how it works in `docs/reference/how-it-works/live-talks.md`, "Group meetings GM2"): items 1 to 3 and the proxy pick "a line to one man is his" below, in `world/folk/persona/floor.rs`. The night proxy's picks for what the items left open, each proposed, not confirmed (Cain to confirm):

- **The room's own stakes, sized.** A coach you took over and haven't decided on weighs 0.8 x (0.75 + 0.5 x closeness) on the men he coaches, a coordinator 0.75 of that on his side. You, new, weigh 0.5 on every man for 45 days after you take over, fading to half, more for an ambitious man. At a college in the NIL era, the NIL money (and the revenue share where your school shares it) under the new staff weighs 0.45, more for a greedy man. A game lost weighs its point's size on the men who played and 0.6 of it on the rest. A teammate's suspension or team rule broken weighs half on the men at his spot, never on him.
- **The chart is the room's question, a man's own job isn't.** "How the depth chart gets set from here, and whether every job is open" can be asked in front of the team; "where do I stand?" waits for your office.
- **Asking again.** A man who already asked this meeting asks again at half, once for each question.
- **His tone.** An edge the men behind him share, still with a player's respect for his head coach, when his trust in you is under 0.35 or his mood -0.35 or lower; plainly and at ease at trust 0.6 or more and mood -0.1 or more; else respectfully and directly.
- **The floor closes** on a line that moves the meeting on (a request, a decision, an offer, a commitment, an invite, a threat or a goodbye); asking the room again opens it again.
- **Held back** stays GM1's read (mood and how the line took him): a question the room shares is asked for the room and sends no one to your office.
- **A dodge** costs each man who shares the question a room line's share, 0.5, of a dodge to his face.
- **A question left open** is kept in a store of its own (`Memory.left`), and its weeks add to one dated reason a man (one entry in his history, not eight). In his one-on-one it is on his card at 0.9, and a line that takes it up answers it for him.
- **An answer takes the question up** when it isn't a dodge and does something beyond a question, a hello or a goodbye, or lands on something narrower than the room as a whole. "Anything else?" heard as a sting on the team answers nothing (from the real-model replay).
- **An answer for the whole staff.** When the question is about a coach you took over and your answer speaks of the whole staff ("every coach", "all the coaches", "this staff"), it answers every man's question about his own coach: it reaches each of them on his own group, no man asks about his own coach after it that meeting, and none of those questions is left open (from the real-model replay: "I'm meeting with every coach on this staff this week, and I'll tell you who's staying by Friday", then the quarterbacks asked about their coach).
- **Never about his coach in front of him** (found merging with GM5, which puts your staff in the room). A man doesn't ask whether a coach you took over is staying with that coach in the room: in his position room, with the coach at the board, the question waits for your office; at a full team meeting, with your staff along the wall, the men waiting on their coaches ask one question about the staff as a whole ("what happens with the staff, and whether their coaches are staying on"), and any answer to it answers every man's coach.
- **Other rooms.** Rooms that aren't your players' (parents, feeder coaches) keep GM1's floor.
- **A line to one man** calls him by his first, last or full name at its head (at most three words before the first comma, colon or dash). The room's and the groups' hits move to him (a want of the room's on his own want, else his pride), unless the line has hits on him already, speaks to more than him ("all of you", "everybody", "the team", a group's call-out) or two men in the room share the name.

## Sizes (proposed, not confirmed)

| What | Size |
|---|---|
| Men sharing a point for a room question | 3 in a full room, 2 in a small one |
| Standing to ask in a full room | captain 1.0, senior or veteran 0.8, starter 0.6, others 0.3; 1.0 in a small room |
| Questions an open floor yields | at most 3 in a full room, 5 in a small one |
| An answer's share for each man who shares the question | `ROOM_WEIGHT` 0.5 of a line to him |
| An open question's weight | -0.01 mood a week, up to 8 weeks |
| A coach you haven't decided on, on his men | 0.8 x (0.75 + 0.5 x closeness); a coordinator 0.75 of it |
| You, new, on every man | 0.5 for 45 days, fading to half |
| The NIL money under a new staff | 0.45 |
| A game lost, on a man who didn't play | 0.6 of the point |
| A teammate's trouble, on his position room | half of it |
| A man who already asked, asking again | half, once for each question |
| A dodge, for each man who shares the question | 0.5 of a dodge to his face |
| An open question on his card in a one-on-one | 0.9 |
| Body language masking | 30% hidden per standard deviation of professionalism; noise 0.3 of the signal |
| The lean from a typed meeting | `team_effect`'s factors; first meeting 1.0, later ones 0.5 less 0.22 a repeat |
| Men who held back who come | trust 0.35 or more, at most 5, over 3 days |
| Exact words recorded | about 5% of loud meetings |
| A man who wasn't there | half his closest teammate's take |
| A position coach's backing | his bond with each man x 0.2 |
| A holdover tied to the old coach stays cool | while his trust in you is under 0.5 (proxy pick) |

## A line to one man is his (night proxy pick, agreed 2026-12-11)

From Cain's captains' room screenshot (2026-12-11, about 00:00 UTC: "addition to already proposed fix for talks, see if it matches"), question 3 in the thread "Make talks human, not checklists" (`docs/design/talk-direction.md`, section 12). Cain was asleep, so it was taken by his night rule (the most realistic option); he confirmed it at 11:16 UTC ("it's fine"). Built in GM2.

- **What changes:** in a room, a line said to one man by name lands on him. The others hear it as said to him (a captain praised in front of the room, a man called out), not as said to each man in his group.
- **Example:** "TreVaughn, I want you leading the linebackers in the weight room" is TreVaughn's. The other linebackers hear that he has been given the room; none of them hears it as his own job.
- **Why:** the ear hangs the hit on the man's group, and `crowd::expand` gives every member of it the hit (`persona/crowd.rs`, `aim`, `expand`).
- **Lane:** GM2, which already reads `crowd::expand`. Sizes proposed, not confirmed.

## Proxy picks, GM5, 2026-12-11 (Cain to confirm)

Cain was asleep, so his night rule applies: the most realistic option, Cain to confirm. Sizes proposed, not confirmed.

1. **When he speaks.** In his room's meeting, on a line you say to the room (the ear hears it as the room's or a group's, or it reaches more than half the men) that moved the men by the meeting's bar (`MOVED`). Not on a question to someone by name, an open floor, a line to one man or a few, and not two lines running. Real position coaches back the head coach on his big points and keep quiet on the rest.
2. **He goes first, then one man.** When he speaks, the man the room picks answers after him, hearing him; no second man that line, so still at most two replies a line.
3. **What "stays cool" is.** A holdover who came up under the man you replaced (his mentor) stays cool while his trust in you is under 0.5: he says nothing, and the scene shows it on his face ("He lets that go by. He doesn't add a word."). In front of his players a holdover doesn't argue with his new head coach; silence is how it shows. His first impressions start him at 0.35 + 0.1 x your fit, so he comes round by what passes between you.
4. **Against you only when it's nasty.** His trust at 0.2 or under (`Respect::Worn`, the leverage design's line): he says in one short sentence he doesn't see it your way, without cursing at you or making a scene.
5. **His backing's reach.** Bond x 0.2 scales each man's own take on that line, in its own direction: a line that went over goes further, one that didn't is softened. Against you, the other way. Only on lines he speaks; the caps still hold.
6. **What he says.** His own words, never yours repeated, with one detail of his own from his room's season (a man's name, a number, what the room will work on) when one fits; one or two sentences. Never his own job, contract or future in front of his players.
7. **A question to him is his.** "Coach, what did you see from this group?" in his room goes to him. The ear is told the head coach calls his assistants "Coach", never his players.
8. **Who stands along the wall.** At a full team meeting: a college staff's coordinators and position coaches, an NFL club's coordinators and a high school's (the coaches the world keeps as people). They aren't counted among the men, answer only when asked by name, and the list shows them under "Your staff" with each man's job and, for a holdover, "Came up under" the old coach.
9. **Their faces.** At most two staff faces a line in the scene, after the room's read: a line about one of them on his face; a line about the man you replaced on each holdover who came up under him (a small nod when it's warm; when it's hard, a jaw that sets on a professional man and a face that hardens or arms that fold on the rest); a cool coach at the board. Never the man who answers, never a line twice.
10. **What a line about them does.** A line about one of your staff, or about the old coach (felt by each holdover who came up under him, on his pride), moves his trust in you inside the limits for the people in your building (`office::cap`), as it would if he heard it in your office.

## Proxy picks, GM4, 2026-12-11 (Cain to confirm)

**GM4 built 2026-12-11** (thread "Build group meetings lane GM4"; how it works in `docs/reference/how-it-works/live-talks.md`, "Group meetings GM4"). Items 6 to 9 as agreed. The details they left open were picked as the most realistic option, each proposed, not confirmed:

1. **When it happens.** Once, when the meeting ends, on each man's take on the whole meeting (GM1's badge), for your first team meeting, a team talk, a position room and the council; never a game day's locker room. A meeting you walk away from without ending carries nothing out, as its summary doesn't.
2. **The weight of a later meeting.** A position room and the council count at the team talk's weight (0.5 less 0.22 for each of the last four team talks said in the same tone), the tone read from the meeting's own manner. Only a team talk adds to the tones a room has heard.
3. **"Some of you won't be here."** An ultimatum to the room, your word that a man's future isn't here, or a threat the room or a group heard.
4. **Who comes first.** The most bothered man who held back first (his low mood plus five times what the meeting cost him), the five who trust you enough over three days (1, 1, 2, 2, 3), each with what weighs on him most from his fact sheet, else where he stands. A man already on your calendar counts as one of the five.
5. **The position coach's memo.** One a coach, at 8:05 the next morning, naming his men and the subject most of them came about. A man with no position coach on your staff (a high school without one) says nothing more.
6. **Families.** The same day, half the man's take, for college and high school players; an NFL man's family isn't in the building's trust.
7. **Recruits.** At a college only: a recruit holding your offer from the same high school as a man who was moved hears that man; one whose brother plays for you, or who visits within a week, hears the room's mean. A point on the people at 0.3 of the take inside one point's range, so the best point on the people still counts first.
8. **The press.** Only from a full team meeting or a team talk (a position room or the council stays inside the building). "Strongly" is GM1's read of Lands, Good, Bad, Misses or Split. The beat writer is your team's first reporter, else the local paper. A room that soured or split is a rift story at 2.0 heat.
9. **Loud, and recorded.** A rant is a line at heat 0.7 with language 0.85, or heat 0.9. A promise to the room is one to three men or more. A recording gets out of 5% of loud meetings, with your hottest line; how you talk is public and the meeting's promises are public.
10. **Win now.** A promise of parts on the team's season (its wins, the postseason, a title) judged on the season it reads now (this one, or the coming one once the regular season is over), or the chips' "We win now", raises the bar by 0.25 only when the room felt it strongly or it was recorded. The chips' message no longer raises it at once.
11. **Who isn't in the room.** A college man in the portal; a man in the first 7 days after an injury that keeps him out 6 weeks or more; a high school kid at his other sport's practice outside his football season (fall camp, 28 days before the first Friday, to his last game); in the NFL's voluntary weeks (the program's first day to the mandatory minicamp), a man away over his deal, or a veteran of 4 seasons or more with his extension in talks (open, standing or broken off) who is greedy (12 or more) or sour (mood -0.35 or lower). The same room for the chips, and the first meeting's count.
12. **Secondhand.** From his closest teammate who was there with a take, by GM1's closeness (their tie, the same room, the same side), at half that take and in its direction, as trust and mood like a room line's; it counts for his lean and his family. A position room's absent men only; the council has none.
