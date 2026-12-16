# Coach development visualization — decision log

**Approved by Cain on 16 December 2026 · Design only · Progression rules open**

This is the visual reference for **Your career → Coach development** across all ten coaching attributes. The [coach system decision log](coach-system-decisions.md) records the football decisions separately. Use that log for what an ability does and this one for how the player sees and understands it. Keep the two records independently maintainable.

The approved version is the refined interactive profile with **How to improve**, a preview of the next action and **What you learned**. The images below preserve that design with neutral labels. The letters, chart shapes, marker positions and instructional text stand in for game content.

![Desktop planning view with the coach’s ten-axis profile on the left and the selected ability, next action and projected effect on the right](coach-system-visualization/plan.jpg)

## 1. Make getting better the main experience

The player should be able to answer three questions without leaving the screen.

- **Where am I stronger?** See how the individual abilities that define this coach have developed since the start of the career and the current season.
- **What do I do next?** Find a specific piece of coaching work and understand why it could improve the selected ability.
- **What difference would that make?** See what the coach could do better in a comparable football situation, then check what actually changed.

A season without awards still needs to show development. A list of accomplishments tells the player what happened. A branching unlock map tells them what they have collected. Neither answers those three questions. Keep recognition, reputation and career history separate from the measure of personal ability.

## 2. Show the whole coach and one ability together

On desktop, give the larger left panel to the coach. Keep the portrait, name, role, background and career context above a **ten-axis radar chart**. Give each attribute its own labelled axis in a stable position. The shape should make different strengths and different career paths easy to recognise. Avoid collapsing the profile into an overall score.

| Reference | Visual treatment | What it tells the player |
| --- | --- | --- |
| **Day one** | Fine, subdued solid outline | The abilities the coach brought into the career. Preserve this reference across seasons. |
| **Season start** | Light dashed outline | Where the current season began. This moves forward with the season. |
| **Today** | Warm gold edge, translucent fill and visible points | The current balance of abilities. Emphasise the selected axis, point and label. |

Select a label or point to update the right panel in place. Previous and next controls in the panel move the same selection on the chart. The coach stays in view throughout.

**Day one**, **Season start** and **Today** switch the comparison view. **Watch growth** animates the profile between those references and returns to today. Reviewing a past state never spends time or changes the save. Make the return to today clear before the player takes an action.

## 3. Make the next action obvious

The right panel has the same reading order for every attribute.

1. **Ability and mastery.** Lead with the selected name and a short description of the coach’s current proficiency. A horizontal strip distinguishes the starting ability, the season marker and the current position. Use a separate, lighter marking for a projection. Show small changes even while the description stays the same. The divisions on the strip carry no implied unlocks, stars or fixed rating levels.
2. **How to improve.** Describe the actual coaching work in plain language and explain what the coach practises by doing it. If the work takes a selectable amount of time, put that choice here.
3. **Practical effect.** Give the player one relevant situation and one legible comparison. Label the current effect **Now** and the forecast **After the work**. Show the difference in the units that make sense for that ability. Explain why it matters for the next football decision. State what stays constant so the player can attribute the difference to the coach.
4. **Primary action.** Use one prominent gold button. Its verb should name the work. The player should know what they are about to do before pressing it.

The default comparison is **today versus the proposed work**. A career-long comparison alone hid the value of the next decision in the earlier design. Opening the effect card gives the deeper day-one comparison without crowding the planning view.

## 4. Close the loop in the same panel

| State | What the player sees |
| --- | --- |
| **Planning** | The work, its commitment and the likely effect. Changing the plan updates the forecast while the current profile stays put. |
| **Completion** | **What you learned** replaces the instructions. **Before → Now** compares the state immediately before this work with the resulting state. The visible change agrees with the chart and mastery strip. |
| **Next decision** | Explain what the change means in play. Keep the result readable after the animation ends. **Plan next session** returns to planning from the new starting point. The player can also choose another attribute. |

A forecast is an estimate. Show the actual result even when it differs from the preview. If there is no measurable change, say so plainly. A more capable coach can still make a poor decision or encounter an unfavourable situation.

## 5. Preserve the AFM presentation

Follow [AFM’s Showtime design language](../../ui/showtime/README.md). Use Archivo, a near-black room, restrained team-colour lighting, a photographic focal point, soft panel edges and quiet dividers. Reserve warm gold for the active selection, current development and primary action. Keep the supporting text readable over the imagery.

On narrow screens, show the selected ability and action first. **Choose another attribute** takes the player to the full chart below. Selecting an attribute brings its details back into view. Preserve access to comparison controls on both layouts.

Use restrained motion to draw attention to the affected point, the strip and the changed outcome. Keep labels and line styles distinct so the comparison also works without colour or animation.

<details>
<summary><strong>Mobile reference — completed work and the next decision</strong></summary>

<img src="coach-system-visualization/result.jpg" width="340" alt="Completed work on a narrow screen. What you learned and Before versus Now appear above Plan next session and the full attribute chart.">

</details>

## 6. Keep these decisions open

The prototype let the player choose an activity and duration, then simulated the work. **That was a way to demonstrate the screen. It does not settle how a coach improves.**

- What earns development, including the roles of everyday work, deliberate practice, decision quality, feedback and delegation.
- How starting strengths, acquired proficiency and other influences interact. No existing benefit is resized or redistributed by this design.
- The underlying scale, pace, limits, time costs, available durations and how uncertain a forecast can be.
- The final attribute names, proficiency wording, activities, measures and effects. Each attribute can use a different measure within the shared layout.

## Handoff check

For each attribute, the build team should be able to identify the work, explain the ability it exercises, choose a fair comparison and show the result in football terms. If an effect is still undefined, flag that gap in the relevant gameplay decision log. A moving bar alone cannot fill it.

Review the screen with a player who has never seen the design discussion. Can they point to the next action, explain what it could improve and tell what changed afterward, even if they earned no award and their proficiency description stayed the same?
