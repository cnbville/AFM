# The coach's day: a building, not a clock

Design, 2026-12-05/06, thread "Make the coach's day feel like mentoring". Cain, 2026-12-05: "i'm not feeling the immersion, the immersion that would trigger me to have a informal talk with the player to see how he's doing long term. Right now i only feel prompted to do that whenever i want something out of the player or situation, in real life a coach is as much of a parent/mentor and the current day progression doesn't make it immersive enough." He agreed to the problem ("agree", 2026-12-05) and to all eight items ("agreed", 2026-12-06). Every size below is Claude's, proposed, not confirmed until measured. Lane CD1 (the building: places by seat and hour, moments from what's true, who notices) built 2026-12-09 (`world/folk/building.rs`; how it works in `docs/reference/how-it-works/people.md`, "Your day as a building"); Lane CD2 (the check-in: the short talk at no talk hour, half a week of contact, the class word, drop-bys, walked past) built 2026-12-09 (`world/folk/check_in.rs`; the same page, "The check-in"); Lane CD3 (the screens: the stop card's place, who is around and each moment with its check-in, the date opening a closed card again, Next for you's rule) built 2026-12-09 (`app/ui/screens/daystop.js`, `dsHere`; `world/for_you.rs`, `here`; the same page, "The stop card and Next for you").

Kept as it is: the six stops (`day-sections.md`, Cain's rule) and Next for you. The personal HUD and your own life are separate designs (`coach-life.md`; Cain, 2026-12-05: "no seperate from that").

## What it does in the game

A Tuesday in October at a college seat, home game Saturday. You press Continue six times, as now, but each stop puts you somewhere with people around you.

- **5 AM, the weight room.** The strength coach mentions Malik, your redshirt freshman safety, missed the 6 AM lift, his first miss all year.
- **8 AM, the hallway after the staff meeting.** The academic advisor: Malik also skipped Monday's biology and his tutor.
- **1 PM, the training table.** Malik eats alone, phone out. You sit down. A few lines in he says he isn't sleeping and misses his grandma, who raised him. You tell him about your own first year away. He says he'll be at the lift tomorrow.
- **After practice.** Your backup quarterback stays to throw. His dad is driving up for his first start.
- **7 PM, your office, door open.** Darius, a senior close to you, knocks. He wants nothing; his mom is flying in Saturday.

Walk past Malik and maybe his position coach catches it, maybe nobody does, and three weeks later he is on the Monday memo leaning to the portal. Over years a kid you showed up for stays through a bad spot on the chart, buys in, follows you and comes back. Those payoffs are the built bond's (`docs/reference/how-it-works/people.md`, "Coach and player bonds"); this layer is how you earn them and see them.

## The problem (agreed 2026-12-05)

1. The day is a clock, not a building: a stop names the schedule ("4:00 practice, then the staff meeting") with nobody in it; Next for you skips every stop with nothing "yours", and a quiet stop says "Nothing needs you".
2. Players come to you only with a problem (`persona/people`, `coming::comes`: a lost job, a trade, pay, the portal, a death or sick parent, family on playing time), and the Monday morale memo lists only the men who are down.
3. Quiet trouble stays hidden: life events are told only at trust 0.55 and up, homesickness is no reason to come, and nobody around him passes on what they see.
4. Every talk is priced like a deal: 10 talk hours a week in season, 16 out, a one-on-one costs 1, opened from his page.
5. The bond pays, but all you see is a stage word on his People tab.

The cause: talks were built as tools for jobs (recruiting, the portal, promises, NIL, discipline) and the day as a clock. Nothing owned the people in your building on a normal day.

## How real coaches do it

- Coaches mean to be found. An Auburn assistant: if players aren't stopping by a coach's office, something is wrong (Rivals, "McGriff's impact felt beyond football"). Mack Brown would not let a player leave a hard practice without sitting down with him first (On3). Mike Gundy: "I'm much more of a mentor now than I am a coach" (USA Football).
- The building tells them. LSU's academic center checks players into every class; South Carolina emails coaches on each absence, with set penalties (LSU Reveille; USC advising newsletter, October 2023). Tyrone Willingham relied on advisors and professors to keep him informed.
- Assistants are closer than the head coach, at every level (azpreps365, "Assistant coaches act as direct mentors").
- The NFL eats together: Jim Harbaugh had the Chargers' cafeteria built so the whole roster eats at once (chargers.com).

## The eight items (agreed 2026-12-06)

1. **Where you are.** Each stop puts you at the place your seat's real day has you at that hour, with the people there (table below). The place follows your team's own practice hour (`training/days.rs`, `practice_start`, `staff_start`), game days (`world/sections.rs`) and Ground's road days (`ground.md`, E).
2. **Moments from what's true.** 0 to 3 moments a stop, each from something real about a man in that place: a life event (`folk/life.rs`), a dated mood reason (`folk/talks.rs`, `Reason`), grades and the term checks (`college.rs`, `finals_week`; `PersonCal`), football (a first start, a job won or lost, a long injury in the training room, a slump in snaps), his ties (a friend gone, friction), a bond moment (`folk/bonds.rs`). Good news comes as often as bad. Nothing is made up; drawn details (his mother's name, his major) only colour a moment.
3. **Who notices.** You hear what someone near him sees, each by his own read of people: the strength coach (missed lifts), the academic advisor (missed class, grades), the trainer (pain, rehab), his position coach (the built "tell me if he's slipping" read), his friends and captains (ties). You see a sign, not the cause ("missed the lift"); the cause comes out by talking, on personal talk's layers (`personal-talk.md`). A guarded man (low openness) shows less.
4. **Free but placed.** Stopping for a moment is a short talk on the spot, up to four lines, on live talks (chips without a key). It costs no talk hour. You are in one place a stop, and a moment lasts only its stop.
5. **What it builds.** A check-in is half a week of contact toward his bond (a sit-down is one, `bonds::sat_down`), once a man a week; personal talk's extra week still applies as built (`bonds::personal`). A check-in inside a hard moment's 21 days counts as showing up for it (`bonds::waiting`).
6. **Your word on class.** A check-in about school adds to that term's grades, by his work ethic, coachability and your bond: up to +0.02 GPA a term, about a good academic center's lift (`finals_week`: 0.03 × (support − 0.5), at most 0.015). A 2.3 student you keep after can stay eligible.
7. **They drop by.** Men come to your office with ordinary things (good news, a question, nothing), by his openness and his bond with you, so a full doorway is your read of the room. Each drop-by is a moment.
8. **Walked past.** A man you never stop for, while you stop for others in his room, loses a little trust over the weeks, more with his need (`bonds::need`) and his ego.

## Where you are, by seat (proposed, not confirmed)

| Stop | College in season | High school, school year | NFL in season |
|---|---|---|---|
| 5 AM | Weight room, your office | Morning lifts before school | The building, early film |
| 8 AM | Staff meeting, the halls, position rooms | The school day: your classroom, the hallway | Meetings, then practice |
| 1 PM | Training table, meetings, film | Lunch, the hallway, the last bell | Cafeteria, training room, meetings |
| 4 PM | Practice and after it | Practice and after it, parents at the gate | The building empties |
| 7 PM | Your office (or home, by the evening pool) | Home; Friday is game night | Your office or home |
| 10 PM | Texts from men close to you, rarely | The same | The same |

A morning program (one college in five, `morning_program`) swaps 8 AM and 4 PM. Out of season the places follow the real calendar: spring ball like the season; summer, the men on campus for workouts and classes; the NFL offseason away, so moments come as texts and calls; Ground's road weeks away, so men close to you text in the night calls slot.

## Screen calls (Claude's pick, Cain's to change)

- The stop card's quiet line ("Nothing needs you.") becomes where you are and who is around you, with the moments.
- Next for you still skips moments, except a hard moment (a death, a sick parent, an injury of 4 weeks or more) of a man at Trusts you or closer.
- Built in lane CD3 (2026-12-09) with three more picks of Claude's, proposed, not confirmed: every stop's card shows where you are, not only a quiet one's (on a quiet stop it takes the quiet line's place, with Next for you and the next thing that is yours under it); Next for you stops for a hard moment until you have been there for it (a check-in or a one-on-one with him since it began), and once a stop, so a live moment later in the same section doesn't stop it again, while the card keeps showing the moment where you are; the date in the top bar opens a closed stop card again while the clock stands at its stop, so a stop's other moments are still there after one check-in.

## Sizes (proposed, not confirmed)

- Moments: at most 3 a stop, your roster only; a sign's chance is the observer's read (relationships / 20) × (0.6 + 0.4 × his openness).
- Check-in: 0.5 week of contact, once a man a week; up to 4 lines.
- Class word: 0.02 × clamp(0.5 + 0.25 × coachability z + 0.25 × work ethic z, 0, 1) × (0.5 + closeness), once a term.
- Drop-by: weekly odds 0.15 × openness × min(1, closeness / 0.35).
- Walked past (since 2027-01-01 only a man no position coach looks after: `docs/design/delegation.md`, step 2): from the sixth week with no stop while others in his room got one, trust −0.005 a week × need × (1 + 0.3 × ego z), at most −0.04 a season; any check-in resets it.

## Fits with

- **Your coach's life** (`coach-life.md`): its evening pool owns your nights. A night at home moves the 7 PM place home, where only texts reach you; whichever builds second fits to the first.
- **Ground** (`ground.md`): the road weeks keep their scenes; this layer only adds texts from close men there.
- **AI coaches** keep their built rules (weekly contact by their people skills); this is your seat's view of the same people, so only your team's results move.
- **Never** reads or touches your coach's ratings (Cain designs those himself).

## Lanes (proposed, not confirmed)

- **CD1 the building:** places by seat and hour, moments from what's true, who notices.
- **CD2 the check-in:** the short talk, contact, the class word, drop-bys, walked past.
- **CD3 the screens:** the stop card's place and moments, the Next for you rule.
