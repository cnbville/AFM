# Promises in your own words

Design thread "Design free-form custom promises", 2026-12-05/06. Agreed by Cain on 2026-12-06. Lane PW1 built 2026-12-10 (section 17; how it works in `docs/reference/how-it-works/people.md`, "Promises in your own words"); PW3 built 2026-12-10 (section 18); PW4 built 2026-12-10 (section 20; the same page, "AI staffs and people asking, on the catalogue"); PW2 built 2026-12-10 (section 19; the same page, "A typed promise read into parts"); PW5 built 2026-12-11 (section 21; the same page, "Promises spoken with no key"). Every size and pick that Cain didn't answer by name is marked proposed, not confirmed. The working proposal is in the project folder at `afm/custom-promises/proposal.md`.

## 1. Cain's words

- The ask (2026-12-05, 20:54 UTC): "Instead of adding promises, is there a way we build a tool that can convert and maintain custom promises without forcing it into a already excisitng generalisation".
- On question 3, vague words (2026-12-06, 13:44 UTC): "Not just a little, it makes sense, if i promise a mom i'll take care of her son then cut the reveneu that defines me as a man negativelly, BUUUT it depedns on the reasoing, if i do it because her son has not been behaving/putting in the effort or show progress it's somewhat justified in her eyes even if the son doesn't agree ? does that make sense ?"
- After more examples for question 1 and a plainer question 2 (2026-12-06, 14:30 UTC): "agreed".

So all three are agreed: (1) every promise is built from facts the world keeps, so a new promise needs at most a new fact, never a new kind; (2) the built promises move onto it, one machine for every promise; (3) vague words are a promise of care, broken at full cost with no reason, and a reason counts person by person (section 9).

## 2. The problem

- You can only promise what the game has a kind for. The ear has 13 (`afm-game/src/live_talk/say/mod.rs`, `PROMISE_KINDS`: start, role, touches, ahead of, position, place, contract, stay, early chance, no redshirt, usage, draft, captain), plus the 35 usage measures. Anything else is squeezed into the nearest kind or dropped to a talking point (agreed item 9, 2026-11-14).
- Squeezed, it goes wrong. "I'll make sure Christian Shipman Jr. comes for a visit in July so he can work with you" came back as an official visit invite (GAPS, 2026-11-18). A money promise to a college player is "a contract talk", judged on a pro contract he can never have, so it always breaks 150 days on (GAPS, 2026-12-02; `talks::kept`, `PromiseKind::Contract`).
- Dropped, it's lost: "Coach Smith is your OC all four years", "we won't take another quarterback in this class", "redshirt this year, start next year" are never held, believed, judged or remembered.
- The cause: each promise is a hand-built kind with its own judge, due day, words, belief, ledger test and lines. `PromiseKind::` is on 323 lines in 56 files, so each new promise has needed its own build (usage, the draft, help, captain, your word on his work), and the long tail of real promises never gets one.

## 3. What it does

Any promise you make, typed in a talk or built on a card, becomes parts the world checks against facts it already keeps. The person believes it as much as he would, judges it by what he can see, comes to you when it slips, and reacts when you keep or break it, with the costs today's promises have.

| Seat | You say | The game checks |
|---|---|---|
| HS | To a sophomore: "You'll start at quarterback, and you'll have a Division I offer by signing day." | His starts at quarterback over the season's games; Division I offers by signing day (colleges decide, so the blame is shared) |
| HS | To a sophomore: "You'll play both ways this year." | His snaps on offense and on defense, game by game |
| HS | To a college coach: "He'll qualify academically." | His grades and eligibility when he signs |
| HS | To his mother: "He'll graduate on time." | His graduation by the end of his senior year |
| College | To a recruit: "Coach Smith is your OC all four years." | Smith in that job every day through the end of his last season |
| College | To a receiver: "Coach Davis stays as your position coach." | Davis in that job every day through next season |
| College | To a linebacker: "We're going to a 4-3 and you're our Mike." | The front you run next season, then his spot in games |
| College | To a recruit: "Redshirt this year, start next year." | Four games or fewer this season (the 2018 rule), then a start over next season's games |
| College | To a starter: "Your revenue share doubles next year." | What your school pays him next season against this one, on the NIL desk's numbers |
| College | To a quarterback: "We won't sign another quarterback in this class." | Your quarterback signings, high school and transfers, until the class closes |
| College | To a starter: "We won't take a transfer at your spot this winter." | Your portal signings at his position in the winter window |
| College | To a recruit: "You'll get first-team reps all spring." | His practice group every week of spring ball |
| College | To a booster: "Your son gets a walk-on spot." | His roster spot at fall camp |
| NFL | To your quarterback: "We won't take a quarterback in the first round." | Your club's first-round pick at quarterback this year |
| NFL | To a free agent: "We won't sign a veteran at your spot." | Your signings at his position this league year |
| NFL | To a veteran: "If we're out of it at the deadline, we'll trade you to a contender." | A condition on your record at the deadline, then a trade to a team over .500 by it |
| NFL | To a veteran: "If we don't extend you, we'll cut you before free agency." | A release by that date if no extension came |
| NFL | To a veteran: "We'll extend you before camp." | A real offer at his market value by camp, signed or not; if he turns down a fair offer, you're off the hook |
| NFL | To a rookie: "You make the 53." | The roster at the final cutdown |
| Staff | To your DC: "You'll be head coach when I leave." | Who the school hires after you (the AD decides, so the blame is shared) |

Real anchors: about half of FBS offensive coordinator jobs changed hands in 2023-24, and 63 did in 2022-23 (FootballScoop, On3), so a sharp family won't fully buy "Coach Smith stays four years". In 2015 Roquan Smith reopened his recruitment when UCLA's defensive coordinator left for the Falcons. Kirk Cousins said he felt misled when Atlanta took Michael Penix Jr. eighth in 2024, a month after signing him.

AI staffs do the same (P2's rule, agreed 2026-11-13: AI staffs make and keep promises by the same rules). A rival can sell a recruit on his coordinator staying, lose the coordinator in December, and then lose the kid to the portal.

## 4. One shape for every promise

A promise is one or more parts. Each part says:

- **About**: him, a named person (a teammate, a coach, his brother), your team, your class, you.
- **What**: a fact from the catalogue (section 5).
- **The mark**: is, isn't, at least, at most, one of.
- **When it's judged**: on a day or an event (the opener, signing day, the draft's last night, the captains' vote); every day through a window (it breaks the day it turns false); over games (3 of every 4 he's healthy for, P1's rule); by a day (true once by then); on the season's record (N2's season terms).
- **His side**: anything in the catalogue about him (grades, weight, conduct, practice, a stat line, "you commit by Friday"), as P1's conditions are now. A conditional promise ("if you play well in camp, you'll get a chance", sent here by the talk arguments design, section 6) is his side plus a part. Exploding offers (GAPS, its own lane) can use his side too.
- **What pauses or ends it**: his injury pauses a playing-time part (as now); he leaves on his own and it lapses (as now); the person it's about dies or retires for his health and it lapses.
- **In writing** and **said in public** (as now).
- **Your own words**, kept beside it (about 200 characters), so his memory, his lines and your ledger can quote you ("You said: ...").

The plain words on the card and the ledger come from the parts ("Jim Smith is your offensive coordinator every day through the 2029 season."), so nothing is forced into a kind's wording. A plan of several parts is one promise. Each part is judged on its own day, and a broken part costs by its weight.

## 5. The catalogue of facts

One entry per fact the world keeps. Each entry says:

- how to read it on a day;
- who it can be about, and at which levels and seats;
- **who sees it**: anyone (staff moves, signings, the draft), him (his pay, his practice group, his snaps), the room (captains), your staff only (the depth chart, the draft board), nobody. A promise is judged only on what he can see, as P1 does for the chart (Cain, 2026-11-13: no player sees the depth chart);
- **who controls it**: you (your chart, your signings, your NIL desk, firing a coach), shared (a coach can leave, a donor can stall, colleges decide offers), outside (a rule change);
- **which of his wants it touches** (N1's wants: role, money, security, development, academics, scheme, family, place, draft, career) and how much;
- **how likely it is**, from the world's own history and today's state (section 7);
- **what keeps it**: a plan setting (as usage promises have), or the screen action that would break it, whose confirm card names the promise ("Firing Jim Smith breaks your word to Tate, Brooks and Jones");
- its words.

A new promise needs, at most, a new entry, and every entry serves every promise and every person after it.

What the world keeps today, from a check of the code (each entry confirmed in the build):

| Fact | Kept today | Where |
|---|---|---|
| His snaps, starts, touches, spot, package, downs, special teams, freedom at the line, run family | Yes | the 35 usage measures (`usage.rs`) |
| His season line, honors, the team's wins, playoffs, title and rank | Yes | season terms (`terms.rs`) |
| His practice group | Yes | `seen.rs` |
| His position | Yes | `PromiseKind::Position` |
| Captains | Yes | `PromiseKind::Captain` |
| Your job | Yes | `PromiseKind::Stay` |
| The draft: who took whom, in which round | Yes | `PromiseKind::Draft` |
| Your club's new starters by position | Yes | `PromiseKind::Help` |
| His individual work (projects, focus) | Yes | `PromiseKind::Work` |
| A college's coordinators and position coaches | Yes | `Program.oc`, `dc`, `position_coaches` |
| An NFL club's head coach and coordinators | Yes | NFL clubs keep HC, OC, DC |
| The systems a team runs (offense, front, coverage) | Yes | `world/systems.rs`, `Installed` |
| Redshirt, games a season, early enrollment, his eligibility clock | Yes | `redshirt_used`, `roads` |
| NIL and revenue share paid to him | Yes | `nil_income`, the NIL desk |
| Grades, academic eligibility, graduation | Yes | `gpa`, `cal.graduated` |
| Walk-on, scholarship, a protected roster spot (House) | Yes | `walk_on`, `designated` |
| Offers to a recruit (his brother too), signings by position | Yes | recruiting |
| Rooms and their levels | Yes | Capital, `Program.campus` |
| Arrests, cases, rulings, team rules broken | Yes | courts, team rules |
| Injuries, days out, playing hurt | Yes | injuries, EG1 |
| Contracts, tags, extensions, trades, releases, the 53 | Yes | section 5 (the NFL) |
| Time away, your talks and contacts with him | Yes | `life::grant_leave`, the talk calendar |
| Jersey numbers | No (only retired numbers, in stories) | missing |
| NFL position coaches | No (not kept as people; GAPS already) | missing |
| A tutor assigned to him | No (words only) | missing |
| His major as a choice he keeps | No (drawn for talks) | missing |
| A second sport | No | missing |
| An alum coming to work with him | No | missing |

## 6. Reading your words, the card and the builder

**With a key**, the ear already reads every promise (lane 9, v3's promise act). Its schema gets the shape: the fact as a catalogue key from its fixed, cached rules (as the usage reader gets `MEASURES`), the mark and number, the window, his side, in writing. No extra call: the rules grow by the catalogue and stay cached. The game checks the reading (the fact fits him and your seat, the dates make sense) and builds the promise. The ear decides nothing else (as now). A vague mark ("a lot of carries", "soon", "a chance") is read to a number, and a big ego hears it bigger (P1's ego reading), so the card shows what he heard. The talk arguments design reads a line's arguments and its promise apart (its section 7); this design owns the promise.

A line that names nothing the catalogue keeps comes back as "no fact" with a short label ("his jersey number"). Section 10 says what happens then.

**The confirm card.** A promise binds you, so it asks first (as now). It shows the promise in plain words, what it's judged on and when, whether he can see it, your staff's read of how he takes it (in words, never a number) and what breaking it would cost, in words. "Change it" opens the builder filled in.

**The builder** makes the same promise by hand: pick a fact (only the ones that fit him at your seat today), the mark, the window, his side, in writing. It fixes a misread, and it's how you make a custom promise with no key. Any promise can also go into a deal as a give (N3's `meets` reads it).

## 7. Belief and how much he cares

P1's formula stays: (0.25 + 0.45 x trust + 0.30 x record) x likely x past x ear x shape (from 2026-12-12 good faith first: `docs/design/promises.md`, "Changed 2026-12-12"). Two parts read the catalogue.

- **Likely, as he reads it.** Each fact's own odds, from the world's own history and today's state: a coordinator staying a year (the world's own rate for his job and level, lower when he's hot, `staff::hotness`, and when you're on the hot seat); a system staying (its installer staying); a signing you control (high, unless a man at his spot has already committed in public); money you control (your room under the cap); graduation (his grades); a room by a date (the drive's stage); the draft (his projection, as built). He doesn't read the true odds: a pro or a man with an agent reads close to them, and a 17-year-old without a sharp parent mostly takes your word. Proposed, not confirmed: likely as he reads it = 0.85 + savvy x (true odds - 0.85), savvy 0.3 for a high school kid on his own, 0.6 with a sharp parent or trainer or for your own player from his third year, 0.9 for a pro or a man with an agent.
- **How much he cares** (the pull and the cost), from his wants as N3's `meets` does now. A coach staying reads his bond with that coach (closeness, coach bonds) and whether it's his position coach or coordinator. A system staying reads his fit in it (SF11's `fit_at`). Money reads his money want. A signing at his spot reads his role.
- **Rivals' words.** A recruit weighs your promise against rivals' promises on the same fact (P2's case), and a sharp one asks you to match ("Alabama says their OC is staying").
- **Two promises that can't both be kept** (the start promised to two quarterbacks; a coordinator staying while his replacement is promised the job): P1's rule made general. When either man finds out (friends, a leak), both beliefs halve and your room name drops.

## 8. Judging, blame and what he does

Each Monday every open promise reads its state (on track, behind, owed, missed, paused, waiting; P1). A part judged every day through a window is read every morning. Your ledger shows any promise with where it stands and why (J5's `standing`). Kept and broken cost what P1's do (`settle`), times how much he cares, and by blame (proposed, not confirmed):

- in your control: the full cost;
- shared: 0.6 of it;
- outside: 0.3;
- you told him straight before it broke (P1's "the real reason"): half.

A promise already broken when you said it (your OC had already taken the Falcons job) is a lie, judged the day he sees it at a lie's cost (the truth check typed promises use now). An AI coach who knows his coordinator is leaving can still promise he stays if he isn't careful, and found out, it costs the same.

Everything P1 does today works on any promise: he asks to see you when it's behind or owed, his portal lean takes the pull, his friends and the room hear it, your three names move (room, trail, agents), and rivals' recruiters hold your broken word against you through your trail name. The voice and "You and the coach" (`between.rs`) list every promise with where it stands, as Cain's rule for talks asks.

He also asks for promises (N1's wants): a man whose top want a fact can meet, and who doubts it, asks ("Is Coach Smith staying?"). P1's follow-ups ("by when?", "in writing?", "what do I have to do?") and your answers (take it back, a later date, a condition, the real reason, in writing) work on any promise.

## 9. Reasons: a broken promise judged person by person (agreed, question 3)

Cain's rule, read into the design (the rule is his; the sizes are proposed, not confirmed):

1. **Vague words are a promise of care.** "We'll take care of him" makes no part to check and pulls no more than a pitch, but going plainly against it later with no reason costs what breaking any promise costs (P1's `settle`). This replaces agreed item 9 (2026-11-14) for vague words: they are no longer a talking point that never costs.
2. **Whoever heard it judges it.** Words to his mother are her promise too. She judges it herself, from her own memory of you (parents and guardians already have a steady key, drawn traits and trust in `folk.mine`, the talk arguments design, section 7; a recruit's family has its standing in Ground's stores, `ground::stores::family_trust`). He judges it himself.
3. **A reason is something he did before your act**: conduct (cases, rulings, team rules broken, suspensions), effort (your staff's flag on his effort, missed workouts), progress (no growth, behind your staff's marks for his level, the roster calls' read), grades (ineligibility).
4. **Each person weighs the reason by what they can see.** Public facts (an arrest, a suspension) everyone sees. What happens in practice the room sees. Your staff's reads only you see, unless you tell the person, before or after the act (P1's "the real reason", made general). His mother also hears his side, which plays his part down as far as he's honest.
5. **And by who they are.** He weighs his own fault the way he takes his trouble today (owns it, plays it down, denies it, defiant: `talk_points::stance`), so a man with a big ego rarely agrees. A teammate who saw him coast thinks it's fair.
6. **A good reason shrinks the cost, but never to nothing for the one you promised** ("somewhat justified"). Proposed, not confirmed: the cost x (1 - 0.8 x how justified it looks to that person).
7. **It covers every promise, not only vague words.** Every promise carries an unwritten "as long as you do your part". Benching your promised starter after a suspension is fair; benching him because you like the transfer better isn't. P1's written conditions already release you; this adds the unwritten ones. One piece already works this way: an NFL release for his own conduct closes a promise of his place quietly (`talks::let_go`).
8. **The trail hears the story the way it's told.** Your name with recruits' families moves by how justified it looked to the family telling it.

Example: you told Marcus's mother "we'll take care of him." In his second year you cut his revenue share.

| Why you cut it | Marcus | His mother | The team |
|---|---|---|---|
| No reason | A broken promise | A broken promise, and other families hear it | "Coach doesn't keep his word" |
| He broke team rules twice and skipped workouts | Blames you anyway (big ego) | Mostly fair, if it was public or you told her | Saw it, shrugs |
| He just hasn't gotten better | Doesn't believe it | Fair only if you showed her | Sees some of it in practice |

## 10. What it can't check

- **Real, but the world doesn't keep it** ("you'll wear #1", "you can play baseball in the spring", "an alum will come work with you in July"): no promise, a talking point, as agreed item 9 says. "Heard as" names what's missing ("the game doesn't keep jersey numbers"). The game counts each one in a list of missing facts kept with your save, so the facts people promise most can be added later, each in its own small lane.
- **He can't see it** ("you're second on our board"): judged only on what he can see (the draft itself), as P1 judges the chart.
- **Vague words**: section 9.

## 11. One machine for every promise (agreed, question 2)

Each built kind becomes a catalogue entry with its own judge kept as the fact's reader: a start, a role, his place, a transfer's and a recruit's promises, the draft, help, captain, work, usage terms, season terms, a booster's wants, a raise. A test plays a small world's built promises through both paths and checks every judged promise matches. After that, new promises never add a kind, and a change (such as section 9's reasons) is built once for every promise.

The college money promise is the one that changes: it becomes "what the school pays him next season", so it can be kept.

## 12. AI staffs, levels, eras, lines, saves

- **AI staffs**: P2's rules on the same catalogue. An AI head coach sells what the recruit wants most, the strongest promise his read puts at 0.7 or more (or a stretch if he isn't careful), judged on the same facts with the same costs, reasons and the same burned rule.
- **Levels and eras**: what can be put in writing follows the level's rules: a revenue-share contract term at college from July 2025 (schools pay players under contracts that can carry buyouts), a contract clause in the NFL (incentives, no-trade), a stronger word anywhere else. In writing at college, a money term is paid by the NIL desk on its date. A promise the era's rules forbid (pay from the school before July 2025, money for a recruit before NIL in July 2021, a job for his parent, an NFL club promising another club's player before the negotiating window) is still a promise to him; the card says it's against the rules. The layer that could find it isn't built (GAPS).
- **Lines with no key**: with a key the voice speaks from the promise's words and standing. With no key, new bank parts by family (role, staff, scheme, money, academics, roster, future, health, family, place) and moment (heard, asks, slipping, kept, broken, the real reason, a reason he doesn't accept), with the promise's words as a fact (`{promise}`): about 70 parts in one line bank run. Recruiting lines follow the bank's rules as they do now. Built in PW5 (section 21).
- **Saves and memory**: a part is a few dozen bytes, your words up to about 200. Catalogue keys are stable codes (as `Topic::code` keeps talk points), so a reordered catalogue keeps old saves, and a save from before keeps its promises.
- **Cost**: no extra AI call. The ear's rules grow by the catalogue and stay cached.

## 13. How it's measured

- **The same results.** Lane PW3's test: every built promise judged the same through both paths on a small world.
- **The world.** `promise_check` on a small world: AI staffs' promises by kind of fact, how often each is kept against the world's own rates (a coordinator-stays promise kept about as often as the world's coordinators stay), and the portal total kept at real, as staff urgency kept it.
- **The ear.** Cain's own lines join the ear audit's check lines (the Shipman visit, the kicker's field goal line, "if you play well in camp, you'll get a chance"), each read to the right parts or to "no fact".
- **Reasons.** Unit tests: the same cut with no reason, with public trouble, with trouble only your staff saw (told and not told), each judged by him, his mother and the room.

## 14. Lanes

Each lane in its own thread. Proposed, not confirmed: the split and the order.

| Lane | Scope | After |
|---|---|---|
| PW1 | The shape, the catalogue over the facts kept today, the judge, the ledger rows, the builder, the confirm card, the warnings on screen actions, section 9's reasons | First |
| PW2 | The ear reads any promise into the shape; "no fact" answers and the missing facts list | PW1, and talk arguments WA1 (both change the ear's reading) |
| PW3 | The built kinds become entries, with the matching test; the college money promise fixed | PW1 |
| PW4 | AI staffs and people asking for promises on the catalogue; `promise_check` | PW3 |
| PW5 | The bank parts for no-key play | PW2 |

## 15. Proposed, not confirmed

Every size above: savvy (0.3, 0.6, 0.9) and the 0.85 base in likely as he reads it; blame (shared 0.6, outside 0.3, told straight half); a good reason's 0.8 at most; your words kept to about 200 characters; about 70 bank parts; the lanes' split and order. The catalogue's first entries are the facts kept today (section 5); each missing fact is its own small lane when wanted.

## 17. PW1, built (2026-12-10)

Cain's go 2026-12-09 ("start with PW1-PW5"). Code in `crates/afm-engine/src/world/folk/parts/`, on lane P1's promise (`PromiseKind::Parts`). The picks below are Claude's, proposed, not confirmed:

1. **Twenty facts** in the first catalogue (the reference page lists them). Left out for now, each a missing fact: a brother's offer (a brother is not a person in the world), a redshirt year (no season-level read of it), an NFL club's free agent signings in the signings fact (it counts draft picks only).
2. **Each part settles on its own day** by its weight's share; the promise closes when every part is judged (broken if any part broke).
3. **A fact you control that isn't so today** ("he'll play safety", "he's on scholarship") opens three weeks on, or at next season's start for a recruit; one outside your hands that isn't so today is a lie on the day you say it.
4. **A promise of care breaks** on a cut, a release, a trade or a dismissal, his pay cut below 0.8 of what he had on July's money year, or his scholarship taken; it lapses quietly after 5 years.
5. **His family heard it** in a family call, a parents' meeting, a home visit or an official visit's talk: their trust moves with it (0.2 x the cost broken, +0.05 kept).
6. **The reasons** (section 9) read team rulings (0.1 to 1 by the ruling's weight; public once he sat a game), arrests and court cases (0.9, public), your position coach's effort flags (0.4 each, 0.8 at most), your staff's roster call (move on 0.6, over him 0.3) and academic ineligibility (0.8). He weighs your staff's read at 0.35 untold and 0.7 told. The same weighing applies to P1's built kinds broken to a player.
7. **A recruit who never comes** (signed or enrolled elsewhere, or not on your team once its first window opens) closes it quietly, as P1's lapse does.
8. **The card's read** is P1's three bands (believes you, isn't sure, doesn't believe it), never a number.
9. **The warnings** name at most four promises, then how many more; firing the coach who installed a system a promise names says "may break".
10. **His answer in the meeting** uses the bank's `talk.reply.promise` parts (his family's `parents.reply.promise`) with plain lines in code until PW5. Since PW5 (section 21) the family's `promise.heard.*` parts come first.

## 18. PW3, built (2026-12-10)

Built under Cain's proxy (his go 2026-12-09, "start with PW1-PW5"). Code in `crates/afm-engine/src/world/folk/parts/built.rs`; how it works in `docs/reference/how-it-works/people.md`, "The built kinds on the catalogue"; tests in `tests/built_promises.rs`. The picks below are Claude's, proposed, not confirmed:

1. **Nine new facts** for the built kinds the first catalogue lacked: more touches, his place, a transfer's role, a recruit's signing promise, help your club signs, your word on his work, a pro contract, a booster's want and a raise (codes 21-29). The rest reuse PW1's facts: a start, snaps, his position, how you'll use him, the draft, a captaincy, that you'd stay, a college man's money. The nine are made only by their own talks, not on the builder.
2. **Each kind keeps its own judge as its fact's reader**, as section 11 says: a kind over his games reads P1's terms (who he's ahead of, his condition, the injury rule); a captaincy reads the room's vote and his condition; the rest read on their day through the parts' own judge. Its window and day are P1's.
3. **The same results**: the test plays every built kind through the new door and P1's old door (frozen in the test) at a college and an NFL club, on the day they're said, after games and after moves, cuts and transfers, and every verdict and every "holds today" matches. Costs stay P1's for the built kinds. Blame by who controls the fact and how much he cares still apply only to promises in your own words, so no result changes; whether the built kinds should read them too is in `GAPS.md` for Cain.
4. **Two readers made one**: the draft fact reads the built draft rule for every promise (void if another club took him before your first chance by that round, or he went back to school; Cain 2026-11-15), and his position holds only while he's on your team, as the built kind always read it.
5. **The college money promise**: what the school pays him in the money year that starts next July, judged the day after it starts, kept at 1.1 times what he had when you said it or more (`MONEY_RAISE`), or any pay at all if he had none. A save from before carries no mark, so its old money promises read any pay as kept. A pro's contract talk is unchanged.
6. **A man done playing holds you to nothing** and counts as kept, as P1 always judged it (not changed here).

## 19. PW2, built (2026-12-10)

Built under Cain's proxy (his go 2026-12-09, "start with PW1-PW5"). Code in `crates/afm-engine/src/world/folk/parts/heard.rs` and the ear's form in `crates/afm-game/src/live_talk/persona/ear.rs`; how it works in `docs/reference/how-it-works/people.md`, "A typed promise read into parts"; tests in `tests/promise_heard.rs` and `persona/fact_tests.rs`. The picks below are Claude's, proposed, not confirmed:

1. **The built kinds stay the ear's names for what they cover** (a start, a role, touches, ahead of, a position, his place, a contract, that you'd stay, an early chance, no redshirt, usage, the draft, a captaincy), since PW3 put each on the catalogue. Any other promise is the kind `fact` on one of eleven builder facts (practice, snaps, a season line, scholarship, the school's pay, graduates, no trade, a coach stays, a system, signings, a room), `care` for vague words, or `no_fact`. One reading, one part: a line with two promises is two promise acts.
2. **The arguments come from the engine's own lists**, so the ear's form can't drift from what the game reads: positions by short name, a coach by his tag or his job (oc, dc, a room's coach), systems, rooms and season lines by their names.
3. **What the game fills in**: signings with no position named are at his; a system with none named is the offense you run; a share of the snaps said as a percent is a share; "doubles" is twice what the school pays him now (no promise when it pays him nothing); a room with no level is level 3; a season line with no number is no promise.
4. **Said in a room** (a team or position meeting), a promise on a fact is made to each man it covers, in public (double cost broken), as P1's room promises are.
5. **To a recruit**, a promise on a fact is made on the parts machine beside the recruiting desk's pledges (the built kinds); its pull on his recruitment is not built (`GAPS.md`).
6. **Heard as** says "a promise the game can't hold you to" with the reason in words: what the world doesn't keep, a fact that doesn't fit your seat, a coach you don't have.
7. **The missing facts list** keeps up to 40 labels with how often, first and last said; the least said go first. Only `no_fact` readings go on it (a fact that doesn't fit your seat is kept by the world). It's read by the game's `people_promise_missing` and shown nowhere yet.
8. **Cain's lines in the ear's checks**: the Shipman visit (`no_fact`), a coach staying all four years (`coach_job`), no other receiver this class (`signings`), a jersey number (`no_fact`), "if you play well in camp, you'll get a chance" (an early chance, a role or a start) and taking care of a mother's son (`care`). The real-model replay was not run: the line bank key was refused by the API on 2026-12-10.
9. **The older option-card reader** (`say/mod.rs`, scenes that don't play as live talks) still reads the 13 kinds only.

## 20. PW4, built (2026-12-10)

Built under Cain's proxy (his go 2026-12-09, "start with PW1-PW5"). Code in `crates/afm-engine/src/world/folk/ai_promise.rs` and `parts/asks.rs`; how it works in `docs/reference/how-it-works/people.md`, "AI staffs and people asking, on the catalogue"; tests in `tests/ai_promises.rs` and `tests/word_asks.rs`; the measure is `promise_check`. The picks below are Claude's, proposed, not confirmed:

1. **Every AI promise names its catalogue fact**: a recruit's pledge, a transfer's role when he came, a stay meeting's starts, each judged by its own reader on the season's record as before (no result changes for them), and a coach-stays promise on `CoachJob`.
2. **What a recruit wants most** is read from his wants and his family's (`wanting::raw`). A recruit's wants hold no scheme, so the one new sell is his development: that his position coach stays. A kid who weighs his development over his snaps hears it first when the coach's read of it is sure (0.7) or a stretch he takes; else the playing-time kinds, with the same rolls as before.
3. **The window** runs from the sit-down to the end of the kid's first college season. Real pitches say "all four years"; a year and a half keeps the read close to the world's own rate.
4. **The odds** are `catalogue::stay`'s rule read once a season at fall camp (the share of college men in the role who were in their job before the season; heats at every 5th percentile of the role), so a sit-down never walks every coach; x0.8 when the head coach is on the hot seat.
5. **Its pull** on the case: 0.035 (a real role's) x his development want against his top want x 0.5 (most position coaches stay a year anyway) x his belief.
6. **Broken**: read every day, it breaks the day the coach leaves his job; costs P1's sizes x 0.6 (shared: a coach can leave on his own). Before the kid signs, the school's case pull turns negative. A new head coach isn't bound (it lapses), as for every AI promise.
7. **Your players ask** once a year at a college seat, only in a one-on-one with no point's question and no job question: his position coach staying (he weighs development at least as much as snaps, or is close to the man at 0.4; the odds as he reads them under 0.8), or nobody else at his spot (a starter who wants his snaps most, a man at his spot committed). Your promise runs through next season.
8. **Not in this lane**: AI staffs selling a system, no other signing (their recruiting would have to keep it), graduation or money; coach-stays to transfers or at the stay meeting; high school and the NFL; asks with a key; the bank's lines for the asks (PW5).

### PW4's world measure (2026-12-10)

Cain's yes 2026-12-10. `promise_check 0.05 3 587 2100` on main 7756b77, twice: sells on, and `AFM_COACH_WORD=off` (the world before PW4). Stand-in games, about 31 minutes a world on 4 cores.

| | sells on | sells off |
|---|---|---|
| Coach-stays promises said | 3,247 | 0 |
| Judged in the last two seasons: kept, broken, lapsed | 216, 532, 2,443 | |
| Playing-time pledges said to recruits | 2,670 | 2,844 |
| College position coaches staying a year (2025 fall camp) | 65% | 63% |
| Burned players | 1,160 | 4 |
| Coaches with a trail name | 686 (lowest -0.21) | 5 (lowest -0.04) |
| Portal entries 2023, 2024, 2025 | 7,099, 8,730, 8,745 | 7,276, 8,956, 8,811 |
| FBS portal entries 2023, 2024, 2025 | 3,630, 4,735, 4,765 | 3,626, 4,918, 4,817 |

What each line says, and why:

1. **The sell is common.** About one recruit promise in two is now a coach-stays one. It is read first for a kid who weighs his development over his snaps, so it takes 6% of the pledges a kid would have heard before. Real staffs pitch the position coach to nearly every kid like that, so this reads right.
2. **The world's stay rate is near real.** 63-65% of college position coaches keep their job a year. Two worlds part after the first sell, so the 2 points between them are noise.
3. **"Kept 29% of judged" is not a fair read, and too much breaks.** A promise is read every day from the sit-down, and a kid who hasn't signed counts as still the school's. So a coach who leaves before the kid signs breaks the promise to a kid who was going elsewhere anyway: 77% of the promises lapse when the kid signs elsewhere, but every one of them could break first. Kept ones count only kids who came. This also burns those kids and costs the head coach his trail name, so 1,160 players are burned (4 before) and 686 head coaches carry a trail name (5 before), 68 of them below -0.05. A kid whose recruiter leaves before signing day reopens his recruitment; he doesn't call the head coach a liar. The run can't split the 532 broken ones by signed and unsigned.
4. **The portal shows no clear effect.** Sells on has 1-4% fewer FBS entries in 2024 and 2025, about the same in 2023. Two worlds part after the first sell, so this is inside the noise of one seed.
5. **The playing-time kinds all lapse** on stand-in games (no play log), as before PW4. They need an engine world to be judged.

**Cain's pick 2026-12-10 ("No burn before signing"), built the same day:** a coach who leaves before the kid signs ends the pitch (`ai_promise::pitch_ends`). The school's case loses the pull, as before, but nobody is burned and the trail name doesn't move. Burns and trail names start once he signs, so `promise_check`'s kept and broken now read signed kids only, and it counts the ended pitches apart.

Measured again the same night on the same seed (sells on, the new rule; about 22 minutes):

| | before the pick | after |
|---|---|---|
| Coach-stays promises said | 3,247 | 2,994 |
| Judged in the last two seasons: kept, broken, lapsed | 216, 532, 2,443 | 201, 43, 2,706 |
| Kept of judged | 29% | 82% |
| Pitches ended before the kid signed (all three years) | | 3,471 |
| Burned players (4 with no sells) | 1,160 | 193 |
| Coaches with a trail name (5 with no sells) | 686: 68 under -0.05, 63 over 0.05, lowest -0.21 | 560: 5 under -0.05, 120 over 0.05, lowest -0.07 |
| Portal entries 2023, 2024, 2025 | 7,099, 8,730, 8,745 | 7,295, 9,047, 8,516 |
| College position coaches staying a year | 65% | 62% |

Why: a broken promise now needs a kid who signed, so only 43 break in two seasons and 82% of signed kids see it kept. That is above the world's 62% a year because the head coach sells it only when he reads his man as likely to stay, and the window from signing day to the end of the first season holds one winter of moves. Burned players fall to 193, and trail names now lean good (kept +0.04 each). The portal still moves inside one seed's noise (worlds part after the first sell).

## 21. PW5, built (2026-12-11)

Built under Cain's proxy (his go 2026-12-09, "start with PW1-PW5"). Code in `crates/afm-engine/src/world/folk/parts/speak.rs`; the lines in `crates/afm-engine/data/lines/promise_lines_run.txt`, written by `tools/linebank/promises.py` (`run.py --job promises`); how it works in `docs/reference/how-it-works/people.md`, "Promises spoken with no key"; tests in `tests/promise_lines.rs`. The picks below are Claude's, proposed, not confirmed:

1. **Thirteen families**, from a promise's first part that has one: role (his playing time and how you use him), position, captain, place, staff, scheme, money, academics, roster, draft, work (a project or a focus), building and care (vague words). Section 12 named ten; a position, a captaincy, the draft, his work and a building are each their own talk, so the first run's "role" and "future" lines named one of them for all ("you said I'd be a captain" for a start). Section 12's "health" has no catalogue fact, so no promise is about it yet (`GAPS.md`); its "family" is the family's own voice (`promise.*.kin`), not a topic.
2. **109 parts**: his answer to your word by how far he believes it (good, flat, bad: `promise::band`), slipping and kept (not for care, which has no day to slip or keep), broken, the real reason he takes, a reason he doesn't take, his family's answer to your word and their two reasons, and his two asks for your word (PW4's coach stays and no signing at his spot).
3. **Versions asked**: 20 for each heard part, 30 for his family's and for slipping, kept, the reasons and his family's reasons, 36 for broken, 40 for each ask: 2,978 in all, 2,893 kept (97%; every part at 80% or more). After main's one pronoun read (2026-12-11), 13 versions that called you or his agent "he" or "a man" were reworded by hand (`{coach_man}`, `{coach_his}`, `{coach_he}`, or no pronoun), so a woman head coach hears her own words.
4. **The promise as a "would" clause after a verb of saying**, one form for every fact in every voice: his ("you said I'd start this season"), his family's ("he'd start this season") and yours ("that you'd start this season"). Two parts at most, joined by "and"; a season is this season, next season or its year; a day is "October 4" this year, else "May 2028". The writer may only put `{promise}` straight after said, told or promised (`check.py`, `promise_ok`: 81 of the first pool's lines dropped and written again), and outside it a line may not say which promise it was (`promise_neutral`: 162 dropped and written again; a family with one fact may name it, and role may speak of playing time).
5. **Where each moment is said**: his answer when you give your word in a meeting (his family's when they're in front of you), to a Promise move or a promise answering his question in a one-on-one; his ask for your word; his first words on an open promise that slipped or one that broke; his answer to "The real reason" and to the ledger's "Tell him why"; and his words in the note when a promise lands, kept or broken, while he's on your team. The bank's line comes first and the older line is the fallback.
6. **A one-on-one makes your promise before he answers**, so his answer reads the promise he just heard. Same steps, same rolls and costs, only their order.
7. **The real reason he takes** reads the reasons' share as the judge's words do: under 0.6 of a full broken promise's cost is "he knows why"; told and still weighing more is a reason he doesn't take; untold is plain broken.
8. **"Your word" on the fact sheet and in live talks**: a promise in your own words read "your word" on every talking point (`claims::player` used the kind's words, not the promise's), and with a key on his card's promise item and in "Heard as" ("stung on your word", `persona/talk/items.rs`). Now each reads the promise's own words, and he asks it in his own ("You told me I'd start this season, Coach. Is that still happening?"). The built kinds keep their words on the fact sheet; on the live talk's items a built promise that carries its own words (a college money promise, a usage promise) now shows them.
9. **The real reason on a promise in your own words** (a result change, small): in the talk when a promise slips, "The real reason" closed a promise of parts at no cost, since P1's judge doesn't read parts. Now he is told, as with the ledger's "Tell him why", and the promise stays open, weighed by the reasons when it breaks. Taken under the proxy as a plain bug.
10. **Writer and checker**: Haiku 5.5 writes, Sonnet 5.5 checks, as the line bank's top-up (Cain 2026-11-08). $2.83 in all: $1.90 for the first run, $0.93 to write the new families and the lines the second check dropped.
11. **The ear on the real model** (PW2's lines, never run there: the key was refused on 2026-12-10): all six read as labelled on 2026-12-11 (`real_ear_on_the_sets`, the player, recruit and family sets): taking care of a mother's son (`care`), a jersey number (`no_fact`), "if you play well in camp" (an early chance), a coach staying all four years (`coach_job`), the Shipman visit (`no_fact`) and no other receiver this class (`signings`), for under a cent. One older line in the player set missed ("I'm going to have Coach Reyes look at your film before I decide anything", read as a request to another man to evaluate), not PW2's and left to the ear's own audit. Two talks replayed on the real model (`replay_tests`, facet `word`, new: a backup told "You'll start this season" two months ago, due in ten days; and `lampkins`, a built promise): with this lane his card read the promise's own words where it read "your word" in two places, and "Heard as" no longer says "stung on your word"; the built promise's card is unchanged.
12. **Not in this lane** (`GAPS.md`): P1's own promise talk parts (`talk.promise.*`, no bank has them); your answer lines that read `{promise}` as a noun; a kept promise he brings up in a one-on-one; the live talks (with a key, the voice speaks from the promise's words, section 12).

## 16. Sources

- On3, every FBS coordinator change in 2022-23 (63 offensive, 42 defensive): https://www.on3.com/news/coaching-carousel-complete-list-fbs-coordinator-changes-2022-23
- FootballScoop, FBS offensive coordinator tracker 2023-24 (about half the jobs): https://www.footballscoop.com/fbs-offensive-coordinator-tracker-2023-24
- Roquan Smith and UCLA, 2015: https://m.washingtontimes.com/news/2015/feb/11/snyder-truth-advertising-needed-when-it-comes-coll/ and https://www.ajc.com/2015/02/06/the-dark-side-of-recruiting-right-after-signing-day/
- Revenue-share contracts and buyouts from July 2025: https://frontofficesports.com/how-college-athlete-buyouts-could-work-in-the-revenue-sharing-era/
- Cousins and Penix, 2024: https://www.si.com/nfl/kirk-cousins-michael-penix-comments and https://sports.yahoo.com/kirk-cousins-reportedly-given-no-022612085.html

## 22. A yes to a star, built (2026-12-31)

Built under the night's proxy, sizes proposed, not confirmed. A star who asks for something and gets a yes now holds you to it. Code in `world/folk/star.rs`; how it works in `docs/reference/how-it-works/people.md`, "A star's ask, and your yes". The picks:

1. **What he asks for reads his spot and his place**, so every yes is about something the world can count: a start, touches, throws, audibles, stunts, blitzes, man coverage. A man whose ask can't be counted (a safety, a lineman, a high school defender) asks for your word that the job is his.
2. **The coordinator gone** is a promise that he isn't in the job by the next opener, or by 30 days after the season when that is close. With no coordinator, it is today's system gone by the next install.
3. **Your plan isn't touched.** The setting that would keep it is there and off.
4. **Halfway promises nothing**: a voice in the plan is no fact the world keeps.
5. **Two words on how you'll use one man both stand** when they are about different things.
