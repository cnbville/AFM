# Codex review for claw

**AFM recruiting pulls and player decisions · High school and transfer portal**  
18 December 2026 · Prepared for the audit team · Reviewed at [AFM d289dc2](https://github.com/cnbville/AFM/tree/d289dc29d06106087e1fc2c9a39a4a2b3f12ae24)

**My recommendation is to check how AFM records evidence and explains decisions before changing any recruiting weights.** The most consequential findings involve family pressure, the credibility of usage promises and the information that survives until decision day. The clearest staff-facing problem is that asking the same question can make a guess look certain.

This is a review for the team to evaluate. Each finding includes a way to challenge it. The team can accept, revise or close each item independently. No gameplay change is implied by inclusion here.

| Where to start | What the audit should establish |
|---|---|
| A1–A3 · Decisions and retention | Can the same offers and preferences produce different results because information was lost? |
| A4–A6 · Staff evidence and NIL | Can the file misrepresent what the player said or what the school offered? |
| A7–A8 · Advice and explanations | Can the staff attribute a result to the wrong cause? |
| B1–B6 · Design questions | Which differences represent intended uncertainty, a change of circumstances or an actual inconsistency? |
| C · Personal motivations | Which additions would make player decisions more believable? |

**Verification limits.** I traced the engine, staff screens, dialogue, design notes and relevant test code. I checked the numerical examples separately against the source formulas. These are constructed cases. I did not run the Rust suite, a save or a full-world simulation. Source links use repository-relative paths. For the original line numbers, open this file at the commit that added it or consult the reviewed revision above. Confidence below describes the code path. Frequency and balance still need measurement.

## How to read the two systems

AFM stores six personal priorities and a second set for the person who decides at home. The high school comparison uses the decision-maker’s priorities. A transfer weighs schools using his own. The seven topics in “What pulls him” organize evidence from conversations, reactions, staff observations and guesses. A staff estimate can be wrong. Pitches and promises can separately affect a school’s appeal. Seeing Home in both views does not establish double counting. [Family generation](./crates/afm-engine/src/world/background.rs#L218-L275) · [Recruit race](./crates/afm-engine/src/world/recruiting.rs#L12656-L12670) · [Portal comparison](./crates/afm-engine/src/world/recruiting.rs#L9902-L9928) · [Evidence](./crates/afm-engine/src/world/folk/pulls.rs#L217-L288) · [Ranges](./crates/afm-game/src/lane_frontoffice/pulls.rs#L425-L447) · [Case and promises](./crates/afm-engine/src/world/folk/case.rs#L165-L197)

| What pulls him | What the offer comparison describes | What the distinction means |
|---|---|---|
| Playing time | Playing time or the job he’d have | A starting spot, targets and a route to playing next year are different goals. |
| Money | NIL money | Annual cash, guaranteed years and the personal value of security differ. |
| The school | Academics | The player may care about a specific degree, academic help or campus life. |
| Close to home | Distance | Family access, a state preference and childhood fandom may point to different schools. |
| The people | Ties, feel and staff work | A connection can help, hurt or mean little to this player. |
| The league | Coaching and development | This group covers the path to the pros. Conference belongs under Winning. |
| Winning and the name | Winning, visibility and program standing | A player can value championships differently from recognition. |

See the [pitch categories](./crates/afm-engine/src/world/folk/claims/kinds.rs#L277-L343) and the [mapping](./crates/afm-game/src/lane_frontoffice/pulls.rs#L20-L23) used by the comparison. A player can put development first and still choose a clearer starting job if both finalists develop players equally well.

**Protect these outcomes.** A parent, grandparent, handler or trusted coach can legitimately sway a decision. A player may hide his priorities, change his mind after transferring or take an exceptional NIL offer despite ranking money low. A staff can misunderstand him. The special reward for clearly outbidding everyone else is deliberate. The repo separately identifies the high school coach’s direct influence as an open design question. [Who decides](./docs/reference/how-it-works/recruiting.md#L249) · [Coach influence and geography](./GAPS.md#L419-L421) · [Money rules](./docs/reference/how-it-works/recruiting.md#L231-L232)

## A. Findings to reproduce

### A1. Family pressure can be recorded when the player agrees

**High confidence · High school signing and later retention**

The signing code asks where the player would have gone himself. It assigns every school \$100,000 and the same board standing of 0.5. That comparison leaves out the actual money advantage, position room and staff relationship. A rival ahead by more than 0.06 can mark him as `steered`. The flag later multiplies his existing inclination to leave by 2.5. That multiplier is applied to his lean, so it does not guarantee a transfer. [Steering check](./crates/afm-engine/src/world/recruiting.rs#L7760-L7771) · [Flag](./crates/afm-engine/src/world/recruiting.rs#L8020-L8033) · [Fall camp](./crates/afm-engine/src/world/college.rs#L4562-L4574) · [Multiplier](./crates/afm-engine/src/world/recruiting.rs#L9019-L9026)

Imagine a father and son both prefer A because it pays more and has an open job. B has the bigger name. Take away A’s real advantages and B can win the rerun. The reverse error can hide a genuine disagreement.

**Check.** At signing, keep the same viable offers, money, roster, relationships and timing. Change only whose preferences apply. Identical preferences should produce no family-pressure flag. Then vary the parent’s priorities enough to change the choice and verify that the flag still works. Preserve the family’s power to decide.

### A2. A portal usage promise loses its credibility discount

**High confidence · Portal ranking**

When a staff promises a specific amount of work, the conversation discounts belief and appeal by how likely the school is to deliver. The portal ranking later treats usage code 2 as generic role code 1. The specific obligation still follows the player if he signs. The high school path retains the discounted pull. [Promise made](./crates/afm-engine/src/world/front_office/portal.rs#L272-L293) · [Offer passed on](./crates/afm-engine/src/world/front_office/college.rs#L541-L554) · [Ranking](./crates/afm-engine/src/world/recruiting.rs#L9920-L9928) · [Generic role calculation](./crates/afm-engine/src/world/folk/dialogue.rs#L268-L327) · [Obligation](./crates/afm-engine/src/world/front_office/college.rs#L1549-L1560) · [High school](./crates/afm-engine/src/world/folk/pledge.rs#L183-L202)

For a projected backup with average playing-time interest, base belief of 0.8 and usage likelihood of 0.3, the conversation gives **0.00504** appeal. Ranking gives **0.0168** at the same base belief.

**Check.** Compare two promises with different levels of support in the team’s history. Hold the player, role and underlying trust fixed. Trace what he hears, what the ranking credits and what the staff must deliver after signing.

### A3. The reason for a coaching-change transfer can disappear during the final calculation

**High confidence in the lookup · Outcome depends on the simulated pitch**

The preview can see the portal entry. Decision day clears that entry before rebuilding the list of schools. The reason still reaches the destination rules, but simulated staff calls read the player’s record again. The People value for a coaching-change entrant can drop from 0.8 to 0.5. A call may select a different point or give the same one a different value. [Preview](./crates/afm-engine/src/world/recruiting.rs#L10377-L10419) · [Record cleared](./crates/afm-engine/src/world/recruiting.rs#L10575-L10582) · [Rebuild](./crates/afm-engine/src/world/recruiting.rs#L10606-L10620) · [Staff call](./crates/afm-engine/src/world/folk/dialogue.rs#L216-L230) · [Care lookup](./crates/afm-engine/src/world/folk/case.rs#L344-L356) · [People weights](./crates/afm-engine/src/world/folk/claims/program.rs#L128-L162)

**Check.** Compare the preview with the final calculation using identical offers, coaches, date and random draws. Record the People value and which points the simulated staff selects. Isolate the effect of clearing the entry from any real change in the market.

### A4. Repeating a question can manufacture a firm priority

**High confidence · Portal staff file**

A transfer may want to move from FCS to FBS. In the preset conversation, the coach asks why he left. The answer “move up” is mapped to The league, labelled development in the file, and stored as `BroughtUp`. The file says he asked about development first. A new call permits the same question again. The evidence accumulates even though the underlying event is unchanged. [Movement between levels](./crates/afm-engine/src/world/recruiting.rs#L9399-L9416) · [Fresh call](./crates/afm-engine/src/world/front_office/portal.rs#L400-L411) · [Question menu](./crates/afm-engine/src/world/folk/pitch.rs#L911-L925) · [Question handling](./crates/afm-engine/src/world/folk/pitch.rs#L2031-L2044) · [Question](./crates/afm-engine/src/world/folk/pitch.rs#L1665-L1697) · [File wording](./crates/afm-engine/src/world/folk/pulls.rs#L407-L423) · [Group vocabulary](./crates/afm-engine/src/world/folk/pulls.rs#L381-L393)

With only those entries in that group, no recruiter guess and no conflicting observations, the formulas give the following ranges.

| Separate calls on which the coach asks | Evidence score | Staff range out of 5 | Firm |
|---|---:|---:|---|
| 0 | 0 | 1–5 | No |
| 1 | 1 | 3–5 | No |
| 2 | 2 | 4–5 | No |
| 3 | 3 | 5–5 | Yes |

A direct statement that Home comes first scores 2. Repeating the coach’s question three times can outrank it. This changes the staff’s assessment. The three entries do not directly award a school three appeal points. [Evidence weights](./crates/afm-engine/src/world/folk/pulls.rs#L34-L48) · [Writing evidence](./crates/afm-engine/src/world/folk/pulls.rs#L192-L210) · [Evidence](./crates/afm-engine/src/world/folk/pulls.rs#L217-L288) · [Ranges](./crates/afm-game/src/lane_frontoffice/pulls.rs#L425-L447) · [Firm label](./crates/afm-game/src/lane_frontoffice/pulls.rs#L394-L404)

A related case occurs when a former high school teammate leaves. The extra chance to enter the portal can give the player a playing-time departure label. That label alone does not establish what he wants next. [Entry reasons](./crates/afm-engine/src/world/recruiting.rs#L9419-L9476) · [Teammate route](./crates/afm-engine/src/world/recruiting.rs#L9480-L9507)

**Check.** Repeat the question across three calls, then ask what the player wants at his next school. Inspect the event that triggered the departure, who asked, what he answered and what he volunteered. The file should preserve those distinctions.

### A5. The staff file can lose the stated order or overstate confidence

**High confidence · High school and portal**

| Case | What to reproduce | Why it matters |
|---|---|---|
| A stated first choice loses a tie | Home first scores 2. Playing time second plus an earlier question also scores 2. With no recruiter guess, the first sort favors Home. The final sort drops that preference and puts Playing time first by category order. | The order changes without new evidence. [First sort](./crates/afm-engine/src/world/folk/pulls.rs#L278-L288) · [Second sort](./crates/afm-engine/src/world/folk/pulls.rs#L364-L375) · [Category order](./crates/afm-engine/src/world/folk/claims/kinds.rs#L64-L75) |
| Neutral responses look firm | Three polite responses have zero total weight. They can qualify as firm while the text says “Hard to say.” A recruiter guess can also count toward the row threshold. | Quantity alone can narrow the range. [Evidence scores](./crates/afm-engine/src/world/folk/pulls.rs#L83-L99) · [Counting](./crates/afm-engine/src/world/folk/pulls.rs#L235-L276) · [Firm label](./crates/afm-game/src/lane_frontoffice/pulls.rs#L394-L404) · [Pull label](./crates/afm-game/src/lane_frontoffice/pulls.rs#L105-L123) |
| One voice disappears | Ask the player directly when a family member decides. The main view filters to the decision-maker’s rows. | The staff can lose sight of what the player himself said. [Speaker](./crates/afm-engine/src/world/folk/pitch.rs#L246-L257) · [Recording](./crates/afm-engine/src/world/folk/pitch.rs#L511-L517) · [Display](./crates/afm-game/src/lane_frontoffice/pulls.rs#L352-L376) |

**Check.** Preserve speaker, source and the distinction between an observation and a guess. Compare the raw notes with the final ordering. Consider displaying both voices when the family decides, with the deciding voice clearly marked.

### A6. A guarantee can appear as additional annual cash

**High confidence · High school NIL**

Suppose a player values each additional guaranteed year at 10% of annual cash. His school offers \$100,000 per year for three years. The comparison value is \$120,000. The agreement still pays \$100,000 per year. The race page can print the adjusted value as “\$120,000 a year.” The immediate money response also compares offers without applying that term adjustment. [Annual offer and guarantee](./crates/afm-engine/src/world/front_office/college.rs#L2174-L2202) · [Guarantee calculation](./crates/afm-engine/src/world/nil_bid.rs#L539-L567) · [Comparison amount](./crates/afm-engine/src/world/front_office/college.rs#L4496-L4504) · [Offer lookup](./crates/afm-engine/src/world/recruiting.rs#L12623-L12625) · [Annual label](./crates/afm-game/src/lane_find/race.rs#L325-L342) · [Immediate response](./crates/afm-engine/src/world/front_office/college.rs#L3595-L3616) · [Ranking in the response](./crates/afm-engine/src/world/front_office/college.rs#L3654-L3682)

**Check.** Hold the annual amount fixed and change only the guarantee. Add a rival paying \$110,000 for one year. Confirm the player can prefer the security of the first contract while the conversation, comparison and signed deal all report the same annual amounts. Distinguish cash, term and perceived value.

### A7. The coordinator can recommend more calls for an advantage created by childhood fandom

**High confidence · Portal comparison and advice**

The seventh contribution is the total appeal left after subtracting the first six. It can include state preference, fandom, scheme fit, aid, pro day, promises and personal feel. The row’s winner marker uses staff work. The coordinator can interpret the entire remainder as staff work. [Scoring](./crates/afm-engine/src/world/recruiting.rs#L3701-L3739) · [Breakdown](./crates/afm-engine/src/world/recruiting.rs#L12830-L12856) · [Dot and advice](./crates/afm-game/src/lane_frontoffice/stand.rs#L238-L317)

Consider a transfer whose home weight is 0.06, with no family crisis. His childhood team is in state, 120 miles away. The other school is across the border, 60 miles away. Give the schools identical staff contact and hold everything else equal.

| Advantage for his childhood team | Appeal difference | Current category |
|---|---:|---|
| Distance | −0.006 | Close to home |
| Staying in state | +0.150 | Ties and the staffs’ work |
| Childhood team | +0.180 | Ties and the staffs’ work |
| **Combined** | **+0.324** | The closer rival wins the distance row |

The transfer may reasonably prefer his childhood team. The misleading part is advice that the other staff worked harder. Separately, an exact tie in a comparison row goes to the first column, normally the user’s school. Two schools offering zero NIL can still produce a winner marker. [Home amounts](./crates/afm-engine/src/world/mod.rs#L2384-L2402) · [Distance and fandom](./crates/afm-engine/src/world/recruiting.rs#L3463-L3498) · [Dot and advice](./crates/afm-game/src/lane_frontoffice/stand.rs#L238-L317) · [Portal columns](./crates/afm-game/src/lane_frontoffice/stand.rs#L336-L362) · [Win marker](./app/ui/screens/fo-college.js#L641)

**Check.** Change only fandom and then only contact activity. Staff effort should change in the second case. Try equal scores and inspect the winner marker. The [existing portal test](./crates/afm-engine/src/tests/portal_recruiting.rs#L276-L297) checks that the seven parts add up. A catch-all seventh part can pass that check while giving the wrong explanation.

### A8. A loss message can put an unverified reason in the player’s mouth

**High confidence · Portal loss messages**

The staff saves a comparison with the user’s school and up to three rivals. On decision day a first choice can fall through. If the eventual winner appears in the saved comparison, the loss message takes its largest advantage there. After contact, the message can present a stock line as the player’s own words, even when every saved difference is zero or negative. A projected backup can say he will play immediately. If the winner is absent from the saved list, the game already acknowledges uncertainty. [Saved comparison](./crates/afm-engine/src/world/front_office/portal.rs#L302-L316) · [Actual selection](./crates/afm-engine/src/world/recruiting.rs#L10633-L10652) · [Inbox](./crates/afm-game/src/lane_core/mail/portal.rs#L316-L334) · [Generated explanation](./crates/afm-game/src/lane_frontoffice/stand.rs#L398-L470)

High school reports have similar limits. A win can use public grades against a generic midpoint. A loss can use today’s comparison. Even the optional signing log excludes some of the factors used at signing. [Win and loss messages](./crates/afm-game/src/lane_help.rs#L1063-L1129) · [Loss factors](./crates/afm-game/src/lane_help.rs#L1171-L1198) · [Log limits](./crates/afm-engine/src/world/wlog/why.rs#L33-L39)

**Check.** Remove a first choice at the deadline. Compare the actual selection with the last saved ranking and the inbox. Preserve a lost option as an explanation when known. Distinguish the staff’s inference from the player’s words.

## B. Design questions for the audit team

These behaviors are visible in the source. Their intended meaning and impact need judgment before anyone changes them.

### B1. Can an individual player value the people above everything else?

For an ordinary player listening directly, People has an interest value of 0.5. A coaching-change transfer gets 0.8 while his entry is available. The six other interests are normalized around one, so at least one reaches one. People cannot come first on this particular measure. Family listeners have different values. Real coach relationships, staff development and typed conversations also have other paths into the game. [People weights](./crates/afm-engine/src/world/folk/claims/program.rs#L128-L162) · [Proof](./crates/afm-engine/src/world/folk/claims/sheet.rs#L20-L23) · [Scoring](./crates/afm-engine/src/world/folk/case.rs#L76-L103) · [Reaction](./crates/afm-engine/src/world/folk/pitch.rs#L460-L488) · [Pitch application](./crates/afm-engine/src/world/folk/pitch.rs#L1406-L1448) · [Development](./crates/afm-engine/src/world/dev_gap.rs#L164-L180)

I recalculated the first People point in a full sit-down with elite proof at every integer pair of Recruiting and Relationships ratings from 1 to 20. All 400 combinations produced a small negative contribution for the ordinary direct listener.

| Recruiting / Relationships | Appeal from this point |
|---|---:|
| 5 / 5 | −0.00036 |
| 10 / 10 | −0.00072 |
| 15 / 15 | −0.00114 |
| 20 / 20 | −0.00156 |

A stronger recruiter amplifies the result in either direction. A poor topic choice could reasonably hurt. **For the audit team** · Should a player who needs a trusted mentor be able to value credible evidence here more than another player does? Test the size and frequency of the effect before tuning it.

### B2. How much should the player know about his future role?

**High school.** The current race uses a school-wide playing-time grade with common board standing of 0.6. It can trigger an immediate commitment. Signing adds the actual board position, position room and staff relationships. Early uncertainty is reasonable. A reversal should be explainable if the same facts were available throughout. [Early race](./crates/afm-engine/src/world/recruiting.rs#L12634-L12642) · [Early yes](./crates/afm-engine/src/world/front_office/college.rs#L4387-L4403) · [Recruit score](./crates/afm-engine/src/world/recruiting.rs#L12755-L12778) · [Signing](./crates/afm-engine/src/world/recruiting.rs#L7084-L7102) · [and room](./crates/afm-engine/src/world/recruiting.rs#L7140-L7169)

**Portal.** The projected role compares performance visible to the market. The room contribution compares the entrant with internal overall ratings of incumbents and uses different tie and season rules. Supporting teammates also affect that contribution. A receiver can benefit from a better quarterback without moving up the depth chart. [Portal depth](./crates/afm-engine/src/world/recruiting.rs#L9704-L9737) · [Public evidence](./crates/afm-engine/src/world/nil_bid.rs#L1077-L1086) · [Role](./crates/afm-engine/src/world/recruiting.rs#L10233-L10240) · [Internal ratings](./crates/afm-engine/src/world/recruiting.rs#L3852-L3869) · [and fit](./crates/afm-engine/src/world/recruiting.rs#L3914-L3926)

**Check.** Hold public performance constant and change only an unproven incumbent’s hidden rating. Inspect the projected role, the player’s own assessment and the job row. Decide what he should reasonably know at that point.

### B3. What makes a lone offer worth accepting today?

The immediate commitment check assigns a fixed lead when the school is alone. High school uses 0.06 and the portal uses 0.08. This is a documented way to represent willingness to wait. [High school threshold](./crates/afm-engine/src/world/front_office/college.rs#L4282-L4313) · [Portal threshold](./crates/afm-engine/src/world/front_office/portal.rs#L30-L40) · [Lead and meter](./crates/afm-engine/src/world/front_office/portal.rs#L94-L116) · [Commitment rules](./docs/reference/how-it-works/recruiting.md#L449-L452) · [Portal decision](./crates/afm-engine/src/world/front_office/portal.rs#L302-L326)

With an illustrative high school threshold of 0.10, the meter reads 80%. Improving the offer leaves that meter unchanged while it remains the only option on the same day. Adding an inferior rival 0.20 behind can clear the threshold, assuming other commitment requirements are met. This check covers immediate acceptance. Eventual placement has its own rules.

**For the audit team** · Should the quality of the only offer affect the value of waiting? Test a dream offer and a marginal one on the same date with the same player.

### B4. What should the staff infer from a brother attending the school?

The engine already handles this personal distinction well. A player who wants to follow his brother gets +0.15 toward the school. A player who wants his own identity gets −0.05. The public ties score adds 0.15 in either case. The fact sheet deliberately hides how the player feels. [Public ties](./crates/afm-game/src/lane_find/race.rs#L483-L515) · [Brother’s preference](./crates/afm-engine/src/world/recruiting.rs#L3729-L3731) · [Hidden evidence](./crates/afm-engine/src/world/folk/claims/program.rs#L617-L629)

**For the audit team** · The staff may know about his brother without knowing how he feels about following him. Can the staff discover his feelings through a conversation, and can it revise its initial assumption?

### B5. When should typed and preset answers differ?

Preset answers can reflect guardedness or a desire to hide interest in money. Typed priorities can blend family and personal views, add urgency to a transfer’s role, account for leverage and split winning from the name before ranking. Some differences are believable. Others can come from the way topics are grouped. [Preset answer](./crates/afm-engine/src/world/folk/pitch.rs#L1586-L1639) · [Typed priorities](./crates/afm-engine/src/world/folk/persona/wanting.rs#L23-L57) · [and adjustments](./crates/afm-engine/src/world/folk/persona/wanting.rs#L79-L159) · [What gets filed](./crates/afm-engine/src/world/folk/persona/talk/recruit.rs#L909-L923) · [Known disclosure gap](./GAPS.md#L532-L532)

**Check.** Compare an honest speaker in identical circumstances across both modes, then repeat with a guarded player and a different family member. Preserve intentional differences and identify any caused solely by the conversation interface.

### B6. Where is home, and how long does a crisis matter?

A boarding school can become the origin for the distance calculation even while the family remains elsewhere. Some messages use state centers and assign 60 miles to any in-state pair. A death or job loss can increase home and money urgency while it remains the latest story entry. An unrelated later entry can remove that extra urgency. [School move](./crates/afm-engine/src/world/hs_transfer.rs#L636-L649) · [Enrollment](./crates/afm-engine/src/world/hs_transfer.rs#L205-L212) · [Board](./crates/afm-game/src/lane_frontoffice/college.rs#L642-L665) · [Loss message](./crates/afm-game/src/lane_help.rs#L1122-L1146) · [State distances](./crates/afm-engine/src/world/geo.rs#L65-L79) · [Life events](./crates/afm-engine/src/world/background.rs#L412-L449) · [Offer weighting](./crates/afm-engine/src/world/recruiting.rs#L3654-L3671) · [Home and money adjustments](./crates/afm-engine/src/world/recruiting.rs#L12865-L12885)

**Check.** Move a player to a boarding school without moving the family. Compare the distance he weighs with the distance shown. Then advance the date with and without a later unrelated event. Decide separately how long immediate urgency and lasting financial hardship should persist.

The existing [recruit weights plan](./docs/design/recruit-weights.md#L19-L39) already addresses parts of home weighting and coach evidence. Check progress there before opening duplicate work.

## C. Personal motivations worth exploring

A broad pull becomes useful when the staff understands what would satisfy it. Four receivers can rank playing time first and prefer different offers.

| Player | Personal motivation | What might satisfy him |
|---|---|---|
| Five-star freshman | Wants immediate recognition | Starting as a freshman |
| Junior transfer | Needs NFL film | High receiving volume |
| Former starter | Wants to regain confidence | A clearly defined offensive role |
| Developmental prospect | Wants a realistic opportunity | A credible route to starting in year two |

The brother example in B4 is a useful precedent. The same fact can mean different things to different people. AFM already has roles, scheme fit, personal history and usage promises. The opportunity is to follow the specific motivation through each stage of recruiting. [What the six weights store](./crates/afm-engine/src/world/background.rs#L57-L101) · [What the school offers](./crates/afm-engine/src/world/recruiting.rs#L3688-L3740) · [Usage terms](./crates/afm-engine/src/world/folk/usage.rs#L1501-L1530)

For example, consider this fictional player explanation.

> I wanted to stay close to home because my mother needed me around. Their offer would let her move closer, and I could start there right away.

The player still cares about family. The financial offer changes what staying close would require. The starting job helps decide between acceptable options.

For each case, the audit team could ask six questions.

1. **What does he value?** Identify his broad priorities.
2. **Why does he value it?** Capture the personal circumstance when it is known.
3. **Who has influence?** Distinguish the player’s wishes, trusted advice and the person with the final say.
4. **What does the staff know?** Keep direct statements, observations, guesses and unknowns distinguishable.
5. **What separated the offers?** Preserve the options actually available, decisive advantages, accepted sacrifices and any late changes.
6. **Did the choice work out?** Compare the experience with his expectations. Reserve a broken-promise consequence for a commitment actually made.

## Suggested audit sequence

1. Reproduce A1–A3 with the same player and offers on both paths. Record which decisions or retention outcomes change.
2. Reproduce A4–A8 against the staff file, comparison and inbox. Check what the staff could know when each message was written.
3. For each B item, record whether the behavior is intentional, needs clearer communication or warrants a gameplay change. Keep personalization proposals in C separate from defect fixes.
4. Before changing weights, compare multiple seasons on matched seeds. Report high school and portal separately. Measure early commitments with one offer, projected versus actual roles, home-state shares and distances, the concentration of top recruits, and first-year departures after family involvement. Report how often each discrepancy occurs and how often it changes an outcome.

**The first question for the team is whether AFM can explain a decision from the offers the player actually had, while preserving what the staff genuinely did and did not know.** That gives the team a basis for deciding which mechanics to keep and which to revisit.
