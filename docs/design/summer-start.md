# The summer start (the rebrand patch)

Design only, 2026-12-18 with Cain. Nothing here is built. Every item below is proposed, not confirmed, until Cain answers it in the thread "Design the summer-start rebrand". Cain is still adding start changes, so this file grows.

## Cain's words

- "every single time the first few months are overwhelming. Or not even the first few months, it's the first few days. It's just meeting after meeting after meeting, unhappy players ... you barely even feel like you're playing a game and more like you're doing a job."
- "start off the first season in like summer camp, a point of time where you've basically already have your coaches locked in, a point of time where you've already had your portal stuff, your previous recruitment stuff. You know, you can judge the new incoming players."
- "postponing the ground ... to like the first winter after you take the job, so that it isn't something that immediately happens, and it's something you gradually fall into after you've already made yourself familiar with the way of talking, how you bond, and all that stuff."
- "having gameplay start in the summer camp of 2025, then postponing the first possible ground until the first of January, or after the first season ends."
- "a big cinematic lock on the page ... you are basically wondering, oh, when is this going to release? ... it gives you something to look forward to."
- "January would still be very busy, but it would be very busy with your mind made up. ... I'm supposed to know which players are worth keeping ... which players I'm able to sign in the portal without really having a history ... I'm not able to scout."
- "add a ability where we can basically cut a player in advance ... right-click on this profile page, select cut after season or cut at a certain date, and then it should automatically cut that player unless I take him off ... it's also something that I should be able to do with coaches."

## 1. The problem

**What he sees.** A new career starts on 1 January (Cain's pick of 2026-11-08, `docs/reference/how-it-works/clock.md`, "Where does a Jan 1 world stand?"). That morning sits in the middle of everything at once: the welcome meetings packed into two days (`world/folk/takeover.rs`, `rush_schedule`), the holdover staff to keep or let go, the December signees who ask out, the January portal opening the next day, the coaching-change window on day six, and the commits and boosters. The thread "Spread out the first days' talks" counts about 25 meetings in two days before the extra calls.

**Why it can't be fixed by spreading alone.** The load is not only the count. Every January choice (keep this coordinator, cut this player, sign this transfer) needs a read of men you have never seen play or coach. On 1 January you have no season of your own behind any of them, so each choice is a guess. Spreading the meetings makes the guesses slower, not better.

**The cause.** The start date. 1 January is the busiest decision point of the football year, and a new coach arrives there with no history. A coach who arrives in summer gets a season of his own before the same January.

**Real life backs it.** Summer takeovers happen at FBS about once a year, almost always after a scandal or a sudden exit, and the new man inherits a staff and a roster that are set: Ohio State 2011 (Tressel resigned 30 May, Fickell interim), North Carolina 2011 (Davis fired 27 July, Withers interim), Arkansas 2012 (Petrino fired 10 April, John L. Smith on a 10-month deal), Illinois 2015 (Beckman fired 28 August, Cubit interim), Baylor 2016 (Briles fired 26 May, Grobe for one season), Ole Miss 2017 (Freeze resigned 20 July, Luke interim, then the job in November), Northwestern 2023 (Fitzgerald fired 10 July, Braun interim on 13 July, then the job in November). High school coaches are hired in spring and summer as a rule. Football Manager starts in preseason too.

## 2. What it changes

### 2a. The career starts in summer 2025

- The world's history stops before the 2025 season, and the 2025 season is your first (Cain's "summer camp of 2025"). Your first winter is 1 January 2026, the moment today's careers start on, but with a season of your own behind it.
- The world is built as a 1 January 2025 world (one history season fewer than today's 2026 worlds) and played on to the start day with the game's own day step, as `afm_dated summer` already does for the test worlds (`crates/afm-game/src/bin/afm_dated.rs`). So it is about five months shorter to build than today's worlds, not longer.
- Today's library worlds (seeds 421, 431, 451) stand on 1 January 2026 and can't be rewound, so the summer start needs new worlds on new seeds. That is a world run, with its cost asked first.

### 2b. How you arrive

- Your team's head coach leaves after spring ball. The reason comes from the real mix of summer exits by his makeup and record (fired for cause most often, then a resignation, health or family), through the systems that already read an exit: the press, the commits' reopen chance (`world/recruiting.rs`, `decommit_after_firing`), the players' "coach gone" lean (`world/college.rs`, `coach_gone`) and his buyout.
- His staff stays. The men he hired in the winter coached spring ball with the players: they are the holdovers you keep or let go, as at any takeover.
- The welcome fortnight runs the non-rush schedule (`takeover::schedule`, two weeks), spread the way the first-days thread spreads the winter's (captains a few a morning, one booster a day, the press and tour later).
- There are no December signees to ask out: the 2025 class enrolled in June and is on your roster. The 2026 class's commits get their calls, since a commit reopens on a coaching change.
- NIL for 2025-26 was paid on 1 July (`front_office/college.rs`, `payday`), so the money is set when you arrive, as Cain wants.

### 2c. Ground waits for your first winter

- Ground's pages show a lock page until it opens. What opens when is item 6.
- Under the lock your staff works your ground as an AI staff does (the race's same rules), so the map you open holds real standing, people and leads, not an empty or faded one.
- Recruiting itself is not locked: the board, Find, offers, visits and calls stay, because the 2026 class signs in December.

### 2d. Planned moves

- **A player:** on his move list (right-click) and his page, "Cut after the season" or "Cut on a date". It goes on a list of planned moves and lands on its day unless you take it off. It can be turned off and on again.
- **A coach:** "Let go after our last regular-season game" (the real norm: the carousel opens that Sunday, so he can find a job), "after our last game", "when his contract ends" (no money owed) or "on a date".
- It is the same shape as the NFL's existing "cut at the cutdown" plan (`fo_plan`, `docs/reference/how-it-works/big-actions.md`, "Does a plan that lands later ask?"): it asks once when you file it, with what it will do and the day it lands, and lands through the move's own command (`front_office/college.rs`, `cut`; the firing talk, `staffing::start_firing`).
- "After the season" for a college player lands the day after your last game, so he can enter the January window (real: the exit meetings). A playoff team's player lands the day after its last game, inside the real five-day playoff extension.
- A planned cut that would break one of your promises says so when you file it and again before it lands (`big::word`).
- High schools have no cuts (`clock.md`, "Which dates move a roster"), so only coach releases apply there.

## 3. Logic gaps the changes create (fixed with the build)

These follow from logic or realism, so they are not questions. Impact in brackets.

1. **Jobs held for you would strip the staff you inherit** (high). `staff::held_for_you` lets go every man who joined after the team's last season (`joined_since_the_season`). In summer that is the whole staff the old coach hired in the winter, the opposite of "coaches locked in". Fix: a seat is held only for hires made after the head job emptied. In summer that is nobody.
2. **The coaching-change window follows the real rule of the day** (high). Your hire always opens a window today (`takeover.rs`, `coach_change_window`). The real rule changed in autumn 2025: from the 2026 cycle a hire gets a window only between 2 January and 30 June ([On3](https://www.on3.com/news/more-details-emerge-rules-around-coaching-changes-college-football-transfer-portal)). A July 2025 hire still fell under the old rule. The build reads the rule in force on the hire date.
3. **Your staff must keep your ground alive under the lock** (high). Standing fades from 60 days without contact (`ground/standing.rs`, `month`). Seven months of a locked, idle seat would hand you a faded map. Fix: your coordinator plans and works your week as an AI staff does.
4. **Ground's calls to you need a home under the lock** (medium). Tree calls (NR3), junior college coaches (NR4, from 1 September), the circuit's sheets (NR6) and your players' names from home (NR5) ring you today. Under the lock they go to your recruiting coordinator, whose Monday memo says what he did with them; the leads wait for you on the map.
5. **The carousel warning lives on a Ground page** (medium). "Your men" (`groundstaff`) is where an assistant courted by another school shows, and that comes in your first December, under the lock. It moves to the Staff screen for the lock's months.
6. **The career's first season label** (medium). `cycle_year` counts the old season until fall camp opens (`world/staff.rs`), so a July hire's job starts in the 2024 cycle. Your job, tenure and record must count from the 2025 season.
7. **Seasons left** (low). The class labels moved on 2 January in the history (`college::settle_eligibility`), and `settle_for_new_career` only runs from 31 December to 2 January, so a summer start needs nothing new. The build checks it on the summer test world.
8. **Tests and test worlds** (medium). The screen tests' world cache and the first-morning check stand on 1 January worlds. The summer start needs its own small test world and a first-morning check of its own (the dated worlds' smoke job is the start).
9. **The first-days thread** (low). Its spreading is in `rush_schedule`, the winter one. The summer fortnight is `schedule`; it gets the same caps. The winter one still matters for a later job taken in December and for the 1 January option.
10. **Planned moves and the roster count** (medium). The House limit and scholarships count a planned exit until it lands. The roster page and the recruiting board show places "after planned exits", so you can recruit into them, as real staffs plan.
11. **Planned coach releases and the carousel** (medium). If another school hires a man you planned to let go, the plan drops with a line, and nothing is owed. If he is courted first, the warning says you planned to let him go, so you can let him leave for nothing.

## 4. Gaps in today's systems (fix now or later is Cain's call)

- **AI programs never lose a head coach in summer** (low). Firings happen only at the December review (`world/staff.rs`, `college_review`). Real FBS loses about one a year between spring ball and the season. Raised in the thread.
- **The window rule from 2026 for the AI side** (medium). AI programs' late window runs to fall camp (`late_window_due`); the real rule ends hires' windows on 30 June. Raised in the thread with gap 2.

## 5. Lanes (proposed, not confirmed)

- **SS1, the summer world:** the start day in `afm_dated`, the workflow, and new seeds (a world run, cost asked first).
- **SS2, the summer takeover:** the old coach's exit and its reason, gap 1, gap 2, gap 6, the fortnight's spread, and the setup page's line on why you're there.
- **SS3, Ground waits:** the lock page, your staff's ground under the lock, gaps 3 to 5.
- **SS4, planned moves:** players and coaches, the list, the reminders, gaps 10 and 11.
- **SS5, tests:** the summer test world and its first-morning check.

## 6. Questions

The questions and Cain's answers are in the thread; each answer is written here when it comes.
