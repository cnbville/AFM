# Your coach's life

Design, 2026-12-05, thread "Design a personal player HUD". Cain started it asking for a personal, Sims-like layer: "I'm missing a personal HUD, an informal HUD. Something that borders "Sims" type of behaviour, something that adds an personal Layer." Then: "so to be clear, this is about making me, the HC feel like a human. Meeting my future wife, going on dates. Have it gently influence how i coach, behind every great person is a good partner type of intention."

Cain agreed to the problem ("i agree on principle, feeling liek there is one more layer we could take"), then to the three deeper layers ("agree"), then to the proposal and all five questions ("agree on all"), then to the lanes ("agreed, start building when it's the right time"), all on 2026-12-05. Every size is open: proposed, not confirmed, until a build measures it. Cain confirmed CL7's family pull sizes (picks 9, 11 and 12) on 2026-12-10, after its world measure (`docs/trials/cl7-family-moves.md`). Lanes CL1-CL7 and CS1 (the You page) built 2026-12-07 and 08.

This design never touches your coach's ratings. Cain is designing those himself (`docs/design/coach-ratings-earned.md` is the old attempt). Home reaches work only through your stress, your energy and your time.

## What it does in the game

You're 34, single, and just took the defensive coordinator job at Iowa State. In August a staff wife has you over for dinner and you meet Megan, a nurse in Ames. You ask her out. Each date costs an evening, and in season you don't have many. Some weeks you cancel, and she notices. By the next June you're engaged, and you marry in the offseason, the way coaches do. Two years later she's at the home opener with your daughter. After a 31-3 loss you get home, she's waited up, and the next morning you start the week with less stress than you came home with. Then you take a head job in Texas. Her career, her friends in Ames and your daughter's school all weigh on that move, and you hear it from her in her own words.

## The problem (agreed)

What the game had on 2026-12-05:
- **Your profile** is filled in once at setup and never changes: married or single, a spouse's name, children's names and birth years, hometown, roots, how you grew up (`world/seat.rs`, `Profile`).
- **The household** is one hidden mood, 0 to 1. A move costs it and years in one place bring it back. It writes a few notes a year (a child starts kindergarten or high school, a child graduates, and in November an unhappy spouse "wants to talk about how long you'll stay"), and each job offer says what the family thinks (`world/front_office/market.rs`, `FamilyLife`, `family_mood_words`). The scoreboard keeps the family's year to stay (`docs/reference/how-it-works/scoreboard.md`).
- **Players hear about your family** when you open up in a personal talk (`world/folk/persona/home.rs`, `your_life`, `common`).

What was missing:
1. Nothing changes. A single coach stays single for his career, and a spouse is only a name and a mood number.
2. Work never reaches home. A 90-hour week in November costs the family nothing.
3. Home never reaches work. The household mood counts only when you weigh a job offer.
4. You aren't a person day to day. AI head coaches and coordinators have health scares and burnout, but the weekly roll skips you (`world/folk/life.rs`, `coaches_week`).
5. Nowhere to see yourself as a person.

The deeper layers (agreed):
1. **You aren't a person in the game, only a professional.** Players have mood, stability, traits, life events and ties. You have ratings and a reputation. The people design says "You have no hidden traits: you make the choices" (`docs/design/people.md`, topic 15), so nothing in you can feel a partner, a date or a hard week. This is the root.
2. **Home and the program aren't separate in real coaching.** Coaches' spouses host team dinners, sit with recruits' mothers on official visits and run the staff spouses' circle, and a coach's son ends up on his roster. In AFM your family never touches the program.
3. **You have no people of your own outside the job.** No parents, old friends or old teammates. Your whole network is professional (contacts, favours, bosses).

Why it happened: the people design (2026-10-19, topic 13, "Your own life") planned the same life for you as for every coach: a family, events you decide on, health and burnout from your hours. Only the part about moving for a job got built, inside the job market. The profile was built for other systems to read facts from, not as a life that keeps going.

## How real coaches live

- **The hours.** Staffs work 80 to 100 hours a week in season, and some sleep in the building (Joe Gibbs, Dick Vermeil). Home time is what's left.
- **Health.** Urban Meyer stepped away from Florida after chest pains in December 2009. John Fox (heart surgery) and Gary Kubiak (a mini-stroke at halftime) missed weeks in 2013 while interims coached (`docs/design/people.md`, topic 13).
- **Family rules.** When Meyer came back to coaching at Ohio State, his daughter wrote him a contract of family rules, and he signed it.
- **The family in the program.** Official visits often include dinner at the head coach's house, and the coach's spouse spends the evening with the recruit's parents. Players who can't get home for Thanksgiving eat at the coach's house. NFL clubs have spouses' groups that do charity work.
- **Sons on the roster.** High school coaches' sons playing quarterback for their fathers is a common story. Coaching families run through generations (the Bowdens, the Harbaughs), and Iowa wrote targets into Brian Ferentz's contract on his father's staff.
- **Moves.** A child's last years of high school and a spouse's career make coaches turn jobs down or wait. This is built (`market.rs`, the offer's family words).

## The design (agreed)

1. **You get a state.** Three readings of you:
   - stress, from the job, losing and the hot seat;
   - energy, from the hours you work against the rest you get;
   - home, how things are with the people you live with.

   The weekly health roll runs for you too, on topic 13's rules: a few days off, weeks of leave with an interim, your doctor and family pushing you to step down. Your health never ends your career, and only you end it (Cain, 2026-10-19: "imaging spending months on a save and it gets ripped from you").
2. **Your partner is a full person.** She (or he) has a name, a makeup, a job, friends and wants of her own (time with you, staying put, her career), and remembers you. She runs on the same people engine as players and staff (`world/folk/persona/`). She reads you from what you do, not from a number.
3. **Meeting someone is real.** It happens the ways coaches meet people: through staff spouses, the town, church, or friends from home. People in your town are drawn for this. Dating takes evenings from your week, and it grows or fades with the time you give and how you treat her.
4. **Life goes on.** Engagement, an offseason wedding, children, anniversaries, and your parents and hers growing older. Breakups and divorces happen at real rates, driven by how home is going. None of it ever ends your career.
5. **Home gently reaches work.** A good home takes stress off faster and gives energy back. A strained one does the opposite. Never your ratings.
6. **Your family is part of the program.** Official-visit dinners at your house, Thanksgiving for players who can't go home, the staff spouses' circle that helps a new family settle and hears things. Your son can end up on your roster, with the room's view of fairness (already decided in topic 13).
7. **Your own people.** Your parents, an old teammate and a friend from home, drawn from your profile (hometown, high school, alma mater, how you grew up). They knew you before you were Coach, and they call.
8. **All three seats.**
   - High school: a small town where everyone knows your family, and your kid may be your quarterback.
   - College: recruiting dinners, and a move every few years.
   - NFL: 90-hour weeks, nights at the facility, and the club's spouses' group doing charity work.
9. **The look** (Claude's pick, Cain's to change). A "You" page in the Press Box style: your three readings as bars (you know yourself), your partner and children as cards in words (you read them, you don't see their numbers), the next date or anniversary, and your life as a timeline. A small strip on Home shows your energy and your next night at home.

## The five answers (Cain, 2026-12-05: "agree on all")

1. **Dates as talks.** Dates and nights at home play as live talks with her, typed in your own words the way player talks are, falling back to written choices when there's no AI key.
2. **Home time.** Your evenings are one pool. Every night at the office or on the road is a night not at home, and your staff can take work off you to free nights.
3. **How far home reaches.** Home moves your stress and energy, and through them:
   - (a) your tiredness on film and road weeks (built for scouting: `docs/reference/how-it-works/scouting.md`, tiredness and wear): yes;
   - (b) stress building toward a health scare and leave (topic 13): yes;
   - (c) how hot you come across in the talks your staff gives for you: no. Your own words stay yours.
4. **Recruiting dinners.** Her evening with a recruit's family counts on the visit's result, by her makeup and how home is going.
5. **AI coaches.** They keep drawn families (`world/folk/life.rs`, `family`). Only the parts that change the world (family pulling on job moves, stress, health) run for them on the same rules. No stored partners, to save memory on an 8 GB Mac.

## What it builds on

- `world/seat.rs`, `Profile`: your setup facts, the start of your life.
- `world/front_office/market.rs`, `FamilyLife`: the household mood and log, the yearly notes and the offer's family words. The household mood becomes the home reading's base.
- `world/folk/life.rs`, `coaches_week`, `family`: AI coaches' health and drawn families.
- `world/folk/persona/`: people played as themselves (makeup, knowing, telling, wanting, memory), and `home.rs` for personal talk's layers.
- `world/folk/persona/manner.rs`: how people read your manner from your lines.
- The scouting tiredness and wear (`world/scouting/` session time).
- The scoreboard's family goals.

## Overlaps

- **The coach's day** (thread "Make the coach's day feel like mentoring", 2026-12-05) owns the day's flow and its stops. The evening pool (answer 2) has to sit inside that day. Whichever builds second fits to the first.
- **Your coach's ratings** (Cain's own design) stay untouched.

## Lanes (agreed)

Cain, 2026-12-05: "agreed, start building when it's the right time". Each lane in its own thread, started by the coordinator. CL1 fits the evening pool to the coach's day if that thread has built first.
- **CL1 You:** the three readings, the weekly health roll for you, the evening pool. Built 2026-12-07 (`world/folk/you.rs`; how it works in `docs/reference/how-it-works/people.md`, "Your own life"). Claude's picks there, proposed, not confirmed: a late night for every 5 hours past a 55-hour week, in the order Monday to Wednesday, Sunday, Thursday, Saturday, Friday; the hotel the night before a college or pro game; a night your staff takes costs 5 of the week's film hours; the job's weight by level and role, losing and a boss losing faith as stress's target; energy and home's weekly steps; topic 13's risk for you without the temper term (you have no hidden traits); out, your staff's best man coaches your games and they stay on your record; "Step down" asks first and is the only way your health ends a job. The coach's day (40) was not built yet, so it fits to this pool when it is.
- **CL2 Your people:** your partner (or none), children, parents, an old teammate and a friend, stored on your seat. Built 2026-12-08 (`world/folk/your_people.rs`; how it works in `docs/reference/how-it-works/people.md`, "Your people"). Claude's picks there under Cain's proxy, proposed, not confirmed:
  1. One store: `Career::people` is the truth and every reader moved onto it; the profile stays day one's record.
  2. The setup page asks "Wife or husband" (unsaid, the other sex from yours) and each child's "Son or daughter" (unsaid, read from the name). A married coach who left the name blank has a drawn spouse.
  3. Single with children: their other parent is drawn, never married. Custody without a partner: a father has them home 14%, half the time 30%, at their mother's 56%, a mother the other way round; a widowed parent has them home.
  4. The wedding: a Saturday in the offseason (June, July and May most), at the era's median age give or take 3.2 years, before the first child four times in five, engaged 6 to 18 months before, met 0.5 to 4 years before that.
  5. How you met by era, read from Rosenfeld, Thomas and Hausen's chart; intermarriage before 2000 at 0.45 of today's rate and the 2000s at 0.75; the pairings past Pew's top three.
  6. Her work: the job lists and weights, which jobs travel, wives working 70% and husbands 93%.
  7. Her makeup at the people engine's spread, her wants from her makeup and work, and what she remembers with a weight each for the lanes that read it.
  8. A divorce about 8 years in, a spouse lost about 14 years in.
  9. Parents: the mother's age at a birth in 1950 and 2020, the father 2.8 years older, the life table's points (the SSA's pages were out of reach), how close you are.
  10. Your old teammate: the world's record by room, side and years together; else drawn, your heritage three times in five. Your friend from home still there four times in five.
  11. A career from before this lane draws its people as they were on its first day.
  12. The game-week family moment: your anniversary from the wedding day when it falls before a game, else a child's own game the night before yours (still a 6% roll); never outside your game week.
  13. An offer's family words: a child at the other parent's stays there, farther from you; a spouse whose work doesn't travel would start over.
- **CL3 Meeting someone:** people in your town, the ways you meet, dating as live talks. Built 2026-12-08 (`world/folk/dating.rs`; how it works in `docs/reference/how-it-works/people.md`, "Meeting someone", and `live-talks.md`, "Dates"). Claude's picks there under Cain's proxy, proposed, not confirmed:
  1. The people in your town are drawn when you meet them, not kept as a standing pool, to save memory on an 8 GB Mac; each is a full person on lane CL2's draws (name, age gap, hometown, work, makeup, wants, best friend).
  2. How often: about 6 people a year you could ask out, by your age (1.15 under 30 down to 0.45 from 60), your town's size (0.7 under 5,000 to 1.15 from 100,000) and 0.85 with children at home. Nobody new for a year after a loss, half a year after a divorce, three weeks after something ended.
  3. How you meet: lane CL2's real mix by era. Every way but work and an app needs a free evening, church only on a Sunday for a churchgoer (Gallup: 30%). Told as coaches meet people: an assistant's wife sets you up, your friend from home at the holidays, your school or the university, your mother, a neighbor, a night out, an app from 2012.
  4. Fit and feeling: a hidden fit (0.52 give or take 0.16); she says no to a second date under 0.54 and ends it under 0.38; a weekly fade sized on a class of couples to Rosenfeld (about 56% end inside a year, a quarter of the year-old ones the next); she asks where it's going after 8 weeks at 0.6 (Ipsos: about three months); past 26 weeks without that it fizzles.
  5. Evenings: a date is a night in the pool, the next free Friday or Saturday within ten days. In a week that owes late nights it takes one, 5 hours off film. The calendar calling it off costs 0.04, cancelling for the office 0.06.
  6. The date's written choices: listen, open up, talk football (good only if she likes it), keep it easy, cancel, end it. The scene stops for you on the first three dates, every fourth and after a cancel; the rest play themselves.
  7. A typed line moves her feeling inside the date's worst and best written choice (-0.06 to +0.05). The meeting after an app is a text, "where is this going" a phone call, the rest in person.
  8. A move: someone new stays behind; together, she comes by how she feels, how much she wants to stay put and whether her work travels (5% to 90%).
  9. She likes football 45% of the time (a man 70%): Claude's size, not measured.
  10. Engagement waits for CL4; you date only while you have nobody (no affairs).
- **CL4 Life events:** engagement, wedding, children, anniversaries, parents aging, breakups and divorces. Built 2026-12-08 (`world/folk/life_events.rs`; how it works in `docs/reference/how-it-works/people.md`, "Life events"; measured in `tests/life_events.rs`). Claude's picks there under Cain's proxy, proposed, not confirmed:
  1. You decide when to propose: a moment every 13 weeks once you've been together 26; she says yes from a feeling of 0.56. A man proposes to a coach who is a woman (1.2% a week). After two years she raises it herself if she wants to marry (80%); "not yet" twice ends it.
  2. Engaged, she becomes your partner, her parents come into your life, she moves in by the era's share of marriages that began living together (11% in 1970 to 75% by 2020), and the wedding is an offseason Saturday 9 to 20 months out with a week's honeymoon of nights.
  3. An engagement ends at 0.25% a week at an ordinary home (about one in six), by home, the fit and what she remembers.
  4. Children: the wish drawn after the Census's ever-married women, trying 0 to 30 months after the wedding and 6 to 24 after a birth, the mother's monthly chance by age, twins 3.2%, sons 51.2%; you pick the name from three. Only in marriage, and not for same-sex couples yet.
  5. A coach who gives birth is out six weeks with her staff's best man on the games; a father coach gets the hospital night and two more at home, and a game on the day still goes on.
  6. An anniversary on a free night is a night out (a date night in the pool); one the job takes she remembers.
  7. Divorce: a hard stretch at the real divorce chance by years and era times 2.4, moved by home, fit and what she remembered of the last half year; your answer (counseling, a promise, "it's the job", end it) and home ten weeks on decide it. About 28% by year 20 at an ordinary home.
  8. Parents: health fails (from 55) at 0.8 of the life table, a quiet death at 0.3, a failing parent dies at 1.0 a year; you choose to fly home; the funeral takes one or two nights and the loss weighs by how close you were.
  9. Your partner can die at the life table's rate: two weeks out, your staff on the games.
  10. The sizes of the stress, home and mood steps at each event (a divorce +0.2 stress, a loss +0.35, a parent +0.12 x how close).
- **CL5 Home reaches work:** stress and energy into film and road tiredness, and toward health scares and leave. Built 2026-12-08 (`world/folk/you.rs`, `scouting/film/time.rs`; how it works in `docs/reference/how-it-works/people.md`, "Home reaches work"; tests in `tests/you_life.rs`). Claude's picks there under Cain's proxy, proposed, not confirmed:
  1. Home's pull: -1 to 1 from the home reading, 0 at 0.5; nobody living with you, 0.
  2. A good home takes stress off up to 50% faster and a strained one 50% slower; going up, stress moves as before.
  3. A strained home weighs on you itself: up to 0.06 more on where your stress settles. A good home doesn't make the job lighter.
  4. A night at home gives back up to 40% more energy in a good home, 40% less in a strained one.
  5. Living alone, a week you went out with someone you're seeing pulls half as much, by how she feels about it (it closes the CL3 gap "dating doesn't touch your readings").
  6. Run down (energy below a rested 0.85) costs up to 60% of your eye's fresh hours a day.
  7. The job on your mind (stress from 0.5 to 0.9) adds up to 0.15 tiredness from the first hour.
  8. Your eye on the road reads the same tiredness (it already did through the film room's).
  9. One exhaustion roll: the film room's (four days home at a wear of 0.6 or more) went into the health roll on your energy, run down past 0.6, at the same size (0.5 x how far past it a week), four days home and a steady week back. The film room's wear still tires your eye, costs your position edge and burns you out.
  10. The health roll reads the stress you carried over the last 12 weeks, not this week's alone.
  11. The more stress carried past 0.5, the more of an episode is leave or the warning: a few days 55% down to about 43%.
  12. The film room's Home life cell reads your home reading, not the film room's wear (it showed "Missing you" from wear).
- **CL6 The family in the program:** official-visit dinners, Thanksgiving, the spouses' circle, your son on the roster. Built 2026-12-08 (`world/folk/program_family.rs`; how it works in `docs/reference/how-it-works/people.md`, "Your family in the program"; tests in `tests/program_family.rs`). Claude's picks there under Cain's proxy, proposed, not confirmed:
  1. The dinner is centered: an ordinary evening adds nothing, because the built official weekend already holds one. Her share is (0.3 x her warmth + 0.2 x home) x how much his family decides (a parent or grandparent 1, he himself 0.5, his trainer 0.4), at most half the weekend's pull either way (0.01 of a recruit's appeal). Only the program you run as head coach; with nobody at home an assistant's wife hosts the ordinary evening.
  2. One inbox line a visit weekend, in words, never a number.
  3. Thanksgiving at a college or an NFL club only (high school players eat at home), and not when your team plays that day. Who can't get home: a college player more than 150 miles from home, an NFL man 23 or under. Your role sets whose table it is: the whole team, a coordinator's side, a position coach's room.
  4. Three choices on the Monday: your house, the staff's homes, the team meal; unanswered, the staff's homes. Your table: a bond moment of 0.015 x (1 + 0.25 x her warmth), 0.8 alone, mood +0.03, +0.08 homesick. The staff's: the moment with his position coach, mood +0.02, +0.05.
  5. She remembers hosting: glad (+0.2) unless she is cold or home is strained (-0.15).
  6. The circle is your married assistants (their drawn families), full at eight; welcome = their share x (0.75 + 0.25 x her warmth). It needs a partner who lives with you.
  7. Settling: the household's mood +0.003 x welcome a week for 26 weeks after a move (up to 0.08 of a move's 0.2).
  8. A friend in the circle from six weeks on, 12% a week at full welcome.
  9. "Hears things" is a player's hard life event he hasn't told you (sick parent, divorce, money, homesick; the last 30 days), 35% a week at full welcome, two a week at most, through his position coach's wife; it counts as known from then on. Your assistants' job talks were left out: the world decides a search's man on its day, so nothing is there to hear ahead of it.
  10. The NFL wives' association's holiday drive on the first Sunday of December: an inbox line and three times the week's friend chance.
  11. Your son becomes a player in the world at every seat: on August 1 of ninth grade, at the high school where you live (the biggest public school in your town, else your state), and he changes schools with you.
  12. Your son leans to your program at 0.15 (two of a school's feel's spreads) in any role there; you still have to offer him. A senior-August inbox line says he wants to play for you.
  13. The room at a college reads your son as your guy whatever the bond (the built favoritism costs). At your high school the stands: 2 points of the town's support for each point he is rated below the teammate he starts over (from 3, at most 6), with a line in September.
- **CL7 AI coaches:** the same stress and health rules, and family pulls on their moves, with drawn families. Built 2026-12-08 (`world/folk/coach_life.rs`, `staff::step_away_coach`; how it works in `docs/reference/how-it-works/people.md`, "AI coaches' lives"; tests in `tests/coach_life.rs`). Claude's picks there under Cain's proxy, proposed, not confirmed, except picks 9, 11 and 12 (the family pull's sizes), which Cain confirmed on 2026-12-10:
  1. Who: AI head coaches and coordinators, the men the old weekly roll covered and whose absence the games read. Position coaches stay off it.
  2. Stress on your rules (`you::settles`, `you::stress_step`), turned each Sunday night. The boss's faith in an AI man is read from his last two seasons against what was expected (the reading he brings to an offer), and a seat gone hot from the built hot seat or an NFL seat gone hot in public. In season: a game in the last two weeks, the opener in the next two, or alive in the NFL playoffs. His household's mood eases or weighs on it as yours does.
  3. The weekly roll is yours (age, the stress carried over 12 weeks) plus his temper (0.002 at 20, as the old roll had; you have no hidden traits). The episode's kind is yours too, by the stress carried: the old flat 55/35/10 is gone.
  4. Out on his doctor's orders, his staff's best man has his games and his head coach calls an absent coordinator's side, as for you. No stand-in or interim is ever a man who is out, and a man out takes no calls about other jobs.
  5. The doctor's warning, answered as a man would: stepping down 12% at 50, 1.5 points a year older, 8 more with someone at home, 10 fewer at an ambition of 20 (10 more at 0), within 5-85%. Of the rest, 55% (35-75% by ambition) take the rest of the season off, and the others coach on (home from the hospital in 5 days, stress +0.05). Every answer is serious, as before.
  6. Stepping down leaves the job the way yours does: a search, an NFL interim in season, any other job filled now. At 60 or more he retires. Younger, he sits out the carousels until the next season and is an ordinary man out of work after (Urban Meyer stepped away after the 2010 season and was back at Ohio State in 2012).
  7. His household is replayed from his stints on your household's rules (0.62 at home or 0.5 away to start; a move -0.2, 0.15 more with a teenager, 0.15 less going home; 0.06 back a year in one place). An NFL club's state is its era's; another league's season leaves the family home.
  8. A single father has his children all or half the time in 44% of cases (your people's custody shares: 14% with him, 30% shared), and his wife works in 70% of cases, at your people's jobs.
  9. (Since 2026-12-24 by the miles from his house, nothing within 25 and all of it from 75, not by the state line: `world/staff/moves.rs`; proposed, not confirmed.) The family's pull on a move to another state, in the carousel's prestige points, sized against an offer's money (0.05 x the log of the raise): a junior or senior in high school -0.02 (about a 50% raise), a sophomore -0.012, a child starting high school -0.006; a wife four years or more in the state -0.008; her work that doesn't move -0.008; a household not settled since the last move (under 0.4) -0.004; a single father's children with their mother -0.006. Nothing in the same state, for another league's club, or out of work.
  10. The carousel's own age, tenure and home-state terms stay beside it: they are his own roots.
  11. A new head coach's staff deciding to follow him reads the same pull at 1.5 times, the size a pull has on an offer's chance.
  12. Your offers read it 15 times (your offers weigh a raise at 0.6 a share of his pay, so a 50% raise reads 0.3 there against 0.02 in the carousel), with its words in his answer.
  13. His stress is kept on his working part (in the file only once set); no partner is stored.
  14. In a talk with you, what moving his family costs him raises his opening number by as much as it raises the least he'd take, the way your terms move his number, so a family reason never freezes the haggle at his floor.

  Measured on the tiny seat world (`tests/coach_life.rs`): the weekly roll gave 20 episodes in a year among 3,038 men, against the 26.6 their risks add up to. Across 2,636 college head coaches and coordinators, a move to another state weighs -0.0072 on average (about what a 15% raise is worth), 59% carry some part of it and 20% have a child in or starting high school. Measured on two worlds 2026-12-09 (seed 529, scale 0.03, stand-in games, one with `AFM_FAMILY_PULL=off`; `family_check`; `docs/trials/cl7-family-moves.md`): over 2016-2025 the AI makes 19% fewer moves to another state a season with the pull (1,054 against 1,299) and 12% fewer job changes in all. The family itself turns 87 answers a season, 8.6% of the yeses on offers to another state, 88% of them by pushing a pull from just over the bar (0.03) to under it; each turned answer takes about 2.8 moves with it, through the openings it never leaves, so single men with no child at home move 14% less too. FBS head coach turnover goes from 21.7% to 20.9% (real 18.0%) and FBS coordinators' from 58.5% to 56.1% (real about 40%): the pull doesn't thin hiring below real.
- **CS1 The You page** and the Home strip. Built 2026-12-08 (`afm-game/src/lane_core/life.rs`, commands `life_page` and `home_tonight`; `app/ui/screens/life.js` and `life.css`; the engine's reads in `world/folk/you.rs`: `stress_why`, `ahead`, `week_ahead`, `can_go_home`; how it works in `docs/reference/how-it-works/people.md`, "The You page"; tests in `tests/you_life.rs` and `lane_core/life_tests.rs`). It reads CL1-CL7's store and moves nothing but tonight. Claude's picks there under Cain's proxy, proposed, not confirmed:
  1. Where it lives: a tab of Your career called "Your life", after Profile, not a new sidebar row. Profile's At home panel keeps the family line and links to it.
  2. Your three readings: words and a thin bar, never a number. Amber only when one reads badly: stress at "under strain" or worse (0.55), energy or home under 0.4. Each says which way the week is taking it (stress climbing, easing or holding; energy coming back or wearing down; home getting better or slipping) and why: what weighs on your stress, largest first (the job by level and role, the season, losing with the record, your boss losing faith or a seat gone hot, a strained home or dates going badly); the week's hours and nights behind your energy; the family's mood and the nights home needs (two in season, four out).
  3. This week: Monday to Sunday, the nights gone dimmed, tonight in gold, the rest as the week stands (the late nights it still owes, the road, the team, a date). A night at home is a filled mark. Under it the week's hours, late nights and nights at home against what home needs.
  4. "Go home tonight" sits under the week and on Home's strip whenever your staff can take the night, with its cost in words (five hours off this week's film). It acts at once, with no confirm, since the cost is shown and it is one night.
  5. Your next night at home, looked for three weeks ahead: "Tonight", "Tomorrow", a weekday, or a date further on.
  6. Your weeks: the last 52 as each Sunday left you, one small line a reading on one time line, a crosshair and a tip in words on every week, and the same weeks as a table (the readings in words; the hours and nights are the only numbers).
  7. Your people as cards in words. Your partner, or the person you're seeing, on a wide card: where she's from, how and when you met, the wedding, her work, a baby on the way, a hard stretch and your answer, and the newest four things she remembers of you. Each child: school by age, where he lives, your son's team with his page, a birthday inside a month. Your parents and hers, your old friends with where they are now, and "Before": former spouses and partners and the last four people you dated.
  8. Coming up, soonest first: the next date, the wedding, the next anniversary (with whether the night is free for it or the job has it), a baby due and a child's birthday inside a month.
  9. Your health, newest first, with what you told your doctor in words. Your family in the program: the spouses' circle, the last Thanksgiving, the newest six official-visit dinners as a warm, easy or stiff evening, and your son.
  10. Your life as a timeline, newest year first, each year with the job you held: the family log since your career began, your health, your first day and each job you took, and your people's own dates for what came before (meeting her, the wedding, the children, losses). A day the log kept is not told twice.
  11. Home's strip, above the week's levers: your energy as a bar and in words, tonight, your next night at home, Go home tonight and a link to the page.
  12. The page found a bug in CL1's nights ahead (`this_week`): it showed every free night ahead as a night at home, though the week's late nights still had to fall somewhere. `you::ahead` places them the way the week will (Monday to Wednesday first), and a test holds the nights it shows equal to the nights the week then takes. Nothing else read it, so no result changes.

## Sizes (proposed, not confirmed)

None are set. The rates for meeting, marriage, children, divorce and health come from real data by age where it exists, and every other size is measured on a small world before it is shown to Cain.
