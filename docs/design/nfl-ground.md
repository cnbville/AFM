# The NFL scouting season

Design round opened 2026-12-24 by Cain's "agreed" to opening it (player visits, agent calls, making the case for a pick). **Cain agreed the same day ("agree on all") to the design's four choices (section 12).** Sizes are proposed, not confirmed, until each lane measures them. The screens (section 10) come before anything is built.

It answers two earlier notes. On 2026-11-15 Cain kept Ground to college because he was "planning on doing a seperate NFL update" (`ground.md`, scope). On 2026-12-24 his Codex work brought a working mock-up of a Detroit scouting season (his own folder; the review is in the project folder at `afm/nfl-draft-data-review/`). Its Draft data screen (PR 1502) and its draft rules (PR 1518) are already on main. This is the rest.

## 1. What exists, and what this must not rebuild

Built and kept: eight area regions, nationals and a director with contacts and biases; four pre-draft lists (30 top-30 visits, combine interviews, private workouts, medical rechecks); the interview room with its whiteboard, coached answers and typed questions; your own trips to one man's game, pro day, workout or all-star week; film, your eye and its hours; tips; the hunt; staking your name; leaks and smoke; the promise of a pick; the February and April board meetings; the live war room; the undrafted rush; draft grades and look-backs; Find prospects and Draft data. How each works: `docs/reference/how-it-works/scouting.md` and `draft.md`.

So this is not more scouting tools. It is the season that ties them together.

## 2. The root cause

Read on main at 40fb4836.

1. **A club's scouting year happens in two lumps.** All of an area scout's fall school calls are filed on one day after the regular season (`pro/scouts.rs`, `fall`, called with the December reads). The spring's coach film, cross-checks and top-30 visits are all filed on the visit deadline, eight days before round 1, with earlier dates written on them (`spring`). A March look that arrives in mid-April can't change a March decision. That is why there is nothing to come back for.
2. **Nothing happens from May to August.** Assignments run only on Wednesdays from September to April (`dept.rs`, `nfl_day`), and nobody is on your board until August, because the board starts from the men the public ranks (`public.rs`, `is_prospect`; `board.rs`, `seat_grades`).
3. **You have no list of your own.** A man without a public read can't go on the board ("He isn't on your board"). My players is a follow list without order.
4. **A prospect has no agent before the draft.** Agents are given out once a man is drafted or signed (`pro/market.rs`, `sign_agent`), so there is nobody to call.
5. **A visit is one player, never a school.** A day in Ann Arbor shows one man, not the six others in the building.

## 3. The year on its real days

Every look lands on the day it happens, for all 32 clubs, by the same rules.

| When | What a real club does | What lands |
|---|---|---|
| Week after the draft to Memorial Day | The spring meetings: each area scout presents his rising seniors, beside the service's list (National and BLESTO, up to 900 names) | The next class opens; names your men have that the service doesn't are theirs |
| June and July | Summer film on that list, by region; fall routes set; a real break in July | Film looks week by week |
| August to November | School calls, about five schools a week for each area scout, his main schools twice | Each call that week |
| November and December | Cross-checks: scouts swap areas, nationals and the director on the top | Second opinions, one at a time |
| January | All-star weeks | As built |
| February | First full board meeting; the combine | As built |
| March to eight days before round 1 | Pro days, workouts, top-30 visits a few a week, medical rechecks | Each on its own day |
| April | The final board, position by position | As built |

- **Same work, spread out.** The number of looks a club gets stays as built (about 38 calls an area scout, 100/40/60 cross-checks, 30 visits), so no club knows more on draft day than today. Only the timing moves. The build proves it: files on draft morning before and after, look for look.
- **Two classes at once.** From the spring meetings the next class is open while this year's rookies arrive. A junior who goes back to school keeps his file, your notes and your open question.
- **Who may be spoken to.** Seniors and declared men. Since February 2017 also up to five underclassmen an FBS school names (the league's agreement with the coaches' association). Any other junior can be watched on film, never spoken to. A call to him or his people breaks the rule and is an act for the league office like any other (`infractions.md`).

## 4. Your pools

- Make as many as you like, name them, start empty or copy one: "Early-down ends", "Small schools", "If our corner walks". Anyone can go in, from any screen, ranked or not, seen or not. **Ungraded** is a fair answer.
- A man can sit in several pools. His file, your notes and your price follow him.
- **A pool never makes a pick.** Following, ranking in a pool and asking for a look change nothing on the draft board. What your staff may pick for you comes only from your prices (section 7) and your do-not-draft list.
- **Your needs and your luxuries.** Your open jobs come from the real depth chart, contracts and age, as the draft room reads them. You can rewrite a job ("an end who can hold the edge on first down"), close it, or mark a man a luxury. When you sign a veteran the job gets less urgent; no prospect's file changes.
- Your board stays the staff's order, with your moves on top. Moving one man moves that man.

## 5. A day at a school

You pick a school, not a player. A day there covers everyone who can be drafted from it.

- **The day has real stops and not enough time for all of them:** the film room in the morning, the pro liaison, the position coach, the trainer, the strength coach, the academic adviser, a position meeting, practice. You choose. Each person knows what he would really know, and a coach defends his own players, as sources already do.
- **What you learn is what those looks already read** (practice, sources, film, medical hearsay). No new kind of knowledge and no bonus for being the head coach beyond your own eye.
- **The man you didn't come for.** Your eye can catch another on the practice field, and a coach who trusts you can point one out. He comes as a lead with the reason he said it.
- **How far in you get** is the school's standing with your club: Stranger, Known, Trusted, Home, as at college. Your scouts' years there, coaches from your tree, and how open the school is move it. When its staff is fired, it drops.
- **When you can go.** As head coach your weekends in season belong to your team, so in the fall you have the bye week, and your scouts do the rest. (Giants GM Joe Schoen used a bye week for Colorado against Utah.) From January to June you are free to travel. Each day costs the hours it takes.
- **Others see you.** Being there leaks interest, by the trip rules already built. So does staying away.

## 6. Visits, workouts and the agent

**Visits are bookings.** From early March to the deadline, a few a week: 30 from out of town, local men on top without a limit. No drills at your building. You choose who sees him: you, his position coach, the doctors, the whiteboard. Your staff fills the places you leave open, and says who it has booked before it does. A visit can be a decoy; the real ones use a few a year that way.

**Every declared man has an agent from January,** by the shares already built (the biggest agencies have most of the first round); a very few speak for themselves. The one he signs with stays his agent as a pro.

**You call the agent, or he calls you.** What a call is for:

| You ask | What he really has | Why he may shade it |
|---|---|---|
| A workout, a visit, the medical papers | His client's calendar | He turns down a club he doesn't want his man at |
| Where he thinks his man goes | What the clubs told him: he hears from those that really have his man high | He says earlier than he believes |
| Who else is in on him | The visits and workouts he booked | He invents a rival, or names one to hurry you |
| Would he be happy here | His man's real wants | He won't say no; he goes vague |
| The knee, the arrest | What he knows | He leaves it out, or says it plainly before you find it |

- **The range is a real tool.** Tampa Bay's front office emailed agents for the range they expected, to check its own mock draft. Here his word goes into your staff's odds that a man is there at your pick, weighed by the agent's record with you.
- **An agent never tells you how good his man is.** His word moves the odds, the access and the wants. It never moves a grade.
- **His record.** What he said is checked against what happened on draft night. Lie to him and he remembers it at the next contract: it's the same man and the same trust as your pros' agents.
- **You can tell him things:** real interest, smoke, or a promise of a round, as built. He repeats some of it.
- **He calls you** for a reason: his man is sliding, a rival wants a late visit, a doctor found something, his man wants out of a visit. These are letters and calls you can return; only a man in one of your pools with a deadline that day stops the clock.
- Played on today's call screen, typed with a key and by choices without one. It does not build on the talk mind, which waits for Cain's play test.

## 7. The case for a pick

**A case is your price and why.** For any man:

1. **Your price:** the earliest pick you'd spend. The screen shows how far that is from the public's rank and your staff's grade.
2. **The job** he'd do for you in year one, from your open jobs.
3. **The evidence:** looks you attach from his file, dated, with who saw it. Production counts as evidence with its opponents.
4. **What would change your mind,** in your words. When a new look bears on it, the case opens again and says so.
5. **Your fallback** if he's gone.

**The room answers.** Each man there has his own read, his own doubt and his conviction, as built. Evidence that speaks to his doubt can bring him round; evidence that doesn't, won't. A better argument never beats a man who saw more: three looks at practice outweigh one tape.

- Each scout has **one red star** a year for the man he'd stake his name on, as scouts in Baltimore and Cleveland had. It's on his record.
- What a case can change: the other men's reads of him inside your room, by a little; whose name the pick goes under; what your staff does when you hand it the pick. **It never changes the player.**
- **Going against the room has the price already agreed** for college staffs (scouting update SK28 to SK30): the final word is yours, a man's trust dips by how hard he argued, and three years on the look-back says who was right.
- AI clubs do it with the same people: a scout with conviction and evidence can already lift a man on his club's board; the red star is new to them too.

## 8. Draft night and after

- At your pick the war room opens your case: the price, the job, the evidence, the fallback. When a man falls to your price, it says so.
- Handed to your staff, the pick follows your prices, fallbacks and do-not-draft list, then the staff's board.
- He arrives with his question attached. Rookie camp, camp and the preseason answer it with snaps he really played. No snaps leaves it open.
- The men you priced and lost are kept, with where they went.

## 9. Goals and the verdict

In February you set two or three goals with your director ("an early-down end", "one Day 3 man off our own ground"). They are judged at the final cuts, with a why on each. As at college the verdict moves your owner's trust and your staff a little and never fires you on its own.

## 10. Screens

One section in the sidebar at an NFL seat, **NFL Ground**, and every scouting and draft page lives in it (Cain, 2026-12-25: "i want everything under NFL ground"). It is laid out as his mock-ups' own sidebar, in three groups with the open needs under them:

- **NFL Ground:** Find prospects, Draft data, Team needs, My pool, Compare.
- **On the road:** Schools & visits, This week, then the pages already built that the mock-ups keep on the road: Film room (the reports), Evaluation, Department (your scouts), Pro scouting, The hunt.
- **Draft:** My draft board, Pre-draft, and the Draft room while the draft is on.
- **Open needs:** each job Team needs has open, which opens it there.

Nothing scouting or draft is left outside it at an NFL seat: Draft data leaves Data there, the Scouting section's pages come in, and the draft board, Pre-draft and Draft room leave the Season section. College and high school seats keep their own menus. This replaces the line written on 2026-12-24 that kept Department, Evaluation, Film room, The hunt, Draft board, Find prospects and Pro scouting where they were.

**The screens are Cain's own.** Cain, 2026-12-24: "there should already be mock ups". Their two Detroit mock-ups (35 screens, in Cain's folder `Codex Researches/NFL Scouting/`) are used as they are and not redrawn:

| Part of the season | Cain's screens |
|---|---|
| This week | This week, Weekly plan |
| The map | Schools, Campus visit |
| Pools and needs | My pool, Team needs, Create a board, My boards, Next class |
| Finding and reading men | Find prospects, College file, Compare, Testing, Draft leaders, Draft finder |
| Reports and scouts | Field reports, Reports, Scouts |
| The case and its price | My valuation, My draft board |
| January to April | All-star week, Combine, Pro day circuit, Spring follow-up, Final board |
| May to September | Spring meeting, Summer film, Training camp, The final 53, First returns, Our rookies |
| The agent | Agent call |
| Light theme | NFL Ground light, March light |

**Six new ones** fill what those don't show or what Cain's four answers change (canvas "NFL Ground screens": https://claude.ai/artifact/H7WdhJZVN3udpsBDWNNvHb), in the same look. Cain approved them on 2026-12-24 ("looks okay"):

1. **A day at a school** (section 5): who you see in six hours, the man you didn't come for, what the school thinks of you.
2. **The visit book** (section 6): all 30 visits by week, yours in gold, what your staff wants to book.
3. **The agent call** (section 6): a talk in place of the small window, his range for the pick beside yours, how his word held up before.
4. **The April meeting** (answer 4): the case argued live with the men against it.
5. **Draft night** (answer 2): your case open while you are on the clock, your pick.
6. **Goals and the verdict** (answer 3): what you set out to do, read the day after the final cuts.

## 11. Build lanes

One thread each, in this order. Sizes get set and measured in each lane.

| Lane | What | Proof |
|---|---|---|
| NF1 (built 2026-12-24) | The year on its real days, all 32 clubs, two classes at once | Files on draft morning match look for look; draft position shares, trades and boards don't move |
| NF2 (built 2026-12-25) | Pools, jobs, one man's move on the board | Tests |
| NF3 (built 2026-12-25) | Schools: standing, the day's stops, leads | Reads narrow exactly as the same looks do today |
| NF4 | Visits and workouts as bookings, your staff filling what you leave | 30 out of town, every club |
| NF5 | Agents from January, calls both ways, the range in the odds | How far agents' ranges miss, by honesty; clubs' behaviour unchanged when you never call |
| NF6 | Cases, the room, the red star | No case ever moves a rating; how often the room turns |
| NF7 | Draft night, the rookie's question, goals and the verdict | A played January to September |
| NF8 | The screens after the mock-up | Screen checks |

**What this waits on.** AI boards still don't weigh production enough and the public read still leans on hidden potential. That is being fixed with Gen 2 player development, not here. A case may cite production from day one.

### NF1 built (2026-12-24)

`world/pro/scout_year.rs` plays the year day by day for all 32 clubs; how it works is in `docs/reference/how-it-works/scouting.md`, "The NFL clubs' files". Days, weeks and shares are proposed, not confirmed.

Measured with `scout_year_check` on the seed 661 summer world, 8 July 2025 to draft morning 2026, before and after on the same world:

| | Before | After |
|---|---|---|
| School looks a club | 2,515, all filed one November day | 2,530, on 75 weekdays from August 15 |
| Cross-checks and director looks a club | 360 and 140 | 360 and 140 |
| Top-30 visits that came | 29, all filed on the deadline | 29, in six weeks |
| Men on file a club | 6,294 | 6,298 |
| A club's grade of a man | | the same on average, 0.23 points apart |
| A club's top 100 | | 98% the same men |
| Trades a draft (20 drafts) | 16.7 | 17.2 |

- Picks by position move by no more than 1.8 a draft of 259, inside the chance of 20 drafts from one morning.
- 67 summer film looks a club have no call after them (of about 10,600 looks): men who changed schools after a scout filmed them, and men a scout brought in May and didn't note again in the fall.
- The week's cross-checks and visits read every club's list on twelve Mondays a year in place of three evenings: a few seconds each on four cores.

### NF2 built (2026-12-25)

Your pools (`world/scouting/pools.rs`), your club's jobs with your word on top (`world/scouting/jobs.rs`) and the commands for them (`crates/afm-game/src/lane_pools.rs`). How they work is in `docs/reference/how-it-works/scouting.md`, "Your own scouting pools". The pool screens come with NF8; what shows today is the draft room's "Your needs".

- **One man's move on the board** was already on main (PR 1562, 2026-12-24): moving a man moves that man.
- **A fault fixed on the way.** "Your needs" read the depth chart, and that is only rebuilt when the draft is over. After you drafted a tackle it still called tackles your top need. Now the men you have drafted count at once.

Rules picked in the build, proposed, not confirmed:

1. A starting job is open when nobody good enough has it next fall: a hole, a thin man with none better due the year after, or an average man who is gone by then (60 of 100 on the draft room's scale). At eight clubs of a generated league that is 8 jobs in the middle on draft day and 13 in October.
2. The first place behind the starters at eleven positions is a job too (the swing tackle, the third safety), open when it is thin or empty. It asks for less, by how much such a man plays.
3. A man from rounds 1-3 settles the starting job that asks most at his position. A later one settles only the place behind the starters.
4. What you close, open or call a luxury holds until that draft is over. Your words for a job stay.
5. A closed job says so when it asks for more than on the day you closed it.
6. A man who is gone (drafted, signed, out of football) stays listed with where he went until the draft after, or until you clear him.
7. Your pools come with you to another club. What you said about the jobs stays with the old one.
8. An assistant can keep pools. The jobs are the head coach's to change.
9. A new man goes in at the bottom of a pool.

What NF8's screens call:

| Cain's screen | Commands |
|---|---|
| My pool | `pool`, `pool_move`, `pool_take`, `pool_add`, `pool_clear` |
| Team needs | `team_jobs`, `job_set`, `pool_luxury` |
| Create a board | `pool_make` (empty, a copy, or with men in it) |
| My boards | `pools`, `pool_order`, `pool_name`, `pool_remove` |
| Next class | `pool`: each man's `draft` year and `coming`; `pools`: how many are for a later draft |
| "Add to a pool" on any list and his page | `pool_for`, `pool_add` |

For the lanes before it: a man in one of your pools is `Pools::has` (NF5's deadline day), the open jobs he could fill are `jobs::for_man` (NF6's cases), and where a lost man went is on the pool's list of men who are gone (NF7).

### NF3 built (2026-12-25)

A day at a school (`world/scouting/schools.rs`) and its commands (`crates/afm-game/src/lane_schools.rs`). How it works is in `docs/reference/how-it-works/scouting.md`, "A day at a school". Its screens came on 2026-12-25 (Schools & visits, below).

- **Reads narrow exactly as the same looks do today.** The film room files your film look, practice your practice look, and the people answer as a source you phone does. A test plays a day, files the same looks and calls by hand on a second copy, and every man's file is the same to the last digit (`tests/schools.rs`).
- **Standing never narrows a read.** It opens doors, and a coach who trusts you drops his sales talk.
- **What else moves for the other clubs:** a club's leaked interest is half believed when nobody there has seen the man in person. All 32 clubs' scouts call at nearly every listed man in the fall, so this reaches few men.

Rules picked in the build, proposed, not confirmed:

1. A day is six hours: film room 3 hours, practice 2.5, a position coach or a position meeting 1, the trainer, strength coach, academic adviser and pro liaison half an hour each. Each stop costs the same hours of your week.
2. A day covers the men in the coming draft's class who are on a list of yours: your club's spring list or files, your pools, your board, your players. The film room gets to nine of them, twenty minutes a man, your own names first and then by public rank.
3. An underclassman scouts may not ask about is on tape only.
4. In the fall you go once, on a weekday of the bye week. From January to June you go on any weekday once your season is over, but not in combine week, during the draft or in July.
5. Schools practice for scouts on Tuesday, Wednesday and Thursday while they still play. From January to June there is no practice and no position meeting.
6. Standing runs from 0 to 100 on college Ground's four steps: 10 to start, up to 60 for your area scout's people there (his contacts, times how long the staff has been in place against his own years; a third of it outlasts a firing; 0.8 at FCS, 0.6 below), up to 30 for one coach there who knows you or a coordinator of yours, and 8 to 15 for each day of your own, 45 at most.
7. 15% of head coaches keep practice closed to a club they don't trust, and 25% keep every door open (10 points of standing each way).
8. The trainer talks, and a position meeting lets you in, from Known. At Trusted a position coach says it straight, warns you off a man and brings up one of his own your lists don't have.
9. At practice one man you didn't come for can jump out: your eye has to catch a skill that is a standout for a draft prospect.
10. The press or an agent sees you there for a man 15% of the time, as on a practice trip, three men a day at most.
11. A day you plan and don't play runs by itself as planned. What you skip, your area scout asks on his own call.
12. If you leave the club, days you hadn't had yet are off. Your names and what your own visits did for you go with you.

What NF8's screens call:

| Screen | Commands |
|---|---|
| Schools | `schools` |
| A school, "Who you can see" | `school` |
| Plan or change the day | `school_plan`, `school_cancel` |
| A day at a school | `school_day`, `school_stop`, `school_who`, `school_leave` |
| The man you didn't come for | `school_leads`, `school_lead` |

For the lanes after it: `schools::standing` is any club's standing at a school, for NF4's visits and NF8's map; `schools::seen_live` says whether a club has seen a man in person; `Schools::leads` with nothing done yet are open names for NF5's weekly meeting.

### The first screens of NF8 (2026-12-25)

Cain asked for every NFL scouting page under one NFL Ground section (2026-12-25). Built with it, on NF1-NF3's rules: This week, Schools & visits with the campus visit and the day at a school, My pool and Team needs, and the star beside each man in Find prospects and Draft data that puts him in your pool or takes him out (`app/ui/screens/nflground.js`). How it works: `docs/reference/how-it-works/sidebar.md`, "NFL Ground", and `scouting.md`, "Your own scouting pools" and "A day at a school".

Left out until their rules are built: Field reports (the Film room keeps the reports), the season screens by month, the agent call, My valuation and the case for a pick, the visit book, goals and the verdict (NF4-NF7). Picks in the build, proposed, not confirmed:

1. This week's "Next question" is your oldest open name from a day at a school; "Still open" is Team needs' open jobs with how many men in your pools play there.
2. The star puts a man in your first pool (making one if you have none); in more than one pool, taking him out asks first.
3. The sidebar lists at most six open needs, in Team needs' order.
4. Compare is the existing compare page, listed under NFL Ground at an NFL seat.

## 12. Cain's four answers (2026-12-24, "agree on all")

1. **The NFL gets its own Ground,** laid out like college's: map, weekly meeting, leads, goals.
2. **You always make the pick,** also at a club where the GM has the final say (Q1, 2026-10-10: GM and head coach in one). His line on day one, that the say is his, gets corrected (`folk/takeover.rs`; lane NF7).
3. **Your scouting season is judged at the final cuts.** The three-year look-back stays as it is.
4. **You argue your case live in the April meeting,** with the one or two men most against it.

## 13. Real facts used

- Top-30 visits, local men outside the count, no on-field work at the building: [CBS Sports 2026 tracker](https://www.cbssports.com/nfl/news/nfl-draft-top-30-visits-tracker-2026/), [A to Z Sports](https://atozsports.com/?p=439624). First visits the week of 2 March 2026, to about a week before the draft: [TribLive](https://triblive.com/sports/steelers-pre-draft-visit-tracker-college-prospects-formally-hosted-at-team-facility/).
- 21 of 2011's 32 first-rounders had visited or worked out for the club that took them: [Bleacher Report](https://bleacherreport.com/articles/1124903-2012-nfl-draft-ignore-team-visits-and-private-workouts-at-your-own-risk).
- Tampa Bay emailing agents for a range: [NFL.com](https://www.nfl.com/news/bucs-officials-solicit-agent-feedback-to-construct-mock-draft-09000d5d81f14dab).
- Agents and clubs spreading false interest, a few misleading visits a year: [Fox Sports](https://amp.foxsports.com/stories/nfl/the-art-of-nfl-draft-misdirection-how-teams-use-subterfuge-to-hide-their-plans).
- Five underclassmen a school since February 2017: [NFL Football Operations](https://operations.nfl.com/updates/the-players/nfl-afca-reach-agreement-on-expanded-contact-with-underclassmen).
- Spring meetings and the 900-name lists: [Bleacher Report](https://bleacherreport.com/articles/2567691-the-nfl-draft-before-the-draft-inside-the-start-of-scouting-season). About 40 schools a scout, 30 for the Steelers' GM: [Steelers.com](https://www.steelers.com/news/on-the-road-with-kevin-colbert-3101618).
- A scout's day at a school: [Succeed in Football](https://succeedinfootball.com/2014/11/21/nfl-scouts-a-week-in-the-life/), [Auburn](https://auburntigers.com/news/2022/11/24/they-can-get-there-from-here-auburns-pro-liaison-smooths-path-to-nfl). Schoen's bye week: [Giants report](https://inkl.com/news/giants-joe-schoen-scouted-colorado-utah).
- The final board talked through player by player, the head man settling it, (one red star a scout, in Baltimore and Cleveland, comes from the same search; I couldn't tell which page): [CBS Chicago](https://www.cbsnews.com/chicago/news/gabriel-the-details-behind-setting-a-draft-board/), [Baltimore Ravens](https://www.baltimoreravens.com/news/byrne-identity-quiet-week-publicly-one-of-most-intense-for-ravens-15151763).

These were read through search summaries; most of the pages themselves can't be opened from a cloud thread.
