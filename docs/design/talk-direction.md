# Talks with a person, not a checklist

Design, 2026-12-10 (thread "Make talks human, not checklists"). Cain agreed to the problem at 22:43 UTC ("it does") and to all fourteen items at 23:20 UTC ("agreed"). Every size and the lanes are proposed, not confirmed. Not built.

## 1. Cain's words

- 21:44 UTC, with a screenshot of his interview with Malcolm Finley:
  - "nope, one i interviewed him from "staff -> search coach -> OC -> interview candidate" so why does he think or talk about receiver room ?"
  - "I've made it clear mutliple times i want the ai to have human interactions, ones without rushing to the point, so when i clearly ask him about his private life and he lists of some shit then immediately goes to "The scheme and room" in the same breath means that you've only patched the symptons and not the root cause of the AI having human interactions. It tells me about it's family becuase it has to, not because the feels the need to"
- 21:45 UTC: "you're missing the point of the AI behaviour, it's not that he recites his family, it's why he talks about scheme after i specifically told him i want to focus on private first"
- 22:43 UTC, on the problem as traced (section 3): "it does"
- 22:47 UTC, with a second screenshot: "as an addition, it feels inhumane"
- 22:48 UTC: "is this fix a root cause fix that also includes other power dynamics/talks ?" The answer was "not fully": the first list read power only as who called the meeting and left out what he feels. The list was rebuilt as the fourteen items below.
- 23:20 UTC, on the fourteen items: "agreed"

The standing rule this keeps (2026-12-10, decisions section 45): "an innate tone of respect towards the HC while keeping it organic and natural, especially in NCAA unless the relationship is bordering 'nasty'".

## 2. The interview

Cain, a new head coach, interviewed Malcolm Finley, wide receivers coach at Kentucky, for offensive coordinator (Staff > Search coach > Offensive coordinator > Interview candidate). His app was build 896 (commit `af4d799`): it had leverage lane LV1, not LV9 (#973) or the weighing, WA1 (#952).

Screenshot 1:

| Who | Line | Heard as |
|---|---|---|
| Scene | "Malcolm Finley sits across from you with a binder he made for this job. He's wide receivers coach at Kentucky now." | |
| Finley | "Mostly I want a locker room that trusts me, and trust comes from showing up every day." | |
| Cain | "Hey thanks for meeting me this late, as a new HC i'm trying to get the staff put together quick. Tell me a bit about you before we move on to the the technical stuff" | respected on his life; it landed |
| Finley | "Good to see you, Cain. Happy to make the time, and I know how it is building a staff right after the season. I'm from Texas myself, so I'll tell you straight: I hardly have a day off in season, and that's the only way I know how to coach. Jasmine keeps me honest, and I've got three kids at home, Elijah who's 11, Tiffany who's 16, and Gianni who's 5, so my days are full whether we're winning or not. I came up as an offensive line coach and wound up with the receivers because I love building a room that trusts each other. What do you want to hear first, the room or the scheme?" | |
| Cain | "I watched your film, and i'm curious. What do you feel like your weakest point is ?" | a question; respected on his pride; it landed |
| Finley | "Truthfully, I don't know yet, and I'd rather tell you that than hand you a guess. Most people don't ask it that straight, and I take that as a sign you're serious about building this right. So tell me how you see the receivers room fitting together, and where I'd fit into your plans for my own next step." | |

The ideas under the box: "Talk to me about a title and a clear next step. What would that look like for you?", "What would you need to take this job?", "How would you run your room here?"

Screenshot 2:

| Who | Line | Heard as |
|---|---|---|
| Cain | "I think you're misunderstanding it, you're not here to talk about a receiver job buddy. I'm thinking of you as our next OC, depending on this talk" | it landed |
| Finley | "Then I'm glad I came in with the receivers binder, because I'd rather know now what you're really asking. OC is a different conversation, and I want to hear how you see the offense before I say more, since calling it is where I want to be. What's your thinking on who calls the plays there?" | |
| Cain | "I'm not here to feed you what i want, i want to know what YOU want" | a question |
| Finley | "Fair enough, Cain. What I want is to call plays, and I want a job where the offense is built around how I see the game. A title one day, sure, but right now I want the chance to prove I can run an offense. I'd also like to know what the pay looks like before we go any further, because I've got a family to think about." | |

What he's after: "A good read…", "A title and a clear next step", "More money", "A team that wins now".

## 3. The problem (agreed)

### The root

The man across the table is built as goals and facts to deliver, not as a person. A person in a talk has four things the game doesn't give him:

1. **Where the talk is going.** You set a direction ("tell me about you before the technical stuff"). Nothing reads it, nothing keeps it, and nothing says who leads a meeting.
2. **The power between you.** A candidate in front of the head coach who might hire him follows the head coach's lead. The card tells every man to push his own goals, whoever sits across from him.
3. **How he feels about what you just said.** Told he might be your coordinator, a real coach feels it. The landing read gives the voice small fixed words ("it helps a little"), on one scale for small talk and life-changing news.
4. **Choosing what to say.** The game hands the voice a list to say in full ("say all of it, add nothing") and queues his own ask, so he recites and pivots on cue. Cain: "It tells me about it's family becuase it has to, not because the feels the need to".

The lost job (the receivers room) is the same root seen from the card: the card is built from what he is today, not from what this talk is.

### Each line, traced in the code (Cain's build; main where it differs)

- **Before Cain speaks.** `staffing::interview_open` draws an opening line from the bank (`staff.interview.open`, `data/lines/staff_run.txt`) and says it for him. In a real interview the head coach opens.
- **"The room or the scheme?"** The game gives no ask on the first line. It is the voice obeying its card: "What this talk is to you (play toward it)" (`talk/stakes.rs`, `stakes`) and the rule "Play toward ... Push for it" (`VOICE_RULES`, `live_talk/persona/voice.rs`).
- **The family list.** Asked about himself, `home::answer` released up to three bits of his life by his openness (`home::how_many`), and the turn put them under "What the game decided you say this turn (say all of it, add nothing)" (`talk/mod.rs`, `home_turn`, `t.say.released`). Three children's names and ages in one breath is that rule.
- **"The receivers room".** His card says "You are: Malcolm Finley, wide receivers coach at Kentucky" (`cards::person`). The job he is interviewing for is nowhere on it: the scene keeps it (`Scene.b`, `staffing::role_from`), but `stakes::this_talk` says only "a job on his staff", and his wants are worded without it ("your own career: a bigger job one day, a title, calling plays"; `wanting.rs`, `want_words`). On main, LV9 names the job inside the leverage block only (`everyone::candidate`).
- **"I don't know yet" on his weakest point.** A player's card has his own game in words (`talk/own_game.rs`). A coach's card has no read of his own coaching, so he has nothing true to say.
- **"My own next step".** From the coach's second line, the game queues the heaviest want he hasn't been given as his own ask (`Conversation::turn`, `ASK_WEIGHT` 0.22, `line >= 1`). His Career want is worded "his own next step" (`ask_words`).
- **"Who calls the plays there?"** Cain's correction landed in the read, but nothing on the card changed: the stake still "a job on his staff", the wants the same, and no line on what the news means to him. He asked his own question back as a counter, as the card's push tells him to.
- **"Fair enough, Cain. What I want is..."** "What do YOU want" put his three wants in front of him in weight order, and he recited them. "Cain": the voice rules forbid opening on "Coach," by habit and his drawn habit was "no title" (`speech::habits`), so the voice used the first name.
- **The screen.** Cain is described to him as "a peer, not your boss" (`stakes::to_you`, `Kind::OtherCoach`). "What he's after" words Career as "a title and a clear next step" (`after.rs`). The ideas for another program's coach are fixed: "How would you run your room here?" (`view.rs`, `ideas_for`).

### Where else it shows

Items 1 to 10 reach every one-on-one talk, in both directions (you call him in, or he comes to you), in every seat:

- A player you ask about his mother's surgery turns to his snaps in the same breath.
- An athletic director you drop by on "just to catch up" goes straight to his goals.
- At a recruit's home you open with his family, and he asks about the depth chart.
- In your boss's goals meeting, which he leads, you set the agenda as if it were yours and nothing happens.
- An agent with the stronger hand waits for you to lead, where he should make you come to him.
- A date turns into a list of her facts.

Rooms (the team, a position room, your staff together) are thread "Make group meetings feel alive" (`docs/design/group-meetings.md`).

## 4. What it builds on (already agreed)

- Live talks v3 (`docs/design/live-talks-persona.md`): the game decides what's true, what he knows, what he accepts and what happens; the voice only words it. That stays: items 8 to 10 give the voice a choice in what he shares, never in what's decided.
- Every person's own goals (2026-11-15): the stake, his three wants, what rides on the talk. They stay on the card (item 7).
- Personal talk (`docs/design/personal-talk.md`): his life in layers by openness and bond, "he stays on it", both sides remembered.
- Talk replies (`docs/design/talk-replies.md`, 2026-11-19): each person's own way of talking (item 8 there), the whole talk remembered.
- Leverage and respect (`docs/design/leverage.md`): the one read of what each side holds, and respect toward the head coach for every kind. Items 3 and 4 read power from it.
- Talks that weigh what you say (`docs/design/talk-arguments.md`): the voice gets the verdict and its reason. Item 8 reads what a line means to him from the weighing where it is built.
- Cain's bar (2026-11-16, his holdover OC meeting): "I was direct, he was coherent".

## 5. The fourteen items (agreed)

Items 1 to 10 are every one-on-one talk. Items 11 to 13 are interviews. Item 14 is every coach you talk with.

### Item 1. Your direction is heard

- **What changes:** the ear reads where you take the talk, as its own act beside the rest of the line: what to talk about now, what to leave for later, what not to talk about, and giving him the floor ("anything you want to ask me?", already read as an open floor).
- **Example:** "Tell me a bit about you before we move on to the the technical stuff" reads as a question about him and a direction: him now, football later.
- **Other talks:** "no football today, how's your mom?"; "let's keep this about your family"; "we'll get to money"; "I'm just catching up".
- **In the code:** a new ear act (`persona/ear.rs`, `Act`, over the ear's topics) and the ear's JSON (`live_talk/persona/ear.rs`); Cain's lines in the ear set.

### Item 2. Your direction is kept

- **What changes:** the talk keeps what you set until you change it or its moment comes: the subject now, what waits for later, what's closed. The game's turn reads it: he answers inside it, his own ask waits (item 6), and a subject you closed stays closed unless it can't wait. It goes on his card with the talk so far, in words.
- **Example:** after Cain's first line, Finley talks about himself, and the scheme waits until Cain moves on ("Alright, let's talk offense") or the talk winds down.
- **In the code:** the talk's direction on `talk/store.rs`, `Open` (set by item 1's act, changed by a new one); read in `Conversation::turn`; on the voice card ("The coach wants to hear about you first and the football later"). One store with the meeting so far in rooms (GM1's `Open.stands`, PR 1040) once that has merged.

### Item 3. Power sets who leads

- **What changes:** who leads a talk is read, not fixed. It comes from the leverage read and respect (`docs/design/leverage.md`), how close you are, whose place it is (his office, yours, his home) and who asked for the meeting. The man who leads sets the direction. The other follows it and brings his own business at its moment (item 6).
- **Example:** a head coach interviewing a candidate leads. The interview opens with you: the scene sets the room, and he says nothing from the bank before your first line.
- **Other talks:** a recruit's mother leads her part in her kitchen; your boss leads his goals meeting; a player who came to your office leads until he has said his piece; a star's agent with three teams calling leads the money.
- **In the code:** a who-leads read beside `leverage::read` (`talk/leverage.rs`), on the card with the stake; `staffing::interview_open` stops saying a `staff.interview.open` line before you speak (the lane decides whether those lines move to his first answer or go).

### Item 4. Power sets how he speaks

- **What changes:** a man with less power than you follows your lead: he asks rather than tells, waits for his turn and softens a push. A man with more holds his ground. Pushing past the lead of a man with more power costs a little: when you do it to your boss in his meeting or a booster at his table, a little of his trust. A man with less knows the same holds for him, so he rarely does it to you. Respect is the floor (`leverage.md`); power is how the talk is shaped above it.
- **Example:** Finley, a position coach up for coordinator in front of the head coach, asks how Cain sees the offense once Cain gets there. He doesn't ask "who calls the plays?" before Cain has said what the job is.
- **In the code:** the power side of `leverage::stance`; `VOICE_RULES`' "as far as your position carries you" read from it; a small trust cost for overriding a stronger man's lead (`talk/hits.rs`).

### Item 5. He calls you what he'd really call you

- **What changes:** how he addresses you follows who you are to him and where you are. A candidate, a player, a recruit and his family say "Coach", or "Coach" and your last name. Your own staff say "Coach", or your first name once close. Your boss, a booster, an agent, a GM and another head coach use your first name. A reporter says "Coach". He says it as often as a real man does, never at the start of every line, and never uses your first name if he wouldn't.
- **Example:** "Fair enough, Coach." not "Fair enough, Cain."
- **Replaces:** in talk replies item 8 (2026-11-19), "no title, which is most common for staff and bosses" and the rule against opening on "Coach," by habit. Each man's own draw stays (`speech::habits`); its choices come from who you are to him.
- **In the code:** `persona/speech.rs`, `habits`; the address rule in `VOICE_RULES`.

### Item 6. His concerns wait for their moment

- **What changes:** his own asks come when a man would raise them: when you give him the floor, when the subject you set is done, at the wrap-up, or straight away when he came to you about it. He cuts in only when it can't wait (it presses on him and its clock is short). The setting counts: a long dinner or a home visit has room for his questions; a short call has room for one.
- **Example:** Finley asks about pay when Cain asks "what questions do you have for me?", or as the talk winds down. Not in his answer to "what do you want?".
- **Replaces:** his own ask from the coach's second line on (live talks v3 5.4, question 3, 2026-11-15) as the trigger. The weights stay as the bar for which want he raises.
- **In the code:** the ask gate in `Conversation::turn` (`talk/mod.rs`; `ASK_WEIGHT`, `OPEN_FLOOR_ASK`, `line >= 1`) reads the moment (item 2's direction, the floor, the wrap-up, who asked for the meeting) beside the weight; `home::PRESSING` becomes the can't-wait bar on every subject.

### Item 7. His card follows the talk, not his goals

- **What changes:** the card stops telling him to play toward his goals in every line. It says what the talk is to him and what he wants from it, and he plays it as the talk goes: on him, on you, on his family, on the job. The 2026-11-15 targets stay: the stake, his three wants, what rides on it.
- **Example:** asked about himself, Finley talks about himself, and doesn't steer to "the room or the scheme".
- **Replaces:** "What this talk is to you (play toward it)" and "Play toward ... Push for it" (2026-11-15). They become "What this talk is to you" and "you want these; raise them when the talk gets there or the coach gives you room".
- **In the code:** `talk/stakes.rs`, `stakes`; `VOICE_RULES`.

### Item 8. He feels what you just said

- **What changes:** what you say means something to him, and he feels it: big news, a slight, praise that hits home, a no, a question about his kids. The game reads what it means to him (from what rides on the talk for him, and the weighing where it's built) and how much it surprised him. His makeup decides how it shows: an open man shows it, a savvy one hides most of it. It lasts a few lines. It changes how the talk goes and how open he is, never a deal's numbers.
- **Example:** told "I'm thinking of you as our next OC", Finley is caught off guard and glad, since it's the job he wants, and it shows his way before he says anything else. Nothing about the receivers binder.
- **In the code:** a felt read beside heat and patience (`talk/feel.rs`), from the landing (`ear::Landing`) and the weighing (`talk/weigh.rs`) against his stake; one line on the card ("That surprised you, and you're glad: it's the job you want"); the landing's words (`cards::landed`) sized by what it means to him.

### Item 9. He chooses what to say

- **What changes:** the card gives him everything he could say (his life, what he knows, his wants), and he picks what fits the moment, the way a man does. The game records only what he said, so what he left out stays his to tell another day. The game's decisions stay the game's: a yes or a no, a number, a lie, a refusal to tell. Those he says.
- **Example:** asked "tell me a bit about you", Finley picks where he's from and how he came up, and maybe his family. Not three children's names and ages in one breath.
- **Replaces:** "say all of it, add nothing" for what he shares (live talks v3, 2026-11-14; his life's bits went under it with personal talk, 2026-11-17). It stays for the game's decisions.
- **In the code:** the voice card splits "what the game decided you say" from "what you could share"; the voice's JSON names what it used; `home_turn` records only that as told (`home::answer` keeps the rest).

### Item 10. He asks you back

- **What changes:** a man asks back when it's natural: you told him about your family, he asks about yours; you're new in the job, he asks how it's going. It is his choice (item 9) inside his place (item 4), not the game's ask.
- **Example:** after Cain says he's a new head coach building a staff fast, Finley might ask how the first weeks have gone.
- **In the code:** the voice's JSON may carry a question back by topic; the game keeps it as his question, so your next line is heard as the answer.

### Item 11. The job is on his card

- **What changes:** the job he's interviewing for is on his card and in the scene, beside his current one.
- **Example:** "Malcolm Finley sits across from you with a binder he made for the offensive coordinator job. He's wide receivers coach at Kentucky now." His card: "You're interviewing for offensive coordinator on his staff."
- **In the code:** `staffing::interview_open` (the role from `role_from(s.b)`), `stakes::this_talk` (Interview), `cards::person`.

### Item 12. His wants are read against the job

- **What changes:** a candidate's wants say what this job gives him: the title is this job, play-calling against who calls plays on your staff, the pay against his own, the years, bringing his own people, moving his family. A want this job doesn't touch drops for the talk.
- **Example:** Finley's Career reads "this would be your first coordinator job, and you want to call plays"; his family reads "a move from Lexington with three kids at home".
- **In the code:** the interviewing branch of `persona/wanting.rs` and `want_words`; `talk/everyone.rs`, `candidate` (LV9 names the job in the stake already).

### Item 13. He knows you're the head coach hiring him

- **What changes:** his card says who you are to him in this talk: the head coach who would be his boss and decides whether he gets the job. Not "a peer, not your boss".
- **In the code:** `stakes::to_you` for `Kind::OtherCoach` when interviewing, and for every other kind of candidate.

### Item 14. A coach knows his own coaching

- **What changes:** a coach can talk about his own coaching: his strengths and weak spots from his ratings, said by his honesty and pride (a proud man names a small flaw, an honest one a real one), with your staff's read under it when he's yours.
- **Example:** asked his weakest point, Finley says something true about himself ("I've never called a game; I've game-planned for one room") rather than "I don't know yet".
- **In the code:** a coach's read of his own coaching in words, beside `talk/own_game.rs`; `coaching::read_note` under it.

## 6. Screen picks (Claude's picks, Cain's to change)

- "What he's after" follows the job: a candidate's Career reads "the offensive coordinator job and calling plays", not "a title and a clear next step" (`after.rs`).
- The ideas under the box follow the job and the talk: "What would you need to take the coordinator job?", "How would you run the offense here?" (`view.rs`, `ideas_for`, `want_idea`). None asks him about what you put off for later.

## 7. Rules this replaces

| Rule | From | Now |
|---|---|---|
| "No title, which is most common for staff and bosses"; don't open with "Coach," by habit | Talk replies item 8, 2026-11-19 | Item 5 |
| His own ask from the coach's second line on | Live talks v3 5.4, question 3, 2026-11-15 | Item 6 |
| "What this talk is to you (play toward it)"; "Play toward ... Push for it" | Every person's own goals, 2026-11-15 | Item 7 |
| "Say all of it, add nothing" for what he shares | Live talks v3, 2026-11-14; personal talk, 2026-11-17 | Item 9 (it stays for the game's decisions) |

## 8. Not in this design

- Rooms: the team, a position room, your staff together, parents' night (`docs/design/group-meetings.md`, GM1-GM5).
- One talk with a man at a time (PR 1033).
- What a line argues and whether it's true (`docs/design/talk-arguments.md`, WA2-WA5).
- What each side holds (`docs/design/leverage.md`): items 3 and 4 read it and don't change it.

## 9. How it's measured

- New replay facets in `live_talk/persona/replay_tests.rs`, played on the real model:
  - `finley`: an offensive coordinator interview with a receivers coach from another program, Cain's four lines word for word.
  - `mom`: a player you ask "no football today, how's your mom?"
  - `catch_up`: your athletic director, "just catching up".
  - `goals_led`: your boss's goals meeting, which he leads.
  - `home_family`: a recruit's home visit opened with "family first".
  - `agent_strong`: an agent whose client has three teams calling.
  - `date`: a first date.
  - The earlier facets no worse: `oc`, `meet`, `staff`, `ad`, `ad_goals`, `donte`, `merez`, `recruit_home`, `family` and `andreas_fbs` first.
- What counts, line by line: he stays inside your direction until it changes or something can't wait; his asks come at their moment; he calls you what he'd call you; big news shows; no list is recited; a candidate talks about the job he's up for; a coach answers his weakest point with something true.
- The real model needs a working key. `AFM_LINEBANK_KEY` has been refused (401) since 2026-12-10, so until Cain sets a new one each lane proves the game's side with tests (the turn, the cards, the ear set's expected acts), and a later thread replays.
- Each lane updates `docs/reference/how-it-works/live-talks.md` and bumps its commit line.

## 10. Lanes (proposed, not confirmed)

One fresh thread each.

| Lane | Items | What it does | After |
|---|---|---|---|
| TD1 Power | 3, 4, 5 | Who leads, how he speaks by power, what he calls you; an interview opens with you | First. Not beside a lane mid-build in `stakes.rs`, `speech.rs` or `voice.rs` |
| TD2 The interview | 11, 12, 13 and the screen picks | The job on his card and in the scene, his wants against the job, you as the head coach hiring him, What he's after and the ideas | Beside TD1 |
| TD3 Your lead | 1, 2, 6, 7 | The ear's direction, kept on the talk, his asks at their moment, the card following the talk | TD1 (it reads who leads) and GM1 (one store on `Open`) |
| TD4 Feelings | 8 | What your line means to him, how it shows and for how long | TD3 |
| TD5 How he talks | 9, 10 | He chooses what to share; he asks you back | TD4 (both change the voice card and its rules) |
| TD6 A coach's own coaching | 14 | His strengths and weak spots in words | TD2 |

## 11. Every size (proposed, not confirmed)

- **Who leads:** the man who asked for the talk leads, unless the leverage read gives the other side the decision (`Decides`) with a strong hand (`Hand::Strong`): then that side leads its part (an agent the money, a mother her son's choice). His own place gives him his part (the welcome, his family). Close men (bond "trusted" or more) share the lead.
- **Pushing past a stronger man's lead:** a quarter of a jab's trust cost (`talk/hits.rs`), once a talk.
- **Can't wait:** a want weighing 0.5 or more (today's `home::PRESSING`) whose clock is inside 7 days, or the thing he came to settle.
- **The setting:** on a call, one ask of his own unless you give him the floor; at a sit-down, as today (one at a time, once a want).
- **Address:** at most one line in three, never two lines running.
- **A feeling:** lasts three of your lines, half as strong each line; an open man shows it in full, a savvy one about a third.
- **What he could share:** at most six things on the card at once.
- **A coach's own read:** his two best and two worst coaching ratings against the typical coach at his job and level; a proud man names the smaller flaw.
