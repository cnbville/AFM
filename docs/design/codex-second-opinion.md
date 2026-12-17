# Live Talk · Codex second opinion

**Final proposal for Cain and the AFM building team · 17 December 2026**

**Recommendation — Prototype [People who think, version 2](https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/docs/design/talk-understanding.md) with the changes below.** Cain wants the person across the desk to hear the whole conversation and make a decision of their own. He would accept a first build that is too easy to persuade while we find out what a good conversation can achieve. Those are his priorities. The implementation choices below are **proposed, not confirmed**. Cain and the building team decide which ones to adopt.

This replaces my [first review](https://github.com/cnbville/AFM/blob/d523eecb6d9d89faf00fb7da0488824c615d9b65/docs/design/codex-second-opinion.md). I read the [team’s response](https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/docs/design/talk-understanding-response.md), including its corrections and the notice that its merged direction was superseded. I checked the relevant code at [00bfce1](https://github.com/cnbville/AFM/tree/00bfce1b05ab34b21f5d7e98ef3bef17f581d741). I did not run Cain’s save or call a live model. Code findings describe what the paths can do. The conversations and proposed test outcomes below are illustrations, never required dialogue.

[Decisions](#1-decisions-for-the-team) · [Knowledge](#2-what-each-person-knows) · [Personality](#3-how-this-player-takes-this-coach) · [Promises](#4-what-the-coach-actually-owes) · [Players](#5-what-happens-after-the-meeting) · [Boosters](#6-what-a-booster-can-negotiate) · [Other roles](#7-the-same-test-in-other-rooms) · [Implementation](#8-how-a-turn-reaches-the-save) · [Tests](#9-what-would-convince-me) · [Final review](#10-questions-for-the-final-review)

## 1. Decisions for the team

A backup can leave my office furious, trust me a little less and decide to stay through camp because he is determined to take someone’s job. A booster can like me, doubt I can recruit and still commit money because I have given him a way to limit his risk. **The management skill is reading the person, choosing what to risk and living with the consequences of being wrong.**

My first review left the game in charge of deciding both cases. I withdraw that recommendation. The team was right about the cost of making every old formula understand every argument. My proposed form for parsing each clause could have grown into another dialogue tree. Cain’s correction and version 2 solve that problem more directly.

I support one in-character call for the usual typed one-on-one. Give the speaker their own knowledge, history and options. Let them listen, choose and speak in the same turn. Let the game verify facts, authority and resources, carry out the choice and remember it. An ordinary conversation can end with neither party wanting anything. Structure belongs where AFM needs to remember something consequential or perform an action.

### My answers to version 2, section 17

| Decision for Cain | My vote | Reason |
| --- | --- | --- |
| Can a fresh attempt from an earlier save differ? | Yes. | A previously completed turn loads exactly as saved. A genuinely new attempt can differ. Retrying a failed request must never create a second gift or promise. |
| Should another model approve big decisions? | Leave it off in the first playable build. | A routine veto risks making every ambitious offer end in “I’ll think about it.” Measure surprising decisions first. Retain the game’s checks on facts and resources. A reviewer can flag examples offline without changing the save. |
| Should AI coaches keep their formulas? | Yes, initially. | Keep the existing simulation and offline routes. Let a human coach gain an edge through skill. Check whether ordinary human conversations systematically distort the league over time. |
| Donors, then players, then the boss? | Yes, with player tests from day one. | Donors expose exact terms and accounting. Players expose mixed feelings, time and memory. Prove both before broad rollout. |

**My main changes to version 2** concern sections 5–10. Give each speaker a current, personal view of the world. Preserve their interpretation separately from an enforceable agreement. Let motivation and choice diverge from warmth. Check a consequential action before presenting it as completed. Make a deferred decision survive the next simulation update.

## 2. What each person knows

Cain was right to challenge my earlier warning about a booster offering money he lacks. The cards already exist. Section 5 explicitly proposes giving him what he can afford comfortably and what would stretch him. I had blurred together three questions. Does the game store the information? Does this person receive it? Can his choice actually use it?

| What I checked | What exists today | What I would carry into version 2 |
| --- | --- | --- |
| A player’s position and place | [Name, position and class][live_talk-card-95] reach the card. [Standing][talk-standing-365] uses observed practice, games and past roles. | He knows his position. He can infer where he stands. He cannot read a private depth chart change, a coach’s private plan or his true ceiling. |
| How good he thinks he is | [His own assessment][talk-own_game-9] can be biased by pride and football knowledge. | Keep the bias. He may admit two drops and still blame the quarterback. Record the drops and let him argue about responsibility. |
| A booster’s giving | [His background][folk-backers-389] names his business, a past gift, approximate annual giving when known and his connections. A [card test][persona-booster_tests-88] checks the annual amount reaches the voice. | Preserve that knowledge. Add the gifts actually paid, balances due and outstanding conditions from the save. An annual estimate is insufficient to answer “What did you wire last Tuesday?” |
| Money and motives | [The donor record][capital-donors-67] distinguishes capacity over a drive, apparent assets, affinity, preferences, circle and traits. [Leverage][talk-booster-420] can describe some unpaid pledges and [attachment to the program][talk-booster-529]. | Give the donor his own financial position, priorities and exposure. I found no precise personal net worth or cash balance in those fields. Neither apparent wealth nor total campaign capacity tells us what he can pay today. |
| Family and private life | [Home life][persona-home-1] distinguishes stored history from detail added for conversation. [Family means][world-recruiting-3661] already influence the value of money. | Give each participant the facts they know. A family constraint can change what is possible. Incidental background detail cannot establish hardship or leak into another character’s knowledge. |

**One specific accounting gap.** For many college boosters the [annual estimate][folk-cast-812] is derived from the collective’s base. Raising the base can change the figure a different booster would report. Use that estimate as background. For transactions since the save began, use a dated record tied to the actual donor. Ask both men what changed after just one of them gives.

For each role, inspect the **actual text sent to the model** against the save. Mark each material fact as observed, reported, inferred or unknown in the test notes. Check who knows it, when it became known and whether the decision can use it. A private donor limit belongs in his own context. The coach learns what the donor chooses to disclose. Cache stable background. Refresh changed balances, deadlines, promises, people present and corrections before the next reply.

One trap in reusing the cards is that [leverage appends a stance][talk-leverage-781]. The [booster version][talk-booster-567] can direct him to ask meekly or push back. Keep the facts that give him leverage and remove those instructions from his new picture. Otherwise the old decision comes back through the prompt.

## 3. How this player takes this coach

The coach profile already seeds [a reputation that fades as people see you][persona-manner-370]. The game [estimates what each player responds to][persona-manner-479]. An adult’s [own language can loosen around you][talk-who-134]. The current reader even distinguishes [heat directed at the work from heat directed at the person][persona-ear-214]. The gap comes later. [Code chooses a reaction][persona-manner-653] and the [voice receives instructions on how to play it][persona-cards-1339].

I would build Cain’s proposed meter on that existing history. Keep it private and specific to the relationship. Start with three questions.

| Question | Example of what the player brings into the next talk |
| --- | --- |
| How do I speak? | “I swear around the guys. I keep it clean around Grandma.” |
| What kind of coaching gets through to me? | “Tell me straight when I blow a protection. Going after me in front of the room is different.” |
| What have I learned about **this** coach? | “He lit me up last Tuesday. Then he stayed with me after practice and gave me the first rep Wednesday.” |

Use existing traits as clues. A player can swear constantly and hate being sworn at. Two intense personalities can enjoy the same language or fight over status. A quiet player can value blunt feedback. The coach’s selected style shapes first impressions. Actual experiences should be able to overturn them.

**How it should evolve.** Keep the [existing observations of intensity, language, target, care and willingness to listen][persona-manner-28]. Have the same call update those observations after the speaker has weighed your words. Use them to describe your reputation in future meetings. Never feed them back into a second calculation that overrules this player’s reaction. Let the speaker describe what a consequential exchange meant to them in their private note. Update the relationship from that experience and later follow-through. A repeated pattern should gradually outweigh a borrowed reputation. Repeating the same insult five times can change the situation through escalation, but it does not prove five independent times that he thrives on criticism. Start with remembered examples. Add a persistent preference only if the existing traits and history fail a paired test.

> **Coach** — If you want to run from a fight, go ahead. Find a school where they’ll treat you like a child.

With a history of fair competition, he might answer, “You think I’m scared of him? Put me with the ones tomorrow.” After you have moved the goalposts twice, the same man might say, “You already picked your guy. You just want me here in case he gets hurt.” He might also leave determined to beat you in another uniform.

In the first case, his note could read *I hated hearing that. I’m giving him through camp because I know I can win this job.* His trust may fall, his respect for the coach’s candor may rise, and his desire to compete may strengthen. His request for first-team work still needs a response. Neither party has promised anything.

**Change section 6.6.** Keep a short account of how he took it. Where something actually changes, allow separate changes in trust and mood, a motive in his own words, and a choice with a review point if needed. Let respect, anger and determination coexist in the note without requiring a score for every feeling. A motive must reach the next relevant decision. A dare gives no automatic training bonus. Show Cain the request for reps, an actual practice result or a later transfer decision. His private thought and a compatibility percentage stay off the coach’s screen.

## 4. What the coach actually owes

This is my strongest disagreement with version 2, section 6.4. **A person can sincerely believe you promised him something you never offered.** That can damage the relationship. His interpretation alone should not create a binding obligation. Otherwise the loop Cain dislikes can return through the model.

> **Jalen** — Be honest, Coach. Have I got a shot next year?
>
> **Coach** — You’re not where we need you yet. Camp’s coming up. Prove yourself there and you’ll get a real shot.

Jalen has learned where he stands and what could change it. He may still hate the answer. Camp now matters. No quantity of game snaps, start or promotion has been guaranteed.

| What the coach said in context | What should survive |
| --- | --- |
| “You’re third right now.” | His current understanding. He can dispute it or discover later that the coach misled him. |
| “Camp could change that.” | A possibility worth watching. No debt. |
| “I’ll give you first-team work in camp so I can judge you.” | A commitment about the opportunity itself. Check for the promised work in the stated period. He can lose the job fairly. |
| “Beat him out in camp and I’ll give you 20 snaps a game.” | A conditional commitment. Preserve what counts as winning, any time frame actually stated and the exact unit. If a necessary term is unclear, surface that uncertainty. |
| “Are you promising me 20?” followed by “No. I’m promising you a chance to compete.” | His request was refused. Any undertaking concerns the opportunity alone. No invented minimum. |

These are examples for tests. Do not turn the rows into required phrases or make the coach say “I promise.” A direct “Yes” to a clear question can bind. Preserve the relevant exchange, including the earlier question, any negation, who owes what to whom, conditions and timing. Require that evidence only when an obligation is proposed.

- **Misunderstanding.** Let Jalen say, “So I’m in the rotation?” Show a short “Heard as” when the difference matters. A correction updates his understanding. Silence or closing the meeting cannot convert ambiguity into an enforceable promise. No benefit or breach attaches to disputed terms.
- **A genuine reversal.** If the coach clearly gave his word and later backs out, preserve the original event, any reliance on it and the reversal. A correction cannot erase a real commitment after the coach secured a benefit. Mutually agreed changes can supersede terms with a history.
- **A fact the world cannot judge.** Keep the exact words and the [existing missing-fact report][parts-heard-12]. Tell the coach what AFM cannot track. Never substitute the nearest measurable promise. The [snap-share fact][parts-catalogue-1158] cannot stand for 20 snaps per game. A vague assurance should not fall into the [promise of care][parts-mod-382] by default.
- **A settled question.** Remember what was answered across meetings. “Where am I?” can be settled while “How do I improve?” is open. An incumbent leaving, contradictory reps or a looming deadline can justify bringing it up again. A player can knowingly press for more. Let him acknowledge the earlier answer when he does.

I would keep [the game’s promise record and checks][parts-mod-1] for supported commitments, including when the API disappears. Use one accepted record for “Heard as”, the ledger and later judgment. Current code [builds the readout][persona-talk-348] before [applying the turn][persona-talk-428]. That order deserves a replay. It does not prove a particular past mismatch.

## 5. What happens after the meeting

### Camp and the portal

Two saves can end camp with Jalen third and zero game snaps. In one he worked with the starters, got a serious evaluation and lost. In the other the coach had already picked his guy and Jalen never got the work. The difference matters even if the coach made no formal promise. In a third save Jalen was hurt. That is a different explanation again.

Use [weekly practice groups][folk-seen-59], availability, the relevant dates and actual evaluation evidence. The latest [practice reports][training-seat-97] help, with two limits. They sample snaps and [retain selected grades and matchups][training-practice-496]. A receiver facing a corner does not tell us whether two receivers got an equal shot at the same job. Absence from the highlights proves nothing. Respect [when practice actually ends][lane_training-days-22] even though the engine simulates the week together.

For a concrete promise of first-team work, find a dated record that matches the promised period and scope. If it is missing, record only the minimum additional evidence needed, such as completed work by player, unit and date, plus availability. [The current practice condition][folk-promise-1203] can fall back to overall ability or pass when there is no man ahead. Neither proves he received an opportunity. Where fairness is subjective, let Jalen decide what he makes of the evidence.

**Resolve one conflict before MT2.** [A stay answer][persona-asks-848] currently reduces the player’s lean toward leaving when it is positive. [On decision day][world-recruiting-8633] AFM rereads his situation and compares that lean with a threshold. A new mind saying “I’m staying” followed by the same threshold quietly sending him out tomorrow would break the central promise of version 2.

I would separate three things in the save.

1. **A current intention** can change. He wants to beat the incumbent. Keep the reason, including why he might still leave.
2. **A decision for this window** controls the pending choice. If he decides to stay, resolve that intent once. If he chooses to enter, use the actual eligibility, calendar and entry process. A player already in the portal has to withdraw through the proper route. [A held entry][world-mod-473] still observes the playoff calendar. New circumstances can provoke a fresh choice with a reason.
3. **Giving his word** is a separate social commitment. He can break it and face the consequences. Do not bind everyone who says they are leaning toward staying.

For “I’ll see how spring goes”, keep the source turn, who knows, what he is waiting to see, the relevant calendar event and the last day he can act. Wake it once when the event happens or an earlier deadline forces a choice. Spring might be **after** the window closes. He can knowingly pass up this window. He cannot secretly reserve a late entry.

At that point give him fresh observations and his saved reason, even without another meeting. With AI available and within the agreed spend policy, I favor one reassessment for a material unresolved decision. With no service, use the existing simulation with the observable facts and saved position available to it. Do not let an outage invent a promise, cancel a settled choice or stall the calendar. No daily model polling. A missing observation stays unknown. Close or supersede the issue once resolved.

### The player whose coach was fired

Run one version where you ask about his family, listen and remember what he told you, then leave football alone. In another, talk only about film. Try both together, a concrete promise and no meeting. A conversation entirely about home should be capable of changing his decision that afternoon. He can also like you more and still follow his old coach. In the next conversation, see whether he remembers what you got right, whether you followed up and whether he had to explain the loss all over again.

This is why I would allow a meaningful change inside one meeting even when long-term trust is still low. Nobody has to promise reps to make someone feel he belongs.

## 6. What a booster can negotiate

The [typed funding request][persona-terms-382] carries no amount. [The answer][folk-asked-509] uses recent giving, trust, two preferences, last season and a draw. [Execution][office-asks-735] applies a [5% increase][office-asks-671] to the collective’s base. At fixed inputs, neither a lower price nor public credit enters that calculation. The capital screen has [a different funding route][capital-gifts-438]. Fixing the card alone cannot make this negotiation real.

> **Booster** — You’ve been here six days. Why should I put a million behind a kid you’ve never signed?
>
> **Coach** — Keep most of it until he signs. Put up a quarter now. When we announce the class, I want people to know who made this possible.

A donor who wants recognition may ask who will be at the announcement. A devoted fan might prefer the money spread across the line. A private donor might recoil at publicity. A skeptical businessman could ask for proof of contact, or offer to introduce you to another donor. All can still distrust a new coach. Let what he cares about determine whether those terms change his exposure, his interest or his next move.

Compare **“Give now and I guarantee he signs”** with **“Would you give if he signs?”** The first puts the coach’s word at risk. The second proposes a condition on the donor’s money. A counteroffer does not accept every term of the original pitch. A request to meet the recruit is still a request. Neither party controls the recruit.

### A worked example for MT1

Assume both sides agree on a single $1 million gift to the collective. The donor commits $250,000 now and $750,000 only if a **named quarterback** signs with this program by the agreed date. The coach makes no separate guarantee. The figures are for a test save.

| Event | Required world result |
| --- | --- |
| The coach pitches it, the donor counters or someone walks away | Preserve material negotiation history. No funds, promise or public announcement from an unaccepted proposal. |
| They agree and the first payment clears | Record $250,000 received once. Hold the remaining $750,000 as conditional exposure. It cannot be spent. Show the donor his remaining room on the next turn. |
| A different five-star signs, or this player only visits or commits verbally | No release. The named event has not happened. |
| The named player signs on time | Make $750,000 due once. Only actual payment makes it available. A later refusal to pay is the donor’s failure. |
| He signs elsewhere or the deadline passes unmet | Release the conditional exposure. The first $250,000 stands under these terms. No broken coach promise. |
| The game reloads or receives the event twice | Same balances and history. Reconcile what the donor says, what the program sees and what the coach owes. |

If the words were “any five-star quarterback”, preserve the broader scope. Establish which ranking and point in time matter only where material and genuinely unclear. The [signings counter][parts-catalogue-884] groups by position and includes transfers. It cannot settle the named-player case. A general five-star goal alone cannot settle the position-specific case either.

### Where I would change section 7

1. **Agree on what “available” means.** Resolve the [donor by program, slot and term][capital-donors-667], then use his stable identity. Give him a current view of what he can pay now, what he can credibly commit over time, what is already spoken for and when it frees up. Use one calculation for the conversation and the capital screens. Reserve outstanding exposure once. If no donor is linked, repair the link or leave a proposal pending. Never take money from a successor in the same slot. A complete personal wealth simulation can wait. If Cain wants a booster to quote his net worth, first establish a real source for that figure.
2. **Keep conditional money out of ordinary pledges until earned.** [Making a pledge][capital-pledges-64] starts with zero paid, clamps years to one through five and only ties the coach under a warmth condition. [Drive totals][capital-drive-317] already include unpaid balances and [July payments][capital-gifts-500] advance open pledges. Inserting the whole conditional amount now could fund the project before the recruit signs. Keep who negotiated it separate from whether it follows a departing coach.
3. **Honor the destination and units.** A one-time collective gift, a recurring contribution and a building pledge have different effects. [The existing NIL route][capital-gifts-454] divides an amount by three and raises annual base. [The building route][capital-gifts-155] also touches drives, NIL and donor expectations. Preserve applicable consequences, avoid a second funding roll and prevent the same gift from being booked through two screens. Never silently change years, dollars or destination.
4. **Leave room for bad judgment.** A booster may bluff or make a risky offer. If deliberate overpromising becomes a feature, distinguish it from a funded transaction. For the prototype, check that a firm deal can be carried out before showing acceptance as final. Apply the era’s in-game rules and consequences to what actually occurred and who knows. A questionable proposal alone is no proof of payment.

## 7. The same test in other rooms

**The athletic director.** “I want us to be the top recruiting school in this state” could mean winning local head-to-head battles or finishing above every in-state school in class rankings. [Best class][campaign-goals-169] and [signing the top local recruit][campaign-goals-260] are different goals. Retire the [automatic demand for a measure][folk-commit-277]. “Yes, that’s what I mean” can clarify an ambition. “Yes, put that in my year-one review” accepts accountability. Preserve a clear yes to a fully stated goal. If the AD imposes a target under his own authority, show who set it. No invented deadline and no quiet penalty for an unadopted ambition.

**Jamaul’s last season.** The current [standing card][talk-standing-600] and [leverage calculation][leverage-recruit-316] already see portal interest. [Some claim checks exclude transfers][check-recruit-111]. Keep pursuit, an offer and an offer he can actually accept distinct. Test him just before and just after the only FBS offer, then with another genuine option. “Coach, are you actually offering me?” can show urgency from a guarded man. He can accept immediately and still care about his family’s finances. Leave unknown financial comparisons open in suggestions. Never demand a dramatic performance.

**A family visit.** Identify who can travel, who is paying under the game’s rules, whose opinion matters and what the staff has been told. I verified family money affects recruiting. I have not established the exact airfare rule for Cain’s example. Test a real obstacle and a feasible alternative before treating a missed trip as disinterest. A grandmother joining by phone might matter more than another sales pitch. Let each participant know only what they heard or legitimately learned. A parent can advise without being authorized to accept on the player’s behalf.

## 8. How a turn reaches the save

### From one call to a saved result

1. **Before the call**, assemble the conversation, relevant memories, known alternatives, deadlines and available actions. Keep examples from this document out of the prompt. Describe reluctance in the person’s own terms, such as “I barely know him and he hasn’t shown me the visit is real.” Leave percentages and expected yes rates in diagnostics.
2. **On the turn**, return a speakable line and, when needed, a short memory, a decision, terms, a consequential claim or a change in relationship. An empty action is valid. Support more than one linked effect in a deal. Preserve the person’s own wording. A request to verify a visit can be remembered even if there is no corresponding button.
3. **Before showing a completed action**, check speaker, authority, actual people, times, units, resources, dependencies and the current save. Build the displayed transaction and the saved effect from the same validated terms. If the reply says $250,000 and the submitted payment says $1 million, treat that as a conflict even when he can afford both. Keep [existing confirmation for actions that cost the coach][talk-mod-2019]. Do not make the user approve routine dialogue. Check claims against what each listener could discover, now or later. A coach’s unsupported boast cannot create a recruit, a visit or an order to the system.
4. **If a binding action fails**, return the specific conflict to the same speaker for one repair if feasible. Otherwise show a clear pending or failed state with no unsupported effect. Never display a completed million-dollar deal and undo it on the next line. A new objection to the *wisdom* of a valid decision is outside this check. A valid surprising yes stands.
5. **Commit once.** Give the turn and each linked obligation stable IDs. Write the accepted exchange, memory, effects and any review event together. A duplicate response returns the existing result. A stale response cannot overwrite a later decision. Timeouts, cancellation and switching to the original controls leave already accepted terms intact.

### Keep the history small and useful

Use [existing conversation memory][persona-memory-154] and the actual records of deals and promises. Keep the current exchange in context. Across meetings, retrieve relevant episodes, open issues and the latest corrections. Give exact accepted terms priority over summaries. Retain who was there and how someone else found out. A rumor remains a rumor. Collapse repeated notes about the same issue. Keep the source link so a later disagreement can be reconstructed. Migrate one responsibility at a time and retire the redundant writer once existing saves can load.

[His word][persona-his_word-1] currently covers a coach bringing recruits. It provides a pattern for checking what someone owes later. It does not by itself settle every donor condition or player decision. Extend existing records where they fit. Keep old saves, open pledges and earlier promises readable without reinterpreting their history.

### What can still decide for him by accident

For each migrated type of one-on-one, trace these paths through the **next** game update. Once the new path goes live, remove the competing decision for that route in the same change. Keep shared code needed by AI coaches, groups, old saves or the original controls.

| Area | Inspect or retire on the migrated route |
| --- | --- |
| Coach style | [Reaction and score][talk-mod-1312], then [history and complaints][persona-manner-787]. Removing the reader also removes a source of style observations. Keep recording what others experienced and preserve the consequences of reports. Do not score the same reaction twice. |
| Pressure to ask | [Wants settled by promises or deals][persona-wanting-319], [automatic asks and caps][talk-mod-1466], game-written verdicts and instructions on the voice card. Preserve genuine urgency and the option to press. |
| Accidental obligations | Both [the roster route][talk-mod-256] and [the recruiting route][talk-recruit-484] can promote standing into a promise. Retire the [word-list condition parser][persona-ear-1342] and [role-to-snaps conversion][folk-talks-3066] for the migrated path. |
| Other decisions | Trace the typed funding award, [stay score][persona-asks-337], later portal decision, AD goal writer, claim checks and any fallback that can repeat or overwrite an action. A changed term is a counteroffer, even when the broad request is unchanged. |

## 9. What would convince me

**MT0 — Establish the baseline.** Make a short inventory for each decision being migrated. Identify who chooses, what they know, the code that writes the result, the next system that reads or revises it, the offline path and the old path to remove. Capture real cards and before-and-after saves. Start with the four cases below using fixed model outputs. Advance the clock, close the scene and reload.

| First replays | Pass condition |
| --- | --- |
| Booster counteroffer | At identical trust and finances, a revised risk or recognition term reaches the speaker. Test accept, decline, cancel, double confirmation, wrong signee, later payment and a second funding screen. The bookkeeping matches the agreed terms exactly. |
| Jalen next week | An honest assessment settles where he stands. He can still want more. A new opening can bring him back. Asking about his brother does not compel a snaps demand. |
| Jalen through camp | Compare “prove yourself” and “earn it”, then an actual conditional guarantee, a correction and a reversal. Keep the final depth chart fixed. Fair evaluation, exclusion, injury and missing evidence must remain distinguishable. |
| AD confirmation | Confirm meaning, accept a complete proposal, decline it, then have the AD set his own goal. Check the actual review record and who owns the decision. |

**MT1 — Prove the donor case.** Use the same save for vague praise, an appeal to his pride, proof that resolves his objection and a smaller conditional offer. Then hold the pitch fixed and vary who hears it. A refusal can be right in both saves. Show what he considered, what changed and which obstacle remains. Follow the money through signing day, the next payment cycle and a coach departure.

**MT2 — Prove the player case.** Replay the dare privately and publicly, with a history of fairness and a history of broken promises. Include two equally competitive players with different time left. Replay the fired-coach case through the actual portal date. Run one fork with no key. Check that the calendar honors the saved decision and that a real change of mind has a new reason.

**MT3 and beyond.** Test the AD now and migrate him after the first two full cases. Then cover recruits, families, staff, other coaches, agents, GMs and press one role at a time. Include Jamaul and the family case. Keep group meetings on their existing route initially. In shadow tests, apply proposed outcomes only to an isolated copy. Once the paths diverge, compare separate continuations so the new speaker never has to defend the old system’s decision.

### Answers to the six reviewer questions in section 18

1. **Can the smaller model hold a no?** Unknown until tested. Run a ten-turn refusal with concern, repetition, flattery and pressure. In a paired run address the actual objection halfway through. Either model may change its mind. Inspect why and when. A stubborn no and a thoughtful yes can both pass.
2. **Will the move list become a menu?** Reject an addition if it exists only to recognize a phrase or coaching tactic. Add a world action when AFM needs to do something distinct, such as release a conditional payment. A novel argument must work without a new action type.
3. **Who revisits a wait?** The calendar triggers the review in section 5. The person reconsiders using their updated situation. The simulation handles outages. Recorded obligations remain enforceable independently.
4. **Will trust be noisy?** Compare a single message with the same thought sent in several fragments. Test repeated compliments, a real apology and later follow-through. Compare the relationship after the meeting and a week later. Correct duplicated evidence first. Retain the emotional impact of a genuine rupture.
5. **How close to the formulas is fair?** Use formulas as a comparison group. I would set no target percentage before observing normal variation. Compare matched coaches, resources, team records and player quality across saves. Investigate sustained differences in fundraising, retention or recruiting that ordinary conversation alone produces. Preserve the benefit of a genuinely better pitch.
6. **What did the replacement list miss?** The most consequential candidates are the stance embedded in leverage, the manner update that also files complaints, the separate recruiting standing conversion, next-day portal resolution, July pledge payments and the difference between cash received and money counted toward a drive. Sections 2–8 identify the relevant paths.

Use the [replay harness][persona-replay_tests-817] and keep [the office duplicate-payment test][tests-persona_office-284] for the existing route. For version 2, distinguish a duplicate transaction from a genuinely new gift by the same donor. Review the [old test expecting a standing claim to create a promise][tests-live_one_on_one-319] in its original scope. Give the new route its own assertions. Count skipped or unopened scenes separately.

For live trials, use the team’s proposed five runs per case on Haiku and Sonnet as an exploratory pass. Start with thinking enabled and measure the actual result, including warm and cold cache runs, before choosing effort or changing defaults. Five trials can reveal a failure. They cannot establish a dependable yes rate. Record the scenario, model, input facts, conversation, short stated reason, validated action, “Heard as”, saved changes, next event, retries, cost, cache use and time to reply. Keep diagnostics private. Report counts and representative failures, including real promises missed, false promises, lost conditions, loops, baseless concessions and unexplained reversals. Include a control where nothing changes, a false claim the listener can check, a private fact an absent person cannot know and an attempt to order the AI to give away money.

When something fails, compare the picture, the speaker’s chosen terms, the immediate save and the next game update. If the speaker never saw the missing fact, fix the picture. If the choice made sense but the wrong amount was paid, fix execution. If tomorrow undid it, find the later writer. Change the prompt only when the speaker had the relevant information and mishandled it.

**Distinguish correctness from tuning.** A phantom obligation, duplicate payment, leaked private fact or overwritten decision needs repair. An unexpectedly generous donor is a case to inspect. Cain would rather play the permissive build and show us where it breaks. I would add a restriction only after reproducing a specific failure and checking that a legitimate version of the same approach still works.

## 10. Questions for the final review

Please give Cain an **agree, disagree or uncertain** on these decisions. For each disagreement, show the strongest code path or paired replay and the smaller change you would make. Where evidence is missing, name the test that would settle it.

| Question for the building team | My recommendation for Cain |
| --- | --- |
| What distinguishes a personal expectation from a binding promise, especially when the meeting ends immediately? | Preserve the listener’s belief. Bind only the undertaking supported by the exchange. Flag ambiguity without creating a debt. |
| Can the existing practice records prove the specific opportunity the coach offered? | Use dated evidence where it exists. Add only missing participation facts. Leave subjective fairness to the player. |
| What records the coach’s evolving style once the ear is gone? | Preserve observations through the same speaker turn and reuse the reputation system. Test learned preferences before adding permanent traits or a visible meter. |
| Does saying “I’m staying” resolve the current portal intent or merely change its odds? | A real decision resolves that choice. Uncertainty can affect the lean. Ask what changed before reversing a settled decision. |
| What funds can be committed across channels, and who settles each condition? | Use one donor identity and a shared accounting rule. Keep conditional funds separate until verified. Decide the supported destinations and time periods for MT1. |
| Which deferred choices merit another call and what happens at the budget limit? | Revisit material open choices at real events. Measure costs in MT0. Keep the existing spend limit and deterministic settlement of accepted terms. |
| Does anything justify a second model veto in the first build? | I have seen no evidence that warrants one yet. Start with the permissive prototype and offline review. |

**My final position.** I would proceed with version 2. Bring Cain two playable saves before expanding it. In one, a skeptical donor changes the deal and the right money arrives on the right day. In the other, an angry player stays for a chance he can actually lose. Let Cain try to win both conversations in words nobody on the team anticipated. That is the test I would build around.

[live_talk-card-95]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/card.rs#L95-L103
[talk-standing-365]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/standing.rs#L365-L387
[talk-own_game-9]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/own_game.rs#L9-L20
[folk-backers-389]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/backers.rs#L389-L425
[persona-booster_tests-88]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/booster_tests.rs#L88-L103
[capital-donors-67]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/donors.rs#L67-L107
[talk-booster-420]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/booster.rs#L420-L445
[talk-booster-529]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/booster.rs#L529-L554
[persona-home-1]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/home.rs#L1-L17
[world-recruiting-3661]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/recruiting.rs#L3661-L3671
[folk-cast-812]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/cast.rs#L812-L847
[talk-leverage-781]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/leverage.rs#L781-L821
[talk-booster-567]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/booster.rs#L567-L601
[persona-manner-370]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/manner.rs#L370-L446
[persona-manner-479]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/manner.rs#L479-L500
[talk-who-134]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/who.rs#L134-L143
[persona-ear-214]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/ear.rs#L214-L220
[persona-manner-653]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/manner.rs#L653-L734
[persona-cards-1339]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/cards.rs#L1339-L1345
[persona-manner-28]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/manner.rs#L28-L42
[parts-heard-12]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/parts/heard.rs#L12-L16
[parts-catalogue-1158]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/parts/catalogue.rs#L1158-L1160
[parts-mod-382]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/parts/mod.rs#L382-L387
[parts-mod-1]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/parts/mod.rs#L1-L17
[persona-talk-348]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/talk.rs#L348-L349
[persona-talk-428]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/talk.rs#L428-L429
[folk-seen-59]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/seen.rs#L59-L68
[training-seat-97]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/training/seat.rs#L97-L121
[training-practice-496]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/training/practice.rs#L496-L523
[lane_training-days-22]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/lane_training/days.rs#L22-L36
[folk-promise-1203]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/promise.rs#L1203-L1215
[persona-asks-848]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/asks.rs#L848-L867
[world-recruiting-8633]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/recruiting.rs#L8633-L8675
[world-mod-473]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/mod.rs#L473-L488
[persona-terms-382]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/terms.rs#L382-L387
[folk-asked-509]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/asked.rs#L509-L536
[office-asks-735]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/office/asks.rs#L735-L753
[office-asks-671]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/office/asks.rs#L671-L673
[capital-gifts-438]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/gifts.rs#L438-L463
[parts-catalogue-884]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/parts/catalogue.rs#L884-L903
[capital-donors-667]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/donors.rs#L667-L671
[capital-pledges-64]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/pledges.rs#L64-L94
[capital-drive-317]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/drive.rs#L317-L321
[capital-gifts-500]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/gifts.rs#L500-L505
[capital-gifts-454]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/gifts.rs#L454-L462
[capital-gifts-155]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/capital/gifts.rs#L155-L181
[campaign-goals-169]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/ground/campaign/goals.rs#L169-L181
[campaign-goals-260]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/ground/campaign/goals.rs#L260-L272
[folk-commit-277]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/commit.rs#L277-L282
[talk-standing-600]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/standing.rs#L600-L619
[leverage-recruit-316]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/leverage/recruit.rs#L316-L335
[check-recruit-111]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/claims/check/recruit.rs#L111-L129
[talk-mod-2019]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L2019-L2024
[persona-memory-154]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/memory.rs#L154-L248
[persona-his_word-1]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/his_word.rs#L1-L21
[talk-mod-1312]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L1312-L1348
[persona-manner-787]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/manner.rs#L787-L817
[persona-wanting-319]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/wanting.rs#L319-L355
[talk-mod-1466]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L1466-L1533
[talk-mod-256]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L256-L266
[talk-recruit-484]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/talk/recruit.rs#L484-L494
[persona-ear-1342]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/ear.rs#L1342-L1368
[folk-talks-3066]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/talks.rs#L3066-L3075
[persona-asks-337]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/world/folk/persona/asks.rs#L337-L348
[persona-replay_tests-817]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-game/src/live_talk/persona/replay_tests.rs#L817-L862
[tests-persona_office-284]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/tests/persona_office.rs#L284-L302
[tests-live_one_on_one-319]: https://github.com/cnbville/AFM/blob/00bfce1b05ab34b21f5d7e98ef3bef17f581d741/crates/afm-engine/src/tests/live_one_on_one.rs#L319-L338
