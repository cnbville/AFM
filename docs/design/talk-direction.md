# Talks with a person, not a checklist

Design, 2026-12-10 (thread "Make talks human, not checklists"). Cain agreed to the problem at 22:43 UTC ("it does") and to all fourteen items at 23:20 UTC ("agreed"). Every size and the lanes are proposed, not confirmed. TD2 built 2026-12-11 (section 6, "TD2 built"); TD3, TD4, TD5 and TD6 built 2026-12-11 (section 6, "TD3 built", "TD4 built", "TD5 built", "TD6 built"); the rest not built. Items 15 to 28 (section 12) were the night's proxy picks on 2026-12-11, and Cain confirmed all of them at 11:16 UTC ("it's fine").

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

**TD4 built (2026-12-11).** In `talk/feel.rs` (`felt`, `Felt`, `Emotion`), the turn's end, the open talk (`store::Open.felt`), `home::Asked::lift` and the voice card (`cards::felt`, `cards::landed`, a rule in `VOICE_RULES`); how it works in `docs/reference/how-it-works/live-talks.md`, "He feels what you just said". Claude's picks, proposed, not confirmed:

1. What a line does to him, as a feeling: good news on a want glad, praise proud, a kind word on his family or his life touched, a worry taken off relieved; a sting on a want or a no let down; a sting on his family, his life, his word or a promise hurt; an insult hurt, angry for a temper of 13 or more; a threat, a decision against him or "no future here" shaken. How you said it, a fair challenge he owns and a stake he doesn't buy are no feeling. The strongest thing in the line each way counts; a line that cheers and stings at once leaves the stronger, less the other.
2. What it means to him: his weight on what it touched (`hits::weight`: a want against his top want, his pride by his ego, his family, his life) times how hard the line hit it (a believed stake, an insult or a threat 1; good news 0.8; a sting 0.6 to 0.7; a doubt 0.4 to 0.5; flattery 0.3), over 1.6, his top want hit as hard as a line hits.
3. Surprise: good news on a want he hasn't got and bad news on one he has 1, good news on one you've given him 0.3, bad news on one he was only after 0.5; praise 0.3; a slight 0.5 plus half his trust in you; a kind word on his family 0.5, 0.8 once you remember what he told you; a promise broken 1; a repeat 0.
4. Strength: what it means, at half for a thing he saw coming. Under 0.12 it's small talk; 0.3 clear; 0.6 big.
5. A new feeling the same way takes over only when it is at least as strong as what is left of the last; one the other way offsets it (good news after a blow softens it, a slight after good news takes the shine off), leaving the stronger less the other.
6. How much shows by his openness (`home::openness`): a third at 0.6, all of it at 1.4, even steps between.
7. The landing's words by what it means: a big feeling the line's way reads "it means a lot to you" (landed) or "it eases you" (helped a little), "it hits you hard" or "it doesn't sit well with you" the other way.
8. How open he is: while a feeling lasts, his openness for what he tells you of his life is times 1 plus or minus 0.2 of its strength. Never his trust, his heat or a deal's numbers.
9. Not in rooms: the group meetings lanes read their men their own way.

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

### TD2 built (2026-12-11)

Items 11, 12 and 13 and the two screen picks, in `talk/job.rs` (the job read), `stakes.rs`, `wanting.rs`, `after.rs`, `staffing::interview_open`, `cards::person` and the page's ideas (`view.rs`, `talk_points::idea`); how it works in `docs/reference/how-it-works/live-talks.md`, "The interview knows its job". The coordinator's brief added Cain's Pinkney discipline meeting: its ideas drifted to "talk to me about the money", "his suspension" and "Testing day" because they came from his wants and his chips, not from why he was in your office, so the ideas of every meeting held for a reason of its own come from that reason.

Claude's picks, proposed, not confirmed:

1. The job read's bands: a step up is 0.1 in standing (half a rung, `job::STEP_UP`); the job's going pay is a raise at 15% over his own and a cut at 5% under (`RAISE`, `CUT`).
2. The job's words: "your first as a coordinator", "a step up the ladder from the job you have now", "the same job at a bigger program", "a college job, the step up from high school ball", "a way back in: you've been out of work since the 2025 season".
3. Bringing his own people is a coordinator's want at a college or a club, weighed 0.06 + 0.04 × his loyalty, as hiring weighs the assistant he picks by his loyalty (`PROMISE_ASSISTANT`).
4. A man of yours up for a bigger job on your staff gets a candidate's wants, plus staying with the program (0.1 + 0.1 × his loyalty).
5. A family's move reads from his team's town, his wife, the children at home and the oldest in high school; children who don't live with him make it "farther from your children"; the job in his home state "brings you home".
6. Ideas from the meeting's purpose: interviews, discipline (a rule broken, an arrest, a case's end), holdovers, letting a man go and reference calls. Other meetings with a purpose (a parent's call, a signee asking out, the boss's meeting, a staff proposal) keep their seat's ideas for now (`GAPS.md`).
7. An interview's ideas run in a real interview's order (him, the job, his side of the ball, his questions for you), and an idea whose question you've asked drops. "None asks about what you put off for later" needs your direction kept (TD3).
8. A discipline meeting's ideas: what he did, said to him; "Is something going on that I should know about?" the first time, "That's the second time. What's going on with you?" after; "You know the standard here. What do you think should happen?"; then your word and the life points on his sheet. No football, money or calendar ideas.
9. Every point on his sheet is asked in your own voice (`talk_points::idea`), never its third-person or calendar label.
10. The top of your read is asked as a question about that want ("How do you see your role here?"), never "Talk to me about the money. What would that look like for you?".
11. Support heads are asked about their department, a coordinator about his side of the ball, and a coach at another program who isn't interviewing about the league.

### TD3 built (2026-12-11)

Items 1, 2, 6 and 7, in `talk/direction.rs` (the subjects, the ear's `Steer`, the kept `Kept`, `keep`, `moment`, `urgent`), the ask gate in `Conversation::turn`, `talks::one_on_one_open` (what he came in with held) and `talk::held_moment`, the ear's form and rules, the cards, `VOICE_RULES` and the ideas (`view.rs`); how it works in `docs/reference/how-it-works/live-talks.md`, "Your lead". TD1's two gaps close with it: in a one-on-one you called he no longer opens on his own business, and a line that takes the talk where you want it counts as pushing past a stronger man's lead.

Claude's picks, proposed, not confirmed:

1. Six subjects a talk is steered by (him, football, money, his future, school, the program), read from the ear beside the acts. Coarse on purpose: people steer by parts of life, never by the game's topics. Each question topic and each want maps to one (`of_topic`, `of_want`); what he wants, a case, the rules, the grapevine and an open floor map to none.
2. A plain question sets no direction. A question of yours on another subject than the one you set moves the talk there, and one on something you put off or closed opens it again.
3. His moment: the floor, the talk on the ask's subject, the wrap-up (a talk's last two lines, `WRAP_LINES`), his own talk, or it can't wait. A closed subject stays closed even on the floor.
4. In a talk you lead with no subject set, a line of yours that asks him something gets his answer and no ask of his; a line that asks nothing is a pause, his moment. Close men and talks with no lead read keep the old rule, within your direction.
5. "From your second line on" stays in every talk: in his own talk his opening already says what he came for, so his first ask comes after your first line.
6. Can't wait: the spec's 0.5 and 7 days. The clocks read are his job decided in this very talk and a dated point on a player's fact sheet on the want's subject; other kinds of people have no dated clock yet (`GAPS.md`).
7. What he came into a one-on-one you called with (his own point when it leads, his question whether you're staying, his ask for your word) is held on the typed path and said at his moment; an open case, or trouble or his life pressing on him, comes on his first answer.
8. A direction counts as pushing past a stronger man's lead whatever it names.
9. Card words: "He wants to talk about you and your life now: stay on it, and keep your own business for when he moves on or gives you room"; "He put off football for later in the talk: leave it until he gets there or gives you room"; "He doesn't want to talk about football today: leave it alone unless it can't wait". "Heard as": "your lead: him now, football later".
10. The ideas under the box drop an idea on a subject you put off or closed, in an interview and from his top want.

**A recruit you called (2026-12-13, Cain's call to Emmanuel Wright).** TD1 held only the discipline and holdover openers and TD3 only a one-on-one's, so a recruit's and a transfer's talks you lead still opened with his greeting, the news he heard (the coach's loss), where you stand and his first ask (his top pull, "I want wins, plain and simple") before the coach said a word, and the ear read the coach's first line against that ask. Now he answers the call and the rest waits for its moment as item 6 says (`scene::hold_own`, `talk::held_moment`; how it works in `docs/reference/how-it-works/live-talks.md`, "Your lead"). Claude's picks, proposed, not confirmed: his greeting stays (he picks up or says hello); his held business has no subject of its own and never presses, so it comes on the floor, a line of yours that asks nothing, or the wrap-up; on the chips and in his family's call (they lead) he opens as before.

### TD6 built (2026-12-11)

Item 14, in `talk/own_coaching.rs` (his read of his own coaching), `knowing::knows` (his answer when asked about himself), `coaching::read_note` (your staff's read under it) and the voice's card (`cards.rs`, "Your own coaching, as you see it"); how it works in `docs/reference/how-it-works/live-talks.md`, "A coach knows his own coaching". The cause: a player's card carried his own game in words (`own_game`), a coach's carried nothing of his coaching, and the game's answer to "what's your weakest point?" (the ear reads it as a question on his character) was "He doesn't know", so the voice made a weak spot up or had none.

Claude's picks, proposed, not confirmed:

1. He measures himself against the typical man in the job at its level in the world today: in an interview the job he's up for, at your level; else the job he holds (a junior's post by its room, a man out of work by his last job). His room's teaching is read against that room's coaches. When fewer than 5 men hold the job at the level, every level's men.
2. The parts of the job he reads: a position coach's room; a coordinator's scheme, play calling and the room he'd coach on his side (his room now, else the one he came up in); a head coach's scheme and game management (a high school head coach's room too); every coach's motivation, discipline and relationships; recruiting and his network at a college, his network at a high school; picking up something new. A room he wouldn't coach isn't read.
3. Sizes on the page's 1-20 scale: 1.5 points over the typical man is "better than most at the job", 3.5 "a real strength"; the same under "behind most at the job" and "a real weak spot"; anything closer "about as good as most at the job". His two best and his two worst (section 11), fewer when the job reads fewer than four parts.
4. A man whose pride (ego) runs 2 points or more past his honesty names the smaller of his two weak spots, and his pride keeps the real one out of his answers unless you name it yourself, though he knows it and the card says so; anyone else names the real one. On the real model a proud man led with the smaller flaw on five first asks of six, and pressed for more he gave the bigger one (two of two), as a proud man pressed often does. With ego and honesty each drawn 10 ± 3.5, that is about one coach in three.
5. What the job asks that he has never done is his to own, and he owns up to it asked his weak spot: a coordinator's chair, calling plays (when he'd call them), college (never coached or recruited there) and the NFL, from TD2's job read.
6. No new ear topic: a plain question on his coaching reads as his character, and his character, asked of a coach about himself, answers from his coaching. He gives his strengths first, so a man holding back gives the safe half; a coach of yours or one you're interviewing answers straight (his pride picks the flaw, not whether he answers). The real ear read Cain's own line as his football in two of seven replays, so a man you're interviewing asked about his football with no one named answers the same: in an interview his football is his coaching.
7. Your staff's read goes under his answer for only what he named (`coaching::read_words`): a weak spot he kept stays unread there. The same note isn't said twice in a talk.
8. The card's section is on for every coach in a one-on-one; a group talk, your position coach in his room and a reference call (he talks about the other man) drop it.

### TD12 built (2026-12-11)

Items 15 and 25, in the ear (`live_talk/persona/ear.rs`: the `plan` act, the promise rule, the hits rule for a plan, SHORT REPLIES), the ear's card (`cards::short_reply`), the turn (`talk/mod.rs`: a plan on the talk's settled list, your yes or no to his ask when it is only in his words, `Turn::planned`, `Turn::replied`) and "Heard as". The cause: the ear's promise rule said "telling a player what he will get (the job, the ball, a role) commits the coach", with no act for a plan, so a plan about him was a promise or a remark; and its `answer` act took only an ask the game had put on the table, while its hits never read his last line, so "everyone" to an ask in her own words was read on its own, as praise. TD4's gap (a plan with a sting heard as reassurance) closes with it: the hits rule says a plan that rests on his game falling short stings his pride and reassures nothing.

Claude's picks, proposed, not confirmed:

1. A plan is its own act, `plan`: what the coach means to do with the team or with the listener's work, as his intention, not as what the listener will get. A promise is said as certain or with promise words. A plan that is one of the game's actions (a body project, a focus) stays a `do`; an ask inside it is a request beside it.
2. A plan goes on the talk's settled list in his terms ("the coach told you his plan: blitz a lot more this year (you'll expect it, but it's a plan, not a promise)"), so both cards carry it for the rest of the talk; never on `Folk.promises`. It ends with the talk, as the settled list does (`GAPS.md`).
3. "Heard as" says "a plan, not a promise".
4. A short reply is four words or fewer (`SHORT_REPLY_WORDS`), said right after his line: the ear's card says so, and the rules read it first as a reply to that line: an answer to his question, a yes or no, or a grant of his ask, an `answer` act whether or not the ask is on the table. Its hits touch only what he asked about, and his pride only when its words say something about him.
5. A yes or no to an ask only in his words (none the game put on the table) goes on the settled list ("the coach said yes to what you asked for on your last line: his line is his answer"), and "Heard as" says "your yes to her ask". What the ask was stays the voice's: the game doesn't know it (`GAPS.md`).
6. A plan is let through on any line of the ear's sets, as an extra question is: it changes nothing the game judges.

Measured on the real ear (2026-12-11): every labelled set, twice on main's rules and twice on these, with six new lines (a plan to a player and to a coordinator, a plan with a sting, short replies after an ask and after a question). Labelled lines read right 132 and 134 of 164 before, 138 and 135 after; the coordinator's tempo plan reads as a plan in every run with the new rules (a remark on main's), the plan with a sting stings his pride every run and reassures nothing, and no short reply touched his pride. On the first draft of the rule a bare "Alright." after a question read as a yes, so the rule now says a reply to his question is no act; the ear still names an answer there but leaves its yes out, so the game reads none. Three question topics moved in both runs (`GAPS.md`).

#### The game settles a plan from a promise (2026-12-21)

The ear could hear a plan and a promise on the same words, and the game kept both, so "I saw you as my second running back this year and then a starter next year if you progress well" (Cain's 1 January talk with Anthony Cox) put a starting job on the man's file. The ear's rule says a plan is never also a promise, but nothing on the game's side settled it. Built in `ear::plan_holds` and `ear::intended` (how it works in `docs/reference/how-it-works/live-talks.md`, "Plans and short answers"). Claude's picks under the night's proxy, proposed, not confirmed:

7. In a line with no promise words, a promise said as intention is a plan, with or without a plan beside it: its own words carry intention, or, with no settled "you'll", "you won't", "it'll" or "you're my" of its own, every sentence of the line it is drawn from does. The intention words (`INTENT`: "considering", "I see you as", "the plan is", "hopefully", "could", "might" and the rest) and the settled words (`SETTLED`) are lists in the code.
8. What a plan holds for him joins the plan's words on the settled list ("second running back this year, then a starter next year if you progress well"): he expects it, and it is no promise. Since 2026-12-22 a plan he can hold you to is judged and costs a third of a broken promise when you break it (Cain: "breaking a plan you agreed with a player costs you his trust"; `docs/reference/how-it-works/live-talks.md`, "Plans he counts on").
9. A promise the game can't find in the line stays the ear's call. The ear's January set reads the Cox line as a plan now.

### TD5 built (2026-12-11)

Items 9 and 10, in `home::answer` (what he could tell), `talk::home_turn` and `ear::Say::could` (his to pick from), the voice's card ("What you could share about your own life", `cards.rs`), the voice's JSON (`shared`, `asked_back`, `voice::picks`), `store::tell` (only what he said is kept) and `Open.asked_back` (his question back, on the ear's card for your next line); how it works in `docs/reference/how-it-works/live-talks.md`, "He chooses what to say, and asks you back". The cause: every bit of his life the game released went under "say all of it, add nothing" and was kept as told before he spoke, and nothing let him ask back.

Claude's picks, proposed, not confirmed:

1. What he could share is his life only (`home`): the game's other answers (what he knows, a yes or a no, a number, a lie, a refusal) stay its decisions, and his wants stay their own section on his card, which lane TD3 changes.
2. The game still chooses what he would tell (named first, never deeper than he goes with you); he chooses among them. At most six on the card (section 11), one when he went short; "about N" from his openness as today (`how_many`: 1, 2 or 3), fewer if that's him.
3. When the voice can't say which he told (a failed call, the chips, a reply from before it), the first as many as he'd tell at once are said plainly and kept, as before.
4. A question back is by what it's about: your family, your life away from football, how the job is going, your team, how you see something you raised. It counts only when his line still asks a question after the filters, never on his last line and never in a room.
5. Your next line is heard as its answer: on the ear's card as his question on the table, on his card as "He answered what you asked him back". Ignored, it costs half a dodge (`BACK_DODGED` 0.5), since it's a personal question, not his business.
6. When the voice asks back is the voice's choice inside its rule (after he's answered, when a man in his place would, never on most lines, never to steer to his business); the game doesn't size how often.
7. His life's facts are on his card once: the surface he isn't offered this turn stays as background he doesn't tell yet, never a second list under "share it when it comes up".

Replays on the real model (2026-12-11, the project folder's `afm/td5-replays-2026-12-11/`): Cain's four Finley lines word for word, then his first line five more times, and a three-line family talk. Asked "tell me a bit about you", the receivers coach gave a short snapshot (from Ohio, his wife, his daughter, church, how he came up) in two or three sentences, never a recital, and on the later lines answered his weakest point, took the coordinator news and said what he wants with no family on them. On a broad question the model tells three or four of his things even when the card's guide says one for a man that guarded (`GAPS.md`), and once named a fact in `shared` it didn't say. Asked how his family was, he asked back about yours ("How about yours?"), and your answer was heard on his life; once it marked "Where do you want to start?" as a question back about your family.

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

## 12. Fifteen more questions, 2026-12-11 (night proxy picks, agreed)

Cain sent three more screenshots after the fourteen, and fifteen questions came out of them. He was asleep when they were due, so his standing night rule applied: take the most realistic option. Every item in this section was taken that way, as a proxy pick, and Cain confirmed all fifteen at 11:16 UTC: "it's fine". Their lanes are on the queue (`docs/handoff/agreed-not-built.md`, section 2d). In the thread's list the questions were numbered 1 to 15. Here they are items 15 to 28, and question 3 ("A line to one man is his") went to the group meetings spec, where its lane is.

### What he saw

**The captains' room** (2026-12-11, about 00:00 UTC; "addition to already proposed fix for talks, see if it matches"). A coach who had just taken over heard "Fall camp is on" in January. The meeting with the team's leaders said they come by one at a time but sat them together, so every one of them heard every line. A line to one captain landed on every man in his group. Telling a player the plan for him was heard as a promise.

**The respect that feels fake** (00:06 UTC): "I'm noticing a unusal respect that feels fake, when i prompt a position coach with high ambitions to flip a recruit from his current school to mine in return for a 1.5 million OC job he doesn't even bother to try. Now when i prompt a linebacker to make sure his unit lives in the weightroom it says "only if they want to" ... I can't even express how pissed of that makes me and it's totally immersion breaking for a sport where high testestorone and ruthlessnes is expectedx". The linebacker, in a room:

| Who | Line | Heard as |
|---|---|---|
| Cain | TreVaughn we'll be blitzing a lot more this year, we're gonna work on your upper body strength so that they'll shit their pants if they see you coming. I also want you to lead the linebacker room into working out together, i need you guys to be a unit of monsters. Can you lead that ? | a request; hard to tell how the room took it |
| TreVaughn | Blitzing's where I do my best work, and I can get after it. Upper body, that's the part I'll take. Leading the room, yeah, I can do that, but I want the guys in it to be on board, not just told. | |

**Sarah Robinson's academic and conduct report** (00:15 UTC), with the director of academic support in the academic center:

| Who | Line | Heard as |
|---|---|---|
| Cain | With all due respect, how are 20 out of 117 players below acceptable grades ? how did you let it get so bad | a question; a claim; stung on his pride; it cost you a little |
| Sarah | Twenty of 117 is a number I didn't like either, and I'm not going to dress it up. ... What I need from you is a say on who's pulled from practice when the grades are behind, because right now I'm the one chasing it. | |
| Cain | everyone | respected on his pride; it landed |
| Sarah | Everybody's in study hall this week, and I've got the freshmen on a check-in every Monday. Your guys aren't going to sit on that if it's tied to practice time, so that's the part I need from you. | |
| Cain | DO YOUR FUCKING JOB | insulted on his pride; it didn't land |
| Sarah | I'm doing it. Sit down with me on the freshmen and then tell me what I'm short on. | |
| Cain | We don't pay you this much money for my input on stuff that's your department, fix it our you're out | you didn't answer his question; insulted on his pride; it didn't land |
| Sarah | You want it fixed, fine, but don't tell me I'm out when you won't even hear what I need. You've put it to me, so it's your call on whether the freshmen get pulled from practice when they're behind. Until you make that call, I'm not going to keep carrying this by myself. | |

### Why (traced in the code)

- **What a man will do is a flat rule.** Any ask of a coach who isn't on your staff is a no, every time (`persona/asks.rs`, `willing`; `office/asks.rs` falls back to it). A coach on your staff says yes to almost anything. A player's yes starts from his trust in you: the base is 0.5 + 0.5 x (trust - 0.5), so at a stranger's trust (0.4) any ask lands under the 0.5 yes bar, and one on one he wants something back for it. Only a fixed list of asks reads his makeup. An ask outside it ("lead the room") reads trust alone and runs nothing (`Request::Other`). In a room the game turns a conditional yes into a yes (`talk/mod.rs`, `room_ask`), so TreVaughn's "not just told" came from the voice, not the game.
- **Nothing you put up counts toward an ask.** The OC job and the flip are weighed apart: the job only inside an interview's hiring talks (`office/deals.rs`, `role_for`), the ask by `willing`. Only a role for a player who wanted one is read with it (`gives_role`). An exchange in one line ("get me X and I'll do Y") exists only as a money request to a boss or a booster (the ear's rules, `live_talk/persona/ear.rs`).
- **Recruits never follow a coach who moves, except your own men's.** When a college coach changes schools, the players close to him can follow (`recruiting.rs`, `follow`, from `staff.rs`), but his recruits stay put. Only your own men's commits waver and follow them (`ground/staff/carousel.rs`, `BOND`, `FOLLOW`). There is no ask for "bring the kid with you": `steer` is a high school coach's.
- **The voice plays every man as a polite professional.** `VOICE_RULES` tell him to push back "the way a real professional in your position does", say "you can still disagree plainly" and "speak of hard things with care". The respect line bans "yes sir" as stock courtesy (`talk/leverage.rs`, `respect_words`; `docs/design/leverage.md`, "Respect"). Cain's words were "organic and natural"; the ban was Claude's reading. His makeup reaches the card as a few mild tags ("driven, wants more", "hates to lose", "a grinder"; `talk/who.rs`). With nothing about football's culture on the card, the model's own polite default fills the gap.
- **Her job wasn't on her card.** Academic support "answers to the athletic department, not to him", its talk decided by the rules, its job never on the line (`talk/everyone.rs`, `support`). A support head has no job security want, and LV1 counts a threat fair only on one (`leverage::judge`). So the ear could only file "fix it or you're out" as an insult to her pride. That is the org chart, not real power: a head coach who wants his academic director gone can usually get it done through the AD, and she knows it.
- **"everyone" answered her ask, and her ask is nothing the game can grant.** The team rules have going to class and study hall (`folk/rules.rs`), nothing that ties grades to practice. Her ask came from the voice, not the game, so the ear's `answer` act (an ask on the table) had nothing to take, and it guessed praise.
- **The time of year reads your own games.** `talk/between.rs`, `moment`, asks whether a game was played since fall camp from `w.seat_games`, your own games with the team, which are empty for a coach who just took over. The world keeps the finished season's dates until the day after the Super Bowl (`clock.rs`), so January reads as fall camp.
- **The leaders' meeting is one seat.** `folk/takeover.rs`, `leaders`, says "The captains and the voices of the room come by one at a time." over one `Who::Group("The team's leaders")`.
- **A plan is a promise to the ear.** Its promise rule: "telling a player what he will get (the job, the ball, a role) commits the coach".

Covered already by the fourteen: Sarah pushing her own ask every line ("Power sets how he speaks", "His concerns wait for their moment", "His card follows the talk"); the man lighting up at the OC job ("He feels what you just said"); the job read as the step he wants ("His wants are read against the job"). None of them changes what a man will do for you, or gives him football's voice.

### Item 15. A plan isn't a promise (question 4)

- **What changes:** the ear tells a plan from a promise. What you plan for the team or for his work ("we'll be blitzing a lot more", "we'll build your upper body", "I want you leading the room") is a plan: he keeps it as what you told him and expects it, but it isn't judged as a promise. A promise is a commitment about what he will get, said as certain ("you're my starter", "you'll get 20 carries a game"), or said with promise words. Real players hold a coach to the second, not the first.
- **Example:** "We'll be blitzing a lot more this year" puts nothing on TreVaughn's promise ledger.
- **In the code:** the ear's promise rule (`ear.rs`); a plan kept on the talk as what you said (`Open`), never in `Folk.promises`.

### Item 16. What he'll do comes from the man (question 5)

- **What changes:** whether a man does what you ask is weighed from who he is and what's in it: his makeup (ambition, loyalty, honesty, leadership, work ethic, competitiveness), the power between you (the leverage read), what it costs or gains him, and what you put up for it. Everyone gets the weighing, coaches at other schools too. The flat no for anyone outside your staff goes.
- **Example:** offered your OC job for the kid he recruited, a driven coach with little loyalty to his school: "Make it official and he's coming with me." A loyal one: "I'll take the job. I won't work that kid while I'm still on their payroll."
- **In the code:** `persona/asks.rs`, `willing` and `score`; `office/asks.rs`, `willing`; the turn's request branch (`talk/mod.rs`, `Act::Request`).
- **Replaces:** lane N3's flat rule for people outside your staff (a build pick, never agreed).

### Item 17. Your word is a yes from your own people (question 6)

- **What changes:** your players and staff say yes to the head coach, as real ones do. A no is rare and has a reason he can say: he's on his way out (the portal lean, a decision to transfer), the bond is broken (trust at the nasty bar), or the ask is against his own interest (a starter asked to change positions, a pay cut), weighed as today. How well he does it is where his makeup, his trust in you and his standing in the room show: a wary man says yes and goes through the motions; a leader the room follows makes it happen.
- **Example:** TreVaughn, asked to lead the linebackers in the weight room: "Yes sir. I'll have them in there at six." Whether the room follows is his leadership and their regard for him.
- **In the code:** `asks.rs`, `score` (the trust base), and what a yes runs (`run`), which reads trust and makeup for how well.
- **Replaces:** trust as the base of a player's yes (lane N3, a build size).

#### TD7 built (2026-12-11; Claude's picks, proposed, not confirmed)

Items 16 and 17, built in `world/folk/persona/asks.rs` (how it works: `docs/reference/how-it-works/live-talks.md`, "What he'll do for you"). The sizes above stand; where they left a choice:

- **Your own people** are your players and, while you're the head coach, your staff, coaches and support alike. "On his way out" for a player is the portal or a portal lean of 0.3 (the whisper's bar); for a coach, a yes to another school. The 0.75 replaces the power read for them; anyone else gets trust and power.
- **Against his own interest**: a position move, a pay cut, playing hurt, reporting from a holdout, special teams for a starter, mentoring the kid who'd take his job.
- **What you put up** is counted by the deal weighing's answer: 0.3 for a deal he'd take, 0.15 for one he'd take with a little more or later. A price already in the line that still isn't enough is a no.
- **A coach at another school** working his school's kid for you: -0.3 before what's in it; his price is a job on your staff. Other asks of people outside your staff read their warmth, a reporter's story costs -0.2, and when the rules decide no ask moves them.
- **How well**: trust, work ethic, professionalism, half the margin of his yes, and his standing with the men an ask runs through; past 0.15 either way he makes it happen or goes through the motions, said in his yes and felt in what runs (a tenth on a talk's odds and a pitch, 8 points on a mentor tie).

### Item 18. A deal can ask something back (question 7)

- **What changes:** an offer can carry what he does in return ("the OC job is yours if the kid comes with you"). The ear hears it as one deal, and the game weighs it as one: what it gives him against what it asks of him, for anyone. It stays an unwritten condition, as in real life, never a clause in his contract. What he agreed to is kept as his word and checked on its fact (the kid signs with you), and whether he delivered colours your next talk with him.
- **Example:** the position coach takes the OC job on the condition; the kid's choice decides whether he delivered.
- **In the code:** the ear's DEALS and its "get-me-X-and-I'll-do-Y" rule, today a boss's or a booster's only (`ear.rs`); `terms::Offer` gains what he gives back; `office/deals.rs`; `persona/deals.rs`; his word on a fact through the custom promises catalogue (`folk/parts/`).

### Item 19. Recruits follow their recruiter (question 8)

- **What changes:** when any coach changes schools, the kids he recruited weigh following him, by the rule your own men's commits already use. A kid who has signed is held by the world's signing rules.
- **Example:** you hire Kentucky's receivers coach as your offensive coordinator in December. Two of his Kentucky commits reopen, and one follows him to you.
- **In the code:** `ground/staff/carousel.rs` (`BOND`, `FOLLOW`, today for your men only); `recruiting.rs`, `follow` (players only), called from `staff.rs` when any opening is filled.

#### TD9 built (2026-12-11; Claude's picks, proposed, not confirmed)

Built in `world/follow_recruiter.rs`; how it works in `docs/reference/how-it-works/recruiting.md`, "Recruits follow their recruiter". The carousel's rule is now two shared reads (`carousel::reopen_chance`, `follow_to`), so your men's results don't change. Picks:

1. **Whose kids:** at another school, his kids are the commits his staff's own split of the states gives him (`default_area_coach`), read before he leaves; at your seat, your areas. A head coach recruited his whole class: it reopens by the firing rule as before, and every kid who reopened weighs him.
2. **When:** another school's commits settle the day he is hired, not a week later: his old staff calls every one that day (the call's half in `reopen_chance`). Your own men keep their week and your call.
3. **Who follows:** the carousel's 45% of those who reopen, to a college near the old one's level that takes his stars. None follow to the NFL or a high school; they still reopen.
4. **A follow is a flip:** through `recruiting::commit_now` (the flip count, his story, the news for 4 and 5 stars), with a line in his story naming the coach.
5. **Into your class:** a man you hire brings his followers straight into your class with a memo in his words ("They came because of me, Coach"). Asking him to bring them, and his push on each kid, is item 20 (TD8).
6. **You moving:** your commits weigh you as any coach's do; as a head coach, every commit you leave. Your new recruiting coordinator tells you who followed.
7. **Not measured on a world:** the sizes are the carousel's (BOND 0.35, FOLLOW 0.45), proposed, not confirmed; unit tests only (`tests/follow_recruiter.rs`).

### Item 20. Ask him to bring them (question 9)

- **What changes:** a new ask for a coach you're hiring: bring the kids he recruited. He answers by item 16. Once he's on your staff, his push adds to each kid's pull toward following him. A man low on loyalty and high on ambition may start before he leaves, and his school can find out and let him go.
- **Example:** "Hire me and Hammond's coming with me. I've had that kid since he was a sophomore."
- **In the code:** a new request in the ear's REQUESTS (`ear.rs`); its run adds to item 19's pull.

#### TD8 built (2026-12-11; Claude's picks, proposed, not confirmed)

Items 18 and 20, built in `world/folk/persona/his_word.rs` and the turn (`talk::back_weighed`); how it works in `docs/reference/how-it-works/live-talks.md`, "A deal that asks something back, and his word". Picks:

1. **How the ear marks it:** an offer whose line asks something back carries `value` back, and every request in that line rides on it (`Offer::back`). The asks a deal carries aren't weighed again on their own.
2. **Weighed as one:** only a deal he'd take as it stands is weighed with what it asks; each ask is weighed with the deal counted for it (TD7's `put_up`). Anything short of a yes on an ask makes his answer a counter with the deal alone.
3. **The word's fact:** a kid by name commits, signs or plays for you; for "bring your commits", any one of the commits who weighed him the day he's hired. Kept the day one comes; broken once all have gone elsewhere, or 400 days after his hire. Other kinds of word are weighed, not kept (in `GAPS.md`).
4. **Never a clause:** the word is kept on its own store, not on his contract or the promises catalogue (whose facts are about your word, read by an argument too small to name a kid).
5. **His push:** 0.1 x (half his recruiting, half the bond: how long the kid has been his commit, a year for all of it) on the kid's chance to reopen and on the 45% who follow, only the day he's hired onto your staff and only for kids his word covers.
6. **Starting early:** asked on its own before a deal, at 0.5 x (ambition z - loyalty z), at most 0.5. His school finds out at 0.35 less a tenth of his professionalism z and of any honesty below the middle (0.1 to 0.6), lets him go for cause that day, and his kids weigh him as any man who left.
7. **His next talk:** his card's history with you says what he gave you his word on and whether he delivered.

### Item 21. Football's respect (question 10)

- **What changes:** respect for the head coach shows in football's own forms. Players and young coaches say "yes sir" and "Coach" as often as real ones do: more in the South, more from younger men, by his makeup, never every line. He takes your ask and owns it. A disagreement goes up to you once, then it's done your way. Cain's "organic and natural" (2026-12-10) stays.
- **Example:** "Yes sir. Upper body, I'm on it."
- **In the code:** `talk/leverage.rs`, `respect_words`; `docs/design/leverage.md`, "Respect"; `persona/speech.rs`, `habits`, beside item 5's address.
- **Replaces:** the leverage spec's "never by stock courtesy ("yes sir", "with all due respect")" (2026-12-10, Claude's reading of Cain's words).

### Item 22. His fire comes through (question 11)

- **What changes:** his competitiveness, ambition, temper, ego and work ethic reach the voice the way football men show them: the edge, the hunger, the chip on his shoulder, going after a chance when he sees one. The card says what each means in football, not a mild tag. The voice plays "a football man in his position", not "a real professional". The guards stay: no caricature, never race, and no cursing at you unless the bond has turned nasty.
- **Example:** the driven coach offered coordinator: "That's the job I've chased for ten years. Tell me what you need."
- **In the code:** `talk/who.rs` (the makeup words); `VOICE_RULES` (`voice.rs`).

#### TD10 built (2026-12-11; Claude's picks, proposed, not confirmed)

Items 21 and 22, in `persona/speech.rs` (`yes_sir_rate`, `yes_sir`, `say_yes_sir`), the voice's card (`cards.rs`, `habits`), `talk/leverage.rs` (`respect_words`, `owns_words`), `talk/who.rs` (the fire lines) and `VOICE_RULES` (`voice.rs`); how it works in `docs/reference/how-it-works/live-talks.md`, "Football's voice". The cause: the respect line banned "yes sir" outright, the voice played "a real professional" with nothing about football's culture on the card, and his fire reached it as mild tags, so the model's own polite default filled the gap ("only if they want to", "not just told").

1. **"Yes sir" is the game's call, line by line.** When your line asks him something or tells him a decision, a keyed roll against his rate puts "Yes sir" ("Yes ma'am" to a woman, "No sir" if he won't) on his card for that line, in place of what he calls you. The voice never chooses it.
2. **Who and how often.** You must be the head coach. A player (yours, a recruit, a transfer or a draft prospect): 0.5 of those answers when his home state is in the South, 0.33 elsewhere. A coach under 35 on your staff or interviewing for it: half that, by his home state. A pro 26 or older or in his fourth pro season: 0.05 anywhere. Nobody else (older coaches, support staff, bosses, boosters, agents, the outside). His makeup leans it: ×(1 + 0.25 × professionalism − 0.2 × ego) on the makeup's z scale, between ×0.6 and ×1.4, at most 0.9.
3. **The South** is the Census South: AL, AR, DE, DC, FL, GA, KY, LA, MD, MS, NC, OK, SC, TN, TX, VA, WV.
4. **Never two lines running:** no "yes sir" when his last line called you anything. A "yes sir" line takes the place of the rest the line two back would have given (TD1's one line in three), since item 21's own rule is "never two lines running".
5. **Never once it's nasty:** no "yes sir" when his respect is worn (trust 0.2 or under) or he isn't in football's respect at all.
6. **He owns your ask.** Your players and your staff, when you're the head coach, carry on their Respect line: they take an ask they're doing and own it, with no condition the card doesn't give them, and a disagreement goes to you once, then it's done your way. Whether he does it and on what terms stays the game's (`asks`, lane TD7).
7. **Respect's words:** "the way it does in football: in what you say and how, and in "Coach" or "yes sir" only where your way of talking puts them, never piled on, never an empty "with all due respect"".
8. **His fire on the card:** the top band of ego, temper and ambition for everyone, and of competitiveness and work ethic for a player (coaches keep no such stores), says what it means on a football team: "proud, with a chip on his shoulder: needs to hear he matters and doesn't take being doubted quietly"; "hot-headed: carries an edge, takes a slight personally and it shows fast"; a player's "driven: wants to be great and get to the next level, and goes after a chance the moment he sees one", anyone else's "driven: hungry for the next step up, and goes after a chance the moment he sees one"; "a competitor: hates to lose at anything, a rep, a drill, a game of cards"; "a grinder: first in and last out, would rather show it in the weight room than talk about it". The bands are the ones `who.rs` used before; the low bands are unchanged.
9. **The voice's rules:** pushed back on, he answers "the way people in football do in your position" (was "a real professional"), and his personality, mood and heat come through "the way people in football show them (the edge, the hunger, the chip on the shoulder, going after a chance the moment you see it)". "People in football" rather than "a football man", so a woman on staff isn't played as one. The guards stay: no caricature, never race, no cursing at you unless it's nasty.

Replays on the real model (2026-12-11, the project folder's `afm/td10-replays-2026-12-11/`): a sophomore captain in a one-on-one, Cain's TreVaughn line nearly word for word, then four more asks. He took every ask and owned it ("Yes, I can lead that. Upper body is something I know I need to work on... I'll get the guys in the room together"; "I'll do it."; "Got it. I'll have the guys there"; "I'll tell them tonight. Seven on Monday works."), with no "only if they want to" and no "not just told". "Yes sir" came twice in nine lines, both from his drawn way of calling you; the game's own roll had only three chances (the other ask lines followed a line where he'd called you something, or the ear didn't read them as asks) and didn't fire, which is about what a 0.33 rate gives.

### Item 23. A threat to her job is heard as one (question 12)

- **What changes:** when you put someone's job at stake ("fix it or you're out"), the job is on their card, and the ear files the line as a threat to it, not an insult to pride. A curse with it still costs trust as an insult. A threat the record backs (20 of 117 players below the grades line) is a fair challenge: it hits home without costing trust, as LV1 judges a coach's.
- **Example:** Sarah, told "fix it or you're out" after that term, takes it seriously: "Understood. You'll have a plan on your desk Monday."
- **In the code:** staff wants (`persona/wanting.rs`, no job security want for support staff); `leverage::judge` (a threat fair only on `WantKind::Security`); `talk/everyone.rs`, `support` (academic support's job never on the line); the ear's threatened.

### Item 24. The head coach's reach (question 13)

- **What changes:** a person's read of their own exposure counts your real sway, not only whom they report to. Academic support answers to the athletic department on paper, but a head coach who wants his academic director gone can usually get it done through the AD, by how strong your hand is with your boss (LV5's read of your record and your seat). The rules' own calls stay out of your reach: an eligibility ruling, a medical hold, and the trainer's job under the NCAA's independent medical care rule.
- **Example:** where you've won, Sarah knows the AD backs you; on a hot seat, less so.
- **In the code:** `talk/everyone.rs`, `support` (`CastRole::Academic`: `Decides::Rules`, `on_the_line` false); `talk/leverage/boss.rs` (your hand with your boss).

### TD11 built (2026-12-11; Claude's picks, proposed, not confirmed)

Items 23 and 24 in `talk/reach.rs`, `wanting::raw`, `everyone::support` and `items::items`; how it works in `docs/reference/how-it-works/live-talks.md`, "Threats and reach".

- **Whose call each job is.** Yours outright: the strength coach, operations, the chief of staff, a college's personnel director. Through your boss (0.75 strong, 0.5 even, 0.25 weak, the sizes above): college academic support, communications, an NFL club's cap manager and scouting director, and an NFL club's head trainer (he works for the club; the medical calls stay his and the doctors'). Out of reach: a college or high school trainer (the NCAA's rule, a school's own medical staff) and a high school counselor (the school's, not the program's). None of it when you're an assistant.
- **Her job want.** Your say times 0.5 when the talk touches the job and times 0.1 in any other talk, so a first line that names the job has a want to land on. A coach on your staff keeps his own job want (`stakes::job_weight`); only its words on the ear's card change ("keeping his job, on a deal that lasts").
- **What touches the job.** Her report (the academic report, the trainer's report or a second opinion, a staff report that names her), a firing scene, or an earlier line in the talk that threatened her job or pressed it. From then on it's on the line, so a second threat is judged as LV1 judges a coach's.
- **Her reach factor.** "You answer to the athletic department, not to him" now reads your reach: a strong reach counts 0.25 against her hand ("his record carries weight upstairs: if he wants you gone, he can usually get it done"), a weak one 0.25 for it, an even one nothing.
- **Her record.** Academic support's case counts the players the academic report names against the mean of her division's programs: 5 points of share either way counts 0.75, about the usual counts nothing. A threat is fair unless her case is strong.
- **Not changed.** LV1's judge is unchanged: a threat to a coach of yours is fair only while his job is on the line (a holdover, a man called in). A first threat to her job in a talk that isn't about it costs trust as a threat.

### Item 25. A short answer is an answer (question 14)

- **What changes:** a reply of a few words is read against his last line: an answer to his question, a yes or no, or a grant of his ask, on the table or not. It is never a hit on pride unless it says something about him.
- **Example:** Sarah asks for "a say on who's pulled from practice"; "everyone" is heard as the answer (everyone who's behind sits), not "respected on his pride".
- **In the code:** the ear (`ear.rs`): its `answer` act takes only an ask on the table, and it reads his last line for `dodged` ("Any answer, even short ... is an answer") but not for its hits.

### Item 26. Grades can cost practice (question 15)

- **What changes:** a team rule beside going to class and study hall: a player behind in class sits practice, and games if you set it so, until academic support clears him at the next grade check. You set who decides: you, or academic support on its flags. Real programs do both, and "academic reasons" suspensions are common. The time goes to class and tutoring, so his grades come up sooner.
- **Example:** Sarah's ask, "a say on who's pulled from practice when the grades are behind", is this rule's setting; "everyone" sets it for everyone who's behind.
- **In the code:** `folk/rules.rs` (`RuleKind::Class`, `StudyHall`); academic support's report; a missed game through the depth chart; a missed practice's cost from the practice model where it's built (`docs/design/training.md`, not built).

**TD13 built (2026-12-11; Claude's picks, proposed, not confirmed).** How it works: `docs/reference/how-it-works/people.md`, "Grades and practice". The picks:

1. Behind is under a 2.0 this term or failing a class.
2. The weekly grade check reads the college term in progress on its own draws, as the professors' reports would; a high school's on his level plus a six-week grading period's swing (sd 0.25).
3. The checks run only in term; between terms every hold ends and the eligibility rules take over.
4. Academic support decides by default; you can keep the call and sit men from her flags, or send a held man back.
5. Each week held adds 0.03 to his academic level (0.5 to 1.5 times by work ethic and coachability), at most 0.2 a term, as your word on class does (CD2).
6. Held, he is walked to class: half as likely to stop going that term.
7. A held man's practice week: no field work, half the meetings, his individual time only in the film room, no practice knocks.
8. Being pulled costs -0.03 of mood once.
9. Typed, your words set it: games only when you name them, the call yours only when you say so ("I decide", "my call", "run it by me"); "everyone" gives her the say for everyone behind.
10. Setting it in a talk asks for your confirm first, since it sits players.
11. AI staffs don't run it yet (`GAPS.md`).

### Item 27. The time of year comes from the calendar (question 1)

- **What changes:** the talk's time of year reads the team's own season, not your own games with it. After the team's last game it reads next year's spring dates. A coach who took over in January hears "It's the winter offseason: spring practice opens in early March", not "Fall camp is on".
- **In the code:** `talk/between.rs`, `moment` (`played` reads `w.seat_games`).
- **Built (lane TD14, 2026-12-11):** `moment` reads the team's schedule (`facts::team_games`), whoever coached it; after the last game the college line reads next year's spring practice and the NFL's next year's OTAs (`YearDates::new(season + 1)`), and a high school names next season's first game from its state's calendar (`hs_opener`). That last line is Claude's pick, proposed, not confirmed. Test: `tests/persona_standing.rs`, `the_time_of_year_reads_the_teams_own_season`. How it works: `docs/reference/how-it-works/live-talks.md`, the history card's time of year.

### Item 28. Captains one at a time (question 2)

- **What changes:** the leaders come by your office one at a time, as the scene says. Each has his own talk and card, and each hears only what you say to him.
- **In the code:** `folk/takeover.rs`, `leaders` (one `Who::Group`) and its step "Your office, one at a time".
- **Built (lane TD15, 2026-12-11):** one meeting a captain on the takeover's agenda, him alone in your office (a club's captains on the phone), each with his own talk, card and picks; the high school's seniors who lead stay together in the weight room, as the place says. How it works: `docs/reference/how-it-works/live-talks.md`, "Captains one at a time". Claude's picks, proposed, not confirmed: (1) in the winter rush they come by 15 to 30 minutes apart between 9:30 and 11:00; (2) each meeting's two picks keep the old room's sizes for one man (carry the message +0.04 trust; take your time with him +0.07 and an hour); (3) a man filled in before any vote is titled "a leader in the room", not "a captain"; (4) a man gone from the roster before his meeting takes it off your calendar; (5) the ideas: how he took the change, what he hears in the locker room, what he needs from you, help leading the room.

### Lanes (proposed, not confirmed)

One fresh thread each.

| Lane | Items | What it does | After |
|---|---|---|---|
| TD7 What he'll do | 16, 17 | The will weighed from the man, the power and what's in it; your own people's yes | TD1 (it reads the power between you) |
| TD8 Deals and his recruits | 18, 20 | A deal that asks back; ask a coach to bring his recruits | TD7 and TD9 |
| TD9 Recruits follow their recruiter | 19 | The world's rule for every coach's move | Any time; alone in `recruiting::follow` and the carousel |
| TD10 Football's voice | 21, 22 | Football's forms of respect; his fire on the card and in the rules | TD1 (same respect line and voice rules); never beside TD4 or TD5 |
| TD11 Threats and reach | 23, 24 | A job on the card when it's at stake; your sway past the org chart | TD1 |
| TD12 Plans and short answers | 15, 25 | The ear's line between a plan and a promise; a short answer read against his last line | Any time; never beside TD3 (both change the ear's rules) |
| TD13 Grades and practice | 26 | The grades rule and academic support's say | Any time |
| TD14 Time of year | 27 | A small fix | Any time |
| TD15 Captains one at a time | 28 | The leaders' meeting as one-on-ones | GM1 (rooms) |

"A line to one man is his" (question 3) is GM2's, in `docs/design/group-meetings.md`.

### Sizes (proposed, not confirmed)

- **A yes (16):** the 0.5 yes bar and the 0.35 bar for "he'd do it for something" stay. Each trait that bears on an ask moves it up to 0.15 at its ends. The power read moves it 0.1 toward the side that decides. What you put up counts by its worth to him against the ask's cost, through the deal weighing.
- **Your own people (17):** they start at 0.75. On his way out, or trust at the nasty bar (0.2), takes 0.4 off. Asks against his own interest weigh as today.
- **His recruits (19, 20):** the carousel's sizes for every move (`BOND` 0.35, `FOLLOW` 0.45 to a school near the old one's level). His push adds up to 0.1 to a kid's lean, by his recruiting and their bond.
- **"Yes sir" (21):** a player answering his head coach's ask or order says it in about half of those answers in the South and a third elsewhere; a young coach half as often; a veteran pro rarely; never two lines running.
- **Fire (22):** one line on the card for each trait in its top band (the bands `who.rs` uses today).
- **A job at stake (23):** a job security want at weight 0.5 on any staff card when the talk can touch the job: a report on the work, a firing scene, a line that names it.
- **Your reach (24):** your say on a support head's job is 0.75 with a strong hand with your boss, 0.5 even, 0.25 weak. Never on the rules' own calls.
- **A short answer (25):** four words or fewer, read against his last line when it asked a question or asked for something.
- **Grades (26):** who decides (you or academic support) and whether it covers games are the rule's settings; he sits until the next weekly grade check clears him.

## 13. TD1 as built (2026-12-11; Claude's picks, proposed, not confirmed)

Items 3 to 5, built in `world/folk/persona/talk/lead.rs` and `persona/speech.rs` (how it works: `docs/reference/how-it-works/live-talks.md`, "Who leads a talk"). Each pick below is Claude's, where the items left a choice:

- **Who asked, by the meeting.** You: a holdover's meeting, a staff report, the academic and trainer reports, the recruiting, plan and old coach meetings, an interview, a firing, a discipline meeting, the staff meeting, the combine talk, the draft talks, a sit-down, a reference call, a recruit's home visit, call, message and official visit, a portal call or visit, a donor's meal, your one-on-ones and the negotiation calls. Him: your boss's meetings, a GM's call, a tour, a booster's visit, a staff member's line, a proposal, star power, a second opinion, a ritual, a parent's and a family's call, a signee's release, a college's call, a job interview and job call, a reach-out, a backchannel, an agent calling you back, a one-on-one he asked for to tell you he means to leave, and a rules matter (infractions lane IF6, merged while TD1 was open: your director of compliance bringing you a break, the NCAA's investigator interviewing you, your athletic director with the decision). Ground's scenes, dates and trips: no read yet.
- **Close.** Your player: his bond "trusts you" or more (`bonds::tells_you`). Anyone else: trust 0.75 or more (`CLOSE_TRUST`), the trust scale's stand-in for "trusted". Close men don't share the lead in a formal meeting: an interview, a discipline meeting, a firing, a holdover's meeting, the combine talk, your boss's meeting, a rules matter.
- **Power.** Your boss: more, even with a weak hand. Your players, recruits, transfers and prospects: less, even with a strong hand. Your staff: less while you're the head coach, even when you're an assistant. A coach you're interviewing: less, even with a strong hand. Your partner and a rules talk: even. Everyone else by his hand.
- **He waits for you, typed only.** The discipline meeting's opener (a violation, an arrest, a court date) and a holdover's pitch wait for your first typed line, and his card gives them to say on his first answer. On the chips alone he still speaks as it opens, since the chips answer him. The interview's bank opener is gone on both paths. A one-on-one's point openers wait for item 6 (lane TD3).
- **Pushing past.** A quarter of a doubt's trust, 0.01 (a doubt is the jab that costs 0.04), once a talk, when he leads and holds more of the power or is your boss (whatever his hand: it's his meeting to run), and your line asks, decides, threatens or sets a deadline while his last line asked you nothing. The ear's acts stand in for your direction until item 1.
- **What he calls you.** Item 5's people, plus: a high school coach and a reporter say "Coach"; people at another school or club who'd hire you say your first name. His card rests the title for two lines after he uses it, so never two lines running and at most about one in three.
- **Replays** (real model, 2026-12-11). `finley` (Cain's four lines word for word): the interview opens with you; he answers about his family and his road before any football, names a real weak spot, resets when told it's the coordinator's job, and says he wants to call plays. `pinkney` (a player called in about a curfew break): you speak first; he says what he came in with on his first answer and takes the punishment without arguing. The earlier facets read no worse; one title slip ("Coach", then "sir" the next line) led to the rest replacing the habit that says what he calls you. Both again after TD2 merged (its `finley` facet, the job read on his card): Finley opens on his wife, his daughter, church and his road, says "Coach" once in four lines, asks you back after naming his weak spot, and takes the correction as "Offensive coordinator is the job I came to talk about"; Pinkney waits for you and says what he came in with on his first answer, with TD2's ideas for the ruling under the box.

