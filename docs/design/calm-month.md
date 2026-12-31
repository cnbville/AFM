# The calm first month

Step 1 of the delegation proposal (2026-12-26, thread "Make delegating to coaches worth it"), built 2026-12-31. Cain decided on 2026-12-26: a grace month, a Calm or Full switch with Calm as the default, no daily limit on talks, and a player who may leave always gets through. The coordinator chose to build this step as Cain's proxy on 2026-12-31. Every size and pick below is **proposed, not confirmed**. The other steps (owners all year, orders to the staff, a coach you send, negotiating, scouting) aren't part of it.

## The problem

A new college head coach is stopped by everything at once. Counted on full worlds, first 14 days, your staff taking what stops the day (2026-12-26):

| | Meetings that stop the day | of them, men who may leave | Recruits' families calling | Agents and families about pay | Letters |
|---|---|---|---|---|---|
| Arkansas, July | 55 | 22 | 40 | 31 | 135 |
| Arkansas, January | 67 | 35 | 11 | 33 | 128 |
| The Browns, January | 22 | 0 | 0 | 3 | 43 |

The cause: every man who thinks of leaving filed a meeting of his own (`recruiting::ask_first`), every person around the program filed one with the head coach whoever's work it is (`takeover::plan`), and handing any of them on cost trust, so letting your staff work read as a mistake.

A real head coach meets his coordinators, his captains, his team and the men he can lose. His people take the rest and tell him.

## What Calm does

It covers the first 30 days of a college head coaching job, your first or a later one. Every other seat, and every day after the month, plays as it did.

- **One page for the men who may leave.** Each of them still asks, has his talk on the day he would have had it, and decides on the day he would have decided. His talk doesn't stop your day. One page does, at most one a day: who he is, why, your staff's read, what would keep him and his talk's day. For each man you pick: see him yourself, his position coach, or let him go (only a man who asked). Your staff's suggestion is filled in: the men who play, five at most. A man you leave alone talks with his position coach.
- **Whose each meeting is** (`calm::owner`):

| Yours, as before | Your staff's |
|---|---|
| Your boss, the coordinators, the captains, the first team meeting | The papers on your hire, the trainer's, academic and conduct reports, the tour, the first weeks' plan, the beat reporters |
| Your press conference (an interim: a statement from the school) | Donors past the program's biggest |
| The biggest donor | Your commits who wobble |
| A death or sickness in a player's family, an arrest, hiring and firing | A family about their son's playing time, a player about his snaps: his position coach |
| Anything urgent | A rival's offer to a recruit who isn't near a decision: his recruiter |
| | More money, not urgent: the front office. It comes back to you one man at a time over the month after |

- **One staff note a day.** What your staff took, in six lines at most with names, what needs you on top, and under it the letters that ask nothing of you. A letter that waits on your answer, one from your boss and the biggest news keep their own row. Everything stays in search and in your people log. The note is one letter a day: when more comes in, it grows and turns unread again.
- **A grace month.** Nobody loses trust in you for waiting or for getting your staff first. Your boss does: what he asks of you still costs when you skip it. What you say in a talk counts both ways, as ever.
- **Taking one back.** Open any meeting your staff has and it is yours.

**Full** plays the month as it was before the switch. You choose when you start a career and change it in Settings any day: turned to Full, everything your staff still has comes back to you.

## Before and after

Two weeks as head coach of a small-world FBS team from 1 January (seed 919), each meeting that stops the day handed on as it comes:

| | Full | Calm |
|---|---|---|
| Meetings that stop the day | 79 | 22 |
| Of them, one man who may leave at a time | 49 | 0 (two pages) |
| Letters in the inbox at the end | 88 | 25, the rest behind the daily note |
| Who lost trust because he had to wait | 39 players, 4 donors and the press | the boss alone |

What players still lose on Calm comes from results, their place on the depth chart and the coach who left, and is the same on both.


## Where it lives

`crates/afm-engine/src/world/folk/calm.rs` (the switch, the owners, the page, the note's lines), read by `scene.rs`, `talks.rs`, `takeover.rs`, `handoff.rs`, `persona/coming.rs`, `portal_day.rs` and `recruiting.rs`; `crates/afm-game/src/lane_core/calm.rs` and `staff_note.rs`; `app/ui/screens/calm.js`. How it works: `docs/reference/how-it-works/people.md`, "The calm first month". Counted with `first_days_check`.
