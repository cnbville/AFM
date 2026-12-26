# Open development (Gen 2): how it works today

Written with the lane that built it, over main at 27a0c32ab on 2026-12-25. The focus menu and the projection card over main 5207113c the same day, before it merged. "What he does is what he becomes" with its own lane, over main at 7f4fe1f6 on 2026-12-26. Whom he faces in practice, Physicality from his own hits, drills that go stale and learning without coachability: the lane after it, the same day.

Cain's Gen 2 player development. A choice at the start of a career, off by default. Cain's growth decisions of 2026-12-24 (what a year teaches, why two players grow apart), the design and its evidence: `docs/design/gen-2-decisions.md` and `docs/design/gen-2/`. Everything a standard career does is on [development.md](development.md), [progression.md](progression.md) and [training.md](training.md).

## Quick answers

- How do I turn it on? In New career, on Your coaching style: Player development, Open development. It holds for every team in that career and can't be changed later (`app/ui/pregame.js`; `crates/afm-game/src/setup.rs`, `development_choice`, `development_at_start`).
- Can an old save use it? No. A save keeps the rule it was started with; a career without the field is a standard one (`world/seat.rs`, `Career.open_development`, `World::open_development`).
- Which worlds can start one? Any world with weekly practice. A trial world built with the yearly step says no (`crates/afm-game/src/setup.rs`, `development_choice`).
- Which skills are open? 56: every rating that isn't physical, without Arm Strength, Kick Power and Punt Power (`open_learning.rs`, `teachable`). Coaches drill 50 of them (`drilled`).
- Which can't be drilled? Six: Composure, Toughness, Discipline, Motor, Competitiveness and Physicality. They move with what he goes through, and no focus goes on them (`open_learning.rs`, `lived`; `training/lived.rs`; "The six no drill moves", below).
- Where does a 14-year-old's skill come from? His past, his body and his own feel for the game, all in his ratings from day one (`roots.rs`; "Where a boy starts", below).
- Does anybody read a hidden number? No. Draft boards, stars, offers, the portal and every projection read a forecast of what he can become (`outlook.rs`; "What others see in him", below).
- Do those skills have a ceiling? No personal one. The only bound is the scale's own, and each point costs more work from 70 up: 1.4 times as much at 80, about twice at 90 and 2.6 times at 99, so only a man's life's work gets there (`open_learning.rs`, `cost`, `RATING_BOUND`).
- What about the body? The 9 physical ratings and the 3 powers keep the body model: ceilings, the weight room, body projects and age (`development.rs`, `develop_season`; `training/instruction.rs`, `physical_focus`).
- What makes a drilled skill grow? What he does on the field, first of all: the plays he runs in games and practice decide which skills grow ("What he does is what he becomes", below). A focus comes on top. His coaches and his own hours set how fast all of it lands. No dice (`training/jobs.rs`, `Uses`; `training/instruction.rs`, `apply`, `skill_week`; `training/mod.rs`, `reps_land`).
- Does a player's role change who he becomes? Yes, it is what drives his growth. A back who runs inside builds Leg Drive and Vision, a back who runs routes and catches builds his hands and his routes, and what a man never does goes backward (`training/jobs.rs`, `teaches`, `uses`).
- How much is there to learn in a year? Practice, meetings and film are worth about 5 points of work a year in each skill his position is taught, for a typical college man of 20 who does what the usual man at his spot does. The skills taught are the ones his rating counts, and the few his games ask for beside them (a receiver's Run Blocking, Hand Use and Leg Drive, a quarterback's Ball Carrier Vision and Leg Drive, a tight end's Elusiveness; `open_learning.rs`, `taught_at`, `BESIDES`). The year is worth most at corner, tight end and edge, least for a kicker or a snapper (`open_learning.rs`, `EVERYDAY_YEAR`, `SPOT_YEAR`). A job is made of few skills or many, and a skill already good costs more to raise, so on the same work the spots drifted apart; now a year adds what it does there in a standard career.
- What does a focus add? One period of 30 minutes a week, 4.6 points of work a year on one skill, on top of what his plays teach him; two share it. It takes a skill from 45 to about 70 in four college years, two at once each to about 62 (`open_learning.rs`, `FOCUS_YEAR`, `FOCUS_MINUTES`). The same drill pays less every week and rest brings it back ("The same drill goes stale", below).
- Does coachability make him learn faster? No. Nothing he is born with sets how fast he learns: his coaches, his own hours, his snaps and what he does on the field do. Every learning formula asks `Player::takes_teaching`, which is 10 for everybody in an open career (growth, flaws and tools, habits, a poor staff's damage, a focus on his body). His bond with his teacher still adds up to about 4% (`world/folk/bonds.rs`, `coachability_lift`). A flaw's hidden hold on him is gone too (`craft.rs`, `ease`). Coachability is how he behaves: he follows instructions, takes a hard word, settles in, stays out of trouble.
- Does it matter whom he practices against? A little: "Whom he faces", below.
- What does the focus menu offer? Every rating his job uses, the skills his games ask of him beside his rating, and Play Recognition. The six no drill moves stand in a group of their own: pick one and the card says what moves it (`crates/afm-game/src/lane_training.rs`, `focus_options`; `lane_training/craft.rs`, `project`).
- What fades? Every drilled skill his position uses loses 2.5 points of work a year, worked on or not. A hurt man keeps the meetings and film; a man on a mission or in the service has nothing against it (`open_learning.rs`, `FADE_YEAR`; `training/instruction.rs`, `classroom`; `training/week.rs`, `Stage::Away`).
- Does age matter? Full speed through 19, falling fastest from 20 to 24, half of it from 28 (`open_learning.rs`, `PACE`). Each level has its own pace on top, set so that it stands where a standard career puts it: high schools 0.835 (0.795 until 26 December: the boys' own hours count less there now, which left the best of them almost a point weaker), small colleges 1.03, the FCS 1.07, the FBS 1.12 and the pros 1.02 (`pace`).
- Does every skill come at the same age? Through 20, yes. After that reading the game keeps coming for years while hands and feet slow: by 28 everyday work teaches a quarterback's decisions a fifth more than a receiver's routes, and a runner's cuts a fifth less, by how long each one grows in a standard career (`open_learning.rs`, `ripens`, `RIPENS`). So a quarterback is at his best around 30.
- Do his coaches matter? The best staffs of a level teach 20% more than its typical one, the worst 20% less. Each level is its own yardstick: high schools, the FBS, the FCS, the smaller colleges and the NFL (`open_learning.rs`, `teaching`).
- Do his snaps matter? Yes: a starter learns about a quarter more than a man who never plays, all of it in the skills his plays use (`development.rs`, `GrowthCtx::snaps`; `training/mod.rs`, `reps_land`).
- Does his level matter? At a small college (Division II and III, NAIA, junior college) a year leaves him as much less as in a standard career: 28% in the skills games teach most, less in the others (`development.rs`, `level_growth`, `GrowthCtx::snaps`).
- What are his own hours? The film at night and the work after practice, in hours a week, on his Development tab with the reasons. They replace the work ethic number in what he learns: twice the typical hours teach 41% more, half of them 29% less (`training/hours.rs`, `worth`). Between two typical players that is about 6% in high school, 30% at college and 20% in the pros: a boy's habits hardly show while he lives at home, at college the hours are his, and a pro's job brings the lazy ones back toward the rest (`SHOWS`, proposed, not confirmed). So who will work at college shows in nobody's read of a boy (`foreseen`), and the order of a class isn't settled at 14. Typical is the usual man of his own level, read again every Monday (`usual`).
- What moves his own hours? His drive, his job, the man pushing him or ahead of him, his home, his mood, his contract, another sport, your talks and the extra sessions in his plan (`training/hours.rs`, `Cause`, `read`; `training/seat.rs`, `own_hours`).
- Does a slump come back? Yes: what it took from these skills returns over the next year, a little every Monday, whatever he works on (`open_learning.rs`, `Slump`; `player.rs`, `Player.slump`).
- What does a man learn who changes position? The skills only the new spot uses, for three years, toward what the usual man of his level has in them and as far over or under it as he stands in the skills both spots share. How fast depends on how much of the new job he already knows: a corner is a safety long before a receiver is a passer. His staff counts on it when it looks at where he plays best, and so does the forecast of a man who just moved (`new_job.rs`, `PACE` 0.9, `YEARS` 3, `ALIKE`; `athlete.rs`, `fits_moved`; `outlook.rs`, `ratings`; proposed, not confirmed).
- What else takes from them? Age, injuries, an old position's skills and poor teaching take the same points as in a standard career (`development.rs`, "Ageing", "Old skills fade", "Teaching that costs ability").
- What doesn't touch them any more? The yearly growth, veteran learning, spring steps, bowl practices and growth from results: a good or a bad line in the box score moves nothing by itself, the plays behind it already taught him (`development.rs`, `lesson`, `extra_practices`, `spring_jump`; `training/mod.rs`, `deferred`; `results/mod.rs`, `apply_in`).
- Do other teams play by it? Yes. Each of their players learns from his own plays and his staff's system, and his coach drills one skill with him a week, the ones his role uses most of the time, never by a hidden ceiling (`training/instruction.rs`, `drills`, `staff_drill`; `training/week.rs`).
- Can the old game open such a save? No. It is written as format 3, and an older game says the file is newer (`save.rs`, `OPEN_FORMAT_VERSION`). Standard careers and worlds stay format 2.

## The week

- Each Monday is paid once: the career keeps the last Monday paid and each player his own (`world/seat.rs`, `Career.last_instruction`; `player.rs`, `Player.learning`; `open_learning.rs`, `FocusHistory`).
- Work is counted in points: one buys a rating point up to 70, less above it, and fading takes work, not rating points, so a star's last points are the slowest to go (`open_learning.rs`, `cost`, `everyday`).
- A year no calendar plays (a forecast, a class built without weeks) lands its whole teaching and fading at once (`training/instruction.rs`, `usual_work`; `development.rs`, `develop_season`; `training/mod.rs`, `close_year`).
- A field skill needs a period on the schedule that teaches it: individual work, young players' work, one on ones, ball security, kicking stations or routes on air. A mental skill uses film (`training/instruction.rs`, `Instruction::point`).
- What he attended is what he is paid. Out hurt: no field minutes, film still counts. Away: nothing (`training/instruction.rs`, `Instruction::restricted`).
- With one physical priority and one skill, each keeps its half; the order doesn't matter (`training/instruction.rs`, `physical_focus`, `field_minutes`).
- What he did last week is shown as minutes, never as points (`world/seat.rs`, `Career.open_sessions`; `training/instruction.rs`, `Receipt`; `app/ui/screens/training.js`).

## What he does is what he becomes

`training/jobs.rs` (Cain, 2026-12-26: "it's the groundwork of the entire "no ceiling" aspect"; D17 in `docs/design/gen-2-decisions.md`). This is what drives growth in an open career. The rest works on top of it.

- Every snap gives a man one or more kinds of work, read from the play itself (`read`). The losing reps count like the winning ones, and so does the work away from the ball. A play wiped out by a flag never happened. A call, a touchdown or a win alone teaches nothing.

| Spot | Kinds of work (`jobs_at`) |
| --- | --- |
| Quarterback | Dropbacks, short, intermediate and deep throws, play action, dropbacks under pressure, throws on the move, his own runs, option reads and RPOs, handoffs |
| Back | Runs between the tackles, runs to the outside, short yardage, routes against man and against zone, targets, the ball in the open field, pass blocks |
| Receiver | Routes against man and against zone, targets, deep targets, contested targets, the ball in the open field, blocks in space |
| Tight end | A receiver's, and run blocks on the line, pass blocks, bull rushes met |
| Offensive line | Pass blocks, bull rushes met, quick rushes met, zone run blocks, gap run blocks, blocks in space |
| Edge and tackle | Pass rushes, power rushes, speed and finesse rushes, double teams, run snaps, run blocks taken on, tackles tried, drops into coverage |
| Linebacker, corner, safety | Run snaps, run blocks taken on, tackles tried, man coverage, zone coverage, blitzes, throws at his man |
| Kicker, punter | Short kicks, long field goals, kickoffs; open-field punts, punts to pin them |

- Each kind works on its own skills: a run between the tackles on Ball Carrier Vision, Leg Drive, Ball Security and a little Elusiveness, a target on Catching, Route Running and Ball Tracking, a power rush on Power Rush and Hand Use (`teaches`).
- Half of a rusher's craft comes with every rush he makes, power and finesse alike, and the other half with the move he rushes with. The game's rushers stay with their best move more than real ones do (an edge bull rushes on 1% to 60% of his rushes, a real one on about 13% to 34%), so the moves alone would drive two of them too far apart (`teaches`, `Rush`).
- His work is kept on a log: games in full, a practice team snap at a quarter, and 3% off every week, so a season ago counts about a fifth of last week. A new position starts a new log (`Log`, `FADES`; `training/practice.rs`, `PRACTICE_JOBS`; booked in `results/mod.rs`, `world_game`, for every team).
- On the day an open career starts, every college player and every pro gets a log from the last two seasons' books: his carries by gap, his throws, targets and routes, his blocks, his rushes and his coverage, with what his team called and saw, as old as they are by then. So a power back is one on your first morning. Where a defender lined up says how often he had a man of his own: the Mike and the Sam take one on almost 4 in 10 of their coverage snaps, the Will on 1 in 50, a strong safety on 1 in 5 and a free safety on 1 in 20 (`HAS_A_MAN`, read on the engine's games). What no book keeps, such as how often a tackle met a bull rush, stays the usual man's, and a high school boy starts with what his school's system asks of him. A career from before this rule gets the same on its first Monday (`training/jobs/last_season.rs`, `remember`, `work`; `jobs.rs`, `open_day`, `meet_systems`).
- Practice follows his role. What a team's periods ran at a spot stays what it was; each man gets of it by his snaps there and by how often he does that kind of work in his own log, so the power back runs inside and the receiving back is thrown to (`deal`, `role`).
- A man who plays both ways learns both spots, as a small high school's best boys do and the rare college man who starts at receiver and at corner, and so does a kicker who also plays receiver or a receiver who kicks. Each spot has its own log, so the snaps he takes at one never count against the other. A skill both of them use gets the work of both, each beside the usual man at that spot (`Log::times`). What only the other one uses comes from the snaps he takes there and from his part of that room's days: as much as he plays there, without the drills the room does together. Those skills fade by the same part. The other spot is the one he fits best on that side of the ball, the kicker's for a kick and the punter's for a punt (`Log`, `also`; `part`, `spot`, `Second`; `training/instruction.rs`, `second_spots`; `training/mod.rs`, `reps_land`). His Development tab says how often he is there.
- Beside his own snaps stand 120 of what his staff's system asks of the usual man at his spot, so a man who hasn't played yet learns what the practice week of that system teaches, and a starter's own plays outweigh it after two games (`SYSTEM_SNAPS`, `system`; every Monday, `meet_systems`).
- How much a skill gets depends on how often a snap of his uses it beside the usual man of his level and spot: nothing for a skill he never uses, 0.6 for half as often, 1 for as often, 1.6 for twice as often, 2.3 for four times, and never 4 (`worth`, `MOST`). The research's curve stopped at 2 (`docs/design/gen-2/development.md`, E1); why it is 4: `docs/trials/playstyle-growth.md`.
- Games teach only by that. Of a practice week a quarter is the drills his whole room does together, the same for everybody, and the rest follows what he does (`SAME`, `Lesson`). So about four fifths of what a starter learns follows his own plays, three quarters of what a man learns who only practices.
- Football IQ, Communication, Concentration, a snapper's snaps, and Decisions anywhere but at quarterback come with every snap, so they are the same for the whole room.
- The averages of a level don't move: the usual man's numbers and each system's are read on a year of the test league at every level, its games and its practices (high school: games only, since a high school's practice keeps no plays), each week as heavy as the lessons it holds, so that everybody there learns 1 on average in every skill (`crates/afm-engine/data/job_mix.csv`, written by `job_mix fit`; `crates/afm-tools/src/usual_man.rs`).
- His staff's drill follows it too, when you set no focus. One skill a week, in turn and with no dice: each comes up more the more it counts at his spot, the more his role uses it (four times the weeks for twice the use, a fifth for half) and the further it lags behind the others. A power back's weeks go to Ball Carrier Vision, Elusiveness and Leg Drive, a receiving back's to Elusiveness, Ball Carrier Vision and Catching. His Development tab lists them with their share of the weeks (`training/instruction.rs`, `drills`, `staff_drill`, `ROLE`, `BEHIND`; `crates/afm-game/src/lane_training.rs`).
- The forecast others judge him by takes his staff's system and his plays to last three years (`outlook.rs`).
- Your levers: his snaps, his packages, the plays you call, your scheme and his position. His Development tab shows what he does beside most men at his spot and what that teaches him ("His playstyle"; `style`; `crates/afm-game/src/lane_training.rs`, `style_json`; `app/ui/screens/training.js`, `dvStyle`), and a rating's hover says it when it is a tenth or more either way (`crates/afm-game/src/lane_help.rs`, `reasons`).

## Whom he faces

`training/across.rs` (Cain's D04, opposition). A rep teaches most against a man who is a bit better, and it is the same rule for every team at every level.

- How hard his day is: the men across from him against himself, both in points over the level's typical starter at their spot (`over`). By spot: a tackle meets edges, a corner receivers, a back linebackers, safeties and tackles, a passer the whole pass defense (`faces`). A kicker, a punter and a snapper meet nobody.
- What a rep is worth: 0.91 against men 20 points worse, 1.00 at 6 worse, 1.06 as good, 1.10 at 12 better, and past 20 better it falls again, since he loses every time (`rep`).
- It is read against the usual snap of a man as good as he is at his level, in practice and in games apart (`usual`, `MEETS`, read on 96 teams a level of the test league; `worth`). So of two equal men the one who meets better men learns more, no level's average moves and nobody learns less for being good. Read against one number for everybody, as this first was, a star's plays taught him 8 to 13% less, since he always meets worse men, and three seasons left a tenth to a quarter fewer stars (`a_star_learns_as_much_as_anybody`).
- Which unit: the ones meet the ones, the next ones each other, the rest each other. In a game week the team periods on this week's opponent are the scout team's: the men who dress meet the young men and the young men meet the men who dress, by the minutes of the plan (`scouts`, `scout_share`; `training/hours.rs`, `line_up`). A room too small for a unit takes the men above it (`Rooms`).
- In games it is the men on the field across from him, snap by snap, in place of the other team's strength, by the spot each plays on that side of the ball (`across::game`; `results/mod.rs`, `faced`, `Man::weight`).
- It works on what his plays teach him and never on the drills of his whole room, meetings, film, his own drill or the weight room (`training/instruction.rs`, `skill_week`).
- The scout team is on the practice film too: in an open career those periods are played starters against young men, on the downs of a usual drive, and each man's work is kept like any practice snap. Nobody is graded on them, so beating boys lifts nobody on the depth chart (`training/practice.rs`, `plan_snaps`, `pair_code`, `against_scouts`).
- It stays small on purpose: 28,970 real signees of 2008 to 2019 were drafted no more often behind a better group across the line. Over four years it is worth up to about a point. Snaps beat opponents: with the same staff a starter against weak men learns more than the third man who meets a great room's starters on every snap (`open_development_snaps_beat_better_opponents`).
- The Development tab names the men he mostly faces under his playstyle (`crates/afm-game/src/lane_training.rs`, `across_words`).

## The same drill goes stale

`open_learning.rs` (Cain's D05, "repeated work should have diminishing returns").

- Each skill he drills on the side has a count: every week takes an eighth off it and adds the part of the 30 minutes he gave it. A week pays the fresh size divided by 1 + count / 16: a new drill 1.2 times the old flat pay in college, about 0.8 after half a year of nothing else, and after eight weeks of rest most of the way back (`freshness`, `STALE`, `FORGETS`, `fresh_pay`).
- One focus for four years still pays what it always did, 45 to about 70. Two side by side stay fresher and end about a point higher each than before. Swapping between two every week wins nothing over both side by side. Three or four in turns stay fresher and add up to an eighth in all, but each of them learns three quarters at most of what a skill in a pair does.
- It holds for your drills, film on a mental skill, the film a hurt man gets and the sessions he gave you his word on. His staff's weekly rotation goes stale the same way, but it mixes a handful of skills, so each stays fresh; it is read against what that usually pays at his level and spot, so the usual man learns what he did before (`training/instruction.rs`, `usual_drill`, `drilled_year`). A focus on his body keeps its own limits.
- Eight skills keep a count with him, saved with his ratings; a ninth takes the place of the one he did least. A career saved before this loads with every drill fresh (`FocusHistory`, `StoredHistory`).
- The Focus card says how fresh a drill is and what a new one would pay, and his position coach writes when one of yours has gone stale (`crates/afm-game/src/lane_training/craft.rs`, `fresh_words`; `training/seat.rs`, `GONE_STALE`).

## His own hours

- The typical man: 3 hours a week in high school, 5 in college, 6 as a pro (`training/hours.rs`, `typical`). He is the usual man of that level as it stands today: every Monday the game reads how driven the men at each level are, and everyone's hours count beside theirs (`usual`, `beside`; `world/seat.rs`, `Career.usual_drive`). The hard workers are the ones who reach college and the NFL, more so with every class that grows up this way, so a man of middling drive puts in less than most up there, and a level learns at its own pace whoever makes it there.
- Each cause is a share, and they multiply: his drive (work ethic, a little professionalism) up to a tenth either way for most boys in high school, up to two thirds more or two fifths less at college, a third either way as a pro; a job +10%; an even fight for it +22%, fading as the gap grows; a long line ahead of him up to -22% for the usual man, less for one with more Competitiveness than his level's usual man (read again every Monday, `usual_fire`), and from half a spread over it he works more, not less (`fire`, `CHIP`, proposed, not confirmed); mood up to 25% either way; the last year of a deal +10%, a big contract -11%; another sport in season -30%; something at home -14 to -26% the week it happens, gone after 90 days (`training/hours.rs`, `read`, `natural`, `homes`).
- Your talks: a yes to "more work on your own" is his word, and the film and extra sessions he really does add two thirds of an hour each (`training/word.rs`, `sworn`; [training.md](training.md), "His word to you on his own work"). Your college player who makes up his mind to do more without giving his word adds a third (half for a man who owns it, an eighth for one who goes through the motions); a challenge adds or costs up to a third by how he takes it. It wears off over ten weeks and never goes past half more (`world/folk/persona/asks.rs`, `own_work`; `world/folk/talks.rs`, `CHALLENGE_WORK`; `training/seat.rs`, `URGE_DAYS`, `URGE_MOST`). See [live-talks.md](live-talks.md), "His own hours".
- Extra film and extra technique in his plan count as an hour each, in the weeks he really does them (`training/seat.rs`, `own_hours`, `does_extra`).
- Every other team's players have them too, by the same causes without talks and extra sessions (`training/week.rs`, `monday`; `training/hours.rs`, `spots`).
- The Development tab shows the hours, what most do and every reason with its hours; the Players table has them as a column (`training/hours.rs`, `reasons`; `crates/afm-game/src/lane_training.rs`, `own_json`; `app/ui/screens/training.js`, `dvHisHours`).

## Hurt players

- Your plan for a hurt man: keep the plan, extra film, or film and lifting for the healthy half of his body (`crates/afm-game/src/lane_training.rs`, `practice_plan`, `recovery`). Other teams use film and lifting (`training/week.rs`).
- The day must free the time: 15 minutes for film, 30 for both, inside the rule book's hours (`training/instruction.rs`, `recovery_slot`).
- A leg injury allows upper-body work, a shoulder or hand injury lower-body work. A back injury allows film. A concussion, a neck injury or an unknown injury allows neither (`training/instruction.rs`, `RecoverySlot::plan`).
- The extra lift moves only the one strength rating, and only at a position whose strength lands by the week. Quarterbacks, receivers, corners, safeties, kickers and punters get film (`training/instruction.rs`, `Makeup::additional`).

## Where a boy starts

`roots.rs` (Cain, 2026-12-24, topic 4: "His past sets his start, and his page tells you"). For every new boy of an open career, right after he is made (`World::learn_openly`, `start`).

- His past: the age he began tackle football (10 on average, a football state's boys up to half a year or so earlier), his youth coaches, a father who played and his other sports, one in the winter and one in the spring at most. Those are the one decision kept on him that his training week and the track meets read too ([training.md](training.md), "Other sports"), made before his start is set. A year of youth football is worth 1 point at 14 in every drilled skill, a father who played in college 1 and in the NFL 2; each other sport costs 1 and teaches 2 in the skills it shares (basketball Ball Tracking, Contested Catch, Body Control and Man Coverage; wrestling Hand Use, Tackling, Block Shedding, Leg Drive and Anchor; baseball Catching, Ball Tracking, Quick Release and Touch; track and the throws share none) (`YEAR`, `FATHER`, `SPORT_COSTS`, `SPORT_TEACHES`, `shares`).
- His body: how grown he is at 14 beside the boys at his spot, 3.4 points a spread. A passer's arm and a kicker's or punter's leg count with it, because the boy who throws or kicks the farthest gets the job and the work (`gifts`). His feel: one simply has better hands, 2.8 points a spread. Of the gap between two boys his body makes about 45%, his feel a third and his past the rest (`BODY`, `FEEL`).
- The past fades: a boy who begins at 14 is about 7 points behind one who began at 7, and about 2 by 21, because the basics come fast (`FADES`, `Past::catches_up`). His feel and his body's part stay.
- The best stand further out: a body past 1.5 spreads counts twice, and a boy more than 9 points ahead gets 60% more of what is over it, because he plays up with older boys. That is where the stars come from (`GROWN`, `FAR`, `PLAYS_UP`).
- The six no drill moves are higher in a boy who is ahead too, Composure least: he has played more and been through more (`follows`).
- A man who switches from another sport starts with no years of football and catches up the same way (`Road::Other`; `World::add_athlete`).
- Everyone who already plays when the career starts gets a past that fits how good he is (`recall`; `World::start_open_development`). A grown man's ratings don't move. A boy still in high school gets what a standard career had coming to him: there the better boy pulls away over his four seasons, here he stands that far ahead at 14 already. So the drilled skills of a boy before his first season move by 55% of how far he stands from the usual boy of his spot and age, less for every season he has played, nothing after the last (`keep_promise`, `TO_COME`, `RUNS_OUT`).
- His page shows it: "Where he comes from", on a high schooler's Overview and later on Career, with the points each part gave him at 14 and what is left (`crates/afm-game/src/lane_core/pages.rs`, `roots`).

## The six no drill moves

`training/lived.rs` (Cain, 2026-12-24, topic 4: "You shape them by what you put him through").

| Rating | What moves it | A typical FBS year through 19 |
| --- | --- | --- |
| Composure | Snaps in a one-score fourth quarter and in playoffs and bowls, the first ones most, times how much of such a game comes down to one man at his spot: 3.5 for a kicker, 3.3 a quarterback, 2.5 a corner, 2 a back or a receiver, 0.6 a safety, 0.3 a lineman or linebacker (`COMES_DOWN_TO`) | 1.7 points |
| Toughness | Practice in pads, games, playing hurt, coming back from four weeks out or more; a second big injury (eight weeks) takes 1.5 | 1.9 |
| Discipline | Growing up, his head coach's rules, what follows a flag or a broken rule | 3.3 |
| Motor | Conditioning and hard practices, the strongest voice in his room | 1.9 |
| Competitiveness | How close the fight for his job is; a younger man with the job | 1.3 |
| Physicality | The hits he gives and takes on his own snaps, and the weight room | 1.9 |

- The higher he plays the more it asks of him: high school 45% of an FBS year, small colleges 79%, FCS 92%, the NFL 2.4 times (`asks`).
- Physicality's year is 0.4 from the weight room and the rest from hits: 0.4 in practice and 0.2 in games in high school and college, the other way round in the NFL, where 14 practices a season are in pads (`LIFTING`, `hits`). The practice part takes the contact in the week's plan times how often his own plays make him hit somebody against the usual man at his spot (`training/jobs.rs`, `contact`); the games' part his snaps times the same. A man who plays both ways is read over all his snaps, not twice (`jobs::uses`). So a back who runs inside ends above one who runs routes, and a starter above a man who watches. A team that never hits in practice keeps the games' part.
- They settle as he grows up: all of it through 19, less every year, nothing from 30, but the biggest moments still reach a veteran at 30% (`settles`, `reaches`). Nothing fades.
- From 15 to 22 the typical man gains 5 to 9 points in each, about 15 in Discipline, as in a standard career (`usual_year`).
- By the week: everybody's on Monday (`week`). By the game: pressure snaps, games played hurt and flags (`game`; `results/mod.rs`, `world_game`, `Man::pressure`). Your ruling on a broken rule (`ruled`; `world/folk/rules.rs`, `carry_out`). The training room every Monday (`training_room`).
- A flag his staff lets go makes the next one likelier; a firm answer teaches him (`learned`, `answer`, which reads the head coach's rule on conduct).
- A club's rules are firm or loose against the typical staff's at its level (`firm`).
- His Development tab shows all six with what moved each this season, and whether it did more or less for him than for most ("What he goes through"; `story`; `app/ui/screens/training.js`, `dvLived`).

## What others see in him

`outlook.rs` (Cain, 2026-12-24, topic 3: "The hidden number goes out of every draft board, star rating, offer and portal read").

- Everything that read a hidden ceiling in a standard career reads a forecast here: his ratings played on with his age, his coaches, his own hours, his snaps and what he does on the field, for three years at his own pace and at the usual one until 28 (`ratings`, `PRIME`, `HIS_YEARS`). A starter is expected to keep 60% of his edge in snaps each year (`KEEPS`), and a man at a small college learns less from games there (`SMALL_YEAR`). How much he improved last season counts too, a fifth of it (`improved`, `LATELY`).
- His body still has the room bodies his age have, by his own frame.
- Scouts misread it: the error is widest for the youngest (`scouting.rs`, `scout_player`).
- In a draft grade his tests have a part of their own, a quarter point for each point his body stands over the usual drafted man's at the spot: nobody can coach speed or size (`tests`, `TESTS`, `TESTED`).
- A draft grade shows its four parts on his page ([draft.md](draft.md), "The December read and declaring").
- Since 2026-12-26 the NFL draft of an open career reads none of this forecast: its grades come from what a man has done ([draft.md](draft.md), "The combined draft grade"). Stars, offers, the portal and everyone else's words still read the forecast.
- Where a staff lines him up reads the same forecast at every spot, each against what a boy of his promise usually shows there: a passer's reads are the furthest from done at 14, a runner's legs already show. That keeps the shares of every position at a standard career's (`athlete.rs`, `fits`, `OPEN_FIT`; held by `tests/open_spots.rs`).

## What it changes elsewhere

- Skill projects end when the career starts, and none can be started: they only raise ceilings. Body projects stay (`progression.rs`; `crates/afm-game/src/setup.rs`, `development_at_start`).
- Lost sharpness (rust) can be won back past an old ceiling (`training/prep.rs`, `shift`, `payable_rust`).
- Drafts, recruiting, stars and the portal read the forecast instead of the hidden ceilings ("What others see in him").
- Nobody on your staff misreads how one of your own men works, since his hours are on his page (`world/scouting/file.rs`, `hints`).
- The truth switch shows the forecast where a standard career shows ceilings, and the in-game editor gives what coaches teach no ceiling, limit, technique knack or aptitude (`crates/afm-game/src/truth.rs`; `world/editor.rs`, `view`).

## Where the knobs are

- `open_learning.rs`: `EVERYDAY_YEAR` 4.75, `SPOT_YEAR` (-1.2 to +0.40 by position), `FOCUS_YEAR` 4.6, `FADE_YEAR` 2.5, `COACHES` 0.2, `RIPENS` 0.2, `FOCUS_MINUTES` 30, `STALE` 16, `FORGETS` 8, `fresh_pay` (1.206 in college), `KNEE` 70, `SCALE` 30, `PACE` (1.06 at 19 to 0.44 at 30), `BESIDES`, `pace`, `teaching`. `athlete.rs`: `OPEN_FIT`.
- `roots.rs`: `YEAR` 1, `FADES` 0.179, `BODY` 3.4, `FEEL` 2.8, `GROWN` 1.5, `FAR` 9, `PLAYS_UP` 0.6, `TO_COME` 0.55, `RUNS_OUT` 1.8, `follows`. `outlook.rs`: `usual_gain`, `LATELY` 0.2, `KEEPS` 0.6, `SMALL_YEAR` 0.135, `TESTS` 0.25. `training/lived.rs`: `usual_year`, `COMES_DOWN_TO`, `asks`, `settles`, `HURT_GAME` 0.12, `COMEBACK` 0.6, `BROKEN` 1.5.
- `training/across.rs`: `faces`, `worth`, `USUAL` 1.055. `training/lived.rs`: `LIFTING` 0.4, `hits`. `training/jobs.rs`: `contact`.
- `training/hours.rs`: `typical`, `natural`, `SHOWS` (0.3, 1.6, 1), `BURIED` -0.25, `CHIP` 0.5, `GROWN` (the usual man's drive at each level once everyone grew up this way, for forecasts), `read`, `takes`, `HOME_DAYS` 90, `MOST` 3, `LEAST` 0.1.
- `training/seat.rs`: `URGE_DAYS` 70, `URGE_MOST` 0.4. `world/folk/persona/asks.rs`: `own_work`. `world/folk/talks.rs`: `CHALLENGE_WORK` 4, `CHALLENGE_MOST` 0.3.
- `training/jobs.rs`: `SAME` 0.25, `MOST` 4 (the curve `worth`), `SYSTEM_SNAPS` 120, `FADES` 0.97, `teaches` (which work trains which skill, and how much), `data/job_mix.csv` (the usual man, measured). `training/practice.rs`: `PRACTICE_JOBS` 0.25.
- `training/instruction.rs`: `DRILLS` (every skill taught at the spot, by its weight there), `BESIDE` 0.015, `ROLE` 3, `BEHIND` 40.
- The sizes behind Cain's answers (45 to about 70 in four years, 2.5 points of fading, 20% by coaches, 20% by own hours, 7 points at 14 for seven years of football and 2 left at 21, the feel a third of the gap, 5 to 9 points from 15 to 22 for the six and about 15 for Discipline) are agreed; the rest is proposed, not confirmed.

## Checks

- `cargo run --release --bin job_mix -- fit [leagues] [seed] [file] [men.csv]`: writes `data/job_mix.csv` again and prints how far a level's regulars differ; every league plays a year of practices and games at all five levels, about 35 minutes on 4 cores for the usual six. Run it and commit the file when the engine calls or plays differently: the usual man changes with it, and the test `the_usual_man_does_what_the_file_says` (`crates/afm-tools-tests/tests/usual_man.rs`) fails until you do. `job_mix world <world file>` reads what a career's own men learn against the usual man (the averages should stand at 1).
- `open_check` takes `engine` as its seventh argument: every game on the match engine, so each man learns from his own plays; `AFM_PLAYSTYLE=off` plays the same world with everybody learning the same.
- `training::jobs::tests`, `open_learning::tests`, `training::instruction::tests`, `training::hours::tests`, `roots::tests`, `training::lived::tests`, `training::across::tests`, `tests::training::the_scout_team_gives_the_opponents_looks`, `crates/afm-game/src/open_development_tests.rs`; `tools/gen2-career-smoke.py`, `tools/gen2-injury-report.py`, `tools/gen2-ui-smoke.mjs`.
- `cargo run --release -p afm-game --bin open_check -- <world file> <standard|open> <seasons> [csv]`: the same world played on under each rule, with how good players are by level and age every January, their yearly gains and how far the forecast of each man's prime moved on the year (it should hold).
- `cargo run --release --bin open_class -- [size] [seed]`: a class of 250,000 grown both ways side by side: how good they are at every age, how many stand out, the six, the skills by the age a boy began, and the draft.
- `cargo run --release --bin positions -- [size] [seed] open`: the bodies an open career's class sends to the draft beside the real combine.
- `AFM_OPEN_LEAGUE=1` with `match_check` (or any tool on the test league): the same league with its men taken from an open career's class, as good at every place on the depth chart, to see that their games still look real (`crates/afm-tools/src/league.rs`, `pool`).

## Related pages

- [development.md](development.md), [progression.md](progression.md), [training.md](training.md), [injuries.md](injuries.md), [saves.md](saves.md).
