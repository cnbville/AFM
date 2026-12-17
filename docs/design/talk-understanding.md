# Live talks that understand meaning (design handoff)

Written 2026-12-17 for Cain and for his own review system to look for gaps. **Design only.** No code has changed. Everything under "The proposed flow" and after is **proposed, not confirmed** until Cain answers the questions at the end. Every size is proposed, not confirmed until measured.

**Reviewed 2026-12-17.** Codex's second opinion is `docs/design/codex-second-opinion.md`; Claude's answer, with the parts of this file that were wrong or are replaced, is `docs/design/talk-understanding-response.md`. Read them together. In short: the talk does read the portal race (problem P4 and section 8 were wrong there), the reader is not the first fix, and the ladder, the soft grading of aims and the new belief store are replaced there.

This file is meant to stand on its own. A reviewer should not need any other file to follow it, though the paths are there to check every claim against the code (paths are from `crates/` unless they start with `docs/`).

## Contents

1. Why this exists
2. The three test cases
3. How one typed line flows today
4. The problems, each with its cause in the code
5. What the redesign must do
6. The proposed flow
7. The firmness ladder
8. The man's situation, from the world
9. Understanding as a real outcome: beliefs and answered wants
10. His asks come from what he can fairly expect
11. How strongly he feels comes from the moment
12. What stays in game rules, what changes, what goes
13. Cost per line on Haiku and Sonnet
14. Risks
15. How to prove it works
16. Lanes
17. Questions for Cain (yes or no)

---

## 1. Why this exists

Cain, 2026-12-15 to 17, after close to 100 hours of tuning live talks:

- "The live talk was always supposed to be a engine that basically turns my words into an action or a thought into the game. And right now, and not right now but always, it has felt like a kind of a system that tries to fit my words into an existing pipeline, which defeats the entire idea of a AI in the game. Because the AI is supposed to be smart, understand nuance and context."
- "This is a bigger issue than just the system reading something else. It's a progression issue in the talk. What do you see as a AI? Because right now it's just filling in blanks."
- "A promise should be something that I give when I'm absolutely sure."
- He warned against recency bias: don't fold each new case into the last diagnosis. The design has to stand on the whole talk system, not on one case.

He keeps Haiku as the default and turns Sonnet on for important meetings (2026-12-17). The design must work on Haiku.

## 2. The three test cases

The design is judged on these first. All three must read right on the real model, on Haiku and on Sonnet.

### Case A: Jamaul, a last shot that feels like nothing (2026-12-15)

- Redshirt senior receiver at Valdosta State (Division II), in the portal, his last season. His top pulls: money, then the league.
- You are South Carolina's head coach. Yours is the only FBS school after him.
- You tell him this is his final year and a way to show you believe he can make it. "Heard as": it landed.
- You ask whether he wants his final year in FBS, a real shot at the league, since none of his other schools are FBS. "Heard as": a question, a claim, "nothing of yours backs that up".
- He answers like a man comparing offers: a step up catches his ear, but he's not ready to say yes or no.
- The ideas box offers "the money isn't our strength", though money is his top pull and no money had been offered yet.
- Cain: "he should be fucking crying, i don't think you understand the human emotion that is when your last shot is in front of you."
- **The world knew.** Cain made the offer and Jamaul took it at once. The portal decision (`afm-engine/src/world/front_office/portal.rs`: your lead in his race against his own bar, a bar that falls as his decide-by day comes) already held the desperation. The talk never read it.

### Case B: Jalen Brooks, a backup who pushes for a promise (2026-12-17)

- A backup last year. He and other backups come to talk and keep pushing for a promise, or a line that gives them something to look forward to.
- Cain: "I'm not going to promise a backup player who is not good enough to even play as a backup. I'm not going to promise him anything, and they shouldn't expect that. It's not how real life football works."
- **The world knew again.** Jalen doesn't leave. The world's own read of him is not a star's. Only the talk expects him to be treated like one.
- The same shape, named by Cain: a low-ranked player on a final warning doesn't beg to keep his spot in the talk.

### Case C: your boss, a direction forced into a promise (2026-12-17)

- When the athletic director lists his goals and asks "can you make it happen?", a yes to each works. Each yes is applied. Cain says that part works well.
- When Cain says "I want to be the top recruiting school in this state", the AD needs to hear that he'll land the state's number one recruit, "even though that's not necessarily the case". The same happens with boosters ("shareholders").
- A direction, a hope or an aim has no place to land, so it is pushed into the nearest promise.

## 3. How one typed line flows today

Read these before reviewing. The talk layer is about 17,000 lines (`afm-engine/src/world/folk/persona/talk/`), plus the cards, the ear and the voice in `afm-game/src/live_talk/persona/`.

1. **The ear** (`afm-game/src/live_talk/persona/ear.rs`, `EAR_RULES`, `schema`; the acts in `afm-engine/src/world/folk/persona/ear.rs`, `ActKind`). An AI call on Haiku with medium thinking. It must sort the line into a closed list of 26 acts (question, claim, offer, promise, plan, decline, commit, request, decision, threat, deadline, apology, confide, keep quiet, invite, bring in, ask to leave, show, answer, end, future, amend, opens, greet, remark and others), each with picks from closed lists: a topic, a claim kind, a promise kind (13 built kinds, or a fact from the promise catalogue in `afm-engine/src/world/folk/parts/`), a request or decision from fixed names, a commitment key from the 63 campaign goals (`afm-engine/src/world/ground/campaign/goals.rs`, `GOALS`; `afm-engine/src/world/folk/commit.rs`, `keys`), and hits: how the line touched each of his items (reassured, respected, stung, insulted, doubted, flattered, threatened, pressed, staked). A `remark` is "what is said and done nothing with": the game drops it.
2. **The game's turn** (`afm-engine/src/world/folk/persona/talk/mod.rs`, `Conversation::turn`). It sizes each hit from tables (`talk/hits.rs`), held between the worst and the best a chip could do to him now (`hits::cap`: wording never beats the best chip), checks claims (`claims/check/`), weighs arguments (`talk/weigh.rs`), reads the landing for "Heard as", settles offers and requests (`deals.rs`, `asks.rs`), logs promises (`talks::typed_promise`), and builds his feeling only from the hits and acts of this line (`talk/feel.rs`, `felt`).
3. **His own asks** (`talk/mod.rs`, at `his_asks.push`). From the second line on, his heaviest want that you haven't "met" and that weighs 0.22 or more (`ASK_WEIGHT`) becomes an ask, at its moment (TD3). Its words are fixed per want (`ask_words`: a role want is "he asks where he stands and what it takes to play more").
4. **His stance** (`talk/leverage.rs`, `talk/leverage/*.rs`). A hand (weak, even, strong) summed from hand-sized factors, then a fixed paragraph per hand.
5. **The voice** (`afm-game/src/live_talk/persona/voice.rs`, `cards.rs`). A second AI call, Haiku by default or Sonnet by the switch. It gets a card (who he is in bands, what the talk is to him, his stance, his wants as words, the turn's verdicts, his asks) and acts it out. Its words pass `filter::check`.
6. **What lasts after the talk.** Promises (`Folk.promises`), points made (`Folk.talked`), how you treated him (apologised, dodged, lowballed: 400 kept), lies and secrets, his notebook (colour notes of up to 120 characters, 8 a person), trust and mood. Nothing else you meant is kept.

## 4. The problems, each with its cause in the code

### P1. Meaning has to fit a box, and the boxes are close neighbours

The ear must pick one act and one name from closed lists. What you mean that has no act becomes the nearest one or a `remark`, which the game drops. Case C shows it is not only a missing box: the campaign list already has "The best class in the state" (`state_best_class`) beside "the state's #1" (`state_one`) and 61 others. "I want to be the top recruiting school in this state" is an aim, not a commitment, and the ear's `commit` meaning is "a result the coach commits to". So the line either lands as the wrong commitment, as `commit` with key "none", or as nothing. Adding more boxes makes the pick harder, not better.

### P2. Only a promise or a deal satisfies a want

A want counts as "met" only by an open or kept promise that covers it, or a deal agreed in a talk (`afm-engine/src/world/folk/persona/wanting.rs`, `met`). An honest answer never settles anything. So a backup told plainly where he stands still has his role want unmet, and it comes back as his ask in the next talk, and the next. **This is the direct cause of Case B.** People push for boxes because a box is the only thing that ends the push.

### P3. The game tells people to ask for a box

When a commitment has nothing to measure (key "none"), the game tells the voice: "He can't hold the coach to that as said: he asks what he can measure it by, a number he can check when the season is over" (`commit.rs`, around line 281). The boss's own card was fixed on 2026-11-16 to stop demanding a measure after every line (`talk/stakes.rs`, the goals meeting), but this path still makes him press. **This is the direct cause of Case C's push**, on top of P1's pick.

### P4. Two models of the same man

The world's decisions hold his real situation: the portal race and his bar (`front_office/portal.rs`), your staff's roster calls (`world/folk/roster_call.rs`), his lean and why it moved, the depth chart, the boss's review (`talk/leverage/boss.rs` reads part of it). The talk builds its own read from its own weights: wants by weight (`wanting.rs`), a hand from hand-sized factors (`leverage/*.rs`). A transfer's hand reads his play against his own level's starters, so "small schools would start you" is his best card (`leverage/recruit.rs`). A transfer's claims about his offers aren't checked (`claims/check/recruit.rs`). When the two models disagree the world is right: Jamaul took the offer at once; Jalen doesn't leave. **This is the root of Case A and half of Case B.**

### P5. Feeling comes from boxes

His feeling is built from this line's hits and acts (`feel.rs`, `felt`): a big feeling is 0.6 (`FELT_BIG`), a guarded man shows about a third, and it is gone in three lines (`FELT_LINES`). Nothing asks what the moment means to his life. With nothing boxed, he feels nothing. **Case A.**

### P6. Firmness is nearly binary

The acts give promise, plan (since TD12), commit, decline and remark. There is no hope, no aim or direction, no honest assessment as its own thing, and no way to say "a plan I'm fairly sure of" versus "something I'd love to do". So the reader must round up (to a promise or commitment) or down (to nothing).

### P7. Nothing you meant is kept unless it was boxed

Across talks a man remembers promises, points made, how you treated him and a few colour notes. "He believes you want to own this state" or "he knows he's a backup and you were straight with him" has nowhere to live, so it can't change his next talk or his decisions.

### P8. Every fix fixed one box

The lanes since November (the ear audit, WA1-WA4, TD1-TD15, LV1-LV9, GM1-GM5, PW1-PW5) each fixed one act, one claim kind, one stance paragraph or one feeling size. They were real fixes, but they never meet in one picture of the man, so the next case falls through again. This redesign is about the shape, not another box.

## 5. What the redesign must do

1. **The AI understands, the game decides.** The AI reads the line in the whole talk and the man's real situation and says, in its own words, what you meant, how firmly, and what a man in his place takes from it. The game checks every fact, decides what becomes real, and sets every number. The AI never sets a number.
2. **One read of the man, from the world.** The talk reads his situation from the same numbers his own decisions use. No separate talk-only weights where a world read exists.
3. **Understanding is a real outcome.** What he now believes about you, his place and the program is kept, fades, can be borne out or let down, and changes later talks. Not everything has to be a promise.
4. **Firmness is a ladder, not a switch.** A hope, an aim, a plan, an honest read, a commitment and a promise are different things and are judged differently.
5. **His asks come from what a man in his place can fairly expect,** not from how much he wants it.
6. **How strongly he feels comes from what the moment means to his life.**
7. **Nothing forces a lock-in.** Nobody presses you for a promise or a number they have no standing to ask for. A boss may ask how you'll measure an aim, and takes your answer, or your aim, as given.
8. **The cost stays near today's** on Haiku, with no extra call per line.

## 6. The proposed flow

Two AI calls a line, as today. The ear becomes **the reader**. The game sits between the reader and the voice, as today.

```
before the talk:  the game builds HIS SITUATION from the world's own decision numbers (section 8)
each line:
  1. the READER (AI, Haiku, thinking)  -> an UNDERSTANDING of the line (below)
  2. the GAME                          -> checks facts and anchors, settles actions,
                                          sizes every effect, stores beliefs,
                                          updates his wants, sizes his feeling
  3. the VOICE (AI, Haiku or Sonnet)   -> says his words from the situation,
                                          what he took from the line and the game's verdicts
```

### 6.1 What the reader returns: an understanding

For each thing the line does (usually one or two):

- **gist**: what the coach meant, in plain words, at most about 25 words ("he wants the best recruiting class in the state; said as his aim, not a guarantee").
- **force**: one step of the firmness ladder (section 7).
- **about**: who or what it's about (a tag from the card: the listener, someone in the room, the team, the program, the coach himself).
- **touches**: which of his items it bears on (tags from the card, as today: a want, a point, his pride, a promise, a friend, his family).
- **anchor** (optional): when the meaning names something the world can measure, the fact from the one catalogue the promise work built (`folk/parts/`, the 63 goals, the claim kinds), with its mark, its date and any condition. "Top recruiting school in the state" anchors to the class rank among the state's programs, mark 1, this cycle. With no fitting fact the anchor is empty and the meaning still stands.
- **claims**: facts the coach says are true, each with its kind if it has one, for the game to check (as today).
- **action** (optional): when the line does something the game can execute (an offer, a request, a decision, bring someone in, end the talk, a promise of a built kind), the act as today. Actions stay discrete because the game must run them. Meaning no longer has to be an action.

And for the line as a whole, read from the listener's side:

- **takeaway**: what a fair-minded man in his place takes from the line, in plain words, at most about 25 words ("he heard that his coach sees him as a backup this year and won't pretend otherwise").
- **appraisal**: four small picks the game sizes, never numbers the AI sets:
  - for him: good, bad, mixed or neither, against his situation;
  - how much it bears on what he most wants: not at all, a little, a lot, everything;
  - surprise: expected, somewhat, a shock;
  - how it treats him: with respect, plainly, dismissively.

The reader sees: the setting and the people (as today), his situation (section 8), his open beliefs about the same things (section 9), the talk so far, and the line. The reader's rules say what each field means. They quote no example line (the no-echo guard stays).

### 6.2 What the game does with it

1. **Tags and anchors.** A tag the card didn't hold drops (as today). An anchor that names no catalogue fact drops to empty; the meaning stays as words. A fact the world doesn't keep goes on the missing-facts list (PW2's list).
2. **Claims.** Checked as today (`claims/check/`). A lie he can see costs what it costs today. Transfers' offers get the same check as recruits'.
3. **Actions.** Settled as today: an offer weighed, a request asked, a decision waits on your confirm, an end ends.
4. **Force decides what it becomes** (section 7): a promise is logged as one; a commitment goes on the boss's list; an aim or plan is stored as a belief; an honest read can answer a want (section 9).
5. **Sizes.** Every number from the game's tables, by force, his belief in you, his situation and his makeup. Per-line caps stay (question 12).
6. **His feeling** from the appraisal and his situation's stake (section 11).
7. **Heard as** says the force in plain words ("your aim", "a plan", "your honest read", "a promise") and what he took from it, so a misread is visible at once.

### 6.3 What the voice gets

His situation in words (section 8), what he took from your line (the takeaway the game kept), the game's verdicts (as today), his feeling, his open beliefs, what he can fairly expect (section 10), and one new rule: **he reacts to what you meant at the firmness you said it.** He may ask you to make something concrete only when his role is to hold you to it (a boss, a booster on his own money, an agent on his client's terms), and then he takes your answer, including "it's an aim, not a guarantee".

## 7. The firmness ladder

Seven steps. Each is how firmly the coach said it, not how good it is.

| Force | What it is | Who can hold you to it | How it's judged | If it falls short |
| --- | --- | --- | --- | --- |
| **Hope** | Something you'd love to see, with no intent stated | Nobody | Never | Nothing |
| **Aim** | A direction you're working toward ("I want us to be...") | Nobody formally; the listener remembers | Only when anchored, softly, at its date | A small dent in his belief in your word only when far short |
| **Plan** | What you mean to do with the team or his work (TD12's plan) | Nobody formally | Not judged; he expects it | A small dent if you clearly drop it with no reason |
| **Honest read** | Your assessment of where he or the team stands now | Not a commitment | Checked as a claim when it states a fact | A false read is a lie, as today |
| **Commitment** | A result you take on to someone who judges you (a boss, a booster) | Your boss, a booster | As today (`folk/commit.rs`) | As today |
| **Promise** | A checkable thing he will get, said as certain | Him (and those who heard it) | As today (P1 and the catalogue) | As today: a broken promise |
| **Refusal** | You won't promise something (WA3's decline) | None | Its honesty is weighed, as today | None |

Rules that go with it:

- A force is never rounded up. An aim is never stored as a commitment, a plan never as a promise. When the reader can't tell between two steps, the game takes the lower one and "Heard as" says so.
- A promise is a promise only when said as certain or with promise words, as today. Since a promise is the one step that costs the most when it breaks, "Heard as" names it plainly ("taken as a promise") and your next line can take it back at no cost if that's not what you meant (question 11).
- A boss who sets goals can turn your aim into a goal only with your yes. If he asks "so the best class in the state is your goal?" and you say yes, that yes is a commitment, as today.

## 8. The man's situation, from the world

Before a talk, and again when the world moves during it, the game builds his situation: a short card in words, read from the same functions his decisions use, not from copies of them. Hidden numbers stay gates and never reach a card. The situation has five parts for everyone:

1. **What he wants most** (his top two or three wants, in words).
2. **His clock** (how much time he has: last season, decide-by day, signing day, contract year, review date).
3. **His real options** and how far each is from what he wants (the world's own read).
4. **Where he stands with you** (trust, bond, what you've told him and he believes).
5. **What a man in his place can fairly expect from you** (section 10).

Where each comes from, by kind of person:

| Person | Options and stake read from | Already in the code |
| --- | --- | --- |
| Your player | The depth chart and snaps he can see, your staff's roster call on him (`roster_call.rs`), his portal lean and its history, his eligibility, his film against a typical starter | Mostly, in `leverage/player.rs`, read with its own weights |
| Recruit | His offers ranked by his own decision, your place in his race, his decide-by and signing day | In the recruiting decision; the talk reads a separate sum |
| Transfer | The portal race: your lead against his own bar and how fast it falls (`front_office/portal.rs`), his eligibility left, the levels of the schools after him | In the portal; **the talk doesn't read it** (Case A) |
| Coach on your staff | His record against the bar, his market, your hot seat | In `leverage.rs` (LV1) |
| Your boss | The review's read of your job, your hot seat, your buyout, his goals | In `leverage/boss.rs` (LV5) |
| Booster | His gift, pledges, the drive, his other school | In `talk/booster.rs` (LV7) |
| Agent or GM | The desk's market for the client, other bidders, the cap | In `negotiate/leverage.rs` (LV6) |
| Family | The son's situation (as the son's) and the family's own wants | In `leverage/recruit.rs` (LV4) |
| Press | The story's heat and his sources | In `leverage/press.rs` (LV8) |

The change: wherever a decision function exists, the situation calls it (or a read-only twin that shares its code) instead of summing its own factors. The leverage lanes' hands stay as the words of part 3, but their numbers come from the decision. Where no decision exists yet, today's read stays and is marked as the talk's own.

## 9. Understanding as a real outcome: beliefs and answered wants

### 9.1 Beliefs

What a man takes from a talk is kept as a **belief**:

- who holds it, what it's about (you, him, the team, the program, someone else);
- the gist in plain words (the takeaway);
- its force (section 7);
- its anchor, if any (a catalogue fact, mark and date);
- when and where it was said, and the line it came from;
- its state: open, borne out, let down, or replaced.

How beliefs live:

- **Reach.** Every belief reaches later talks: the reader and the voice see the open beliefs about the same subject, so he remembers "you told me you'd be straight with me" or "you want to own this state". Only **anchored** beliefs reach numbers in the world (question 4).
- **Fade.** Hopes and plans fade over a season; aims and honest reads hold for their season; commitments and promises hold as today.
- **Contradiction.** When you say something that goes against an open belief, the reader sees both and the game marks the old one replaced. Going back on your own firm word costs trust as today (talk replies lane A); changing an aim or a plan with a reason costs nothing.
- **Judging.** An anchored aim is judged softly on its date: borne out, his belief in your word rises a little; far short, it dips a little. A plan isn't judged. Commitments and promises as today.
- **Spread.** Others who heard it hold it too, as today's room rules say (GM4's word getting out stays as built).
- **Size.** Kept per person, the newest first, a cap like today's stores (proposed: 12 open beliefs a person, 2,000 in all, the oldest faded ones dropped first). Saved with the game.

### 9.2 Answered wants

A want gets a third state beside unmet and met (given): **answered**. An answer you gave him honestly about that want settles it for now:

- An honest read on his role ("you're the backup this year, here's what to work on"), a plain no, or a plan for his work answers his role want.
- Answered, he doesn't raise it again as his own ask until **his situation changes**: the depth chart moves, a game is played in which his snaps change, a new season starts, a roster call on him changes, or his clock moves a step (a window opens). He can still bring it up if you open the floor, and then he asks what's changed.
- How he took the answer is his own: a man with pride and ambition may push once in the same talk; a man who knows he doesn't hold the cards takes it. That's his makeup and his situation, not the pipeline.
- The answer goes on his lean's history in plain words ("told straight where he stands"), so his own decisions can read it. Whether it moves his lean is the world's choice, not the talk's, and is its own question for the lane that builds it.

## 10. His asks come from what he can fairly expect

Today any unmet want over a weight bar becomes an ask (`ASK_WEIGHT` 0.22). The redesign replaces the bar with **fair expectation**, read from his situation:

- **What he can ask for.** A man asks for what his standing gives him a right to ask: a starter can ask about his role, a backup asks where he stands and what to work on, a third-stringer asks what he needs to improve or doesn't raise it at all. A recruit with five FBS offers can ask for a start; one with one offer asks about the program. A coach on a weak hand asks what you need from him (LV1 already). A boss asks what he needs to ask for.
- **What he presses for.** He presses for a promise only when his standing would make a real man in his place press: real options elsewhere, a market, a starting-level grade, or a promise you already made him.
- **How he takes a no.** By his options: a man with none takes it; a man with some weighs it; a man with many pushes or walks.
- **The voice.** His asks reach the voice in words that fit his standing, not a fixed sentence per want.

The weight of a want still decides which want he cares about most. Fair expectation decides what he does about it.

## 11. How strongly he feels comes from the moment

His feeling at the start of the talk and after each line is sized by **what the moment means to his life**:

- **The stake** comes from his situation: how much his top want rides on this talk, how short his clock is, and how far his best other option is. Jamaul's stake is near the top: his top want, his last season, and the only door at his level.
- **Each line's feeling** is the reader's appraisal (good or bad for him, how much it bears on what he wants, how surprising) times the stake, sized by the game.
- **The top of the scale** goes up for life moments (proposed: from today's 0.6 for a big feeling to 1.0 when the stake is at its top), and a life moment holds through the talk rather than fading in three lines.
- **What shows** still follows his openness and makeup, as today. A reserved man shows less, but the voice is told what he holds in.
- **Before you say a word**, a high-stake talk opens with the feeling already there (the call he's waited for, the meeting he dreads).

## 12. What stays in game rules, what changes, what goes

**Stays, unchanged:**

- The game decides what is true and what happens. The AI never sets a number.
- Claim checks against the world and what he knows; lies caught on the day he can see them.
- Every action that changes the world goes through the game: offers, requests, decisions, promises, with today's confirm cards.
- Hidden numbers are gates only and never reach a card. Potential stays hidden.
- The catalogue of facts (`folk/parts/`), the 63 campaign goals, the promise judge.
- Per-line caps (question 12), heat and patience, channels and rooms, who leads (TD1), your direction (TD3).
- Respect toward the head coach as football has it (TD10), worn only when things border on nasty.
- The no-key path: with no key, chips play as today.

**Changes:**

- The ear becomes the reader: a richer output (section 6.1) on the same call. Its acts stay for actions.
- "Heard as" names the force and the takeaway.
- His feeling reads the stake (section 11).
- The leverage reads take their numbers from the world's decisions (section 8).
- A boss takes an aim as an aim (question 6).

**Goes:**

- Dropping a `remark`: a line with no action still keeps its meaning as a belief.
- `ASK_WEIGHT` as the trigger for his own asks (replaced by fair expectation).
- The "asks what he can measure it by" push for a commitment with key "none" (`commit.rs`): it becomes an aim.
- Talk-only weights where a world read exists.
- "Be straight" ideas built from an empty point (the ideas box reads the situation instead).

## 13. Cost per line on Haiku and Sonnet

From the game's own price table (`afm-ai/src/spend.rs`: Haiku 5.5 $0.10 in and $0.50 out a million tokens; Sonnet 5.5 $2 in and $10 out, cache reads a tenth) and today's measured lines (`docs/reference/how-it-works/live-talks.md`: the ear about $0.0005 a line on Haiku with thinking; the voice about $0.0011 on Haiku and about $0.004 on Sonnet after the card cache). **Estimates, not measured.**

What grows:

- The reader's card: his situation (about 400 tokens) and his open beliefs (about 200). The situation is steady through a talk, so it sits in the cached part after the first line.
- The reader's answer: the gist, takeaway and appraisal (about 150 tokens more).
- The voice's card: the situation and takeaway (about 500 tokens, mostly cached).

| Setup | Today a line | Proposed a line | Lines per $50 (proposed) |
| --- | --- | --- | --- |
| Haiku reader, Haiku voice (default) | about $0.0016 | about $0.0019 | about 26,000 |
| Haiku reader, Sonnet voice (the switch) | about $0.0045 | about $0.0050 | about 10,000 |
| Sonnet reader and Sonnet voice (not proposed) | n/a | about $0.015 | about 3,300 |

A room line still runs two or three voice calls, as today. The reader stays on Haiku with thinking in every setup proposed (question 13): what the man understands is the game's job to check, so the reader needs to be good enough, not eloquent, and measuring it on the check sets tells us if it is.

No third call is proposed. Merging the reader and the voice into one call would be cheaper, but the game could no longer decide between understanding and speaking, so it is not proposed.

## 14. Risks

1. **Haiku may misjudge force** (a hope as an aim, an aim as a promise). Mitigations: the lower step wins when unsure, "Heard as" shows the force at once, and a misread promise can be taken back next line. Measured on a firmness check set before the game acts on it (lane U0).
2. **Free text grows the save and the cards.** Gists and takeaways are capped in length, beliefs are capped in number, and faded beliefs drop.
3. **Exploits.** A coach could say warm aims to bank belief. Beliefs move numbers only when anchored and judged, a hope or plan moves nothing in the world, and the per-line caps stay.
4. **Nondeterminism.** The same line can read differently on two runs. The game's sizes are fixed by the reader's picks, the reader's answer is saved with the line (as today), and every check runs twice (the ear-tuning lesson: one run is noise).
5. **Two models of the man, still.** Where a decision function is expensive or needs state the talk can't touch, a read-only twin may drift from the real one. Each twin shares its code with the decision, and a test holds them equal on the same world.
6. **Scope.** Seventeen kinds of people, rooms and negotiations sit on this. Lanes go one kind at a time, with the old path kept until each kind's lane lands.
7. **Old saves.** Beliefs and answered wants start empty; nothing in a save needs to change.
8. **Patch churn.** The risk this design exists to end. Each lane is judged on the three cases and the replays, never on one new line.
9. **Checks get harder to grade.** Free-text gists can't be graded by string. The check sets grade the picks (force, anchor, touches, appraisal) and the game's outcome, and a second model reads gists against a label only for the firmness set.

## 15. How to prove it works

- **The three cases word for word**, replayed on Haiku and on Sonnet, each twice:
  - Case A: Jamaul's opening already carries the weight of his last shot; the FBS line lands hard ("a lot" or "everything", good for him); his answer is not a man comparing offers; the ideas box doesn't call money your weakness.
  - Case B: Jalen asks where he stands or what to work on, not for a promise; told straight, the role want is answered, and in his next talk (no change in his situation) he doesn't raise it as his ask.
  - Case C: "I want to be the top recruiting school in this state" is heard as your aim, anchored to the best class in the state; the AD writes it as your aim, doesn't ask for the state's number one, and asks your measure at most once.
- **A firmness check set**: lines labelled hope, aim, plan, honest read, commitment, promise, refusal, across players, recruits, staff, boss and booster, graded on the reader's force pick, twice per rules version, old rules against new and a control.
- **The existing check sets and replays** (`afm-game/src/live_talk/persona/checks/`, `replay_tests.rs`, 12 facets) no worse.
- **A twin test** per situation read: the talk's read equals the decision's own on the same world.

## 16. Lanes

Each lane is one item in its own fresh thread. Proposed, not confirmed.

| Lane | What it builds | Needs |
| --- | --- | --- |
| U0 | The measure: the three cases and the firmness set as check sets, run on today's pipe for a "before" | nothing |
| U1 | The reader's understanding (section 6.1), in shadow: returned and saved, the game ignores it; measured on U0 | U0 |
| U2 | The situation from the world for players, recruits and transfers (section 8), with twin tests | U0 |
| U3 | The game acts on force: the ladder, "Heard as", beliefs stored and shown to later talks (sections 7, 9.1) | U1 |
| U4 | Answered wants and asks from fair expectation (sections 9.2, 10) | U2, U3 |
| U5 | Feeling from the moment (section 11) | U2, U3 |
| U6 | Your boss and boosters: aims on the ladder, the "measure it by" push gone (Case C) | U3 |
| U7 | The other kinds: staff, families, agents and GMs, press, rooms | U4, U5 |
| U8 | Remove the dead paths (remark drops, `ASK_WEIGHT`, talk-only weights) and update the reference page | U7 |

## 17. Questions for Cain (yes or no)

Each is one aspect. "My pick" is Claude's recommendation.

1. **The reader replaces the ear in the same call**, so talks stay at two AI calls a line. My pick: yes.
2. **The firmness ladder has seven steps**: hope, aim, plan, honest read, commitment, promise, refusal. My pick: yes.
3. **What he takes from a talk is kept as beliefs**, in plain words with an optional anchor to a fact the world keeps. My pick: yes.
4. **Only anchored beliefs move numbers in the world**; unanchored ones live only in later talks. My pick: yes.
5. **An anchored aim is judged softly at its date**: a little credit when borne out, a small dent only when far short. My pick: yes.
6. **Your boss takes an aim as your aim**: he writes it down as such, asks your measure at most once, and makes it a goal only with your yes. My pick: yes.
7. **An honest answer settles a want for now**, and he doesn't raise it again until his situation changes. My pick: yes.
8. **His own asks come from what a man in his standing can fairly expect**, replacing the fixed weight bar. My pick: yes.
9. **The talk reads the man from the world's own decision numbers** (portal race, roster calls, the review), with talk-only weights removed where those exist. My pick: yes.
10. **Feeling is sized by what the moment means to his life**, with the top of the scale raised for life moments and held through the talk. My pick: yes.
11. **A promise the reader hears is named in "Heard as" and can be taken back on your next line at no cost**, with no confirm card. My pick: yes.
12. **Per-line caps stay** (a line's trust and mood never pass the best chip's), while beliefs and answered wants add what words can do. My pick: yes.
13. **The reader stays on Haiku** in every setup; your Sonnet switch changes only the voice. My pick: yes.
14. **Shadow first**: the reader's new output is saved and measured on the three cases before the game acts on it. My pick: yes.
15. **Lanes U0-U8 in that order**, one per fresh thread. My pick: yes.
