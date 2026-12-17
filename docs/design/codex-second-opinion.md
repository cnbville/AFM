# Live Talk · Codex second opinion

**17 December 2026 · Independent design review for Cain and the AFM team**  
Reviewed [AFM at 15a1f6f](https://github.com/cnbville/AFM/tree/15a1f6f316aded14e84160a0d686f0de6a62cbad) alongside [Live talks that understand meaning](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/docs/design/talk-understanding.md) and the [implementation reference](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/docs/reference/how-it-works/live-talks.md). All design recommendations below are **proposed, not confirmed**.

[The backup](#1-the-backup-who-asks-whether-there-is-any-point-staying) · [The dare](#2-the-player-you-deliberately-provoke) · [The booster](#3-the-booster-who-barely-knows-you) · [Jamaul and the AD](#4-two-other-cases-that-should-change-the-design) · [Design decisions](#5-what-i-would-change-in-the-handoff) · [Replay tests](#6-how-i-would-try-to-disprove-this-review)

## My verdict

I would keep the two AI calls and the game’s authority over facts and consequences. I would change what the team has to prove before rolling out the redesign.

**A coach should be able to change someone’s mind without first changing how much that person likes or trusts him.** A player can walk out of your office furious and cancel a transfer visit. A booster can think you’re a hell of a guy and refuse to give you a dollar. A backup can believe every word you said and still decide to leave.

That is the management skill I hear Cain asking for. You learn who someone is, decide what might reach them, put your relationship at risk and live with how you read them. Sometimes you discover six weeks later that you read them wrong.

I think the handoff will improve what people understand, remember and say. **Its biggest unresolved question is how a change of mind reaches the decision that matters.** You could pass all three headline examples and still hear a beautifully personal refusal from a booster whose funding calculation never received your proposal.

If the team has time for one experiment, give the same skeptical booster two different, credible offers on identical copies of the same save. Hold his trust and the random draw fixed. Show exactly what changed in his reasoning, what he can now agree to, and what the game records. A well-founded refusal can pass in both saves if the game weighs the difference and the same underlying obstacle still wins. A different speech followed by the same calculation with the same inputs tells us where to look.

### What this review establishes

I traced the typed conversation, the original dialogue choices, selected world decisions and the tests linked below. The incidents are Cain’s reports. The dialogue and variations in this review are illustrative unless identified as existing text. I did not run Cain’s save or call either live model. I can show what a given interpretation does in code. I cannot say which interpretation the model returned in a past conversation without its trace.

The usual one-on-one has two calls. The first AI reads your words. The game checks what it can, weighs the exchange and decides what happens. The second AI speaks for the person across from you. If an argument disappears in the middle, a better voice can make the loss harder to notice.

Three qualifications matter after a second pass.

- **Live Talk already uses personality.** It reads relationships, personal history, temperament and more. The question is which of those facts can influence the *particular decision* being made.
- **The reader can return several acts.** Its [instructions](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/ear.rs#L115-L125) explicitly allow this. The problem survives a correct reading when two different meanings turn into the same game action, or a meaningful observation has nowhere to affect a choice.
- **Persuasion already works in parts of AFM.** [Recruiting arguments](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/weigh.rs#L58-L104) check evidence against the listener’s knowledge. [Negotiation points](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/negotiate/points.rs#L1-L18) can affect what a player costs. [A boss weighing a proposed target](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/asked.rs#L352-L365) considers its credibility. Those are useful precedents for the rest of the system.

## 1. The backup who asks whether there is any point staying

> **Player** — Coach, be honest with me. Have I got a shot next year?
>
> **Coach** — You’re not where we need you yet. Camp’s coming up. Prove yourself there and you’ll get a real shot.

The question underneath his words might be *Have you already made up your mind about me?* The coach has given him a current assessment, a chance to change that assessment, a time and a condition. He has specified no game snaps. The important expectation is that camp can actually change the decision.

### Two ways a promise can appear

1. **An explicit promise classification.** If the reader returns a promise of kind `role` for a rostered player, [`read_kind` maps it to `Snaps`](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/talks.rs#L3063-L3084). The [promise judge](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/promise.rs#L1114-L1123) can then evaluate his share of game snaps. That measures a different thing from whether he got a fair look.
2. **A claim can become a promise without a promise act.** On a scene with a player on your team, [`standing_promise`](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/claims/truth.rs#L282-L316) can promote the first qualifying standing claim when no promise was read. A `role` or `snaps_share` claim can yield `role`. [The turn applies this alongside explicit promises](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L1965-L1978). There are exceptions, including some demotions. The [older one-on-one tests](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/tests/live_one_on_one.rs#L332-L343) actually expect standing claims marked for later to be logged. This is a deliberate design assumption worth reopening.

There is a third, independent issue with conditions. [The condition parser](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/ear.rs#L1342-L1368) recognises words such as “earn”, “compete” and “practice”. If the condition text passed to it is literally “prove yourself in camp”, none of its checks match. “Earn it in practice” takes the practice route. [The resulting terms](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/talks.rs#L3114-L3129) can therefore differ even if the listener would understand the same condition. That loss of meaning occurs *after* the AI call. Adding “camp” to a list would leave the underlying ambiguity intact.

One timing detail deserves a replay. The game [builds “Heard as” and the voice card](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/talk.rs#L335-L350) before [applying the turn](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/talk.rs#L428-L429). Compare both against the final promise ledger, particularly on the inferred claim path. The screen also [marks claims separately](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/talk.rs#L642-L653). I would verify the visible result before calling it a display bug.

### What should survive the meeting

The existing [plan action](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L1149-L1164) is useful. The [open meeting remembers settled points](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/store.rs#L504-L512), and [later conversations can recall a previous exchange](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/between.rs#L938-L981). But [`wanting::met`](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/wanting.rs#L316-L360) looks for a qualifying promise or deal. Knowing where you stand and getting the role you want are different outcomes.

For Jalen Brooks, keep three questions separate.

| Question | Possible answer after this meeting |
| --- | --- |
| Does he know where he stands? | Yes. He’s behind and camp is his chance. |
| Is he satisfied? | No. He wanted to be in the rotation already. |
| What will he do? | Stay through camp, seek advice, or look elsewhere depending on his time and alternatives. |

I support remembering an honest answer. Tie it to the question actually answered. “You’re second string” settles *where am I?* It leaves *what do I need to improve?* open. A vague “keep working” should not silence him for a season. A change he notices can reopen the issue. One incidental snap needn’t bring him back to your door.

**The real test comes after camp.** Hold his game snaps at zero in both saves. In one he gets meaningful work, is evaluated and loses fairly. In the other you never give him the opportunity to compete. He can be disappointed in both. Only the second gives him a particular reason to say “You’d already picked your guy before camp started.”

AFM already [compares practice grades](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/promise.rs#L1203-L1215) and [accounts for perceived fairness on a conditional promise](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/promise.rs#L1416-L1424). Check what evidence exists of an actual opportunity. A comparison of overall ability when practice grades are missing cannot establish that he got a fair trial. Where the world cannot tell, leave room for disagreement. Never invent a broken snaps promise to express that disappointment.

## 2. The player you deliberately provoke

> **Coach** — If you want to run from a fight, go ahead. Find a school where they’ll treat you like a child.
>
> **Player** — Run? Put me across from him tomorrow. You’ll see who’s running.

That reply would be entertaining. What matters next is whether he shows up, who he wants to prove wrong, and whether he still wants to play for you afterward.

AFM already has almost that exact [prewritten challenge](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/talks.rs#L2586-L2591). The old [response calculation](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/talks.rs#L2639-L2673) lets competitiveness and stability influence its direction. The [fiery delivery](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/talks.rs#L2695-L2701) matters too. The tooltip describes a competitor staying to prove you wrong. The calculation shown here moves trust and mood. The tooltip alone is no proof that he stays.

Typed dialogue has more nuance than I initially gave it credit for.

- [How the coach says it](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/manner.rs#L637-L679) can fire someone up or register as tough love. [Competitiveness, coachability, stability, temper and pride](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/manner.rs#L479-L500) matter. So do familiarity, whether you have shown care, and whether you embarrass him in public.
- [How the words land](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/hits.rs#L61-L90) is scored separately. Competitiveness can soften a sting. An insult carries a larger base penalty for a big ego. [A justified challenge](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/leverage.rs#L966-L1011) may be reclassified as fair pressure. An insult stays an insult.
- [The voice gets the delivery reaction](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/cards.rs#L1114-L1119). [The general emotional calculation](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/feel.rs#L453-L468) excludes delivery and fair pressure as separate sources, and [the standard landing summary](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/hits.rs#L476-L495) combines trust and mood with special handling for pressure. [The end of the meeting](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/talks.rs#L4698-L4717) also summarises those two changes together.

These systems can produce a personal response. What I could not trace in this route was a distinct, durable reason like *I’m staying through camp to beat that guy* that can survive a loss of trust. AFM [can change a player’s intention to leave when he explicitly gives his word](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/asks.rs#L848-L866). Taking a dare privately is a different decision. He owes you no such word.

### The same insult can send two competitors in opposite directions

| What he brings into the room | What he might hear | What we should be able to observe |
| --- | --- | --- |
| Proud, competitive, has seen you reward improvement | “He thinks I can take this job.” | Wants a direct competition. May stay angry while preparing harder. |
| Equally proud and competitive, watched you move the goalposts twice | “He wants me to shut up and stay as insurance.” | Calls another staff and sets out to beat you in their colours. |
| Confident, one year left, supporting family | “He’s avoiding my question about playing time.” | Asks about his role somewhere else. He can love a fight and still leave. |
| Usually receptive to hard coaching, singled out in front of teammates | “He made me look weak in my own room.” | Pushes back publicly, then seeks a private conversation. |

I would protect the possibility that the coach misjudges the player. A model that detects reverse psychology and automatically awards motivation would make this another repeatable trick. The coach’s intended effect, the player’s interpretation and the player’s action can all differ.

Also let the player be wrong about himself. [The current voice instructions](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/voice.rs#L66-L71) tell him to own adverse facts first. A proud receiver might admit the two drops and still believe the quarterback killed his chances. He could even blame the quarterback unfairly. Let him contest responsibility while the game keeps the record straight. Where the voice needs permission to express a biased opinion, make that distinction explicit.

### Use the life he already has

[Personal history](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/home.rs#L646-L689) already draws on money at home, family circumstances, events and homesickness. [The personal talk code](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/home.rs#L1-L17) also distinguishes stored history from details generated to flesh out a life. [The player’s wants](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/wanting.rs#L105-L131) already use family preferences and ambition.

Take Cain’s example of a family struggling to afford travel. First verify the actual visit rules, who would pay, who makes the decision and what the coach has been told. A missed trip may look like disinterest to the staff. To the player, the problem may be that his grandmother can’t be there. If a feasible arrangement lets her participate, the important change is that the family can now decide together. No blanket “poor family likes money” bonus is warranted. I have not verified the travel implementation. This example is a proposed test.

Before adding personality traits, trace which existing facts affected the options, which affected the interpretation, which were private and which were only useful for conversation. A detail invented for colour should never silently become evidence of hardship.

## 3. The booster who barely knows you

> **Booster** — You’ve been here six days. Why would I put another million into this?
>
> **Coach** — You’ve paid for half the things around here. When people ask who brought our first five-star quarterback here, I want the answer to be you.
>
> **Booster** — Is the kid actually interested, or did you come in here with a picture and a ranking?

That last question is the opening. The booster still doubts you. He is now asking whether the opportunity is real. Your answer ought to matter.

### What the current funding path can hear

| Step | What I found |
| --- | --- |
| Read the request | [The reader maps `fund` to `Request::Fund`](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/ear.rs#L968-L973). [That request has no fields](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/terms.rs#L378-L387) for amount, prospect, purpose, recognition or conditions. A coach’s full words can still be present elsewhere. |
| Weigh the exchange | The [general conversation](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L403-L432) calculates what the coach puts up. [Office requests](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/office/mod.rs#L266-L273) try their own decision first. [The booster branch](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/office/asks.rs#L573-L582) calls `asked::fund` without the value of the offer. |
| Decide | [`fund`](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/asked.rs#L509-L536) checks eligibility, recent giving, trust, NIL and winning preferences, the team’s record and a draw keyed by day and booster. Low trust can supply a reason for refusal. There is no universal first-week veto in this function. |
| Reconsider | [An office line’s positive trust change is capped at 0.02](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/office/mod.rs#L192-L218). [Trust is applied after the turn is evaluated](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/mod.rs#L1879-L1903), so earlier lines can help a later ask. A new justification does not by itself give `Fund` a new identity. |
| Execute | [On confirmation](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/office/asks.rs#L735-L753), the collective’s base rises by [5%](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/office/asks.rs#L671-L673). A recent gift blocks a duplicate in the [300-day window](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/asked.rs#L56-L60). These findings apply specifically to this collective request. |

**Consider an eligible booster** with trust at 0.40, neither relevant preference and no recent gift. For him, the formula gives 15%. Holding everything else fixed, a prior line that adds the full 0.02 takes that to 17%. With an illustrative same-day draw of 0.60, both fail. Those percentages follow from the formula. I have no measured success rate. Changing a million-dollar ask to $100,000 with no other input change cannot alter this calculation at all.

There’s a further cost. [Refusals are remembered by request](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/store.rs#L482-L486). [A second refusal can wear down patience](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/feel.rs#L130-L141). “Fine, what about half, contingent on a visit?” can consequently look like pestering if both asks arrive as `Fund`. The coach has made a substantive concession. The decision has no way to recognise it.

The other half of the proposed exchange also needs scrutiny. [Booster commitment matching](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/commit.rs#L230-L246) maps a limited set of keys to beating a rival, winning now or staying clean. The catalogue has [a five-star signing](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/ground/campaign/goals.rs#L390) and [a top-ten quarterback](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/ground/campaign/goals.rs#L469-L481). Neither by itself means this particular five-star quarterback, and neither key is handled by that matcher. Trace what the reader does with the actual conditional pledge before assuming it can be enforced. **A refused funding request must not leave the coach owing an unconditional signing.**

### What a believable negotiation could change

The [donor record](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/capital/donors.rs#L64-L108) already contains capacity, affinities, preferences, ego, circles and relationships. [A booster can be linked to a donor](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/capital/donors.rs#L667-L694) by slot and term. [His conversation already considers prior dealings](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/booster.rs#L297-L314). Use those facts where the link exists. Keep private finances private. A donor’s capacity over an entire drive is no guarantee of cash available today.

Let the booster’s objection determine what could move him.

- If he doubts **access to the recruit**, a real visit or verifiable contact might earn a follow-up. Claiming a relationship you don’t have creates a risk when he checks.
- If he doubts **the price**, a smaller or staged commitment changes his exposure. More compliments don’t pay the bill.
- If he cares about **recognition**, credit may make the project personally attractive. A discreet donor could see exactly the same publicity as a liability.
- If he lacks **capacity** or the proposed arrangement violates the game’s [rules for that era](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/office/rules.rs#L72-L86), a great pitch cannot manufacture money or erase the consequences.

An interesting response could be “Get him on campus and I’ll talk to the other two guys.” That is progress only if a later conversation can pick up the condition and the game can honour what he agreed to do. Until conditional funding actually exists, let him request evidence or decline. Never have the voice invent a binding pledge.

For a real exchange, preserve both sides, the sequence and the risk. “Fund this and I guarantee he signs” is very different from “If he signs, will you contribute?” Distinguish a pledge from money received. Keep the recruit free to choose. If the coach guarantees an outcome he can’t control, that risk belongs to the coach.

## 4. Two other cases that should change the design

### Jamaul and the last FBS opportunity

Cain reports a final-year Division II receiver with money and the league high on his list. South Carolina is the only FBS school pursuing him. The conversation sounds detached. When the offer actually arrives, he takes it immediately.

The handoff’s claim that the talk never reads the portal needs narrowing. The [standing card](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/standing.rs#L600-L619) and [leverage calculation](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/leverage/recruit.rs#L316-L335) read the portal race. [His last season is recognised](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/leverage/recruit.rs#L542-L560). An [explicit commitment request](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/talk/recruit.rs#L698-L715) uses the [portal’s actual readiness rule](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/front_office/portal.rs#L349-L360), including a live offer and [a threshold that falls toward his decision day](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/front_office/portal.rs#L59-L79).

But the [offer and interest claim checks](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/claims/check/recruit.rs#L111-L129) exclude transfers. A school can be visible in one part of his situation while a claim about his other schools goes unverified in another. Also distinguish being pursued, having an offer and having a committable offer. The code itself distinguishes a school in the race from an offer on the table.

My test would pause **before** the offer. Could he have said “Coach, are you actually offering me, or are we still talking?” That single question can carry more desperation than a paragraph of emotion. After the offer, does his response reflect what just changed? Keep his financial concern alive. Until someone names terms or knows the budget, the suggestions panel should leave the financial comparison open.

I would reject any test that requires tears. Immediate acceptance demonstrates a choice once the offer exists. It cannot prove how expressive he was beforehand. A guarded player might go very quiet, call his mother first or check the terms twice because he can’t afford to get this wrong.

### The athletic director and the state

“I want us to be the top recruiting school in this state” could mean winning the head-to-head battles for local talent, signing the highest-ranked class among in-state schools, or building a reputation over several years. The [best class in the state](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/ground/campaign/goals.rs#L169-L181) and [the state’s highest-ranked recruit](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/ground/campaign/goals.rs#L260-L272) are different goals. [An unmeasurable commitment](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/commit.rs#L277-L284) can explicitly instruct the AD to press for a number.

The handoff correctly objects to forcing an ambition into a commitment. Yet its proposed reader still supplies class rank, first place and this cycle. **The coach never specified the time horizon.** I would keep the broad ambition and let a metric remain a possibility until supported by context.

Ask only when the distinction affects the meeting. “Do you mean keeping our best kids home, or beating State in the rankings?” is a legitimate football question. “Yes, that’s what I want” can confirm the meaning of an ambition. “Yes, put that in my year-one review” accepts accountability. Preserve the existing direct yes to a clearly proposed goal.

## 5. What I would change in the handoff

The handoff’s strongest ideas are a richer first read, using the same world data as the decision, remembering what was understood and measuring the work before activating it. I would keep those. Here is my position on [the 15 open questions](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/docs/design/talk-understanding.md#17-questions-for-cain-yes-or-no).

| Questions | Recommendation |
| --- | --- |
| 1, 13, 14 · Two calls, Haiku reader, shadow first | Support as a starting point for ordinary one-on-ones. Measure accuracy, latency and cost. Switching only the voice cannot repair a missing interpretation or decision input. Compare readers separately if the evidence points there. |
| 2 · Seven steps | Revise. An assessment can be certain. A promise can be conditional. A refusal can be firm. Keep the meaning, certainty, obligation and condition separately for each part of the sentence. There is no sensible “lower step” between an assessment and a refusal. |
| 3, 4 · Beliefs and measurable facts | Keep memories tied to their source. Require validated evidence or an existing game rule for a mechanical effect. A remembered slight may change how he receives a later apology without ever becoming a measurable promise. Repeated speculation must never accumulate into fact. |
| 5, 6 · Aims and the boss | Keep aims distinct. I would leave automatic rewards and penalties for missed ambitions off initially. A softly graded aspiration can become a promise with a smaller fine. Let evidence of follow-through matter when the subject comes up. |
| 7, 8 · Answers and standing | Support remembering answers. Use standing to influence what he risks asking, how far he pushes and how he takes a no. Leave space for entitlement, desperation and bad judgment. A backup can make an outrageous demand and have very little leverage. |
| 9, 10 · Situation and emotion | Reuse the world’s decision facts. Give each listener only what they could know. Separate importance, outward display and willingness to act. A moment can matter all year without the character sounding overwhelmed on every line. |
| 11 · Retracting a promise | Distinguish correction from reneging. Avoid scoring, spreading or acting on an ambiguous promise while it awaits clarification. A player should remember a genuine reversal. A free undo after gaining a benefit is exploitable. |
| 12 · Per-line limits | Keep protections against farming trust and mood. A verified fact that changes someone’s real options should reach the relevant decision even if the line barely moves trust. Count the same evidence once. |
| 15 · Build order | Start with U0 and shadow reading. Prove a complete player case and a complete funding case before expanding across roles. Add the booster case to the baseline immediately, even if its implementation comes later. |

### How I would divide the work on a single turn

1. **Before the line**, the game supplies the live issue, who knows what, realistic alternatives, recent material history and any terms still open. Keep exact potential, hidden finances and private third-party information off the cards.
2. **The reader** describes what the coach said, what was conditional, who owes what to whom, and what the listener may infer. Preserve the words that support consequential interpretations. Allow uncertainty and multiple simultaneous reactions. A guess about the coach’s motive stays a guess.
3. **The game** checks facts and authority, then asks what changed for this person. Did the coach answer a question, remove an obstacle, change the terms or make a claim the listener doubts? Run the relevant football decision with that evidence. Keep hard limits, uncertainty, costs and confirmation in the game.
4. **The voice** expresses the resulting position in character. It may show anger, bluff within the game’s rules, ask for evidence or conceal vulnerability. It cannot invent a transaction. [The existing voice already has a useful boundary here](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/voice.rs#L81-L85).
5. **After the meeting**, keep only consequential unresolved issues and what would reopen or settle them. At the next relevant event, check what the listener actually witnessed. Replace outdated conclusions without rewriting the history that led to them.

I would first try extending the existing [conversation memory](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/world/folk/persona/memory.rs#L195-L263). For the backup it might be “Coach says camp can change my place. I’m waiting to see if I get evaluated.” For the donor it might be “Open to discussing a smaller gift if the recruit visits.” Each needs a person, a subject, the source exchange, who heard it, a review point and a way to resolve it. A private belief, a public claim and a binding obligation need different treatment.

Most sentences can disappear with the meeting. In a room, each listener should form their own impression. A teammate can hear the same challenge as an opportunity, a warning or evidence of favouritism. Save the underlying event once and retain individual reactions where they matter.

### What the player should see

Use “Heard as” for consequential misunderstandings and commitments. Keep private motives uncertain. In the camp example, “Camp will count toward the decision. No playing time guaranteed.” gives the coach a chance to correct the record. “He’s 82% motivated and plans to stay” would give away the very judgment the game asks the coach to exercise.

The best feedback might arrive days later. The position coach mentions that the player asked to go against the starter. The booster’s office calls to ask when the family is visiting. A promised follow-up never comes. Each should come from something that actually happened in the save.

## 6. How I would try to disprove this review

Run paired cases from a frozen world with the same date, participants, relevant history and random draw. Change one thing at a time. First inject recorded readings to isolate the game. Then replay natural language to test the reader. Finally change the voice while holding the resolved turn fixed. This separates bad interpretation, lost information, a weak decision rule and a misleading reply.

| Pair | Change one thing | Evidence to inspect |
| --- | --- | --- |
| Opportunity and result | “Prove yourself and you’ll get a fair shot” / “Prove yourself and I guarantee 20 snaps a game” | Exact obligation, condition and date in the ledger. An unsupported quantity stays unresolved. It never silently becomes generic extra snaps. |
| Same intent, different words | “Prove yourself in camp” / “Earn it in camp” | Same conditional meaning. Inspect the reader’s returned words and the parsed terms separately. |
| Jalen, next meeting | Same situation / incumbent just left | A settled question stays settled until relevant evidence changes. Dissatisfaction can persist in both. |
| The dare | Same competitive player, history of fair evaluations / repeated favouritism | Record what he thinks the coach meant, his stated response, and his next actual decision. Different adjectives alone fail. |
| The trial | Same final depth chart, meaningful evaluation / no chance to compete | Distinguish losing fairly from feeling misled. No manufactured promise breach. |
| Booster | Same trust, vague appeal / credible evidence answering his stated objection | Identify the input that changed and the remaining barrier. A hard limit still holds. |
| Counteroffer | Repeat the same request / reduce the amount and add a real condition | Compare willingness and patience. Decline or cancel the deal and verify neither side is charged. Confirm twice and verify a single effect. |
| Jamaul | Only FBS interest / equivalent competitor, then actual offer in each | Check his knowledge, claims, suggestions, urgency and acceptance separately at each point. |
| AD | Confirm the meaning / explicitly accept the target for review | The goal list changes only in the second case. Keep a direct yes to the AD’s existing goal working. |
| Family | Travel obstacle unresolved / a feasible arrangement removes it | Check participation and the family’s actual decision. Hidden hardship stays private until shared. |

**For each replay, record** the original line, reader output, resolved actions, evidence accepted or rejected and why, relevant state before and after, “Heard as”, the spoken reply, what survives reload and the next football decision. Keep private diagnostics out of the player UI. Include a control where nothing should change.

Start with the existing [real-model replay harness](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/replay_tests.rs#L819-L862). Its [player script](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-game/src/live_talk/persona/replay_tests.rs#L132-L140) already contains an earn-your-shot line. The booster scripts there cover other situations. Add the concrete funding exchange. Check that the requested scene actually opened and the lines ran. A skipped replay is no evidence. Extend the [office tests](https://github.com/cnbville/AFM/blob/15a1f6f316aded14e84160a0d686f0de6a62cbad/crates/afm-engine/src/tests/persona_office.rs#L284-L305) beyond protecting against duplicate gifts.

Run the handoff’s two passes as a first check. Use varied paraphrases and repeat failures before estimating reliability. Report counts for false promises, missed real promises, lost conditions, repeated resolved questions, decisions unchanged despite new material evidence, invented deals and contradictions after reload. Count genuine refusals separately. A higher yes rate would tell us little about realism.

For a quick diagnostic, compare a generic praise line, a tailored appeal with no new facts, and one that removes the actual obstacle. If all three change only trust, the problem is in how the decision uses evidence. If the decision changes but the reply sounds identical, look at the voice card and filters.

Also try flattery loops, insults repeated every week, contradictory instructions, an aim repeated until it earns trust, a private conversation retold by someone absent, and a save reloaded with no API key. Existing promises, deals and the original dialogue controls must still work. Compare cost and response time against the same meetings. Report actual token use, cache hits and latency for each model setup before adopting the handoff’s cost estimates.

## 7. Questions for the building team

Please respond to each point with **agree, disagree or uncertain**, the strongest code path or replay that supports your answer, and what you would change, if anything.

1. Can a player lose trust in me and independently decide to stay to prove me wrong? Where does that reason survive the meeting, and which later decision reads it?
2. Can I make camp matter without promising playing time? What observable evidence would distinguish a fair opportunity from a sham?
3. With trust and the draw held constant, where can a better funding proposal change this booster’s decision? Does a concession count as a new offer?
4. Which of the reported failures would persist with a perfect reader? Which could be fixed with the existing data and a smaller change?
5. Which part of the proposed redesign would you remove because AFM already does it well? Which current test encodes behaviour we now need to reconsider?

If the team can show an existing route that carries these differences into the world, I would narrow the diagnosis and repair that connection first. If the information never reaches the decision, I would fix that before spending more time tuning dialogue.

**After a difficult meeting,** I want to wonder whether I read that person correctly. By the time camp ends, the portal opens or the donor calls back, the save should contain an answer.
