# Gap test: does the game reward the developer's mindset (the loop as you live it)

Round 3, 2026-12-05. Thread "Gap test: rewarding the developer mindset". Read-only: code, docs and data on main `da31b01`. No world run, nothing played by hand.

Cain's ask (2026-12-05): "hidden gems, cold nights at High schools seeing what no one else sees. Finding that one thing that convinces me to overpay to get him signed/commited before other schools have the time to see what i see", a set position identity in every room, and "it's pivotal that mindset rewards you in recruiting".

What this round is, and isn't:

- It follows the whole loop as you live it, at all three seats, for every position group: where a name comes from, the night out, what you can see, the hunch turning into proof, the decision, the race, keeping him, developing and proving him, the payoff and the credit, and the room he builds.
- It doesn't repeat rounds 1 and 2 (`docs/trials/gap-test-scouting-eye-unit-identity.md`). Their findings are listed once at the end, as pointers.
- It leaves out the valuation root (the world values every player by one hand-set position overall). That is its own issue now, in the thread "Design how the world values players" (`docs/design/value-model.md`). Where a problem here depends on it, it says so.

Every claim is marked:

- **logged**: read in the code or a how-it-works page, with the file;
- **impression**: my judgment of how it plays, not tested by hand.

Playing the loop by hand would test the impressions. Its cost: about 40 minutes to build the browser game in a thread, about 15 minutes for a small world, then a spring and a fall played by hand. That needs Cain's yes.

## The short version

- **Much of the cold-night game is built** (logged). Ground (people, standing, news in order, leads with blanks, finds and blooms, the misses report, rivals as people), trips to a kid's Friday game from the stands, the film room snap by snap, your own read of potential beside your staff's, the hunt with its heat, look-backs, and your eye growing when you're right (`own.rs`, `credit_eye`).
- **But the loop is tuned for one kind of gem.** There are three:
  - **Under-seen**: good today, and nobody has looked. Ground handles him, and since lane G9 the AI races you for him.
  - **Under-grown**: raw today, special later (the 6-5, 190-pound junior, the late grower, the boy from basketball, the quarterback who's a safety). Nobody tells you about him, nobody races you for him, and no story tells it when he blooms.
  - **Under-valued**: good at what the market doesn't price (the blocking receiver, the gap tackle). That is the valuation issue, in its own thread.
- **The developer's gem is the under-grown one**, so the loop Cain wants is mostly the one that's thin.
- **When you hand the work to your staff, they recruit like a buyer.** Road days, the night calls that stop you and the portal's tape all go by the public's stars.
- **The payoff goes quiet.** The world's rise stories read five stats, so a two-star lineman who becomes an All-Pro never becomes "the steal". Your name as a finder is kept and nothing reads it. There are no draft-weekend grades and no look back at a class.

## The loop at a glance

| Step | High school seat | College seat | NFL seat |
|---|---|---|---|
| Where names come from | Your own halls: other-sport boys (SK22), move-ins' old film, the middle school's games (logged, `own.rs`, `trip_day`) | Ground's people, news in order, tips, the paper, side film (logged) | Area scouts' fall lists, small-schools film, cross-checks (logged, `pro/scouts.rs`) |
| Who decides a name is worth telling | You | **His film today** (problem 1) | **Last December's read and his overall today** (problem 1) |
| The night out | Middle school games in the fall | Ground's scenes January to August; the fall is a trip to one named kid's game (problem 4) | Saturday games for a GM, pro days, workouts, all-star week |
| What you notice in person | Snaps from the stands | **A body trait, always** (problem 2); the film room shows everything | Snaps, interviews, the whiteboard |
| Turning a hunch into proof | Your looks | The lead's five blanks, your camp, film | Cross-checks, meetings ("pounds the table"), top-30s |
| The decision | A transfer hunt | **Generic risk lines, no clock** (problem 5) | War room, trade up, the hunt's +2 |
| The race | Private schools' hunts | **Only for the under-seen** (problem 6) | AI boards with scouts' biases (logged): the one seat with real differences of belief |
| Keeping him | n/a | Covered in round 2 (pointers) | Practice squad poaching, waivers |
| Proving him | His college offers | Blooms by starting or all-conference (position-fair) | Snaps, honors |
| The story | Your promo can't say what you see (problem 3) | **Rise stories read five stats** (problem 8) | Same (problem 8) |
| The credit | Credibility, your school's prestige climbs on its old players (logged) | **Your finder name is read by nothing** (problem 9) | **No draft grades, no re-grade** (problem 10) |

## The problems

### 1. People only tell you about kids who are good today (high)

**Logged.** Every channel that brings you a name passes it through his film today against your level's floor:

- His coach's list: "each kid his read places at or above your level's floor", where his read is the kid's film plus noise (`ground/leads.rs`, `coach_list`).
- The weight room on a school visit and the stations at your camp: candidates are ranked by `leads::worth`, which is his film percentile in his class, and only above the floor (`ground/scenes/visit.rs`; `scenes/campus.rs`, `stations`; `leads.rs`, `worth`).
- Tips from coaches, trainers and 7v7 men: a recruit's value is his film (`folk/tips.rs`, `value`).
- At the NFL seat, the area scouts' fall list is the top 5 × draft slots by last December's read; an unlisted senior is noted only when his overall today plus noise reaches the list's median (`pro/scouts.rs`, `fall`).

The one exception is the spring weigh-in: news when a kid grew 1.5 inches in a year (`ground/news.rs`, `GREW`).

**Example.** A coach is Home with you. His 6-5, 190-pound junior is raw on tape but has a frame to add 40 pounds, a father who is 6-7, and he only started playing last year. In real life that coach calls you first, and the call is about the projection. In the game the kid doesn't clear the floor, so his name never comes. Only your own film or the spring weigh-in finds him.

**Why it matters.** Ground was built to find gems, but its people can only point at the kid who's already good. The raw, late, projected kid, the developer's gem, has to be found by you alone, from your own tape.

### 2. What your people notice in person is always a body trait (medium-high)

**Logged.**

- The weight room always notices strength: "is moving more weight than the seniors around him" (`scenes/visit.rs`).
- Your camp's stations always notice agility: "moves like nobody else in his group at the bag drills" (`scenes/campus.rs`, `stations`).
- Asking your man on the night call what he saw himself gives whichever of speed, strength and agility is the kid's highest (`scenes/calls.rs`, `his_eye`).

None of them ever shows effort, toughness, a block, hands, instincts, how he takes a coaching point or how he loves the game. The film room shows all of it, snap by snap, and so does a trip to his game (`film/tape.rs`, `cues_of`; `film/there.rs`). But you only get there once you've already picked him.

**Why it matters.** "Finding that one thing" is the moment of the loop. The scenes where you're out among people are where it should happen, and they only see the body.

### 3. A high school coach can't tell colleges what he sees (medium)

**Logged.** A high school coach's promo has a strength (worth a look, can play for you, a sure thing) and adds visibility only, at most 0.12 (`scouting/hs.rs`, `Promo`, `promos`). It can't say "as a safety", "he'll be 270 by his junior year" or "he learns faster than anyone I've coached". AI colleges judge a kid only at the position his school plays him (round 2).

**Why it matters.** At the high school seat, the developer's work is seeing what a boy will become and getting colleges to see it. The game lets you shout louder, but it doesn't let you say what you see.

### 4. The fall's Friday nights are the thinnest part of the road (medium)

**Logged.**

- Ground's scenes play only from January (after a takeover's weeks) to August (`ground/scenes/mod.rs`, `in_season`: month 8 or earlier).
- The map still lists "Friday nights" as pending (`crates/afm-game/src/lane_ground.rs`, the `pending` list; GR5).
- In the fall your men's road days run (Thursday practice, the Friday game), and you can make a trip to one named kid's game from the stands (`own.rs`, `trip_day`).
- What's missing is the night as a scene: the sideline with his coach, the other team's kid who catches your eye, the rival staff in the stands. "Who else is watching" exists on a trip (SK36). The rest of it is Ground's, and Ground stops in August.

**Impression.** For the assistant seat (lane G10) the fall Friday night is the job. For a head coach it's the January and December contact periods and the bye week.

### 5. The decision has no clock you can read (medium)

**Logged.** The lead card's choices (offer now, wait for his junior tape, fill a blank first) each carry a fixed sentence: "Another staff may offer first, and he'd be their find", "The services may rate him before it fills" (`crates/afm-game/src/lane_leads.rs`, `word`). The world knows the real clock: his next showcase or camp, the services' next update, how long each kind of news takes to go public (`news.rs`, `public_lag`), and who has heard (`who_else`). None of it is on the choice.

**Example.** Real tension sounds like this: "He's entered in the Atlanta showcase on the 14th. If he runs what you think he runs, every staff has his time two days later." The card says "the services may rate him".

**Why it matters.** "Before other schools have the time to see what I see" is a race against a clock. You can't feel a race when you can't see the clock.

### 6. Rivals race you only for the kids the public could see (high)

**Logged.**

- Since lane G9 every AI staff works its own ground: road days, calls and standing. Its board hears news by that standing (`ground/ai.rs`; recruiting.md, "How a staff builds its board").
- So an AI staff that is Home with a coach hears about his good-today two-star before you, its film read sees him, and it can offer first. That race is real.
- But AI staffs read a kid's upside only through the services, and only at his school's position (round 2).
- So for the under-grown kid nobody comes. You never lose a projection to a sharper rival, and you never beat one.

**Why it matters.** Overpaying and moving early only mean something when someone else could see it too. Half of Cain's race exists, and it's the half that isn't the developer's.

### 7. When you hand the week to your staff, it recruits like a buyer (high)

**Logged.**

- The week's road plan sends each man where his area's board recruits weigh most, and a recruit weighs by his stars: 0.5, 0.5, 1, 2, 4, 8 for zero to five stars (`ground/week/plan.rs`; ground.md, "The plan").
- A night call stops your evening when your man saw a four-star nobody of yours had seen, or a coach moved up a level (`ground/week/phone.rs`, `night_call`, `matters`). A two-star your man thinks is special stops nothing.
- The portal's tape is watched best first by the public's read, at positions the needs map calls thin (`scouting/portal_tape.rs`; scouting.md).
- Your staff's own ceiling read sends nobody anywhere.

**Why it matters.** Most players delegate most weeks. The default staff chases the public's stars, so the developer's way of building exists only while you do it by hand. Delegating your way of seeing isn't possible.

### 8. The world's rise stories read five stats (high, every position group)

**Logged.**

- The college and NFL rise stories (a breakout, a freshman star, the walk-on to star, the late-round gem, "the steal of his draft") open only for a man in the top 60 of FBS or the top 15 of the NFL in passing yards, rushing yards, receiving yards, sacks or interceptions (`storylines/detect/weekly.rs`, `college_rises`, `nfl_rises`, `season_nums`).
- Honors read every position's performance (`recruiting.rs`, `honors`, `last_performance`), and so do Ground's blooms (starting or all-conference). So the world knows who played well. Its stories don't.

| Group | Can a rise story tell his climb? |
|---|---|
| QB, RB | Yes (yards) |
| WR, TE | Only as catchers; a blocking receiver or tight end, never |
| Offensive line | Never |
| Interior defensive line | Only by sacks; a run-stopping nose, never |
| Edge | Yes (sacks) |
| Linebacker | Only by sacks or picks; a tackler, never |
| Corner, safety | Only by picks; a shutdown corner, never |
| Kicker, punter, snapper | Never |

**Why it matters.** The classic developer's climbs are the two-star tackle, the walk-on center and the late-round guard. The story layer can't tell any of them, so the game never says "you were right".

### 9. Your name as a finder goes nowhere (medium-high)

**Logged.**

- The game keeps your name as a finder (`Ground.finder`) and each of your men's bloom record (`Ground.men`). They show on the finds page and the lead card (`lane_leads.rs`).
- Nothing else reads them: not recruits, their families or their coaches (beyond the standing the teller gains), not your AD, not the job market, not the press.
- The talk facts' alumni index keeps each pick's position, round and coaches, not the stars he came in with (`folk/claims/alumni.rs`). So your pitch can say "six of our linemen went to the NFL", but never "four of them were two-stars nobody else offered".
- A boss's "develop the young players" goal is judged by nothing (`folk/standing.rs`; already in GAPS.md).
- Credit for coaches belongs to Cain's new coach design. This test doesn't touch it.

### 10. No draft-weekend grades and no look back at a class (medium)

**Logged** (searched the engine, the game and the line bank: no draft class grades, no re-grade, no redraft). Real football grades every club's draft the next day and looks again three years later ("the class that got a C is now the best in the league"). That public verdict is where a scout's eye gets its credit. The game has the private side: the hunt's look-backs move your reputation, scouts carry track records, your eye grows. It doesn't have the public side. The same goes for a college class: ranked on signing day, never re-ranked by what it became.

### 11. What the tape shows is a hand-written list, never checked against the engine (medium)

**Logged.** Each kind of snap names the ratings it shows in a hand-written table (`film/tape.rs`, `cues_of`). Nothing tests it against the ratings the engine reads on that snap. One mismatch, found on the way:

- On a run, a receiver's tape shows Blocking in Space, Motor and Physicality.
- His stalk block in the engine is a block like any other: 0.45 of it is Run Blocking (`game/sim.rs`, `block_base`).
- So you can watch every snap of a blocking receiver and never narrow the rating his block reads.

The other positions weren't checked. The valuation thread's measured model would give the true list for free (value-model step 1).

### 12. The unlock is never shown (medium; impression for the screens, logged for the stories)

When a unit's identity pays off (receivers who spring the back, a gap tackle who frees the doubled edge), nothing connects the two:

- the stories read only the back's yards or the edge's sacks (problem 8);
- no line says who sprung the long runs, or whose double freed whom.

Whether the engine pays for it at all is the valuation thread's question (round 2's measuring items). Showing it is this one's.

### 13. Out of state, your own search can only find kids by stars (high; logged, raised by Cain 2026-12-06)

Cain: "i don't want it to only show up during ground it needs a place in manual scouting searching too otherwise i'm at a severe dissavantage for out of state".

Ground's people only exist where your staff works, so outside your areas the search screens and your assignments are all you have. Both lean on stars:

- **Find recruits** reads your staff's files and public values only (`lane_find/fields.rs`, `value`). "Could play", Frame and Room to grow need a file, so a kid nobody of yours has looked at reads "Not seen" on every projection field. The public fields that hint at projection are few: young for his class, listed height and weight, other sports. Nothing shows how much he grew since last year or a parent who played, though the world stores bloodlines (`world/background.rs`).
- **Assignments** on a state or a position group rank by 2 x stars + 3 x your footprint and pipeline there (`scouting/dept.rs`, `recruits_where`). Out of state the footprint is near 0, so a coach or staffer sent to Ohio works its three- and four-stars first, and a raw two-star is never reached.
- **The board** is offers, visits, commits, Ground leads and three-stars and up (`dept.rs`, `watch`), so no Monday film or evaluation day reaches him either.
- **Your camp** draws board recruits within 400 miles only (`times::your_camp`).
- **What works anywhere:** the film room on any kid, your own potential read from your first look, a coach sent to one named player, and a find counts wherever you found him (`ground/finds.rs`, `on_offer`). But you need his name first, and nothing out of state gives it to you except stars or luck (a kid off another kid's tape).

## Every position group: where the developer's gem gets stuck

The classic real-world bet for each group, and the first step of the loop that drops it. All logged, from the problems above.

| Group | The developer's classic bet | Where the loop drops it |
|---|---|---|
| QB | The raw thrower with the arm and the frame | People never name him (1); no rival projects him (6) |
| RB | The small-school back with burst | Mostly works (yards stories, film) |
| WR | The tall, late-growing receiver; the blocker | People (1); a blocker is unseen on tape (11) and in stories (8) |
| TE | The basketball forward | People (1); the AI judges him at his school's position (round 2); a blocking tight end has no story (8) |
| Offensive line | The 6-6, 250-pound sophomore who'll be 310 | People (1); never a story (8) |
| Interior defensive line | The thick wrestler | People (1); a run-stopper has no story (8) |
| Edge | The long, light end who'll grow | People (1); works once he gets sacks |
| Linebacker | The undersized safety turned linebacker | People (1); the AI judges at his school's position (round 2); no story (8) |
| Corner | The long, raw athlete; the receiver who flips | People (1); a shutdown corner has no story (8) |
| Safety | The high school quarterback | The AI judges at his school's position (round 2); the promo can't say "safety" (3) |
| Specialists | The soccer kicker, the Australian punter | The outside-football list works (SK65); no story (8) |

## AI competition, story and feedback, the screens

- **AI competition**: the race exists for the under-seen (6). There are no rival developers: no AI program lives on junior colleges, walk-ons, converts or length (round 2, "AI staffs never recruit to a shape"). At the NFL, scouts' seven biases and GMs' minimums do give the market differences of belief (logged, `pro/scouts.rs`, `Bias`). That is the seat closest to Cain's market, so the college market is the one that's flat.
- **Story and feedback**: the private feedback is good (logged): blooms come as calls from the man who told you, the misses report, look-backs, your eye growing. The public story is quiet (8, 9, 10).
- **Screens**: the lead card is where the decision lives, and it lacks the clock (5). The finds page shows your name as a finder with nothing behind it (9). Unit identity has no screen (round 2).

## Already in rounds 1 and 2 (not repeated)

AI staffs read upside only through the services; they judge a kid only at his school's position; a kid's knack and aptitude can't be scouted; the first offer's flat +0.02; being the one who believed in him doesn't hold him; no tampering; gem supply is a fifth of real (audit item 17); no developer reputation in the pipeline; no room identity; AI staffs never recruit to a shape; points of emphasis are man by man; the NFL's flat small-school discount; nobody measures whether finding pays. The valuation root and its measuring are in "Design how the world values players".

## Proposals

Cain agreed to the problem list on 2026-12-06. The proposal is `docs/design/developer-loop.md`. Problem 13 came from Cain the same day; its proposal is `docs/design/national-recruiting.md` (lanes NR1-NR15), with the full list of footprint and distance gates.
