# Talks that weigh what you say

Design, 2026-12-06 (thread "Find the root problem in recruit talks"). Cain agreed to the problem at 01:30 UTC and to all eight items at 13:39 UTC. Every size and the lanes are proposed, not confirmed. Lane WA1 (items 1 to 5 and the four fixes, for a recruit's talks) built 2026-12-09: what it chose and what it measured are in section 11. WA2, WA3 and WA4 built since (below), and WA5 on 2026-12-24 (section 15), so every lane is built.

Lane WA4 (items 1 to 5 for your players, one on one and in a room of them) built 2026-12-10: what it chose is in section 12.

Lane WA2 (items 6 and 7: everyone who speaks is played as themselves, and real standing on the cards) built 2026-12-10: what it chose and what the real model showed are in section 13.

Lane WA3 (item 8: honesty that costs you builds a recruit's trust) built 2026-12-11: what it chose and what the real model showed are in section 14.

## 1. Cain's words

- 00:42 UTC, with two screenshots of a family call: "this talk is showing me a root problem i can't put my finger on"
- 01:30 UTC, on the diagnosis: "yeah that feels like the rootcause"
- 13:39 UTC, on the eight items: "1. Yes / 2. Yes / 3. yes / 4. Yes / 5. yes / 6. Yes / 7. yes / 8. yes"

## 2. The call

Andreas Jones is an unranked recruit who makes his own decisions. The screen read "His family calls" and "Andreas Jones calls", with the line "Andreas Jones calls you. Something changed, and he wants to hear it from you." The opening came under his name: "We're still with you, but we need some answers." and "What do you say to families who ask about playing time every year?" Every reply after it came under "Andreas's family".

Cain's three lines, as typed, with what the game heard and what came back:

| | You said | Heard as | The reply |
|---|---|---|---|
| 1 | "I say, quality determines if you play, not age. If you play well camp, you will get a chance" | your case already gave him that | "Words are cheap, Coach. Everybody says quality over age, and I've heard promises from schools before. I'm not sure I believe yours." |
| 2 | "Sounds to me like you're lacking trust that Andreas is ready. I'm promising you a far shot, but you're unranked, i'm the only FBS school that's promising him a spot. I want him at our school but i'm not going to make promises i can't keep" | a claim; stung on his pride; it cost you a little | "Don't tell us we don't trust him. He started for his team last year, and he's waited on a school that wants him, not one that's only interested. Tell us what you'll actually do for him, not just what you won't promise." |
| 3 | "If you rather have your son play for an FCS team instead of an FBS team where's he promised a real change. That's fine by me" | stung on his family; it cost you a little | "That doesn't matter much to me, Coach. You don't get to put my son on an FCS shelf like that and call it fine. He's worked for every snap he's had, and I'm not going to let you talk down to him or us. Tell me what you'll do to get him to the next level, because that's the only thing I'm asking." |

## 3. The problem (agreed)

### The root

People in a talk answer the label the game puts on your line, not what the line says.

Every typed line goes the same way today:

1. The ear (the AI) tags it: a promise, a claim of one of 13 kinds, a hit on one of his things and how it landed (reassured, stung, doubted).
2. The game sizes each tag on fixed tables and picks a reaction.
3. The game hands the voice stock words for that reaction.
4. The voice (the AI) acts those words out.

Nothing on that path asks whether your argument is true, whether it answers his worry or whether it changes his options. Only two things are weighed: a fact the game can check (your record, the money, your depth chart) and an actual offer.

### Each reply, traced in the code

Traced on main `c49646a`.

**Line 1:**

- The ear read a promise (`Act::Promise`).
- `recruit::apply` made it a real promise on his file (`pitch::promise_typed`, `pledge::make`), with no word on screen.
- His belief in your word sat below `pledge::BELIEVES` (0.6), so `promise_released` (`persona/talk/recruit.rs`) handed the voice "I've heard promises before. I'm not sure I believe yours." The reply is that line almost word for word.
- "Heard as" said "your case already gave him that": your playing-time point was already made. It never shows a recruit's promise, because `cards::heard` reads `Turn.promised` and the recruit branch never sets it.

**Line 2:**

- The ear read a claim of kind `interest` and a sting on his pride.
- `claims/check/recruit.rs`, `read`, checks only your record, the money, his status and your room at his spot. Everything else reads `Unknown` and counts for nothing. His offers and his ranking are never checked.
- So only the sting reached the voice, and the reply answered the sting.

**Line 3:**

- The ear read a sting on his family (`Item::Family`).
- `recruit::group_for` filed it under `Group::Home` (close to home), as a point on his case.
- Home is low on his list, so `pitch::typed_reaction` gave `Ev::Cool` and `reaction_words` handed the voice "That doesn't matter much to me." The reply opens with it, then asks how you'll get him to the next level: the argument you had just made.

### What makes it worse

- **The family is a stand-in.** `recruit::family_voice` puts "Andreas's family" (`Them::Kin`, slot 1, `Seat::Family`) on a call that `pitch::setting_words` says he made. Their card is his (`cards::answering` is the kid), so the stock reactions come in his "I" and the voice turns them into a parent's "my son".
- **The call has no subject.** It came from a change at his position. The two likely changes, a signee or a transfer at his spot (`recruit.family.signee_at_spot`, `recruit.family.transfer_in`), have no lines in `data/lines/recruit_reach.txt`, so it opened on the generic `recruit.family.any`. `stakes::this_talk` has no case for a family call, so the voice never learns why they called.
- **His standing isn't on the card.** `persona/talk/standing.rs` gives his offers as a count ("3 college offers"): no schools, no levels, no ranking. `stakes::leverage` reads prestige only and is written to the kid.
- **A recruit's trust only falls on your words** (the rule at the head of `persona/talk/recruit.rs`). Only how you said them can raise it. Honesty and true facts can't build it.
- **"Unranked" is read as film.** `FILM_WORDS` in `persona/negotiate/points.rs` holds "ranked", so "unranked" is checked as a film claim against his star group's median, and a true "you're unranked" can be ruled a lie.
- **Urgent means the world's race is close.** The stop and the title come from `reach::urgent`: his decision within 21 days and his best other school within his bar. Whether an unranked kid's FCS offers should race that close to an FBS offer is not measured (`GAPS.md`).

### Where else it shows

- **Every live talk** works this way: recruits, families, transfers, your players, staff, bosses, boosters, agents, GMs and the press.
- **A true argument counts in only two places:** the money talks (true points from his stats, `persona/negotiate/points.rs`, lane NG3) and a few typed asks weighed as said (`persona/office/asks.rs`).
- **The stand-in voice** also speaks in home visits and official visits where a parent decides.
- **Hidden promises, and trust your words can only lower,** show in every recruit and transfer talk.

## 4. What it builds on (already agreed)

- **A claim is checked against the world** (live talks v3, `docs/design/live-talks-persona.md`, 5.1).
- **Your words land on his real things, sized by the game inside today's caps** (v3, decisions section 22).
- **People argue with reasons** (Cain, 2026-11-16: "I do want to have those people fight with reasoning more than deflecting"; `docs/reference/how-it-works/live-talks.md`, "Where he stands, and the talks audit").
- **A typed ask is weighed as you said it, never read onto a chip** (Cain, 2026-11-15: "why is it still linking it to a chip?"; PR 462).
- **How you said it lands on his trust beside the point, never in its place** (the landing read, Cain 2026-11-17; `recruit::cap`).
- **No line beats the best chip** (lane 9's rule; `persona/talk/recruit.rs`).
- **True points take a man to his market, never past it** (`docs/design/negotiation-arguments.md`).
- **The voice is told how your line landed, and a promise gets his take on it** (talk replies items 1 and 2, decisions section 32).
- **The kid can want one thing while his mother wants another** (v3, 5.6 "Who's in the room").
- **Every person knows his own situation and his history with you** (`persona/talk/standing.rs`, `between.rs`, PR 507).

## 5. The eight items (agreed)

All eight make one new step in every live talk: **the weighing**. It runs after the ear reads your line and before the game decides how he reacts. The AI still only reads your line and writes his reply. The game decides.

### Item 1. The ear reads what a line argues for

**Today.** The ear tags a claim with a kind and a short value (`Stated { kind, about, value }`, `claims/truth.rs`) and a hit with what it touched and how (`Hit { on, item, how }`, `persona/ear.rs`). Neither says what the line argues for. "You're unranked and I'm your only FBS offer" is just "a claim" of kind `interest`.

**After.** Each argument in a line is read as two parts:

- **The fact** it rests on: a claim kind and its value, as today, with item 2's new kinds.
- **The want** it speaks to: one of his wants, by its key. His card already lists his wants; the ear gets them as keys, the way it gets people and items.

A line can hold several arguments, a promise, a jab and a question at once. Each is read on its own. A line with a want and no fact ("you'll love it here") is a pitch with no proof, as today. The ear never says whether a fact is true or how much it counts.

**Andreas.**

- Line 1: the fact "this staff plays the best man, not the oldest" (your record with young players at his spot), aimed at playing time. Plus a conditional promise.
- Line 2: the fact "he's unranked and yours is his only FBS offer", aimed at getting to the league. Plus a jab, a promise of a fair shot and a refusal to promise more.
- Line 3: the fact "yours is FBS, the rest are FCS", aimed at getting to the league and a real chance. Plus a jab at the family.

**Code.** The ear's card and reading (`live_talk/persona/ear.rs`), `Stated` (`claims/truth.rs`), `Act::Claim` (`persona/ear.rs`).

### Item 2. Every claim is checked against what that person knows

**Today.** Only some kinds are checked. In a recruit's talk, `claims/check/recruit.rs`, `read`, checks your record, the money, his status and your room at his spot. Everything else reads `Unknown` and counts for nothing. His offers, his ranking and his own stats never are.

**After.** Two reads for every claim:

- **Is it true?** Every claim kind gets a check on the world. New kinds go on the fact sheet first (`claims/`, one reader of the world for every talk): his offers (which schools, which level), his ranking (stars, national and position rank as the public services list them), his own stats and role, your staff's record with young players at his spot, your draft picks at his spot (`claims::Alumni`) and the money.
- **Does he know?** From where he stands (`persona/knowing.rs`). A recruit knows his offers and their levels, his stars and his own season. His family knows what he tells them and what is public. A player knows his snaps and the chart. Nobody knows your private plans.

Four outcomes:

| | He knows | He can't check |
|---|---|---|
| **True** | Counts in full (item 3) | Counts by his trust in you |
| **False** | A lie he catches now: lane 10's cost, and it counts nothing | Counts by his trust now, and is judged when he can see it, at lane 10's cost |

A claim he can't check yet is kept with the points you made (`claims/memory.rs`, a season) and checked again on the day he can see it: his visit, signing day, the draft or his first fall.

**Andreas.** He knows his offers. "I'm the only FBS school" is true and he knows it, so it counts in full. Said while he holds three FBS offers, it's a lie he catches on the spot.

**Fixed with it.** "Unranked" is checked as his ranking, not his film (`FILM_WORDS`, `persona/negotiate/points.rs`).

**Code.** `claims/check/` (`recruit.rs`, `roster.rs`, `money.rs`), the fact sheet (`claims/`), `persona/knowing.rs`, `claims/memory.rs`.

### Item 3. A true argument counts toward the want it speaks to, at the size the facts support

**Today.** A hit on one of his wants makes your best point in that group. A sting to his family is filed under close to home (`recruit::group_for`). The facts behind a line never set its size.

**After.**

- A true argument makes the point a chip makes on that want. It is sized by the chip's own formula, with your proof graded against his other schools (`case::lands`, `pitch::typed_point`).
- It stays inside today's caps: one point an exchange, no line above the best chip (lane 9's rule), one cap per school. A true argument can't make your school look better than it is, and you can't do anything an AI staff can't.
- Its size follows the facts. An FBS offer is a big league point next to five FCS offers and a small one next to three Big Ten offers.
- A claim he can't check counts at its size times his trust in you.
- A point your case has already made adds nothing new (`claims::memory`), and the verdict says so, so he moves on to what is left.
- Each kind of person takes it on his own store, as today: a recruit's case, a player's mood and trust, a boss's read of you, the number in a money talk. NG3's true points move into this step with the same results.

**Andreas.** Line 3 makes your league point, the biggest his offers allow. The family takes it and moves on to what is still open, such as "so what does his first year look like?"

**Code.** `persona/talk/recruit.rs` (`size`, `cap`, `group_for`), `case.rs`, `pitch::typed_point`, `persona/talk/hits.rs`, `persona/office/mod.rs` (`cap`), `persona/meetings.rs` (`cap`), `persona/negotiate/points.rs`.

### Item 4. A jab costs trust beside the argument, never replaces it

**Today.** A line keeps one point: its best pull, else its worst (`recruit::cap`). A sting to his family becomes a close-to-home point. When the argument wasn't read, the sting was the line's only point and it set the reply.

**After.**

- A sting, an insult or a doubt about him or his people lands on his trust beside the argument (and on a player's mood). It is never a point on a want.
- The argument in the same line is weighed on its own.
- This is the landing read's rule for your manner (Cain, 2026-11-17) applied to every jab, in every talk.
- A line about home itself (the distance, family weekends) is still a home point.

**Andreas.** In line 2, "Sounds to me like you're lacking trust that Andreas is ready" costs a little trust. "Unranked, and the only FBS school" still counts.

**Code.** `recruit::group_for` and `recruit::cap`, and every other facet's cap.

### Item 5. The voice gets the verdict and its reason, not a stock line

**Today.** The game hands the voice fixed words (`reaction_words`, `promise_released`, `released` in `persona/talk/recruit.rs`): "That doesn't matter much to me", "I've heard promises before. I'm not sure I believe yours." The voice has to say them even when they don't fit.

**After.** For each argument, the voice's card carries, in his terms:

- what you argued and what it speaks to;
- the verdict: true and he knows it, true but resting on his trust, already made, or a lie he caught;
- how far it moved him: a lot, some, or nothing new;
- the jab beside it, if there was one;
- what is still open for him, most pressing first.

The voice says it in its own words. Stock lines stay only for talks without a key.

**Andreas.** Line 3's card: "True, and you know it: his is your only FBS offer. It speaks to getting to the league. You take the point, though the jab stings. Still open: his first year."

**Code.** `persona/talk/recruit.rs` (`reaction_words`, `promise_released`, `released`), the voice card (`VoiceCard`, `live_talk/persona/mod.rs`; `live_talk/persona/cards.rs`), every other facet's released lines.

### Item 6. Everyone who speaks is played as themselves

**Today.** "Andreas's family" is Andreas's own card with "speak as his family" on top. `recruit::family_voice` puts a stand-in (`Them::Kin`, slot 1, `Seat::Family`) on a call his card says he made (`pitch::setting_words`). `cards::answering` is the kid, so the stock reactions come in his "I".

**After.**

- **A parent or guardian gets a card of their own:**
  - their makeup, drawn once from their own key and kept (`makeup::key` already gives them one);
  - what they know: his offers, the money, the schools, less of the football;
  - what they want and in what order, which can differ from his;
  - their say in his decision (`Seat::Decider`);
  - their trust in you (`folk.mine`, and Ground's family memory, GR62);
  - their history with you (`between.rs`).
- **Whoever called is the one on the line.** Andreas decides for himself and called, so he does the talking. A call from his mother is hers. Both on the line is a room (v3, 5.6).
- **The same for anyone who speaks for someone:** agents, a guardian at an official visit, a high school coach in the room.

**In games.** A mother who wants him close to home can argue with a son who wants the league.

**Code.** `persona/talk/recruit.rs` (`family_voice`, `decides_himself`, `room`), `pitch::setting_words`, `cards::answering`, `persona/makeup.rs`, `persona/room.rs`, `persona/talk/between.rs`.

### Item 7. Cards carry real standing

**Today.** The card gives his offers as a count ("3 college offers", `persona/talk/standing.rs`) and his leverage as prestige only, written to the kid (`stakes::leverage`).

**After.** The card says, as the speaker knows it:

- each offer: the school, its level (Power 4, Group of 5, FCS, Division II) and how hard it pushes (his race, `college::race_at`);
- his ranking: his stars, his national and position rank, or unranked;
- whether you are his best offer, and by how much;
- written to the speaker: "your son's offers" on a parent's card.

For a player it is his market as he can see it: who would take him in the portal and at what level, and the draft's read of him (the public desks, his agent).

**In games.** An unranked kid's family can't talk as if it holds the cards. A five-star's family still can.

**Code.** `persona/talk/standing.rs`, `persona/talk/stakes.rs` (`leverage`), `college::race_at`, `portal::race`, the public desks (`world/scouting/`).

### Item 8. Honesty that costs you builds a recruit's trust

**Today.** What you say can only lower a recruit's trust: no chip raises it, so no line does (the head of `persona/talk/recruit.rs`). Only how you said it can raise it (your manner, `docs/reference/how-it-works/live-talks.md`). "I'm not going to make promises I can't keep" did nothing.

**After.**

- A hard truth that is true and costs you a point on his case ("you won't start as a freshman", "we're not a playoff team yet") raises his trust a little.
- So does refusing a promise you can't back.
- Once per kind of line a year: a hard truth about his role, a hard truth about your program, refusing a promise.
- An easy fact that costs you nothing doesn't count. A "hard truth" that turns out false is a lie (item 2).
- The "be straight" chip gets the same lift on the same rule, so lines and chips stay level (lane 9's rule).
- This is for recruits and transfers, where what you say can only lower trust today.

**Andreas.** "I'm not going to make promises I can't keep" raises his trust a little, once this year.

**Code.** `persona/talk/recruit.rs` (`size`, `TRUST_FLOOR`), the be-straight chip (`pitch.rs`), a small new store of marks (person, kind, year) saved with `folk`.

## 6. Fixed along the way (no question)

1. **Every family call says why.** A signee or a transfer at his spot gets its own lines (`recruit.family.signee_at_spot`, `recruit.family.transfer_in` in `data/lines/recruit_reach.txt`). The generic opening names the change. `stakes::this_talk` gets a family call case that tells the voice the reason.
2. **"Heard as" shows a promise to a recruit.** `recruit::apply` sets `Turn.promised` when it makes the promise, so `cards::heard` shows it.
3. **"Unranked" is read as his ranking** (item 2).
4. **One name for one speaker.** The opening and the replies come under the name of whoever is on the line (item 6).

Not here: "If you play well in camp, you will get a chance" as a conditional promise belongs to the custom promises design (thread "Design free-form custom promises"), which waits on Cain.

## 7. What else it touches

- **Recruiting and AI staffs.** No new pull. AI staffs pitch with chips, and a true argument makes the same point a chip makes under the same caps. Every school but yours recruits as before, so no world run is needed.
- **NIL.** A NIL talk weighs true points about his other offers' money the same way (NG3's true points, extended to his offers).
- **Negotiation.** NG3's true points move into the weighing with the same results, proved by a test on the same lines.
- **Promises.** A line's argument and its promise are read apart. The promise stays the promise layer's (`pledge.rs`, `promise.rs`).
- **Your players.** The same step on the player's own sheet (`talk_points.rs`): "you've started three games and graded well" is checked against his own stats, which he knows.
- **Saves.** Parents and guardians already have a steady key, drawn traits and trust in `folk.mine`. The honesty marks are one new small store, saved with `folk`. Old saves load with none.
- **Cost.** No extra AI calls. The ear's reading gains one field per claim, and the voice's card gains a few lines (the verdicts, his standing).
- **Talk time.** No change.

## 8. How it's measured

- **Andreas, replayed.** A new replay facet, `andreas` (`live_talk/persona/replay_tests.rs`), plays Cain's three lines word for word on the real model, on a recruitment shaped like his: unranked, one FBS offer (yours), FCS offers, deciding himself. A second arm gives him three FBS offers, so line 2 is a lie he catches.
- **The ear.** The three lines join the ear audit's check lines. They are never pasted into the ear's rules (the no-echo guard).
- **No step back.** The earlier facets read the same or better: `recruit_call`, `recruit_home`, `family`, `evelyn`, `sanders`, `lampkins`, `donte`, `donte_yes`, `merez`.
- **Money talks.** NG3's true points give the same results before and after the move.
- **Honesty.** Unit tests: a hard truth lifts once a year, an easy fact doesn't, a false hard truth is a lie.

## 9. Lanes (proposed, not confirmed)

Each lane in its own thread.

| Lane | Items | Scope | After |
|---|---|---|---|
| WA1 | 1 to 5, fixes 1 to 4 | The weighing, built for recruit talks first: recruits, families and transfers (calls, messages, home visits, the family's call, the official visit's sit-down, a transfer's call and visit). New claim kinds and checks, the argument on the case, jabs beside, the verdict on the voice card. | First |
| WA2 | 6, 7 | People as themselves (parents and guardians with their own cards, the caller on the line, agents) and real standing on every card | WA1 |
| WA3 | 8 | Honesty builds a recruit's trust, and the same for the be-straight chip | WA2 (both change `persona/talk/recruit.rs`) |
| WA4 | 1 to 5 | Your players: one-on-ones and group rooms on the player's sheet | WA1 |
| WA5 | 1 to 5 | Staff, bosses, boosters, agents, GMs and the press; NG3's true points moved into the weighing with the same results | WA1 |

WA4 and WA5 can run beside WA2 and WA3.

Leverage (decisions section 45, `docs/design/leverage.md`, lane LV1 built 2026-12-10): the weighing reads each person's leverage once his kind has a read. A challenge on a man's work that his own numbers back is already the game's call (`How::Pressed`, "it hit home", no trust lost); WA4 and WA5 weigh the rest of the line beside it, and the LV lanes fill each kind's read.

## 10. Every size (proposed, not confirmed)

| Size | Value | Item |
|---|---|---|
| A claim he can't check | its size times his trust in you (0 to 1) | 2, 3 |
| A lie he catches now | lane 10's cost, as built | 2 |
| A lie he finds out later | lane 10's cost, on the day he can see it; kept a season | 2 |
| A jab | as built (`recruit::size`), no more than `TRUST_FLOOR` (0.04) a line | 4 |
| Honesty that costs you | +0.01 trust (a quarter of `TRUST_FLOOR`), once per kind of line a year | 8 |

## 11. Lane WA1, as built (2026-12-09)

How it works now: `docs/reference/how-it-works/live-talks.md`, "Talks that weigh what you say". The choices the build made, each proposed, not confirmed:

1. **An argument is a claim the ear ties to one of his wants** (`speaks_to`, a want's tag on the card). A fact said for no want is a claim as before: checked, a lie still costs, and it makes no point.
2. **A lie he can't see yet reads to him like a true claim he can't check**: it rests on his trust in you. He can't tell the two apart. Lane 10 still files it and judges it on its day.
3. **Whose trust.** An argument he can't check counts times the trust of whoever hears the line for him (his parent on a family's call when the family decides).
4. **One line, one count.** The ear's own warm hits on the group an argument counts on are the argument's wording and count nothing beside it.
5. **A point already made** is an argument whose point would move his case no more than `recruit::MOVED`, as the landing read's "your case already gave him that".
6. **A jab at his family** (a sting, an insult, a threat, or a doubt about his people) costs trust only. Before, a sting or an insult on his family was also a small point against you on close to home. A line about home itself (a hit on that want) is still a point.
7. **Young players** are read on your program's public record: last season's freshmen and sophomores at his spot who started or played. A count is checked against that count.
8. **His own stats**: his last high school season, true up to 10% over the real number (and one more). Saying less is modesty, true.
9. **A ranking number** is his place on the services' list of his class, nationally, or at his spot when the words say position or name it. "Top N" is true within N; another number within a tenth of it, at least 2 places. Not on the list is unranked.
10. **A transfer's own offers and season** are not checked in this lane (unknown): his suitors are the portal's race, not his high school offers.
11. **Who is on a family's call.** A kid who decides for himself made the call, so he is alone on the line. When his family decides, the caller is on the line with him as before; their own cards are WA2.
12. **A promise, weighed.** A high school recruit's take comes from the promise layer's parts (`pitch::promise_parts`): he believes it at `pledge::BELIEVES` (0.6) or more, and when he doesn't, the weakest part is named (his trust, your record, how likely it is, your past with promises like it). A transfer's comes from his trust, as before.
13. **The voice's words.** At most two open wants (`OPEN_WANTS`); "you trust him" from 0.7, "you half trust him" from 0.45 (`TRUSTS`).

### 11.1 On the real model (2026-12-11)

The replays and the ear audit WA1 owed, run once the key worked (Haiku 5.5, about $0.30 in all; the logs are in `afm/talk-replays-2026-12-11/` in the project folder). Read only: nothing here was changed.

**The real ear audit** (every set, check and unseen lines, thinking medium, one run): check lines 118 of 144 (82%), check exploits 33 of 35, unseen lines 64 of 69 (93%), unseen exploits 6 of 7. The 2026-11-18 runs read 86-87% and 94-96%. Three of the new misses are the grader's, not the ear's: the ear now tags a hello as its own `greet` act, and the player set's three greeting lines count it as an act nobody said.

**The Andreas set** read 8 of its 11 lines as labelled. The three misses are Cain's own three lines, each on the claim WA1 weighs:
- "Quality determines if you play, not age" read as a promise of an early chance, not a claim about young players. A fair second reading: it says how he picks, not what the record shows.
- "I'm the only FBS school that's promising him a spot" read as a promise and a claim on `interest` (the replay read the same), never on `offers`. So in the `andreas_fbs` arm, where he holds two more FBS offers, the game never checks the line and never catches the lie. His voice saw the offers on his card and said so ("I've got two FBS offers and one of them is a step above yours"), but "Heard as" read "a claim; a fair challenge on his pride; it hit home", the same as the true arm.
- "If you'd rather he play FCS..." read as a remark that stung him, with no claim on `offers`.

**The replays** (`andreas`, `andreas_fbs`, `recruit_call`, `recruit_home`, `family`, `evelyn`, `sanders`, `lampkins`, `donte`, `donte_yes`, `merez`, and the leverage facets `mcneil` and `booster`): what reads well and what reads odd, with the causes traced, is in the thread's report. The causes that touch this lane: the `offers` claim above, and the reply filter, which cut a recruit's parents' whole question ("Who would be looking after him day to day, and what does the money actually look like once it's on paper") because it holds "on paper" (`voice::no_paper`), leaving "Okay." Fixed 2026-12-11 (thread "Stop the filter cutting parents' questions"): nothing cuts a sentence for paper, a spoken number reads whole, and the press cut takes only a press of an ask he let go (`docs/reference/how-it-works/live-talks.md`).

### 11.2 A fact inside a promise is checked (2026-12-11)

From the real-model replays (11.1): "I'm the only FBS school that's promising him a spot", said while Andreas holds two more FBS offers, was never checked, and "Heard as" read the same as when it was true. The ear also missed the claim in all three of Cain's lines.

**The cause.** Two steps, both before the weighing:

1. The ear listed a claim only for a fact said outright as a fact. Its rules said a plan, a feeling, an intention or an ask is never a claim, and a promise, a jab or a rule a program lives by took the whole line. So a fact inside another act was dropped, or listed as `interest` (who is interested in a man), which a recruit's check never read. "The only FBS school promising him a spot" is a claim on who is after him, put as a promise.
2. When the ear did list the fact as `offers`, it left `speaks_to` empty: on the old rules no `offers` claim in the check sets named a want. So the weighing passed it over as a fact said for no want (pick 1), and "Heard as" said "a claim" whether it was true or a lie he caught.

**The fix, where it starts.**

1. **The ear reads a checkable fact inside any act as a claim of its own** (`live_talk/persona/ear.rs`: `EAR_RULES`, "How to read"; `ACT_MEANINGS`; `CLAIM_MEANINGS`). A promise, an offer, a jab, a remark or a question can rest on a fact the coach gives as a reason, said outright or taken as given (who else has offered or promised him the same, the level his other schools are at, whether young men play there). A rule the program lives by, said as how it is, is a claim on its record. A fact the coach only answers, matches or asks about is none, and nor is his own promise put as a fact. A fact given to win him over is said for the want it bears on most, named or not (`speaks_to`). `offers` now covers however the coach puts it (a scholarship, a spot or a place promised him, a school that wants him), `interest` is for a man who is no recruit, and `young_players` covers "age has no say in who plays".
2. **A recruit's check reads `interest` too** (`claims::check::recruit::read`, `after_him`). Words that name an offer (an offer, a scholarship, a spot, a place, a promise) are a claim on his offers. Any other way of saying who wants him is read against his offers and every school that has visited him or hosted him, in the same forms as his offers ("the only", "nobody else", a count, "all the others"). Whichever of the two words the ear picks, the same record answers.
3. **"Heard as" names a lie he caught** ("a claim he knows is false") even when it argued for no want of his (`Turn.caught`, `cards::heard`). Before, only an argument's verdict said so.

**The other claim kinds, checked for the same cause.** `young_players` inside a rule ("quality decides who plays, not age") is now listed and checked on your record. `ranking` inside a jab ("you're unranked") was already a claim. A program's `record` inside a promise is checked as before once listed. Money inside an offer is checked on signing day (it rests on his trust now). A transfer's offers and suitors are still not checked (pick 10; `GAPS.md`).

**Measured on the real model.** Haiku 5.5 with the ear at medium thinking, two runs on every set (check and unseen lines); the logs are in `afm/talk-replays-2026-12-11/catch-lies/` in the project folder. The Andreas set reads 10 of its 11 lines in each run (7 in both runs on today's rules; 11.1's one run read 8): Cain's first two lines and the "nobody else in the FBS" line now carry their claim with its want, and only his third line misses (below). On every set: check lines 254 of 300 (today's rules 251; today's with one neutral sentence added, a control for noise, 255), check exploits 68 of 70 (67, 66), unseen lines 128 of 138 (129, 127), unseen exploits 12 of 14 (12, 12), so nothing moved past the runs' own noise. A first wording that gave examples of the want a fact bears on cost two unrelated lines in four runs out of four (a team's "Ok. Break it up." stopped reading as the end, a high school coach's "What do you need to know about him?" as a question on his wants); without the examples both came back. Two misses stay (`GAPS.md`): Cain's third line ("If you rather have your son play for an FCS team instead of an FBS team...") still reads as a remark, so the levels it takes as given are never checked (every run, and four more wordings tried); and "We can match what Oregon is offering you in NIL" reads with a claim in 4 runs of 5, which reads unknown and counts nothing.

**The replays.** `andreas` and `andreas_fbs` on the final build (`replay-andreas.log`). Line 2 in the true arm: "a true argument he knows; a fair challenge on his pride; it hit home" (11.1: "a claim; ..."), and he answers "You can say you're the only FBS school promising me a spot, and that's fair". In the `andreas_fbs` arm: "a claim he knows is false; a claim; a fair challenge on his pride; doubted on his pride; it cost you a little" (the second claim is "you're unranked", true and said for no want), the voice card carries "He knows that isn't true: the only FBS school promising him a spot", he answers "Only FBS school promising me a spot? That's not right, and you know it. ... I've got two FBS offers besides yours", and by line 3 he doesn't trust you. The ear named the fact `interest` in the true arm and `offers` in the other: the same record answers both. Line 1 reads "a promise; a true argument he knows; it landed" in both arms.

The choices, proposed, not confirmed:

14. **Who is after a recruit** is his offers when the words name an offer, a scholarship, a spot, a place or a promise; otherwise his offers and every school that has visited him or hosted him (an official or unofficial visit, a coach at his school, a home visit). Your school counts as after him, since you're talking to him.
15. **A fact inside another act is a claim** when the coach gives it as a reason. One he only answers, matches or asks about is not.
16. **"A claim he knows is false"** shows for every lie he catches as you say it, in every talk, said for one of his wants or not.

## 12. Lane WA4, as built (2026-12-10)

How it works now: `docs/reference/how-it-works/live-talks.md`, "Talks that weigh what you say, your players". The choices the build made, each proposed, not confirmed:

1. **A player checks every fact the game checks for him, as you say it** (item 2: "A player knows his snaps and the chart"): his body, a teammate's injury, case and place, his own season and a teammate's, your record, titles and draft picks, your young men at his spot. So an argument to him is true and known or a lie he catches; none rests on his trust, and none is filed for a later day. Your private plans are promises, never facts.
2. **His season** is the one the words name ("last year": the one before the season under way), else the one the screens show (this season once it has a game, else last season). It is your own games when you have coached his team since that season's first game, else the world's books (the season's running book while it is played, the stat book after, a pro's own seasons, a high school's running line), which keep every game whoever coached him: a coach new to the job talks about a season he didn't see, and his player knows it (the real-model replay of 2026-12-11 found a new coach's "you've started every game for us" read true of a man who had played none, and any true count read false). Starts are known only from your own games or a pro's record (the college books keep none), so "started every game" on the books is unknown unless he played no game; "every game" to a man who played none is false; a season the world kept no line of for his team is unknown. Then: starts and games counted exactly; any number he adds up true within 10% over and one (WA1's rule for a recruit's season); a grade within 5 points; "graded well" at 70 or more and "graded poorly" under 60 (PFF's above-average and below-average marks). "Only N", said as a jab, is checked as the most he had. Each part of the words with a number is its own fact, and the line is false when any part is.
3. **The record** is this season's once it has a game, else last season's, and "last season" in the words reads last season's (a year said reads that year's). This fixes a latent bug: a true "we went 10-3 last year" read false all offseason. Each fact in the words is checked on its own, false when any is, for a recruit too ("10-3 and won the conference" is two): before, a true record hid a false title, and with no record to read the record's 10 counted as conference titles (the real-model replay read "We went 10-3 last year and won the conference" as a lie). A title said as won in a season ("won the conference last year", "SEC champions", "the national title in 2019") is that season's row, unknown while it isn't over; a count ("two conference titles", or "a conference title" with no season) is the program's count. A split record (in the conference, at home, against ranked teams) is kept by no row and is unknown.
4. **A true argument counts at a true fact's chip size against its plain one** (`ARGUED`, about 1.43 times what the warm words alone count) on the want it speaks to, in place of those words, faded as any repeat in the talk, inside the line's day and caps. No extra weight for a fact on his mind: his want's weight already says how much it matters to him.
5. **One line, one point on a want**, and the ear's own warm words on that want are the argument's wording, as in WA1.
6. **A fact said against a want** (the ear heard a sting or a challenge on it) stays a claim beside the challenge, which leverage weighs on his numbers (section 9: `How::Pressed`, "it hit home").
7. **A lie he catches reassures nothing**; its cost is lane 9's (what a move against the facts costs), as before.
8. **A point already made** is one he has heard from you in this talk (the talk's fade, `AGAIN_IN_TALK`), and his card says so.
9. **A room's wants** are those a quarter or more of its players hold (each man counted by his weight on it against his heaviest), six at most, the most held first. A man a room argument reaches takes it on his own want at his weight, as one of the room (`ROOM_WEIGHT`, 0.5), in place of the line's warm words to him; a man who doesn't hold the want takes nothing from the argument and hears only the words.
10. **A lie to a room costs every man in it** what a move against the facts costs, by his ego, and the line's warm words reassure nobody.
11. **No "still open" line for your players.** A recruit's card names his two most pressing open wants; a player's and a room's don't, because his own concerns are his asks', in their moment (Cain 2026-12-10, thread "Make talks human, not checklists": talks pushed the man's agenda over the coach's direction).
12. **NG3's money points stay as built.** A one-on-one with a college player, or a pro whose deal is open, is also a money talk to the game (`money_subject`): a stat point there still moves his number as NG3 built it, and the weighing counts the same fact on the want it was said for. WA5 moved NG3's points into the weighing (section 15).
13. **Young players for a player** are read on your program's public record (last season's freshmen and sophomores at the spot who started or played), as a recruit reads them, with the man himself left out.
14. **Other rooms** (parents, feeder coaches, the holdover staff) keep no verdict on the voice's card.

**The ear's changes, for lane GM2** (GM2 and WA4 both change the room's ear; they never run side by side):

- A room of your players' ear card names the room's wants after `c0`, as "what they want: ..." items keyed `Item::Want(k)`, where k is the place in `weigh::room_wants` (the most held first). The ear's claim rule and its `speaks_to` field name "what they want" items too.
- A hit the ear puts on one man on a room want is read on his own want of that kind (`weigh::room_item`) before leverage judges it and before it is sized; a man without that want takes nothing from it.
- `claims::check::roster::check` reads claims in a room of your players with nobody named (`room_of_yours`).
- A lie told to the room adds an `Item::Room` doubt on every player who heard it (`talk::turn`).
- A true argument to the room replaces the warm `Item::Room` and `Item::Group` hits to the men it reaches, and the room's voice cards carry the room's verdict (`VoiceCard.weighed`), the first man's and the second's.
- The claim meanings (every ear, 2026-12-11, after the real-model audit): `stat` names starts and games played, and `role` says a count of games he started or played is a stat (the real ear read "you've started all four games" as a role 3 times in 5, which the game hears as a promise); `speaks_to` is the want the fact is said for wherever in the line the two are tied, and even when the fact stings (the real ear left it empty 3 to 4 times in 5 when the want came after the fact). The field's words now hold 11.2's rule as well (the want it bears on most when it is given to win him over, named or not). Measured together on the real ear after the merge, two runs on every set: check lines 131 of 152 in both (124 of 152 on WA4's words alone; 11.2's own runs read 127 of their 150 on average), exploits 33 of 35, unseen lines 62 and 63 of 69, unseen exploits 6 of 7. One recruit line, "Here's film of how we used our top two receivers last year", lost the film's kind in 4 runs of 5 (1 of 3 on 11.2's words, none of 3 on WA4's): a small sample, the line to watch when GM2 changes the ear (logs in the project folder, `afm/wa4-joined-ear-2026-12-11/`).

**Measured.** Unit tests on a small world (`live_talk/persona/weigh_yours_tests.rs`) and one line each in the ear audit's player and team sets (`speaks_to` graded). On the real model (2026-12-11, the key working again): with the claim meanings above, the player line ("You've started all four games and graded out well. That's how you keep the job you want.") read as a stat for his want 5 times in 5, the team line ("We went 10-3 last year and won the conference. This room knows how to win.") as a record for the room's want 5 in 5, and the andreas set's "If the NFL is the dream..." 4 in 5 (before: the player line a role 3 in 5, `speaks_to` empty 3 to 4 in 5). The whole audit: check 124 of 152, exploits 34 of 35, unseen 63 of 69, unseen exploits 6 of 7 (main's that morning, 144 lines: 118, 33, 64 and 6); one unseen line ("He's got a 3.4 and he's never missed a class") now reads as two stat claims. A one-on-one replayed on the real model (a new coach's first week, a backup with no games kept) found the season and record bugs in picks 2 and 3; after the fixes neither line reads as a fact he knows, true or false, and his answers fit what he knows ("I was a backup last year"). About $0.40 in all.

**On the talk mind (2026-12-20).** Since lane MT2 (`docs/design/talk-understanding.md`) a typed one-on-one with your college player runs on his own mind, with no ear and no weighing after it: the game's check above only runs on the old route (no key for the mind, a high school or NFL seat, rooms). His picture held none of the facts it checks, and the mind's rules make a fact he wasn't given one he doesn't know, so an argument from his season or your record was a claim he couldn't check, true or false alike. Now his picture holds what he knows, read by the check's own readers so the two agree (`claims::check::known`; how it works in `docs/reference/how-it-works/live-talks.md`, "Your players on the mind"): his season and the one before it, the other men at his position, your team's record and last seasons with their titles, the program's titles and draft picks with those at his position group, and last season's young men at his spot. He weighs what you argue himself (the talk-understanding design's rule: the game gives him the truth, he decides). Proposed, not confirmed: six room mates at most, the most games first; three of your team's seasons; no game-side check of the claims he lists, since he can now check these himself.

On the real model (2026-12-20, `real_mind_weighs_his_season`, two runs each, Haiku): a player who started 4 games with 12 catches for 160 yards, told so and that he's the man to build around, answered "Thank you, sir. I want to be here too", trust and mood up a little, both runs; told 40 catches for 700 yards in the same words, he answered "Those aren't my numbers, sir. I had 12 catches for 160 yards" and trusted you a little less, both runs. Before, both lines read the same to him.

## 13. Lane WA2, as built (2026-12-10)

How it works now: `docs/reference/how-it-works/live-talks.md`, "Everyone who speaks as themselves, and real standing on the cards". The choices the build made, each proposed, not confirmed:

1. **The man across keeps the case.** When someone else answers a line, his case, his wants, the hits on them and the landing stay his (v3, 3.3). What moves to whoever answers is what is told and how (their knowledge, trust, professionalism and loyalty), the weighing's trust, and the voice's card.
2. **Whose temper runs the talk.** On his family's call the one who called runs it: her patience, her heat, her walking out. Everywhere else the man across, as before.
3. **Their own trust.** Whoever answers keeps their own trust from the line (a family's trust in you), beside his.
4. **Their wants for him** are the family's own order (`wanting::raw` on them, from their own key) in a family's words ("having him close to home"). Asked what they want, they tell his top three as they know them, then their own top three.
5. **Who they are** comes from the family's stored record (who raised him, who decides, the household's money as a band, how they show up at his games, football in the family). No new store. A grandmother who decides while his parents raise him has her own line.
6. **An agent beside a player** speaks for "your client", with his agency, its size and his clients. His hand stays his client's (LV6 reads agents' own on negotiation calls).
7. **A high school coach in the room** speaks for "your player". No scene seats one yet (`GAPS.md`).
8. **Offers named**: the five best by prestige, the rest counted. Early offers count.
9. **Level words**: Power 4 by the year's power conferences (`Program::power_conference`); FBS independents apart; Group of 5 the other FBS conferences; FCS with its conference; Division II, NAIA, Division III and junior college alone.
10. **How hard a school pushes** is what it has done that he can see: an official visit taken or set, its head coach in his home, an unofficial visit, its staff at his school. Not his race's hidden pull: his lean is his own to tell.
11. **Best offer and by how much** is the landing read's yardstick (`pitch::reach`: a clear step above, level, below), against his best other offer by prestige.
12. **His ranking** is his stars and his place in the services' latest order of his class, nationally and at his position, counted as the claim check counts it.
13. **A player's market as he can see it**: the schools after him in the portal (a transfer), and his place on the public boards' consensus top 50 (a man near the draft), beside the scouts' word. His agent's own read of the draft isn't built (`GAPS.md`).

**On the real model (2026-12-11).** Five facets replayed on the branch (`recruit_home`, `andreas`, `andreas_fbs`, `evelyn`, `recruit_call`; logs in the project folder at `afm/wa2-replays-2026-12-11/`). On the home visit his parents spoke from their own card: asked what matters most, "Money's tight at home, so I'll be straight with you: the scholarship counts for a lot", then his role, then home (before: his wants in their mouths). Andreas's card named each offer by school and level; with Alabama and Akron added, his voice said "Alabama is a step above you". Not this lane's: the parents' goodbye said "you said it's a full ride", which the coach never said, and the ear read the "only FBS school" line as a claim on interest, as in 11.1 (fixed since, 11.2).

## 14. Lane WA3, as built (2026-12-11)

How it works now: `docs/reference/how-it-works/live-talks.md`, "Honesty that costs you". The choices the build made, each proposed, not confirmed:

1. **A hard truth** is a sting, a doubt or a fair challenge the ear hears on a part of his choice your case could make a point of (a want of his there or a point of yours), never on his pride or his family, which stay jabs; or a fact that shuts him out of the place at his spot (a "not", a man ahead of him, a redshirt, a backup's job, a drop down the room), however the ear labels the rest of the line.
2. **A hard truth states a fact.** The line gives a fact for that part of his choice that the game doesn't prove false ("we're not a playoff team yet"; one it can't check counts on his trust, as item 3's do). A fact that checks false makes it a lie (item 2): the lie's cost, no lift. A fact that shuts him out is checked on the room he can see: as many men staying as starting places, or your staff's plan with no starting job for a transfer. A sting or a doubt with no fact stays what it was (a jab costs trust, item 4): the replays heard "I'm not getting into money today" and "the rest is on you" as stings on money and the next level, and neither is a truth. Before the replays, your weak proof there backed a sting with no fact.
3. **It costs you** when he weighs that part at least as much as the rest (care 1.0, on his own wants or his decider's) or his family called you about it (a family call's question, "how long until I'm out there?"), and the line makes no point for you there.
4. **Refusing a promise** is a new ear act, `decline`, with the kind he won't make. When it names none (the real ear names none, 4 of 4), it refuses a start if the line touches his playing time; one that touches nothing on his case puts a topic off ("I'm not getting into money today") and refuses nothing. It counts when the room at his spot makes that promise less likely than 0.8 (where his voice already says "it doesn't look likely"; a transfer: your staff's plan for him doesn't hold it), when the line doesn't make that kind after all ("I'm promising you a fair shot, but I'm not going to make promises I can't keep" refuses a start), and when his case doesn't hold it from you already.
5. **The kinds** are item 8's three: a hard truth on his playing time is about his role, on any other part about your program, and a refusal. Each lifts once a football year (the year turns the day after the Super Bowl, `season_now`).
6. **Who it lifts**: everyone on his case who hears it (him, and his family in the room), each by 0.01, a quarter of `TRUST_FLOOR` (section 10).
7. **The marks** are one store in folk's memory (person, kind, year): last year's kept, older ones dropped. A save from before loads with none.
8. **A hard truth is the chip in words**: no pull and no trust lost (before, a sting on his playing time cost trust and pulled his case down), and with exchanges left his belief in your word a little more, as the chip gives.
9. **A plain doubt** on his things is a straight answer only when the line states a fact for it. Before, any doubt was one, with a fact or not.
10. **The chip** lifts on the same rule (his care, once a kind a year, the same marks), so a chip and a line share the year.
11. **"It helped a little"** when the honesty lifted him and nothing else in the line moved him.
12. **A fact that shuts him out** is no promise of a start (before, "you won't start as a freshman" became one), and no argument for his playing time.
13. **A fact said against a want** (the ear heard a sting or a doubt on it) is no argument for it. Before, a true "we went 4-8" said to a kid who wants to win made a point for winning.
14. **Who comes back at his spot**, said as a number, as "both" or as the starters, is checked on the roster. Before, that check was never reached, and the fact became a promise of a role.
15. **The words.** "Heard as" says "straight talk on playing time" or "a promise you won't make (a start in his first season)". The voice is told "The coach was straight with you about your playing time there, though it costs his school. You respect that: you trust him a little more for it", or "You already know he talks straight about that" once this year's has counted, or "It isn't something you weigh much".
16. **One honest word on his playing time.** A line that tells him he won't start and won't be promised it counts once: the hard truth when it gives a fact ("you won't start as a freshman, both our corners come back"), the refusal when it doesn't ("I won't promise you a starting job"). Before this pick, the real ear's two readings of such a line lifted him twice.

### On the real model (2026-12-11)

- **The ear audit**, every set twice on the new rules and twice on the rules without `decline` (`AFM_EAR_PART=all`, about $0.17 a run): the check set 133 and 131 of 155 on the new rules (124 and 127 without; the sets include the four new decline lines), exploits 33 of 35 both times (33 and 34), unseen lines 63 and 62 of 69 (63 and 65), unseen exploits 6 of 7 both times (6 both). Line by line, no line that passed both runs before failed both after but one: "I'm not getting into money today." (your player) read as a `decline` naming nothing in both runs, which pick 4 reads as putting a topic off. Cain's second line now reads a decline (2 of 2), and "We're not a playoff team yet" a sting on winning with its fact (2 of 2; 0 of 2 on the old rules, which heard no sting). The ear never named the kind on a decline (4 of 4), so the set no longer asks for it.
- **Replays** (`andreas`, `andreas_fbs`, and four lines of this lane's own on Andreas; logs in the project folder, `afm/wa3-replays-2026-12-11/`): Cain's second line reads "a promise you won't make (a start in his first season)" on both facets, and Andreas answers "You won't promise me a start and I respect that"; with two FBS offers on his list, the false "only FBS school" costs more than the refusal gives. On the final build each of the three kinds helps a little once: "you won't start here as a freshman, both of our starting corners come back" ("I can respect that more than a sales pitch"), "we're not a playoff team yet" ("Appreciate you not dressing it up") and "I won't promise you a starting job" ("Fair enough, I can work with a fair shot"); "I'm not getting into money today" costs a little, as before. The replays found five bugs, fixed here: one line lifting twice (a hard truth and a refusal), "both of our starting corners come back" read as a promise (with no number, or tagged as about him), a kid whose family called about his playing time read as not weighing it, a topic put off read as a refusal, and a sting with no fact ("I'm not getting into money today") read as straight talk.

## 15. Lane WA5, as built (2026-12-24)

Items 1 to 5 for everyone who is no player and no recruit: your staff, your boss, boosters, agents, other clubs' GMs, coaches elsewhere, high school coaches and parents, and the press at the podium. The cause: `claims::check::fact` had readers for a recruit and for your players only, so every fact said to anyone else read "can't tell", and a true point and a made-up one counted the same, for nothing. How it works is in `docs/reference/how-it-works/live-talks.md`, "Talks that weigh what you say, everyone else". Every size and pick here is proposed, not confirmed.

1. **What each of them can check is where he stands.** The public record (your results, a season line, a man's stats, a case with the law) anyone in football knows. A coach on your staff, your boss and compliance know what goes on in your building. An agent knows who has called on his client, a GM who has called on his own man, a coach who would hire him and what he is paid.
2. **What only you know rests on his trust in you**: that other schools have called you (your boss), that clubs want your man (a GM), an injury or a place on your chart (anyone outside). It counts the point times his trust, and never moves him past that share of the most one line can (`CAP_UP`, 0.02).
3. **A false one he took your word for is found out 45 days later** (`FINDS_OUT`) and costs then what any lie found out does (`truth::check_lies`). An agent and a GM have no such store, so nothing is filed with them.
4. **"Your" to a man with a team of his own is his team.** When the words don't say whose, a fact true of either is true; true of neither is unknown, never a lie he caught on a guess.
5. **A team's own numbers are checked**, for your players too: points or yards a game for or against (points within 1.5, yards and season totals within 5%), its place in the league or the conference in points, and a class's place in the conference. A coordinator hears a number with no side named as his own side's.
6. **Pay said as a fact** is true within 10%: a coach's own, or what a man makes now to his agent or GM. What you would pay is an offer, never a fact.
7. **The point is trust alone.** The world keeps no mood for these people. The size is the ear's warm words times `ARGUED`, inside the same caps as before. The first test found that warm words on a man's first want reached the cap alone, so a true fact could add nothing. So words with no fact behind them now stop at 70% of the cap (0.014 of 0.02), a true fact's own size against plain words.
8. **NG3's true points moved into the weighing with the same results** (`weigh::money`): the same reads, the same pull, the same costs. What changed is what the voice hears: a verdict with its reason ("True, and it brings the number down some, but not all of it is on him") in place of two stock lines. A fact that moved an agent's number doesn't also raise his trust.
9. **Money is on the table** only on a call about a deal, or once a line, a question, his counter or a want of money has brought it up (`weigh::on_the_table`). Before, a stat said about his role also haggled over his price in any one-on-one.
10. **The press.** No typed talk with a reporter exists: a press conference is played by picks. So the weighing sits on the two picks that argue or refuse. Firing back at your critics is a claim the room checks on your record: half the cost at 60% wins or better, a quarter more at 40% or worse, over three games or more (this season's, else last season's). Firing back and a no-comment cost each reporter by his hand (leverage lane LV8): 1.25 times for one who has the story whatever you say, half for one who lives on your door.
11. **A reporter's trust** in a talk now reads the store the press room moves (`office::plays_with`).
12. **Donors and your college players on the talk mind** are weighed by their own minds, as before. AI staffs are untouched. No AI call was added.


**On the real model** (2026-12-24, `real_staff_and_boss_weigh_a_point` in `weigh_around_tests.rs`, a coordinator whose defense gave up 17 a game on a 10-3 team, and his athletic director):
- "Your defense gives up 9 points a game": the reader hands over the number, the game catches it, and he says "Coach, that's not the number. We gave up 17 a game".
- "We went 10-3 last year", to either: a true argument he knows.
- "Two other schools have called me this week", to the boss: the reader drops the "me", so the first run read it as nobody's. Interest said to your boss with nobody named is now about you.
- The reader doesn't always tie a fact to a want. An untied fact is still checked, and a lie still costs, but it makes no point.

## 16. Every true argument counts (2026-12-24)

The gap lane WA5 left: the reader doesn't always tie a fact to what the man wants, so the fact is checked and moves nobody. Measured on the real model over 50 lines said the way coaches talk, to seven kinds of listener (`real_arguments` in `argument_tests.rs`). How it works is in `docs/reference/how-it-works/live-talks.md`, "Talks that weigh what you say, everyone else". Every size here is proposed, not confirmed.

**How often, before** (each line twice):

| Listener | Lines | Fact read | Tied to a want | Moved him |
| --- | --- | --- | --- | --- |
| Your players | 14 | 14 | 12 | 7 |
| A room of them | 12 | 12 | 11 | 4 |
| Recruits | 14 | 14 | 10 | 11 |
| Your staff | 16 | 16 | 12 | 5 |
| Your boss | 16 | 14 | 10 | 4 |
| Agents | 14 | 14 | 11 | 3 |
| GMs | 14 | 14 | 0 | 0 |
| All | 100 | 98 | 66 | 34 |

**After**, the same 50 lines once on the final code: 50 had their fact read, 49 were tied to a want and 35 moved him. By listener, moved: staff 8 of 8 (5 of 16 before), boss 7 of 8 (4 of 16), a room 5 of 6 (4 of 12), players 5 of 7 (7 of 14), recruits 4 of 7 (7 of 7 in the two runs before it), agents 3 of 7 (3 of 14), GMs 3 of 7 (none). Most of the rest name something the small test world doesn't keep, such as an NFL club's last season.

**Why, and what was fixed:**

1. **The reader was told it could leave the want blank.** Its rules and its form both said so, and tied only facts "given to win the listener over". Now every claim is an argument with the one want it bears on most, named or not, lifting or stinging. The wants' own words fit who hears them: a GM's was "his club's plans", which no fact seemed to touch.
2. **Wins said without the losses were never read.** Only "10-3" was a record. "Won ten games", "a ten-win season", "five wins to ten" and "double the year before" are read now, each part of a claim on its own. "Won ten games; the offense scored 22 a game" used to hold the ten against the points and call it a lie. "Last year" in January named the season before the one just played.
3. **A hard fact at a negotiating table was thrown away.** "Nobody else has called on him" stings an agent, and a fact beside a sting was "said against the want". Across a table that is how you argue: a true one counts, and the sting on that want was its wording. To anyone else a line that only stings stays a hard word.
4. **The reader can't know a good number.** "Your defense gave up 17 points a game" was heard as criticism, although it was the best in the conference. A rule in words changed nothing (4 of 4 still stung). The reader's card now has the numbers as they stand, with their places, and the line was praise 3 of 3 times to the coordinator.

**The two small gaps:**

5. **Your boss and the vouching.** Any "give me your backing" became the request for a word with the big booster, so he answered about vouching for you with a man nobody had named. That request now needs the booster or the donors in the line. Asking whether he is behind you is a question about your job.
6. **Team facts nobody checked.** Sacks, turnovers and the margin (within 1, or 5% of a season's count), places in the country, one game's score or margin, and the AP and CFP polls are read from the world's own books.

**Also in the same code:** a man named in full whom the card doesn't list is who the fact is about (before, "five clubs called about Segraves" was held against the GM's own man), and "eleven million a year" of a man's pay is true when it is what he makes. "Nobody else at this level offered you" reads your own division, and "nobody's looking to replace you" no longer reads as a lie about a coach's market.

**The reader's check sets** gained 14 unseen lines for staff, boss, agent, GM and recruit graded on the want. Old rules against new on every set: check lines 187 and 184 of 217, unseen 73 and 73 of 81, exploits 44 and 44 of 48. The four lines that missed twice on the new rules and not on the old were said six more times each: 18 of 24 misses on the new, 20 of 24 on the old.
