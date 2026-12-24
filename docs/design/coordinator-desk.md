# The coordinator's desk

Design round 2026-12-24 (thread "Design the coordinator's desk"; items M35 and M37 of the last college pass). Cain agreed to open the round. **Everything here is proposed, not confirmed.** Not built.

Mock-up (a game week and the spring): https://claude.ai/artifact/KkuyhU4xZ8V4ecacAqzH75

**Waits for:** "Hide head coach buttons from assistants" (M36) and PR 1540 (the week's plan changes), which touch the same code.

## 1. What it is today

Read on main at `93cfc8cc`, and seen in the played year (Iowa, Tom Hadley, offensive coordinator under Brent Moore, 31 August 2026).

- **The desk is a recruiting desk.** "Your desk" was built as part of Ground: two kids a week to push, his Monday recruiting plan, what he remembers of you, recruiting goals (`app/ui/screens/grounddesk.js`; `world/ground/staff/desk.rs`). Nothing for the football half of the job was ever designed.
- **You are locked out of your own plan.** The call sheet, the week's plan, packages and rotation, and the bye week's self-scout all answer "That's the head coach's call" to an assistant (`afm-game/src/lane_gameplan.rs`, `head`; `sheet.rs`, `week.rs`, `depth.rs`). On Saturday the game still asks you for every call on your side. You call off a sheet you could not touch.
- **Your goals are only recruiting goals, handed out in the wrong month.** `desk::set_goals` writes commits and ground goals and says "I'll judge the spring in August", even on 31 August.
- **You never see what you are judged on.** Head coaches keep or fire coordinators on `side_read`, their side's play against what their men should do (`world/staff/side_read.rs`), times the August recruiting verdict (`desk::review_factor`). No screen shows you the read.
- **Calls that aren't yours stop you.** Recruits' announcement calls for defensive linemen reach an offensive coordinator, and the only hand-off is the defensive coordinator, an equal. Not traced to its line; trace at build.
- **NFL coordinators have no desk.** The sidebar row is college only (`app/ui/nav.js`, `grounddesk`).

## 2. What real coordinators do

- They build the plan by situation through the week. SMU's staff did third down on Tuesday evening, the red zone and the opening script on Wednesday (Dallas Morning News, 1 November 2017). Other staffs shift the days; the order holds.
- The head coach has the last word on what is in or out.
- They are judged on their side. Iowa's Brian Ferentz had 25 points a game and seven wins written into his 2023 deal, or the contract ended (Sports Illustrated and ESPN, 2023).
- Many never call a play: about 20 of 32 NFL and 50 FBS head coaches call a side themselves (the game's own counts are 19 of 32 and 48 of 132, `world/staff/calls.rs`).

The three press sources were read as search results; the pages themselves could not be opened from the build machine. Check them at build before any size rests on them.

## 3. The desk through the year

Home stays the opening page. The desk is the football page under it and changes with the calendar.

**In a game week**
- **Your plan.** Monday first and second down, Tuesday third down, Wednesday the red zone, Thursday the head coach signs off. The whole sheet is still drafted on Sunday, so nothing new stops Continue and what you skip is done by your position coaches.
- **Your men.** Only those who need something: an injury that changes your lineup, a man who wants a word, a man who isn't learning the plan.
- **Your side in numbers.** This season, rank in the league, last season, and one line on how that compares with what your men should do.
- **Your head coach.** Where you stand, the last things he said, and what he wants in the plan.
- **His goals for you.**
- **Recruiting this week** (college). A small block: your two kids and his answer.
- **Your name.** Your side's rank and who is watching you once searches open.

**From the last game to fall camp**
- **Your install.** What you would run, what it costs to learn, what he leans to, and your pitch.
- **Spring battles.** Your rooms, your pick at each open job, and your word on men to keep or move on from. He decides.
- **Your position coaches.** Put a name forward for an open job, ask him to keep a man. He hires and pays.
- **Your list and your recruiting goals** (college).
- **Last season's verdict.**

## 4. What you may do

- A coordinator edits his own side's call sheet, week's plan, packages, rotation and self-scout.
- The head coach's wishes come first. You follow them or make your case. His answer reads last season, your men and how far he trusts you. Going against him without asking costs trust, and he can overrule you.
- Game rules, kicks, timeouts, money, hiring, discipline and the press stay his.
- The other side of the ball stays read-only.

## 5. Goals

- **Season goals** at the start of fall camp, or on your first day if you are hired later. Two or three about your side, sized to your men and last season. Judged after the last game.
- **Recruiting goals** in February, judged in August, as built (college).
- Season goals read the same numbers `side_read` does, so what you see is what he keeps or fires you on. No second judgement.

## 6. Calls that reach you

Announcement calls reach you for kids on your side or from your areas. The rest go to the coach who recruits the kid, never to the other coordinator by default.

## 7. Open questions for Cain

1. Under a head coach who calls your side himself, does he keep the calls? Pick: yes, and the job offer says so before you sign.
2. Do NFL coordinators get the desk in the same build? Pick: yes, without the recruiting blocks.
3. Do college position coaches get it too, cut to their room? Pick: yes.
4. Is the mock-up's look right to build? Pick: yes.

High school has no assistant seat, so it is not affected.

## 8. Build order

1. Rights: your own side's plan, his wishes, making your case, overruling, and who calls (question 1).
2. Season goals and their dates; the announcement calls.
3. The screen for each seat.

Each in its own thread. Old saves keep their recruiting goals; season goals start at the next fall camp or first day.

## 9. Claude's picks, Cain's to change

The plan's days; Home staying first; showing only men who need something; two or three season goals.
