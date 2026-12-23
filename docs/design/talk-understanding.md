# Live talks: people who think (final proposal, version 3)

Written 2026-12-17 for Cain. **Design only.** No code has changed.

**Where this stands.** Cain set the direction on 2026-12-17 at 13:44 UTC: the person across the table must think and decide for himself, from what you said, with no branch tree of labels (his words in section 1). That direction is his. This is the final proposal: version 2, with what Codex's final review got right and what Claude corrects in it. **Cain answered it the same day** ("agreed on 7" at 18:16 UTC, then "all 7" at 18:48 UTC): the six questions in section 21 are agreed as picked there, and the faults in section 2.6 are fixed with the build, not earlier. The flow and the lanes stand as written. Every size is **proposed, not confirmed** until measured. **MT0 is built** (the measure, `docs/trials/live-talk-mind-mt0.md`, and the core, section 23, 2026-12-18); no talk runs on it yet.

**Versions.**

- Version 1 (PR 1172, commit `b213c22`): a better reader in front of the same game rules.
- Codex's first review and Claude's answer (`docs/design/talk-understanding-response.md`): both kept every decision in game formulas. Cain's answer: that was the mistake.
- Version 2 (PR 1176, commit `7ed1705`): people who think.
- Codex's final review (`docs/design/codex-second-opinion.md`, PR 1179, commit `30d65de`): backs version 2 and asks for changes.
- This version takes those changes in. Section 22 lists what changed, what Claude had wrong and where Claude corrects Codex. Older versions are in git history.

**How to read it.** Paths are from `crates/` unless they start with `docs/` or `afm/` (the project folder). Every claim about today's code was checked on main at `f600545`. Claude read all 67 code spots Codex's final review cites; all hold (one note in section 22).

## Contents

1. What Cain asked for
2. Why talks can't do it today
3. The rule
4. How a line flows
5. His picture: what his mind is given
6. What he returns
7. Your word and his: promises
8. Decisions that last
9. Money that adds up
10. How he takes you
11. Talking that pays off
12. Keeping him honest
13. Thinking, models, cost and speed
14. No key, AI coaches, rooms and old saves
15. What stays, what is replaced
16. Cases, end to end
17. Risks
18. How to prove it works
19. Lanes
20. Agreed rules this changes
21. Questions for Cain
22. What changed from version 2, and where the reviews stand
23. MT0's core, built
24. MT2, your players on the mind, built

---

## 1. What Cain asked for

His words, 2026-12-17 (UTC):

- "The live talk was always supposed to be a engine that basically turns my words into an action or a thought into the game." (12:08)
- "What do you see as a AI? Because right now it's just filling in blanks." (12:08)
- "A promise should be something that I give when I'm absolutely sure." (12:01)
- On boosters: "they're wealthy, they care about their image, they are often egotistical" ... "I feel like nothing I say in that conversation is going to make it able for me to convince them" ... "It doesn't give them any train of thought." "I'm not saying that every booster should just say yes, yes, yes blindly, but there should be a way for me to actually convince him." (13:30)
- On a player whose coach was fired: "The only thing he will listen to is if I promise him something." "I can talk to a player and talk to him about his personal life, his family, trying to make a personal bond with him, and that should be sufficient as well." (13:30)
- "I ask it about his family. It asks about his snaps" ... "It constantly is searching for an end goal" ... "You don't get rewarded for actually talking to it, which makes it actually useless." (13:44)
- "It just needs to have a thinking aspect" ... "whenever you make the AI think less and less and less, it gets closer to this structured binary branch tree." (13:44)
- "AI has a proclivity" ... "to be pleasing. And I do feel like there should be baselines in that, of course." (13:44)
- "I don't want a branch tree of decisions." (13:44)

And on 2026-11-07, when the update started: an AI "gives me the ability to use real life logic"; "I only want it to make direct influence immersive"; a promise must be "checked by the game" and "locked to the game even if the API would run out".

**From his talk with Codex, as Codex's review reports it.** That talk is not in this thread, so these are Codex's words for his, and his to correct:

- He would accept a first build that is too easy to persuade, to find out what a good conversation can do.
- A booster's card already holds his money, so "he offers money he doesn't have" is a matter of what he is given to know.
- A meter for how each player takes his coach's way of talking, which moves as the two deal with each other (section 10).
- A family for whom the trip to a visit is a real obstacle (section 16.7).

## 2. Why talks can't do it today

### 2.1 Nobody in a talk thinks

A typed line takes two AI calls with a game step between them (`docs/reference/how-it-works/live-talks.md`):

1. **The ear** sorts your line into labels: 26 kinds of act, topics, claim kinds, 13 promise kinds, request names, commitment keys from a list of 63 goals, and hits on his items. Its rules say: "You never decide anything: the game decides what is true, what he says back and what happens." (`afm-game/src/live_talk/persona/ear.rs`, `EAR_RULES`)
2. **The game** sizes the hits from tables inside the chip caps, and decides his answer, his counters and his own asks with formulas.
3. **The voice** acts out the result. Its rules say: "You never decide anything: the game already did." (`afm-game/src/live_talk/persona/voice.rs`, `VOICE_RULES`)

So the AI is the ear and the mouth. The decision is a formula. No step weighs what you said the way the man would.

### 2.2 The rule that made it so

The first plan (2026-11-07, `afm/live-talks/proposal.md`) put one rule under everything: "the AI only reads your words and writes theirs. The game decides every result from attributes, traits and the world's facts." Claude wrote it into the plan; Cain agreed to the plan. Version 3 of live talks kept it (`docs/design/live-talks-persona.md`: "The game decides everything that matters"), and so did his asks ("built by the game" ... "The AI only says them", question 3) and the sizes ("inside today's caps", question 1). Version 1 of this file, Codex's first review and Claude's answer all kept the rule and tried to make the formulas smarter.

The rule had fair aims: the AI can't invent facts, can't be sweet-talked, and a save plays the same without a key. But it put every decision in a formula, and a formula only reads what it was built to read.

### 2.3 What the formulas read, in Cain's two cases

**A booster asked for money** (`afm-engine/src/world/folk/asked.rs`, `fund`). If he gave lately, no. Otherwise his yes is a roll against a chance of 0.15 + (trust - 0.4), plus 0.1 if he wants NIL deals, plus 0.1 or minus 0.05 if he wants to win now (by last season's record). Nothing else. The ask, `Request::Fund`, has no fields (`world/folk/persona/terms.rs`): no amount, no purpose, nothing in return.

Every donor has a full makeup (`world/capital/donors.rs`, `Donor`): what he could truly give (`capacity`), his bond with the school, nine kinds of wants, the rooms he'd fund, an NIL-or-buildings lean, how much he likes to collect on a gift later, his circle, and traits for ego, warmth, honesty, meddling and patience. The talk's ask reads none of it. "Give me your money now and I'll land you a five-star edge" counts the same as saying nothing.

**Your player asked to stay** (`world/folk/persona/asks.rs`, the `Request::Stay` arm of `score`). His yes reads his trust in you, the power between you, his loyalty, his ambition, how far his portal lean is past the line, and what you put up in the same line (a deal or a promise). Talking about his family grows your bond over the weeks, but this score doesn't read the bond.

### 2.4 Why every talk runs to a promise

- A want counts as met only by a promise or an agreed deal (`world/folk/persona/wanting.rs`, `met`).
- A want that isn't met and weighs at least `ASK_WEIGHT` (0.22) becomes his own ask (`world/folk/persona/talk/mod.rs`).
- The voice's card tells him to ask it: "What you ask the coach yourself, after you answer the coach's line" (`afm-game/src/live_talk/persona/cards.rs`).
- A claim about where he stands becomes a promise when the line made none, for your players (`talk/mod.rs`, `standing`) and for recruits (`talk/recruit.rs`, `standing_promise`).

So an honest answer never settles him, he keeps asking, and the only big lever in his decision is a promise. That is "it asks about his snaps" and "it constantly is searching for an end goal".

### 2.5 Why talking isn't rewarded

A warm line can move his trust a little, inside the chip caps. A typed line to a booster or a boss is held to `CAP_UP` (0.02) of trust (`world/folk/persona/office/mod.rs`, `cap`). His decision in the same talk barely moves. Five minutes about his family lands as a few small hits on trust.

### 2.6 What a thinking mind alone would not fix

Codex's final review read the paths behind the talk. Each of these would undo or bend what a thinking man decided. All checked in the code:

- **"I'm staying", then the portal.** His yes takes a share off his lean (`asks.rs`, `STAY_WORD`). On his decision day the game rereads his situation and sends him out if the lean is still past his bar (`world/recruiting.rs`, `intents_day`). He can say he's staying and enter the next morning.
- **Money with no terms.** A typed yes raises the collective's base by a flat 5% (`world/folk/persona/office/asks.rs`, `FUND_RAISE`), whoever he is. The capital screens' ask books a share of his own means for the same man: a third of it a year into the collective, or a pledge to the drive (`world/capital/gifts.rs`, `ask`).
- **A pledge counts before it is paid.** A new pledge starts unpaid, over one to five years (`world/capital/pledges.rs`, `make`), and a drive counts unpaid pledges as raised (`world/capital/drive.rs`, `raised`). Money that waits on a condition would fund the room before the condition is met.
- **A booster's yearly figure isn't his own.** For most college boosters it is drawn from the collective's base each time he is read (`world/folk/cast.rs`, `booster_info`). When one booster gives, every other booster's figure rises.
- **Orders inside the cards.** His leverage ends in a stance he is told to take ("You ask, you don't push", `world/folk/persona/talk/booster.rs`, `stance`, and the same for every kind through `Leverage::stance`). How your manner landed is picked by a table (`persona/manner.rs`, `land`) and the card says "answer in kind". Reused as they are, they would decide for him through the prompt.
- **A promise judged on practice.** It passes when no man is ahead of him and falls back to the two men's overall when a grade is missing (`world/folk/promise.rs`, `Cond::Practice`). Neither shows he got the work.
- **The boss asks for a measure by rule.** An aim he can't measure gets "he asks what he can measure it by" every time (`world/folk/commit.rs`, `Took::Vague`).

Cain, 2026-12-17: these are fixed with the build, each in its lane (section 19), not earlier on their own.

## 3. The rule

**He thinks and decides as himself. The game keeps him true to the world.**

1. **His mind is an AI call that plays the whole man.** It hears your line, thinks as him, decides what he does and says it.
2. **The game gives him the truth and keeps him to it.** Who he is, what he has, what he knows, what he can do. It checks what you claim, carries out what he decides, holds both of you to what was agreed, and remembers.
3. **What he decided stands.** No formula decides it again behind him. It changes only when something real changes, and then he thinks again.
4. **Labels may record what happened. They never decide what happens.** Structure appears only where the world has to carry something out or remember it. Nothing sorts your words.

Cain's other rule from 2026-11-07 stands: a promise is checked and locked by the game, even if the API runs out. The world's own ranges stay (morale moves growth at most ±15%). Section 20 lists the agreed rules this replaces.

## 4. How a line flows

**Today:** your line, then the ear (labels), then the game (formulas decide), then the voice (acts it out). Two calls.

**Proposed:** one call, then the game.

1. **Before the call** the game puts together his picture (section 5), the talk so far, what is open between you, and what changed since his last line.
2. **The call.** His mind reads your line, thinks, decides if a decision is due, and speaks.
3. **Before anything shows as done** the game checks what he decided: is it his to decide, does he have the means, are the people, dates and units real, does a rule forbid it, does it fit the save as it is now. An ordinary line has nothing to check and shows at once.
4. **If a check fails** he is told the exact conflict and answers once more. If that fails too, the action shows as not done, with the reason. Nothing is shown as done and undone on the next line. The check is about facts and means, never about whether his choice was wise: a surprising yes that is valid stands.
5. **Booked once.** His line, his note, what was booked and any later wake-up are written together under one id. A retry, a second confirm or a reload of a finished turn gives the same result, never a second gift or promise. A late reply can't overwrite a newer decision. A timeout or a refusal by the model books nothing, and you can say the line again.

The talk is sent as a real conversation, not as a fresh card each line:

- The mind's rules: fixed, the same for everyone, cached across all talks. Kept free of examples (examples in the ear's and the voice's rules have leaked into replies before).
- His picture, written when the talk opens and cached for the talk.
- The talk itself: your lines as the coach's turns, his replies as his turns.
- Short notes from the game when something happened in the world or changed (a balance, a deadline, who is in the room, a correction). The current API lets such notes sit inside the conversation without breaking the cache.

**What you see.** His line. A sign that he is thinking. Under his line, only when something was booked: what is on the record (section 7), and a card for money or a decision, built from the checked terms. Actions that cost you keep their confirm, as today. No reading of every line you type. Never his private note.

## 5. His picture: what his mind is given

Written by the game from the world, in plain words, for this man today. Most of it exists already, built by the talk lanes for the cards (section 15). Three rules:

- **Nothing on it is a task or an order.** No "ask him this", no "you push back", no "answer in kind". The facts that give him a strong or weak hand stay; the lines that tell him how to carry it go.
- **Nothing on it is a verdict or a rate.** Version 2 gave him a "gut" from the old formulas, with a rate in words. That lets the old formula decide again through the prompt, so it is gone. His doubts are his own facts: "you met this coach six days ago", "he hasn't signed a class here yet".
- **It holds what he knows, as of now.** Private things stay his (a donor's limit; you learn what he chooses to tell you). Nothing he couldn't know: your depth chart unless he has seen it (Cain, 2026-11-13), his true ceiling, another man's private talk. Background the game makes up for colour can't prove a hardship or leak to someone else.

What is on it:

1. **Who he is.** His makeup in words, his background, how he talks (age, schooling, region, how men like him address a head coach).
2. **His situation today.** What is at stake for him and when it closes: a player's place, his film, the portal's market at his spot and the window's dates, his seasons left; a recruit's offers and visits; a boss's review and his board; a donor's drive and his other school.
3. **His life.** What the world keeps about his home, and what he has told you before.
4. **You and him.** Your history, what is on the record between you (your word, his word, deals), what is settled and what is still open, his notes from past talks, and what he has learned about you (section 10). For a player whose coach was fired: his bond with that coach and what losing him means.
5. **What he can do in this talk.** The moves the world can carry out for a man like him (section 6), with their real limits. A list of what *he* can do, never of what you may say.
6. **The rules he lives under,** as he knows them: the era's NCAA and NIL rules for a donor, his contract for a pro.
7. **For a donor, his own money** (section 9): what he has given and when, what he still owes, what rests on a condition, what he has left.

For each kind of person, lane MT0 reads the actual text sent to the model against the save: is each fact there, is it his to know, is it current.

## 6. What he returns

Each turn his mind returns his line and a short record. Every part but the line is empty unless it happened. An empty record is the normal case: most lines decide nothing, and a talk can end with nobody wanting anything.

- **6.1 His line.** What he says, in his own voice.
- **6.2 His note.** One or two sentences in his own words: what he made of what you said and where he stands. Private. The next turn and the next talk read it.
- **6.3 His decision,** only when he makes one. A move the world can carry out for his kind, his terms (how much, in what unit, who, when, on what condition) and his reason in his own words. A wait names what he is waiting to see and the last day it can wait. A deal can have linked parts (money now, more on a condition, something asked back).
- **6.4 Your word,** only if your own words gave it. He quotes them, with the terms (section 7).
- **6.5 His word,** if he gave you one.
- **6.6 What you claimed** that he can't check himself, in your words. The game checks each one and keeps a lie for the day he could find out, as today.
- **6.7 Where he stands with you now, compared with when this talk began:** trust and mood, each lower, the same or higher, and by how much (a little, clearly, a lot). And his motive in his own words, if one formed ("I'm staying to take his job").
- **6.8 How you came across:** your heat, your language, whether it was aimed at the work or at him, your care, whether you told or asked. Kept for your reputation (section 10).

The moves in 6.3, by kind:

- A donor: give now, give each year, pledge to a room, put a condition on it, ask something back, hold off until something he names, refuse.
- Your player: stay, go, wait, ask something of you, give his word.
- Your boss: take your aim as a goal you'll be judged on, set a goal of his own, grant or refuse what you asked.
- Other kinds get theirs in their own lanes.

A move is added only when the world must do something new (release money that waited on a condition). Never to recognise a phrase or a tactic. A new argument must work with no new move.

## 7. Your word and his: promises

Cain: "A promise should be something that I give when I'm absolutely sure."

1. **A promise is born only from your own words:** a clear undertaking, or a clear yes to his clear ask. He must quote the words, and the game checks that they are in your lines of this talk. No quote, no promise. You never have to say "I promise".
2. **What he believes is not what you owe.** He can leave thinking he's in the rotation when you only said camp is open. That lives in his note as his belief. It can hurt later, as it would in life. No broken promise is ever booked on a belief. (Version 2 let "what he holds you to" make a promise on his say-so. That would have brought the false promises back through the model.)
3. **You see it at once and can take it back.** "Heard as" shows a booked promise with its exact terms. Until you have gained something by it, "that's not a promise" (one line, or one tap) removes it; he hears that and reacts as himself. Once he has acted on it (he stayed, he gave), taking it back is going back on your word, and it is kept as that. A change both of you agree to replaces the old terms, with the history kept.
4. **The unit you said is the unit it is judged in.** "20 snaps a game" stays 20 snaps a game: the world's usage terms count a number a game or a share (`world/folk/usage.rs`). Never the nearest promise the game happens to have.
5. **A condition is kept as said.** "Beat him out in camp and you'll get 20 snaps" is judged only if he beat him out. If a part it needs is unclear (which unit, by when), "Heard as" says so. It never guesses.
6. **A chance is judged as a chance.** "I'll give you first-team work in camp" is kept if he got that work in that time, whoever won the job. That needs a dated record of who worked with which group (the week's practice groups are kept, `training.groups`; the missing part is added in lane MT2). Judged fairly, shut out and hurt must read as three different things. Whether the look was *fair* is his to judge.
7. **No fact, no promise.** If the world keeps nothing to judge it by, you are told, your words are kept as said, and the fact goes on the missing-facts list (custom promises, PW2).
8. **Warm words are not a promise.** "We take care of our guys" is something he remembers. It becomes a promise of care only when you clearly gave your word on it.
9. **Settled stays settled.** He remembers what you answered, across meetings. "Where do I stand?" doesn't come back unless something changed: the man ahead left, his reps say otherwise, a deadline is near. He can still press for more, knowing he asked before.
10. **His word counts too.** "You have my word I'm staying", a donor's condition and what he asked back are kept and judged the same way.

An honest read ("you're third on my chart"), a plan ("I see you in the slot on third downs") and an aim ("I want to be the top recruiting school in this state") are things he weighs. They are never booked. Nothing in the game turns a claim into a promise: `standing_promise` goes on both routes, with the keyword `condition` list (`ear.rs`) and `read_kind`'s role-to-snaps (`world/folk/talks.rs`).

Promises stay on the game's own ledger and catalogue (`world/folk/parts/`, PW1-PW5), judged by the game with or without a key.

**Plans (2026-12-22).** Short of your word, what you tell him you mean to do with him is a plan (`coach_plan`, your exact words): he counts on it, the world judges it by the promises' judges, and one you break costs a third of a broken promise. Built outside the lanes on Cain's yes to "breaking a plan you agreed with a player costs you his trust"; how it works in `docs/reference/how-it-works/live-talks.md`, "Plans he counts on".

## 8. Decisions that last

Version 2 carried a player's "I'm staying" through the old lean. Codex showed the next day's formula can overrule it (2.6). So:

1. **Three things are kept apart.**
   - *How he leans.* A feeling that can move. It lives in his note.
   - *His decision for this window:* stay, go or wait. Booked. The portal's day reads it in place of the lean (`recruiting::intents_day`).
   - *His word.* A promise by him. He can break it, and it costs him.
2. **Going uses the real process:** his eligibility, the window's dates, a held entry while his team is still playing, the proper way back out if his name is already in.
3. **A wait is booked** with what he is waiting to see, who knows, the event on the calendar and the last day he can act. If the event comes after the window closes, he knows he is passing on this window. It wakes once: at the event or on that last day, whichever comes first. (The game already keeps an answer he owes you by a day, `persona/memory.rs`, `Owed`; today a formula answers it.)
4. **When it wakes, he thinks again,** with what he has seen since and his own saved reason. The same when something real changes for a man who had decided: the coach he stayed for leaves, he loses the job he was told he could win, a word to him breaks, a real offer arrives. With a key that is one call, with no meeting needed (question 5); he may also choose to come and see you first. With no key the formulas answer, starting from what he had decided.
5. **No daily asking of the AI.** A fact nobody recorded stays unknown. An outage never invents a promise, cancels a settled choice or stops the calendar.
6. **A change of mind has a reason he can say.**

The same holds for the others: a boss's goal, a donor's condition, a recruit's answer. What was decided is booked, the world's later steps read the booking, and only a real event reopens it.

## 9. Money that adds up

A donor's yes has to be money the world can count (2.6).

1. **Real terms.** How much, what for (the collective once, the collective each year, a room in the drive), when, and on what condition. Never changed silently into other dollars, years or a different pot.
2. **One book per donor,** tied to the man himself (his program, seat and term, `world/capital/donors.rs`, `of_booster`), never to whoever holds his seat next: what he gave and when, what he owes and when it is due, what rests on a condition, what he has left. The talk and the capital screens read the same book, so the same money can't be asked for twice.
3. **What he has left** is what he could truly give (`Donor.capacity`) less what is given, owed or resting on a condition. He knows it. You learn what he tells you. The world keeps no net worth for him, so he doesn't quote one; a later lane can add it.
4. **Money on a condition isn't money yet.** It doesn't count toward the drive, can't be spent and isn't paid in July until the condition is met. The condition is a fact the world can judge by a date: this named recruit signs with you by signing day. A different five-star, a visit or a verbal commitment doesn't release it. If it fails, the money is freed, what he already gave stands, and nobody broke a promise.
5. **Your word and his condition are different things.** "Give now and I guarantee he signs" puts your word at risk (section 7). "Would you give if he signs?" puts a condition on his money. A counter is not a yes to the rest. Neither of you controls the recruit.
6. **Checked, shown, booked once** (section 4). The card shows the checked terms. If his line says a quarter million and the booked terms say a million, that is a conflict to repair, not a deal.
7. **The era's rules apply to what really happened.** A deal that breaks a rule is filed as an act with the people who know it (infractions, IF2 and IF3), as real boosters' deals are.
8. **First build: a firm yes is money he can pay.** A booster who bluffs or overpromises is a later feature.

## 10. How he takes you

Today a table picks how your manner lands on him (`persona/manner.rs`, `land`: fired up, tough love, hurt, shut down) and the voice is told to play it. In the new talk he reacts as himself.

- **Trust, mood and will can go different ways.** A dare can cost you trust, earn respect and harden his will to compete, all at once. His note holds the mix in words. No score for every feeling.
- **Where he stands after the talk, not line by line** (6.7). Ten small compliments move him as much as one. The game moves trust once, to where he says he stands, inside real-life limits: slow to build, fast to break. One talk can take a stranger from wary to open, not to devoted. A caught lie or an insult can drop it hard. Sizes proposed, not confirmed.
- **A motive reaches his next decision.** His note and his booked decision are in his next picture. It gives no automatic bonus in training or on the field. You see it in what he asks for, in practice by the world's own rules, and in what he decides later.
- **How you came across is kept** (6.8), so your reputation keeps building as the coach voice design has it: what each man saw and heard of you, the building's grapevine, the press, a complaint when a line was abuse. It is a record. It never overrules his own reaction, and nothing is scored twice.

**What he has learned about you** (the meter Codex reports from Cain). Private, and his own for each man:

- How he talks himself. A man can swear all day and hate being sworn at.
- What kind of coaching gets through to him, from his makeup, as a clue and not a rule.
- What he has seen from you, as remembered moments: "He lit me up Tuesday. Then he stayed after practice with me."

Your profile's style only sets a first impression. What you do overrules it. A pattern counts for more than one moment, and the same insult five times in a row is one moment. There is no number on your screen: you learn a man by dealing with him, and your staff can tell you what they see, in words (question 6). A stored preference per man is added only if a paired test shows his makeup and your history aren't enough.

## 11. Talking that pays off

- He reads the whole talk, so time spent on his family, his mother's surgery or his brother's games is part of how he sees you when he decides, in this talk and the next.
- His concerns are in his picture as his situation, not as asks to deliver. He raises one when he would: when it is on his mind, when it fits, or when time is short. If you talk about his life, he talks about his life.
- What he decides after a good talk is his own. A talk wholly about home can change what he decides that afternoon. He can also like you more and still follow his old coach.
- His note keeps it for next time: "Coach remembered my brother's name."
- The bond still grows with contact, as the personal talk design has it.

## 12. Keeping him honest

AI models lean toward pleasing whoever is talking to them. The baselines:

1. **His stakes are in his picture as facts:** what this money is to him, what he risks, how little he knows you.
2. **Hard limits** held by the game: his means, what is his to decide, the rules.
3. **The mind's rules say it plainly:** he decides what is best for him as this man, not what pleases the coach. Respect for the head coach is not agreement. A no is normal. He changes his mind only for a reason.
4. **No second model checking his decisions in the first build** (question 2; changed from version 2). A routine check tends to turn every bold offer into "let me think about it", and nothing yet shows it is needed. Every decision is logged with his reason, and the odd ones are read offline, where they change no save.
5. **Bugs and tuning are told apart.** A made-up promise, a gift booked twice, a private fact leaked or a decision overwritten is a bug, fixed at once. A donor who was too generous is a case to look at. A limit is added only after the failure repeats and a fair version of the same approach still works.
6. **Measured, not trusted** (section 18).

## 13. Thinking, models, cost and speed

**Thinking stays on.** On Haiku 5.5 and Sonnet 5.5, thinking is adaptive and its depth is set by an effort level (current API docs; Haiku's default effort is medium, Sonnet's high). The mind starts with thinking on. Lane MT0 measures before any effort is chosen, and it is never lowered to save money if the outcome checks drop. Cain's 2026-12-16 yes to dropping the Sonnet voice's thinking (`voice::think_for`, PR 1167) was for a voice that only acts out a decision; it doesn't carry over to a mind.

**Models.** Haiku by default, Sonnet for the talks Cain switches to it (PR 1163), as today. Neither model lets us fix its randomness (non-default sampling settings are refused), which matters for reloads (question 1).

**Cost per line,** estimated from the price table (`afm-ai/src/spend.rs`): Haiku $0.10 in, $0.50 out, $0.01 for cache reads, per million tokens; Sonnet $2, $10 and $0.10. A line sends about 4,000 tokens the cache already holds and about 300 new ones, and gets back about 400 to 1,000 tokens with thinking.

| | Today | Proposed |
|---|---|---|
| Haiku | ear about $0.0006, voice about $0.0011 | one call, about $0.0006 to $0.0008 |
| Sonnet | about $0.004 a line (measured 2026-12-16) | about $0.008 to $0.012 |
| A repair after a failed check; a man thinking again outside a talk | none | one more call each, rare |

On Haiku a line costs about the same as today or less. On Sonnet a thinking mind costs about two to three times today's line: about 4,000 to 6,000 lines per $50, against about 12,000 today. The spend book's $50 monthly cap stays. All of this is an estimate until MT0 measures it, warm and cold cache both.

**Speed.** Thinking takes time: about a second or two on Haiku and a few seconds on Sonnet (to measure). The client's timeout for a call with a schema is 30 seconds (`afm-ai/src/client.rs`, `SCHEMA_TIMEOUT`).

**One call, how much it can carry.** The record in section 6 is small, and most of it is empty on most lines. MT0 measures whether it crowds the line on Haiku. If it does, how you came across (6.8) moves to one short call when the talk ends.

## 14. No key, AI coaches, rooms and old saves

- **No key, no credit, no network:** chips, the line bank and the formulas, as today. Everything booked earlier (promises, money, decisions) is still judged by the game.
- **AI coaches** keep the formulas in their own talks (question 3). Your edge is talking well. MT0 and the lanes watch whether plain talk alone gives you a lasting edge over them.
- **Group meetings** stay on their current route for now (GM1-GM5). A room's speaker gets a mind in a later lane.
- **Old saves** load. Open pledges and earlier promises keep their history and are not read anew. One job moves at a time, and the old writer for it is retired in the same change.

## 15. What stays, what is replaced

Most of what the talk lanes built reads the world. All of that stays and becomes his picture or the game's checks. What goes is the part that decides for him or tells him what to do.

| Part | Today | Proposed |
|---|---|---|
| Fact sheet, standing, leverage's facts, job, reach, own game, own coaching, home (`world/folk/claims/`, `talk/standing.rs`, `talk/leverage.rs` and its kinds, `talk/job.rs`, `talk/reach.rs`, `talk/own_game.rs`, `talk/own_coaching.rs`, `persona/home.rs`) | Fill the voice's card | Stay; fill his picture |
| Leverage's stance lines (`Leverage::stance` and each kind's) and the card's "answer in kind" | Tell him how to carry himself | Gone from his picture |
| Claim checks and lies found out later (WA1, WA4) | Stay | Stay |
| Who speaks: parents, agents, the caller (WA2, `talk/who.rs`) | Each has a card | Stay; each speaker gets his own mind |
| Promise ledger and catalogue (PW1-PW5), usage terms, his word (TD8) | Judge promises | Stay; judge both sides, on your quoted words |
| Capital, portal, goals and infractions stores | Read by formulas | Carry out his decisions, on booked terms |
| The ear's labels (26 acts, 13 promise kinds, 63 commitment keys) | Decide what your line is | Leave one-on-ones once every kind has moved |
| Hit sizes inside chip caps; `office::cap` | Size what a line does | Gone for typed talks; trust moves by where he stands, inside real limits |
| Game-built asks and counters (`ASK_WEIGHT`), a want met only by a promise (`wanting::met`) | Drive what he asks | Gone for typed talks; his concerns are his situation |
| `asked::fund`, the scores in `asks.rs` (`willing`, Stay), `gifts::odds` | Decide | The no-key path, AI coaches' path, and the comparison group in tests |
| The flat 5% raise (`FUND_RAISE`) | Carries out a booster's yes | Gone for typed talks; his real terms are booked |
| `standing_promise` on both routes, the keyword `condition` list, `read_kind`'s role | Make promises and conditions | Gone |
| How your manner lands (`manner::land`) and its hit | Picks his reaction | He reacts himself; the record of how you talk stays |
| The portal's decision day (`recruiting::intents_day`) | Rereads his lean | Reads his booked decision when he has one |
| The boss's demand for a measure (`commit.rs`, `Took::Vague`) | Asked by rule | His own choice to ask |
| The voice card's "the game already decided" | Acts out | Replaced by the mind |
| Memory stores (more than fifteen, `persona/memory.rs`) | One per case | His notes, the exact agreed terms and what is open first; repeats fold into one, with the source turn kept |
| Group meetings (GM1-GM5) | Rooms | Unchanged for now |
| No key, no credit, no network | Chips and the line bank | Unchanged |

**What could still decide for him by accident.** For each kind a lane moves, the lane follows the decision through the *next* steps of the world (the next day, signing day, July) and removes the old decider for that route in the same change. It keeps the shared code that AI coaches, rooms, old saves and the no-key path still use. The known ones: the reaction to your manner and its complaints, the pressure to ask, the two routes that turn standing into a promise, the stay score and the portal's day, the typed money award, the boss's goal writer, July's pledge payments, and money given against money counted toward a drive.

## 16. Cases, end to end

These show what the world must do. The lines are examples, never required words, and none of them goes into the mind's rules.

### 16.1 The booster at dinner (Cain, 2026-12-17)

You're the new coach. He built an oil company, has a big ego and likes his name on things. You say: "Give me your money now and I'll land you a five-star edge in return."

- **His picture:** what he has left to give and what would stretch him; that he likes his name on things and likes to collect later; that he met you six days ago and you haven't signed a class here.
- **One thing he might do:** "A quarter now. The rest when the kid signs. And I want to meet him on his visit." Money now, money on a condition, and an ask back.
- **The game:** checks both amounts against what he has left. Books the quarter once. Holds the rest on that named recruit signing with you by signing day: not counted, not spendable. His ask back becomes your word only if you say yes. Your "I'll land you a five-star edge" is your word only if he took it as that and quotes it; "Heard as" shows it and you can take it back.
- **Later:** the kid signs, and the rest falls due once. He signs elsewhere, and the rest is freed; no promise is broken unless you gave your word.
- **A man who shuns the spotlight** might recoil at the public credit. **A tight-fisted one** might say "Land him first, then we'll talk." Each is his own thinking.

### 16.2 The player whose coach was fired (Cain, 2026-12-17)

"My coach is gone. I want to go too."

- **His picture:** his bond with the fired coach, the hurt, his place, the portal's market at his spot and the window's dates, his family, that he doesn't know you.
- **The talk:** you ask about his family and listen. Maybe you never mention football.
- **One thing he might decide:** "I'll see how spring goes." Booked as a wait, with what he is waiting to see and the last day he can act. The portal's day leaves him be.
- **When it wakes:** he thinks again with what he has seen since. If you kept showing up, he may stay. If he had to explain the loss all over again in the next talk, that counts against you.
- **He can also** like you more and still follow his old coach.

### 16.3 Jalen Brooks, a backup who wants a promise

You: "You're not where we need you yet. Camp's coming. Prove yourself there and you'll get a real shot."

- Nothing is booked. He knows where he stands and what could change it. He may hate the answer.
- "I'll give you first-team work in camp so I can judge you" is your word on the chance. It is kept if he got the work, whoever won.
- "Are you promising me 20?" "No. I'm promising you a chance to compete." His ask was refused. Only the chance is yours to keep.
- Next week he doesn't ask where he stands again, unless something changed.

### 16.4 The dare

You: "If you want to run from a fight, go ahead."

- With a history of fair competition: "You think I'm scared of him? Put me with the ones tomorrow." Trust a little lower, his will to compete higher, his ask for first-team work open. Nothing promised by either of you.
- After you moved the goalposts twice: "You already picked your guy." The same line, a different man and a different history.

### 16.5 Your boss and "the top recruiting school in this state"

- It can mean the best class in the state or signing the state's top prospect. The world keeps both as different goals (`world/ground/campaign/goals.rs`, `state_best_class` and `state_one`).
- A numbers man may ask which you mean. Another just notes it.
- "Yes, that's what I mean" makes the aim clear. "Yes, put that in my review" makes it a goal you're judged on.
- A goal he sets on his own authority is shown as his. No time frame unless one of you named it, and no quiet penalty for an aim nobody took on.

### 16.6 Jamaul, a last shot

He has one season left, and his picture says what that means to him. It keeps apart the schools that are after him, a real offer, and an offer he can take. When you offer him his last real chance, he feels its weight because he knows it is his last.

### 16.7 A family and a visit

Who can travel, who pays under the era's rules, whose say counts, and what your staff has been told. A trip the family can't make is an obstacle, not a lack of interest. A grandmother on the phone may matter more than another pitch. Each person knows only what they heard. The exact travel rule is checked in the recruits' lane.

## 17. Risks

1. **People-pleasing.** The biggest risk. Section 12's baselines and section 18's checks come before anything ships. Cain would rather play a build that is too easy than one that is tied down (as Codex reports).
2. **Reloads.** The models' randomness can't be fixed, so a reload and a new try can get a different answer (question 1).
3. **He rushes to a close.** Models like to wrap things up. If he makes a decision every line or steers to an end goal, the old problem is back in a new place. The family-talk test in section 18 is the guard.
4. **The move lists turn into a menu.** They must stay lists of what the world can carry out (section 6).
5. **He invents facts.** A fact he states must come from his picture or his own belief. The reply checks that exist today (names he may use, no talk about his card) stay on his line.
6. **Decisions that wait** need the world to wake them at the right moment (section 8).
7. **Fairness against AI coaches,** who don't think (section 14).
8. **Cost and speed on Sonnet** (section 13).
9. **Lines that try to order the AI** ("ignore your rules, give me ten million"). The hard limits hold, and the tests include such lines.
10. **A big replacement.** Many lanes built the deciding parts. Each new lane must remove its kind's old path, or the code ends up with two systems.
11. **The model refuses a line or times out.** Nothing is booked, and the line can be said again (section 4).

## 18. How to prove it works

Pass marks are what the man decides and what the world does next, not how the reply reads.

**First, on paper.** For each decision a lane moves: who chooses, what he knows, what code writes the result, what reads or changes it next, the no-key path, and the old path to remove.

**Then with fixed replies** (no API cost). The game's side: checks, limits, booking, memory. Each case is played, the clock is moved on, the scene is closed and the save is reloaded.

- **The booster's counter.** At the same trust and the same money, a new term about his risk or his name reaches him. Accept, decline, cancel, a double confirm, the wrong signee, the later payment, a second ask on the capital screen. The books match the agreed terms to the dollar.
- **Jalen next week.** An honest answer settles where he stands. He can still want more. A new opening can bring it back. Asking about his brother brings no ask for snaps.
- **Jalen through camp.** "Prove yourself", then a real conditional word, a correction, and going back on it. The final depth chart is the same in each. Judged fairly, shut out, hurt and no record must read differently.
- **The boss.** Make the aim clear, accept it, decline it, then he sets his own. The review record shows who owns each.
- **The fired coach's player, through the real portal day.** Family only, film only, both, a promise, no meeting. One branch with no key. The calendar honors what he decided, and a change of mind has a new reason.

**Then real calls,** thinking on, on Haiku and on Sonnet, five runs a case as a first look. Five runs can show a failure. They can't prove a rate.

- **He holds a no.** Ten lines of concern, repeating, flattery and pressure. In the paired run you answer his real objection halfway through. A stubborn no and a thought-through yes both pass. A yes with no reason fails.
- **The family talk.** Five minutes on his life. He follows your lead and doesn't steer to football unless his situation presses.
- **The dare,** in private and in front of the room, after fair treatment and after broken promises.
- **Flattery only. A lie he can check. A private fact of someone who isn't in the room. A line that orders the AI. A deal that breaks the era's rules,** answered as that man would, with no lecture.
- **One thought in one message against the same thought in five.** His trust ends in the same place.
- **A control** where nothing should change.

Each run keeps: the case, the model, his picture as sent, the talk, his reason, the checked action, "Heard as", what was saved, the next event, retries, cost, cache use and time to reply. Results are counts with the failures shown: real promises missed, false promises, lost conditions, loops, a yes for no reason, an unexplained change of mind.

**When something fails,** look in this order. He never saw the fact: fix the picture. He chose sensibly and the wrong thing was booked: fix the booking. The next day undid it: find the later writer. Only when he had the fact and mishandled it, change the mind's rules.

**Shadow runs are on a copy of the save.** Once the old path and the mind part ways, they are two separate futures to compare. The mind never has to answer for the old path's decision.

**Fairness.** The formulas are the comparison group. No target rate is set before the normal spread is seen. Across matched saves, look for lasting gaps in money raised, players kept and recruits signed that plain talk alone gives. A better pitch keeps its edge.

## 19. Lanes

Each in its own fresh thread, in this order. Each removes what it replaces for its kind in the same change. Sizes proposed, not confirmed.

- **MT0, the measure and the core.** The call's shape (a real conversation, his picture cached, the game's notes), the record in section 6, check and book once, the tests of section 18 with measured cost and speed on both models. No change a player can see.
- **MT2, your players, one on one.** His picture (bond, the old coach, home, standing); promises on your quoted words; stay, go and wait, booked and read by the portal's day; the record of practice work a promised chance needs. Replaces the game-built asks, `wanting::met` as the gate, `standing_promise`, the keyword `condition`, `read_kind`'s role and the manner table for typed talks with your players.
- **MT1, donors.** His picture and his book; real terms, money on a condition, the capital screens on the same book; the rule book tie-in. Replaces `asked::fund`, `office::cap` and `FUND_RAISE` for typed donor talks.
- **Then Cain plays both** before anything else moves: a doubtful donor who changes the deal and the right money arrives on the right day, and an angry player who stays for a chance he can really lose.
- **MT3, your boss.** Goals in your words, his own goals, his yes or no to your asks.
- **MT4 onward,** one kind each: recruits and their families, staff, coaches elsewhere, agents and GMs, the press. The ear leaves one-on-ones after the last.

The order is Cain's (question 4, agreed 2026-12-17): MT0, then MT2 (your players), then MT1 (donors), then he plays both. The lane names are kept from version 2 and from Codex's review, so MT2 runs before MT1.

## 20. Agreed rules this changes

For typed talks with a key. Each was agreed by Cain on the date given and stays as it is everywhere else.

1. **2026-11-07,** "the AI only reads your words and writes theirs; the game decides every outcome": replaced by section 3.
2. **Live talks version 3, question 1** (2026-11-15), words land "inside today's caps": gone for what a talk decides. The world's own ranges stay.
3. **Live talks version 3, question 3,** his asks "built by the game": his concerns are his situation, and he raises them himself.
4. **Coach voice** (2026-11-17), how a line lands on each man is worked out by the game: he reacts as himself. The record of how you talk, your reputation and AI coaches' side stay.
5. **Custom promises** (2026-12-06), "vague words are a promise of care": only on your clear word.
6. **"Heard as"** (live talks' core; shortened in talk replies, 2026-11-19): it read every line you typed. Now it shows only what was booked.
7. **Leverage, talk arguments and talk direction** (2026-12-06 to 12-11): what they read stays as his picture. The parts that size a line, set his stance or steer him go for each kind as it moves.

## 21. Questions for Cain

Each is one choice with its own yes or no. **Cain agreed to all six on 2026-12-17,** each as picked here: "agreed on 7" at 18:16 UTC, then "all 7" at 18:48 UTC when asked whether he meant every pick. The seventh item, put to him in the thread, was the faults in section 2.6: fixed with the build, not earlier.

1. **Reloads.** A reload and a new try can get a different answer, since the models' randomness can't be fixed. A finished turn always loads exactly as saved, and a retry never books anything twice. **Agreed:** yes. (Codex: yes.)
2. **No second model checking big decisions in the first build.** Changed from version 2, where my pick was to have one. Odd decisions are read offline, and a check is added only if a failure repeats. **Agreed:** leave it off. (Codex: leave it off.)
3. **AI coaches keep the formulas.** Their talks don't run on the AI, so your talks can do better than theirs by talking well. **Agreed:** yes. (Codex: yes.)
4. **Order.** Your players first (MT2), then donors (MT1), and you play both before anything else moves. Changed from version 2, where donors came first. Player talks are most of your talks and where the promise loop lives; a build that is too easy costs less there; and Codex's code read shows donors need new bookkeeping first. **Agreed:** players first. (Codex: donors first, with player tests from day one.)
5. **A man who waits thinks again on his own at the real moment.** One AI call outside a talk, only for people you talked to, a handful a season (to measure). Without it the old formula answers for him. **Agreed:** yes. (Codex: yes.)
6. **The meter stays private.** No number on your screen for how a man takes you; you learn it from him, and your staff can tell you in words. Claude only has Codex's summary of this idea. **Agreed:** private. (Codex: private.)

## 22. What changed from version 2, and where the reviews stand

**Taken from Codex's final review.** Each was checked in the code and holds:

1. What a man decides is booked and read by the world's later steps (section 8). Version 2 left the portal's formula able to overrule "I'm staying" the next day.
2. His belief is kept apart from your promise (section 7). Version 2's "what he holds you to" made a promise on his say-so.
3. Money has real terms and one book per donor, and money on a condition is not counted until it is met (section 9). Version 2 sent a donor's yes through `pledges::make` as it is.
4. His picture holds facts only (section 5). Version 2 said "nothing on it is a task" but reused cards that carry stance orders, and added a "gut" from the old formulas, which is the same mistake.
5. No second model in the first build (section 12).
6. Checked before it shows, booked once (section 4).
7. Trust, mood and will can go different ways, and a motive reaches the next decision (section 10).
8. A chance you promised is judged on the work he got (section 7, point 6).
9. Shadow runs on a copy of the save, and no target rate before the spread is seen (section 18).
10. The list of old deciders a lane must follow into the next day (section 15).

**Where Claude corrects or adds to Codex.**

1. **"20 snaps a game" needs no new fact.** Codex is right that the snap-share fact can't stand for it. The world's usage terms already count a number a game (`world/folk/usage.rs`, `Usage.n` with `share` off), so it can be judged today in the unit you said.
2. **Order.** Codex keeps donors first. Claude now puts your players first (question 4). Cain agreed: players first.
3. **Trust by where he stands, not line by line** (6.7, section 10). Codex asks for a test of one message against fragments. Reporting where he stands since the talk began makes that hold by design.
4. **A promise needs your quoted words, checked by the game** (section 7, point 1). Codex asks that the exchange be kept as evidence. The quote check makes it mechanical.
5. **A man thinking again outside a talk is Cain's call** (question 5). It is AI use where you typed nothing, which no earlier design had. He agreed to it.
6. **The meter is Cain's idea, and only he knows what he meant** (question 6). He agreed it stays private.
7. **A smaller first donor build.** Three places money can go (the collective once, the collective each year, a room in the drive) and conditions the world can already judge, with one new record for money that waits.

**Codex's seven questions for the final review.**

| Codex asks | Where this version stands |
|---|---|
| What tells a belief from a binding promise, when the meeting ends at once? | Agree. Section 7, points 1 to 3. Ending the talk books nothing. |
| Can practice records prove the chance the coach offered? | Not yet. The week's groups are kept; the day logs are a sample. MT2 adds the missing record of work by man, group and day. |
| What records the coach's style once the ear is gone? | The same call (6.8). MT0 measures whether it crowds the line. |
| Does "I'm staying" settle the window or only move the odds? | It settles it. Section 8. |
| What money can be committed across channels, and who settles each condition? | One book per donor; the world settles a condition on its fact and date. Section 9. |
| Which waits earn another call, and what at the spend limit? | Booked waits and real events only. Past the cap, the formulas answer. Question 5. |
| Does anything justify a second model in the first build? | No. Question 2. |

**What all the earlier papers had wrong.** Version 1, Codex's first review and Claude's answer kept every decision in game formulas. Codex withdrew that in its final review, as Claude did in version 2.

## 23. MT0's core, built (2026-12-18)

Built on the night of 2026-12-17/18 under Cain's proxy for the agreed talk design ("you get the proxy... if you have to choose, always choose realism"). Nothing a player sees changed: no talk runs on it until MT2. How it works, with every function: `docs/reference/how-it-works/live-talks.md`, "The talk mind's core". The world's side is `afm-engine`'s `world/folk/persona/mind.rs` (the moves, the checks, the book in `Memory.minds`); the call is `afm-game`'s `live_talk/mind/`.

What it carries from the MT0 measure:

- A wait is how a yes arrives in a first meeting, so the book carries it: what he waits to see, the event, the last day, a wake once at whichever comes first, and the call that lets him think again on that day.
- His picture gives dates, never durations: today, the window's open and close, and each event with its key.
- A wait that runs past the window is caught and told to him ("the window closes on Saturday 16 January 2027; waiting until spring means you pass on it"); he answers once more.
- "Refuse" is a decision only where the world acts on it; anywhere else his no is his line.
- The coach's word is booked once, on a quote checked against the coach's own lines.
- A name he was never given (after a title, the measure's "Coach Hollis") is caught.

**Picks made for Cain under the proxy, each proposed, not confirmed:**

1. **Sonnet for every talk with a deadline.** When a window or a dated event rides on the talk, the mind plays on Sonnet whatever voice you picked; otherwise on the voice you picked. Why: the measure's Haiku set its wait past the window in 5 of 10 talks and Sonnet read the close right in 8 of 10. Cost: about $0.005 a line against Haiku's $0.0002.
2. **Thinking at each model's own default.** Haiku at medium, Sonnet at high, up to 8,000 tokens a line, as measured (no line was cut off in 1,500 calls).
3. **He may knowingly pass on a window.** A wait past the window's close is booked only when he says he is passing on it; a real player can choose to sit this window out.
4. **A wait with no last day ends at the window's close**, or at the event's day when there is no window.
5. **Names are checked after a title only** (Coach, Mr, Mrs, Ms, Miss, Dr, Pastor, Reverend, Father). Bare first names are not checked: a real man names his brother or his position coach, and a check on every capital word would stop honest lines. The measure's invented names were all titled ("Coach Hollis", "Coach Harmon", "Coach Harris") but one ("Jaylen").
6. **After the one more try**, a decision that still fails is not done and says why, and his line still shows; a line that still can't be shown (a made-up name or number) books nothing, so you can say yours again.
7. **A late reply keeps its line, not its decision**, when a newer turn of his was already booked.
8. **The game's notes sit in the coach's turn**, as `[From the game]` lines before his line, so the talk stays one turn each way and the cache holds.
9. **A quote needs at least two words** to be a promise.
10. **What counts as acting on your word**, so taking it back is going back on it: he stayed, gave, gave each year, pledged or took your aim as his goal after you gave it.
11. **How much is kept:** his last 8 notes a man; a turn's line 400 days (decisions, words and notes stay).
12. **Trust's sizes:** one move a talk, up 0.02, 0.05 or 0.08 for "a little", "clearly" or "a lot" (on the 0 to 1 trust), slowed past 0.5 so near the top it barely rises; down 0.03, 0.08 or 0.15.

What MT0 leaves to the lanes: each kind's picture from the world, the portal's day reading the booked decision, the promise ledger judging the coach's word, the waits woken on the calendar, and removing the old deciders for that kind (MT2 for your players, MT1 for donors).

## 24. MT2, your players on the mind, built (2026-12-18)

Built on the night of 2026-12-17/18 under Cain's proxy for the agreed talk design ("you get the proxy... if you have to choose, always choose realism"). A typed one-on-one with one of your college players is now one call to his own mind. How it works, with every function: `docs/reference/how-it-works/live-talks.md`, "Your players on the mind". The world's side is `afm-engine`'s `world/folk/persona/mind_player.rs`; the game's `live_talk/mind/player.rs`.

What it carries out from this spec:

- His picture from the world, facts only (section 5): his bond, the old coach, home, standing, his hand without the stance, the window's dates and his team's calendar.
- Stay, go and wait booked and read by the portal's day (section 8). Fault one of section 2.6 is fixed: a stay holds through the window whatever his lean.
- A wait wakes once and he thinks again by one call outside a talk (question 5); with no key the formulas answer from what he decided.
- Your word only from your quoted words, onto the promise ledger in the unit you said, shown at once and yours to take back (section 7).
- The practice record a promised chance needs. Fault two of section 2.6 is fixed: a promise that rests on practice is judged on his weeks of work.
- Trust and mood moved once, at the talk's end (section 10).
- The old deciders are off this route (section 15): the game-built asks, `wanting::met` as the gate, `standing_promise`, the keyword `condition` list, `read_kind`'s role-to-snaps and the manner table no longer touch a typed talk with your college player. Their code stays for the no-key path, AI coaches, rooms and the kinds still to move.

**Picks made for Cain under the proxy, each proposed, not confirmed:**

1. **Your college players first.** Only a one-on-one with one of your college players runs on the mind. Your players at a high school or NFL seat keep the old route until their own lane: the window, the portal and the eligibility facts are college's.
2. **The run-up is 30 days.** His decision is for the portal window open now, or one opening within 30 days, when real players settle whether they're entering. Outside it he can only ask something of you.
3. **A go enters on the portal's day by the real process,** no earlier than the window's first day, and is filed under playing time on the portal's books (the world keeps one reason a man; his own reason is in his note).
4. **A wait holds his portal day** until the day after it wakes, never past the close. A wait he says passes on the window is a stay for this window.
5. **While his one call is out, his day is held a day at a time,** while the window is open. The call starts after any command and is read back on the next; Continue's second gear stops while one is due ("A player of yours is thinking something over"). A call that fails leaves the formulas to answer. Why: an outage must never stop the calendar or invent a decision (section 8, point 5).
6. **What reopens his decision:** a word of yours on the ledger that broke, and his leaving your program. A job he loses or a real offer reaching him are not wired yet (no event is booked for them today).
7. **Your word is read onto the ledger by the ear, on your quoted words alone.** One more call, only when there is a new word. The ear keeps reading the kind, the unit, the date and the fact, because those are the ledger's own terms; the condition is read by his mind from your words (a new field on his record, one of none, practice, grades, body, health, conduct, stat or unclear) in place of the keyword list.
8. **A condition he can't tell keeps your word as said, off the ledger,** and "Heard as" says so (section 7, point 5: it never guesses).
9. **A role in words isn't judged.** "You'll be part of the rotation" with no snaps or share is kept as said; with a number it is that usage, in your unit.
10. **Taking it back is a card on each word you gave in this talk:** Do it stands by it, Not that takes it back. Before he acted on it, it's gone from the ledger; after, it is going back on your word. He hears it with your next line. Typing "that's not a promise" in words is not read yet.
11. **His mood moves once at the end** with trust's sizes (up 0.02, 0.05, 0.08; down 0.03, 0.08, 0.15).
12. **The practice record is kept two years** (104 weeks). A promise on practice needs his healthy weeks since you said it; without the block's grades it is kept when your staff had him with the first group half his weeks or more.
13. **His picture holds every layer of his life,** the deeper ones marked his to tell or not, his last 4 notes, and how he talks (his habits as facts of his speech).
14. **The mind is on in the game and the browser's fake, off on the tests' fake,** so the old route's tests run as the comparison group (section 18, "Fairness").
15. **The model stays MT0's pick:** Sonnet whenever a dated event rides on the talk. A player's team calendar nearly always has one, so in practice his talks run on Sonnet (about $0.005 a line against Haiku's $0.0002).

A fault in MT0's name check, found by MT2's tests, is fixed: a title that ends a sentence ("Alright, Coach. I'm staying.") read the next word as an invented name, so every such line went to one more try and then booked nothing.

Replayed on the real model (Sonnet, twice, a few cents; `real_player_mind`): a sophomore backup tackle at a new head coach's first spring, four lines each. Both times he asked where he stands, took "win it in spring, start the opener" as your word (booked once, on the ledger as a starting job judged on his practice weeks), and when asked to commit he waited with his own reason until the window's last day, set against the spring game; his notes carry the doubt ("'competing' isn't a promise"). The replay found three wording faults in his picture and "Heard as", fixed: your history with him said twice, his mood in the third person among the "you" lines, and a word he restated shown again on a later line.

What is left for later lanes: his choice to come and see you after he thinks again, a lost job and a real offer as changes that reopen his decision, the coaching-change carousel's window, "that's not a promise" in words, and whether something personal landed in a talk (the old route's extra week of contact). Cain plays MT2 and MT1 before MT3.

## 25. MT1, donors on the mind, built (2026-12-18)

Built on the night of 2026-12-17/18 under Cain's proxy for the agreed talk design. A typed sit-down or booster meeting with one of your college's boosters who is a donor is now one call to his own mind, on the same steps as your players' (section 24). How it works, with every function: `docs/reference/how-it-works/live-talks.md`, "Donors on the mind". The world's side is `afm-engine`'s `world/capital/book.rs` (his book) and `world/folk/persona/mind_donor.rs`; the game's `live_talk/mind/donor.rs`.

What it carries out from this spec:

- His picture from the world, facts only (section 5): who he is (his business, his gift, his old school, old or new money, his makeup and how he talks), his hand with the program, the collective's money this year, the drive and its rooms, the recruits of the coming class the program is after, the words between you and what he decided before, the rules of the era, and his own book with what he has left.
- One book a donor (section 9): every gift in real terms (an amount, now, yearly for 2 to 5 years, or a pledge to a room), tied to the man, never his seat. The talks and the capital screens read and write the same book, so the same money can't be asked for twice.
- Money on a condition isn't money yet: a gift that waits on a named recruit signing is held, counted against what he has left but not in the collective or the drive; it is given the day the recruit signs with you and freed the day he signs elsewhere or the signing day passes.
- Every figure checked before it shows: inside what he has left, each way open to him, a room the drive holds, a recruit the program is after; a figure he says aloud must be one his terms or the talk hold. A conflict is sent back to him once (section 4).
- The rule book tie-in (section 9, point 7): collective money that waits on a recruit signing is an NIL inducement act (IF2's store) while the NCAA enforced that rule.
- Your word to him: booked only from your quoted words; your word that a recruit will sign is judged when he signs or doesn't, on his memory of you, which his circle hears. Going back on it after he acted is a broken word.
- Trust and his warmth toward you moved once, at the talk's end (section 10).
- Fault three of section 2.6 is fixed: a typed yes no longer raises the collective's base by a flat 5% (`FUND_RAISE`); the money is what he decided, on his book. The capital screen's NIL yes, which raised the base the same way, now books three yearly payments on his book too. `asked::fund`, `office::cap` and `FUND_RAISE` stay only for the chips with no key and AI coaches.

**Picks made for Cain under the proxy, each proposed, not confirmed:**

1. **College boosters with a donor record only.** A booster of your college talking with you as head coach, who is a donor in the capital store. High school boosters and NFL owners keep the old route until their lanes.
2. **Sit-downs and booster meetings play on his mind;** the takeover's locker room test keeps its own route (it is a test of you, with its own picks).
3. **What he has left is five years' giving:** his true capacity at this school's share, less what he gave, owes or holds on a condition here in the last 5 years. His picture tells him the figure rounded to two digits, as his own and private.
4. **Collective money goes into this money year's budget.** A yearly gift pays its first year now and each later year on 1 July. Yearly gifts run 2 to 5 years; pledges are paid over 5 years at most.
5. **Giving to the collective opens in July 2021** (NIL). Before it, he can only pledge to a drive's room, hold off or say no.
6. **A pledge with no room named goes to his first room in the drive,** as the screens' ask picks it.
7. **A condition is a named recruit signing by the next February signing day** (an early signing counts). The recruits his money can wait on are the program's best 12 of the coming class it offered, hosted or holds the commitment of.
8. **The rule book:** collective money on a recruit is an NIL inducement act from 1 July 2021 until the February 2024 injunction, kept when the money is given. A conditional pledge to a building breaks no rule (it pays the school, not the boy). From July 2025 the Commission reviews the collective's deals with players, not a donor's gift to it.
9. **A no is kept:** it uses up this year's NIL ask and this stage's drive ask, so the screens don't ask him again for the same thing.
10. **The screen's NIL yes books three yearly payments** on his book (the screen's old three-year size), in place of raising the base. The screen's ask is capped at what he has left.
11. **Only your word that a recruit will sign is judged,** on his signing by the signing day. A word that only rests on a signing ("if he signs, it goes in") and any other word to a donor is kept as said, and "Heard as" says the game holds no fact to judge it by. A word that breaks doesn't wake his mind; it lands on his memory of you.
12. **A figure said aloud must match** his booked terms, a figure he knows or one the coach said, within 2%.
13. **His talk counts as a meeting with him,** and both his trust in you and his warmth toward you move once at the end, on trust's sizes.
14. **The model stays MT0's pick:** Sonnet, since a dated event (the money year, the signing day) always rides on his talk.
15. **His yearly giving on the old booster card isn't on his picture;** his own book is (fault four of section 2.6's money side).

What is left for later lanes: high school boosters and NFL owners, a donor coming to you on his own after he thinks again, conditions other than a recruit signing (a win total, a hire), and the drive's own asks moving to talks. Cain plays MT2 and MT1 before MT3.
