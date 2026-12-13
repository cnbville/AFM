# Leverage and respect in talks

2026-12-09/10, thread "Fix staff talks so people read their leverage", from Cain's talk with a holdover defensive coordinator.

## Why

Cain took over a program and met Timothy McNeil Jr., the defensive coordinator the last staff left him. McNeil had been there two seasons, the team was 9-16 since he took the job, his defense gave up 38 points a game over 12 games, his deal ran out after the season and the new head coach hadn't decided on him. Cain asked him how he justified that. McNeil answered in general terms, then told the new head coach he was judging the room wrong. "Heard as" read the challenge as "doubted on his pride; it didn't land".

Cain: "Any coach in this position should offer their first born to stay or at least give me a damn good reason." Then: "people don't understand the position or the leverage they hold" (2026-12-09, 23:54 UTC).

The root, from the code (main 010bc3c):

- No talk turns a person's position into leverage. The card gives him facts about where he stands, but nothing reads what he holds over you, what you hold over him, and what that means for how he carries himself.
- A coach on trial got his record as "What you can point to" ("the team is 9-16 since you took the job; the defense gave up 38 a game"). The card told him to "fight for it with reasons", and told a proud man to argue on his record and tell you you're making a mistake (`stakes::his_case`, `takes_a_no`).
- The voice's rules told everyone put on the spot to argue "what you've done, why it went the way it did".
- A challenge on his work was sized like any jab (`hits::base`, a doubt costs trust), whatever his record. So a fair, direct question from the man deciding his job read as "it didn't land".
- His opening line could stand on a losing record ("Look at the record since I got here: 9-16"). A climber with no market could claim calls about other jobs.
- His asks (a 10% raise, a title, play-calling) and his wants (his career, his pay) ignored where he stood. A pay cut he'd offer to keep the job was refused by the deal code.
- Recruits and transfers were the one exception. Since Cain's fix of 2026-11-22 they get one line on their offers against your program (`stakes::leverage`).

## Agreed by Cain

- The root: people don't understand their position or the leverage they hold (2026-12-09, 23:54 UTC).
- One shared leverage read that every talk goes through. Every kind of person gets it, one fresh thread each after this lane merges. Recruits and parents come after WA1, which is building recruit talks. ("1. agreed", 23:58 UTC.)
- "make the leverage read exhaustive" (23:58 UTC).
- "make sure there is an innate tone of respect towards the HC while keeping it organic and natural, especially in NCAA unless the relationship is bordering 'nasty'" (2026-12-10, 00:01 UTC, edited 00:03).

Every size below is Claude's: proposed, not confirmed.

## The shared read

One read for every person in a talk (`world/folk/persona/talk/leverage.rs`, `read`). It has ten parts. Each part is a list of factors read from the world, and each factor has its words for the card and a weight: plus helps him, minus hurts him.

1. **What rides on it**: his job, his role, his commitment, a deal, a gift, a story.
2. **Who decides**: you, him, both of you (a deal), or someone above you.
3. **His case against the bar**: his results against what's expected at his level, in the numbers he knows (record, his unit's points against the level's usual and his place in the conference, the trend, his teaching, his recruiting, his stats against the level's).
4. **His way out**: what he can do if this goes badly, and how real it is today (his market, who is calling now, open jobs, other offers, the portal, the draft).
5. **Your way out, as far as he can see it**: what you can do without him (a man on your staff who could step up, good coaches out of work, the depth behind him, other recruits at his spot, other donors).
6. **What a break costs each side**: money owed, the players and recruits who'd leave or waver with him, donors who'd sour, your standing.
7. **The clock**: his deal's end, the windows (carousel, portal, signing day, the draft deadline), the time of year.
8. **Others with a say**: your seat (hot or safe), your boss, boosters, the room, his family.
9. **His own needs**: his age and career stage, his roots, his family, what he's paid against his market.
10. **The relationship**: his trust in you and your record of keeping your word. It sets the respect (below), not his hand.

The case part alone says whether a challenge on his work is fair (`Case`: weak, even, strong). The sum of every factor is his hand (`Hand`: weak, even, strong). Whether the stake is on the line now (a holdover you haven't decided on, a man you called in about his job) changes how the hand shows.

## What the read drives

Shared, for every kind with a read:

- **His stance on the card** ("Your leverage", with the reasons that count most). A weak hand on the line: he owns his numbers first, plainly and specifically, with no excuses and no blaming the players, the old staff or the schedule. Then he shows exactly what he'd change, asks what you need, and offers what he can give (less pay, a short deal). He never lectures, tests or instructs the man deciding. An even hand: he owns what went wrong, argues what went right with the facts, says what he'd change, and asks. A strong hand: he makes his case with confidence and can let you know he has options, without a threat he doesn't mean. Off the line, a weak hand keeps his head down and doesn't push, and a strong hand has room to push. His makeup colours how he does it (pride, temper, loyalty), never what his hand is.
- **How a challenge lands**. A challenge on his work that his own numbers back (a weak case, or an even one with something in it against him) is fair (`How::Pressed`, set by the game, never the ear). It costs no trust and weighs a little on his mood. "Heard as" says "a fair challenge on his record; it hit home" (`Landing::Home`), and the voice is told he's right about the numbers, so he owns them. A challenge his numbers don't back stays a doubt or a sting. An insult is never fair. Saying out loud that his job is on the line, while it truly is, is pressing, not threatening.
- **What he asks for**. No raise, title or play-calling from a weak hand, nor from an even hand while his job is on the line. Off the line, an even hand asks a raise only when he's paid under his market, or for his say in the scheme.
- **What he gives up**. To keep a job that's on the line, a weak hand takes a pay cut down to his floor (the higher of his market and three quarters of his pay), and an even hand down to the higher of his market and nine tenths. Under it he names his floor. A strong hand takes none, and nor does a man whose market already pays what he makes.
- **What he cares about most**. While his job is on the line, his career, money and scheme weigh 0.3 as much from a weak hand and 0.6 from an even one. "Keeping your job" drops "on a deal that lasts" below a strong hand.
- **The line bank's facts**. `winning` (yes or no by the record since he came), `form` and `market` (wanted, some, cold) gate the openings, so a man never stands on a losing record, says the work speaks for itself after a poor year or claims calls nobody made.

## Respect

Shared, for every kind (`leverage::respect`). Respect for the head coach is the default, and it shows the way it does in real life: in what a person says and how, never by stock courtesy ("yes sir", "with all due respect") or by calling him Coach every line. Changed 2026-12-11 (`docs/design/talk-direction.md`, item 21, football's respect): "yes sir" and "Coach" now come as often as real players and young coaches say them, never every line. Built in lane TD10 (`persona/speech.rs`, `yes_sir`; `talk/leverage.rs`, `respect_words`).

- **College and high school**: players, recruits, parents, staff, high school coaches and boosters (since LV7) respect the head coach the way the college game does (a coach, when your seat isn't the head coach's). They can disagree and say so plainly, but never talk down to him, mock him, lecture him or curse at him. A booster is the college game's own, however much he gives (LV7, proposed, not confirmed: LV1 had him with the outside).
- **The NFL and the outside** (agents, GMs, the press, other coaches): a professional's respect. Blunt when it's needed, never belittling, never cursing at him.
- **Your boss**: the respect a boss has for the coach he hired, or for the head coach here when he came after you (built in LV5): at a college as the head coach and the face of the program, at a high school as a colleague, in the NFL and the other leagues a professional's. Direct about the goals, the results and the money, even when he's unhappy, never talking down to you or belittling you. When you're an assistant, your head coach respects you as a coach on his staff.
- **Worn to the minimum** only when the relationship borders on nasty: his trust in you at 0.2 or under. Then he is civil, short and cold, and curses at you only past his point. The card names why when the world knows it (a promise you broke).
- A man who may swear may swear, but not at the coach unless respect is worn.
- Someone in your own life (you're dating her, your partner) gets no respect line: it isn't that kind of talk.

## Factors by kind (exhaustive)

**A coach on your staff** (built in LV1). Only a coach in a full-time job, and only when you're the head coach: you decide his job. A graduate assistant, analyst or quality-control coach keeps the old card (his post's facts) until LV9. His years in the job open his record on the card ("hired after the last season, so its results aren't yours" when he hasn't coached a game here).
- Rides on it: his job when it's on the line (a holdover you haven't decided on, a firing talk), coaching for his job when kept, else his standing (raises, a title, the play-calling).
- Case: his unit's points a game against the level's usual and its place in the conference; the team's record since he came; the trend from last season; a position coach's teaching record; the recruits who signed through him.
- His way out: his place on his rung's market (the hottest quarter wanted, the bottom 40% cold); a school courting him now; open jobs like his right now.
- Your way out: a man on your staff who could step up; good coordinators out of work.
- A break costs: what's left on his deal and how much of it you'd owe; the players close to him ("he'd follow him anywhere"); the unsigned commits who came through him; a donor who thinks the world of him.
- The clock: his deal ending after this season.
- Others with a say: your seat (hot, so you need results now, which cuts against a poor unit and for a good one).
- His needs: his age (past 60, another job is hard to find), his family's roots here, what he's paid against his market.

**Your players** (built in LV2, `leverage/player.rs`). Any player on the team you coach: college, high school or the NFL. A recruit, a transfer shopping or another team's man has no read of this kind. Hidden values are gates only: his words carry only what he'd know (his film grades, his offers, the scouts' word), never a rating or a dollar figure.
- Rides on it, and who decides: a ruling on a team rule he broke, his place after his coaches told him he isn't in the plans, his spot on the 53 before cutdown (you decide; the head coach above you when you're an assistant); coming back from the portal (both of you); declaring for the draft once the scouts' word is out or he raises it, and the portal when he raises it (him); his money (you at a school, the front office in the NFL); his last college season; else his role and snaps. A ruling, his place, the portal, the 53, the draft and a talk about his role or how you use him are on the line now.
- Case: who he is (his class and spot); his place as he sees it, never your chart (`seen`: a job lost in the last month and why, buried after two seasons, a job won, starting now, else last season's role); his games and starts this season; his film in your games (the average game grade, this season's once he has three graded games, else last season's) against a typical starter's 60; a slump, his effort flagged, an award.
- His way out: the portal's market at his spot (his play as the market reads it, `nil_bid::season_read`, against the starters at his level, then the level below), with his seasons left and the window (open now, or when it opens); no transferring in his last season; the scouts' word while the draft is near, with the deadline while going is his choice; a high schooler's college offers, commitment or signing; a pro's deal ending against what the market would pay him.
- Your way out: for a starter, the first man behind him at his spot (pushing him, or nobody close); a commit coming at his spot next year (a four-star or better counts more); a transfer your staff has offered at his spot; an open case, a suspension or a broken team rule (cause).
- A break costs: a captain's voice, or his seat on the leadership council; three or more close friends on the team; a commit who is close to him; a pro's dead money.
- The clock: the portal window, the declare deadline, a pro's deal ending.
- Others with a say: his position coach in his corner; a parent who called you; your seat when hot (against a weak case, for a strong one); for a high schooler, the college coaches who ask you about him.
- His needs: his grades near or under the line; homesick, or playing close to home; paid under what players like him get (a pro who outplayed his deal); snaps on tape before the draft; a pro at 30 or older.
- How he carries himself: as a player, by who decides. His role or his place: a weak hand on the line owns his film (or what he did) first, without blaming his coaches, teammates or the scheme, asks what it takes and means to do the work, and makes no demands or threats; an even hand owns what hasn't gone well and asks what it takes; a strong hand makes his case on his play and can say he'd have options; off the line a weak hand keeps his head down and asks what it takes, and a strong one has room to push. His own choice (the draft, the portal): he listens and weighs it, and owes you no answer today when his options are real. In the portal: back only on terms that work for him, or humbly when it hasn't come for him. His makeup colours it.
- A fair challenge: his role and his draft are his work too, and his role named as on the line, while it is, is pressing. A player's day (the small draw each line puts on his freshest hit) shows only in his mood on a fair challenge, so it costs him no trust whatever his day.
- What he gives up: no money in a talk (his money is the NIL desk's and his agent's); while his place is on the line his money weighs 0.3 as much from a weak hand and 0.6 from an even one.

**Recruits and transfers** (built in LV3, 2026-12-10, `leverage/recruit.rs`; folds `stakes::leverage` in). A high schooler or a transfer your college staff recruits, until he signs. Hidden values are gates only: his words carry his stars, his rank, his offers, his visits, his grades and his miles from home.
- Rides on it, and who decides: your offer before you've made it (you, on the line now); where he plays once you have (him); his commitment to you until he signs (both); whether he looks again past a commitment elsewhere (him). A transfer the same out of the portal.
- Case: his stars and his place in the services' national order. A transfer: his play as the portal's market reads it (lane LV2's read) against the starters at his level, then the level below. (His tape, read by your staff, is hidden: a gate the read doesn't use yet.)
- His way out: his other offers against your program (bigger, about yours, none as good, none), how many; official visits he took elsewhere; his top schools named with or without you; a commitment elsewhere.
- Your way out: the commits you already have at his room in his class; the others your board has offered there; a transfer's, the others you've offered in the portal at his room.
- A break costs you: the best-rated name in your class so far, or the first big one.
- The clock: signing day near for an open recruit, cutting against him when he holds nothing as good as your offer and for him when he holds bigger ones; a transfer's last season and the window.
- Others with a say: whoever in his family decides (words only).
- His needs: the academic line; home, when it weighs on him (his family's want when it decides), by miles from your school.
- How he carries himself: before your offer a weak hand wants it (eager and respectful, hears your read of his game out, no demands, no playing schools off each other), an even one wants to see if you're serious, a strong one isn't chasing you; with your offer out a weak hand takes it seriously and doesn't push for promises, an even one asks hard questions, a strong one is in no hurry and can say he has options; a commit to you talks like one of yours. Pride and loyalty colour it.
- A fair challenge, his wants and respect follow the shared rules: a hard truth said outright on his game that his standing backs is pressed (it costs no trust and "it hit home"), while a question stays a question for a recruit or his family (Cain 2026-11-22); money weighs less while your offer is what rides on it.
- Not read yet (in `GAPS.md`): spots left in other schools' classes, his high school and 7v7 coaches, a collective, his honors.

**Parents** (built in LV4, 2026-12-10, `leverage/recruit.rs`, `family`). The family of a recruit, a transfer or a player of yours.
- Their son's read seen from the family: a recruit's or a transfer's factors in their words (his first name, never "you"); a player of yours's read (lane LV2) summed: his case, and his options past your team.
- Who decides goes with the stake: the decider has the last word; when the boy decides himself, or someone else in the family does, a parent has a say.
- The family's own needs: money at home (hidden, a gate), and how far your school is from home when they want him close.
- Their stance by their son's hand: warm and grateful with a weak hand, careful with an even one, gracious but in no hurry with a strong one; a parent of your player asks where he stands and what he needs to do without demanding snaps, or says plainly he has earned more.
- It shows when a family member answers the line (the voice card's leverage and respect are theirs) and in a parent's call about your player.
- Not read yet (in `GAPS.md`): a parent's work (the world keeps none).

**Your boss** (built in LV5, `leverage/boss.rs`). Only when you're the head coach, for the people you answer to at your team: the athletic director and the president at a college, the owner, his family, the team president and the general manager in the NFL, the principal, the school's athletic director and the superintendent at a high school. An assistant's head coach has no read yet (`GAPS.md`). Every factor is read from the same places the world's own firing reads (`staff::college_review`, `nfl_firing`, `front_office::school::verdict`, the hot seat's store), so the card says what truly decides your job. Each is in his second person ("he" is you), with only what he'd know and no dollar figure.
- Rides on it: your job, your goals and your budget. Decides: him (the athletic director, a president, the owner, the principal, the superintendent); a general manager, a team president, the owner's family or a high school's athletic director has a say above you ("it's decided above you, and your word counts in it").
- Your case, as he reads it (a part of its own, `Part::YourCase`: his read of you, never his own case): your season in the job (the first too soon to judge on results, the second nearly); your last two seasons here against what the job expects (at a college and a high school the review's read of what your roster should have won, 1.5 times the last and 0.7 the one before; in the NFL the owner's, the record and half the last season against the roster; in another league the record); a title in your last three seasons (it all, or a conference or a Super Bowl trip); your last judged goals; this season against his wins goal while it's played; your first three seasons' recruiting classes against the three before you (college); your hot seat; at a high school his own trust against his verdict's line.
- His way out: hotter names a search for your job would call who'd take it (`staff::hotter_names`, the carousel's own pool: at a college head coaches in your division or one below, coordinators in your division, NFL coordinators for an FBS job and coaches out of work; in the NFL its coordinators, former NFL head coaches out of work and FBS head coaches; at a college or in the NFL only the men your job would be a step up for, as a search reads each man's interest (`staff::interest`, searches that read interest, 2026-12-10; before, a college head coach counted at a program no more than a step above yours); at a high school the state's head coaches at schools no bigger), named when there are many; your buyout against a fifth of the athletic budget and the boosters' money (`staff::fire_share`, the review's own damping); a high school stipend renewed year to year.
- Your way out: an offer waiting for your answer, a job you turned down since you came here in the last year, your name on your rung's market (`pay::heat_place`).
- A break costs: players in your corner, unsigned commits in your class (college), an NFL deal with three or more seasons left, owed in full.
- The clock: your deal ending after this season; your seat hot long enough to act on in season (`hot_seat::ripe`); the season over with the decision on your job due (until the world's review: the Sunday after rivalry week at a college, Black Monday in the NFL, 20 January at a high school); past the review, or before the opener, a change sets the program back a year.
- Others with a say: the fans and the press (a public story on your seat at 50 or hotter), the program's biggest booster, the big donors who know you, the president (or the athletic director, when the president is across the table), the owner's hurry (to a general manager or team president), a high school's other judge (the principal or the athletic director) and the booster club's president.
- His needs: a boss who didn't hire you wants his own man (an athletic director or principal who came after you, within three years; an owner new to the team, `pro::owners::not_his`). The budget and the program's name come through the buyout and the fans and the press; a falling name on its own is not a factor yet (`GAPS.md`).
- What it drives (the shared parts, read from his side): "Your leverage" says "What rides on this" (not "for you"), "His record here, as you read it" and the reasons on each side; his stance is a boss's (`boss::stance`: on the line and holding the cards he's plain about what has to change and by when and promises nothing; holding the weaker hand he makes no threat he can't back and works with you; coloured by his temper, warmth or ego); a jab at him is never a fair challenge (your record is not his case); his wants and pay are his own (no cut, no floor). His yes to what you ask moves with the hand (`folk::boss::chance_with`): more when you hold the better hand, less when he holds the cards, and no extension while your job is on the line unless you hold the better hand ("Not while the coach's job is on the line: the results have to turn first"). His card's "who you are to him" says he hired you only when he did.

**Agents and GMs** (built in LV6, 2026-12-10; `negotiate/leverage.rs`). Rides on it: a deal. Decides: both sides. Read only on a negotiation call, for the man across the desk: the agent (or a pro who handles his own deal, read as his own agent, his words in the first person) and the other club's GM. Every factor reads the number the desk already deals by, so the card says what his answers do.
- An agent's case: where the market's pay ladder puts his client (`market::market_grade` of the league's read, the view his price is built on: top-five money, one of the better starters, a good starter, a starter, a backup, the minimum), then his number against what the market really pays him (`market::market_apy`, the number `nfl::judge` prices him by).
- His way out: the other clubs that would bid, counted as the desk counts them (on the market `make_offer` 20 days in, as his claim of other interest; before it a month in for the year his new money starts, as his read of the market); an offer on the table or terms agreed with another club. On an offer sheet his only way out is a sheet the old club can match. A restricted man you tendered has none.
- Your way out: your depth at his spot (starters ahead of him, a man close behind, or nobody who could start), the franchise tag until its deadline by the tag button's own rules (`nfl::tag_bar`: used this year, no cap room) for a man a club would tag (`market::tag_worthy`, the AI's tag rule), your tender, two or more free agents at his spot about as good, your cap against his number in year one as your cap manager reads it (`nfl::year_one`).
- The clock: the market opening within a month, the negotiating window, free agency's first week or a month on, camps open, the season under way; an extension with two or more seasons left, or a contract year.
- Others with a say: what his client wants most besides money (`rooms::top_want`), met or missed at your club as his number already reads it (`nfl::want_fit`).
- A GM's case: the man the call is about against the AI's own trade rule (`trade::moves`: rebuilding, a backup, asked out, costs more than he's worth), or his club's need at your man's spot (`career::need`: badly at the bar his free agent offers use, a hole at the bar his own words use, set). Just talking: his club's mode and holes.
- His way out: the other clubs that need the spot, or have a man like yours they'd move. Your way out: your need at his man's spot, other clubs with a man like his they'd move, other buyers for yours, your own reasons to move your man.
- His needs: his cap room (plenty, tight, at the bars his words use), your clubs' past trades (`deals::margin`'s history and a bluff of yours he caught).
- The clock: trades closed until the new league year (nothing on the line: he talks about what might work and commits to nothing), the trade deadline within two weeks for the side that needs the deal.
- His stance: an agent's weak hand makes the case on what his client really does without overselling him and moves toward a number the market backs, an even one trades terms for money, a strong one holds his number; a GM's weak hand is open to a deal, an even one deals value for value, a strong one lets you come to him. His temper or pride colours it. Whether a claim of his is a bluff stays the desk's (his claim line and lies store), never the stance's.
- A fair challenge: an agent's work is his client and his client's money and guarantees, a GM's his club and its winning; a doubt, a sting or a threat to walk away on them hits home while the deal's numbers back it. A doubt on his word stays as heard.
- Not read yet (`GAPS.md`): a prospect's agent in the undrafted rush, the bidders and the tag in your own pro's one-on-one about his deal (which reads him as a player, LV2), and a GM's say on a coach or staff hire. Sizes: below the staff's.

**Boosters** (built in LV7, `talk/booster.rs`). A booster of your college or high school, or a high school's booster club president, talking with you as the head coach; another team's booster or a talk while you're an assistant has no read. College boosters are read with their donor (Capital's store); a high school's have none, so theirs is the club's money, his kids and your seat.
- Rides on it: his money and what it buys him. Decides: him; never on the line. In the locker room test it is his pass, on the line, and you decide it.
- Case ("Your case with him", his standing to push): his gift (the top booster or biggest giver, and a booster club president, have a voice); your record since you took over; then one reason from your dealings: your word broken to him, a broken word he heard of through his circle, or how sold he is on you once you've met. His payments to recruits found out leave him no standing.
- His way out: his other school; while a drive is open in the NIL era, the players' money or a building, whichever he leans to.
- Your way out: other donors who give on his level; the collective's money falling makes every dollar count.
- A break costs: his share of the collective's money (the biggest single giver most); a pledge with money still to come that he could hold back; an old-money circle that follows his lead; payments to recruits under the table inside the NCAA's four years, more when on your watch (his secret: never said or hinted at). At a high school, what the club's money pays for.
- The clock: the drive in its quiet or public phase counting on his lead gift.
- Others with a say: whose ear he has (the AD, the president, the board, the governor; a high school's principal, superintendent, board or AD); your seat hot makes their ear his weapon, a new man's backing or a winning man's safe job takes it away; a program caught with boosters paying keeps them at arm's length.
- Needs: a club president's kids on your team; a bond with the school he'd never walk away from; his first want for his money that only you can give (access, a say in hires, a say on a player, his old high school's players); his fear of his payments coming out.
- His stance is his own (a booster's money is his to give, not a job you decide): strong, he says plainly what he expects his money to buy and can let you know it has other places to go, without a threat he doesn't mean; even, he says what he'd like and asks how you see it; weak, he asks and doesn't push. In the pass test: strong, he pushes back and never begs; even, he makes his case once and takes a no; weak, he owns crossing the line. Always: football is your job; he can say what people are saying and what he expects, and put in a word for a player he likes, but never tells you how to coach.
- A fair challenge: a doubt or a sting on his pride or what he wants for his money, while his case is weak or has something against him. Naming his pass as on the line while it is.
- His asks are not gated by his hand: his stance carries it (proposed, not confirmed).

**The press** (built in LV8, 2026-12-10, `leverage/press.rs`). A reporter on your team's beat now, while you hold the seat; someone else's reporter, or one from an earlier term in the job, has no read.
- Rides on it: his story and his access to you. Decides: both of you (he decides what he writes, you decide what he gets).
- Case: his record as a reporter, how often his reports hold up (careful over 0.85, half of it holds up under 0.55: the media briefing's own marks). How he has covered you (his lean) goes on his card as words only, never into his hand.
- His way out: a national outlet (the whole country reads him, and your program is one story of many); people inside your building who tell him what goes on there (a reporter who leaks); the people around the program who talk to him (his sources).
- Your way out: other outlets on the beat, so you can give a story to any of them; he counts for more when he's the only one who covers you. In the NFL the league's media policy makes you meet him three days a week and after every game, so you can't shut him out.
- A break costs: the access you give (`Folk.media_policy`: an open door he could lose, the little more "fair to all" gives the paper's beat writer, while a closed shop leaves him little to lose), and a beat that lives on your door (the paper's beat writer and columnist, the recruiting site, TV, the high school paper; not the radio shows or the national desks).
- The clock: the postgame podium (he files tonight, and his game story needs your words).
- Others with a say: your seat hot in public (your boss reads every word he writes); your record (this season's from three games, else yours in the job), where winning buys you room to shut him out and losing needs good press; a coach who hasn't coached a game here yet is still winning the town over.
- His needs: the story. The hottest public story you're in about your team (as the press asks them): at 70 heat it runs with or without you, at 40 people want it and it is on the line. A quiet week with no story and no fresh game leaves him needing something to write.
- The club's own website's reporter works for the club: nothing else arms him, and his hand is weak whatever his record.
- Where it shows today: the press conference is picked answers, not a typed talk, so the read reaches it two ways. His hand goes under his question when it isn't even, with the two reasons that count most ("He holds the cards here: a story everyone wants, a national audience." or "She needs you more than you need her: your team is her beat, your open door."). And a no-comment on a story he has with or without you (a strong hand) doesn't cool it and counts as news ("declined to comment" runs in it), where any other no-comment cools the story by 0.92 and is no news; the pick says so before you choose. His card, stance, a fair challenge and his respect (a professional's) are ready for the day the press conference takes typed lines (`docs/handoff/agreed-not-built.md`, "Typed press conferences").
- Sizes (proposed, not confirmed): careful +1, rumors -1; a national outlet +1, sources inside your building +0.75, his own sources +0.25; three or more other outlets -0.5, the only one +0.5, the NFL's media policy +0.5; your open door -0.5, the little more -0.25, a closed shop +0.5, a beat that lives on your door -0.5, the club's own website -2.5; the story at 70 heat +1.25, at 40 +0.5, a quiet week -0.25; your seat hot +1, your record at 0.6 or more -0.5 and at 0.4 or less +0.5, no game here yet +0.25; the postgame podium -0.25. His case and hand on the shared bars.

**Everyone else** (LV9, built 2026-12-10, `talk/everyone.rs`; every size proposed, not confirmed). Every kind no other lane holds. His stance comes in one of five frames (`Frame`): LV1's job talk; a man after something you decide (a job, his draft spot, your word on a kid); a man who holds something you want (his players, a kid he'd steer, a job he can offer you, his read in his club's room); a peer; and the rules. Who decides gains two answers: the rules, and others named in words (a kid and his family, a club's draft room).

- *Your juniors* (a graduate assistant, analyst or quality-control coach, when you're the head coach). Rides on it: his post and his next step, and you decide. Case: the room he helps with grown well or poorly (plus or minus 0.25). Way out: one of the young coaches people talk about (the top quarter by name, +0.5); full-time jobs at his position open at two or more schools of the division (+0.25). Your way out: young coaches line up for his post (-1). Cost: the post is year to year, so letting him go costs you nothing (-0.5). Clock: a graduate assistant in his second season (-0.25), since the NCAA allows two years and a third only with 24 semester hours done (Bylaw 11.01.3). A weak hand asks for nothing, not even a raise. Up for a full-time job on your staff he's after his first one, on the line: he knows your system and players (+0.5); good coaches out of work at the job (-0.5).
- *A coach on the same staff*, when you're an assistant: his standing beside you, decided above him; his record as LV1 reads it; his name against yours (plus or minus 0.5 at 2 points apart, 1 at 4).
- *Your support staff.* The strength coach, operations, the chief of staff and a college's personnel director are the head coach's own picks: one who came with you +1; in your first 240 days the last head coach's man is on the line (-0.5: a new head coach usually brings his own). The trainer: the rules decide (+1), since under the NCAA's independent medical care rule a coach can't overrule a medical hold or hire and fire the medical staff alone (at the NFL, the independent doctor on concussions). Academic support: the rules decide eligibility, and he answers to the athletic department (+0.5). Communications, the cap manager and an NFL club's scouting director answer above you (+0.5). His years; his department head's skill against the level's typical head (plus or minus 0.75 at 3 points apart); three or more as good out of work (-0.5); past 60 (-0.25).
- *A candidate in an interview* (a coach elsewhere or out of work, a high school coach up for a college job): the job, it takes both of you, and it's on the line. His record where he is; a job of his own (+0.5), a junior post elsewhere (-0.5: this would be his first full-time job) or none (-1); a school courting him (+1); his market (the hottest quarter +1, the coldest 40% -1); open jobs like it (+0.25); good coaches out of work (-0.5); camp within 60 days with the job still open (+0.5); your hot seat; past 60; a job that would bring his family home (-0.25). His career, money and say weigh less the weaker his hand, as a holdover's do.
- *Coaches at other programs.* A peer: his team's last three seasons (plus or minus 0.5), his name against yours, his program a step bigger or smaller (plus or minus 0.5 at 10 points of prestige). A reference: your word on a coach he knows, his to give. Calling with a player: what he holds (below). A college coach calling you, the high school coach: his shot at your kid, and the kid and his family decide; bigger programs after the kid (-0.5) or his the biggest (+0.5); his old players from your school on his roster (+0.25 one, +0.5 two or more).
- *High school coaches:* his players' recruitment, and the players and their families decide. His best kid (4 or 5 stars +1, 3 stars +0.5, none colleges are after -1), five or more offers (+0.5), more 3-star kids (+0.5), his team's last three seasons (plus or minus 0.25), his old players on your roster (+0.25 one, +0.5 two or more), an ambitious man who'd like a college job one day (-0.25).
- *A recruit's circle:* a trainer with a kid holds the kid (as above); a feeder coach or the youth league's man holds the boys he sends up, more when your program loses (boys look elsewhere, +0.5) and less when it wins (-0.5).
- *Other clubs' scouts:* at a college, his players' place on the club's board, decided in the club's room: none of yours on the boards +0.5 (his look is rare), three or more -0.5 (every club wants in); at the NFL a peer.
- *Draft prospects* (an NFL seat): where his club takes him, decided in its draft room, by the boards' round (first +1.5, second or third +0.5, fourth or fifth 0, sixth or seventh -0.5, off the boards -1.5), on the line at his combine or draft talk. A fair challenge on a weak case hits home.
- *Officials:* the call on the field, and the rules decide: he answers to his league's office (+1), and arguing past a point is a 15-yard unsportsmanlike flag on you (+0.5). A doubt never hits home.
- *Compliance:* what the program may do under the rules: he answers to the athletic director and the rules (+1); an open case at the program (+0.5); a penalty in the last five years (+0.5).
- *Another school's people hiring you* (its athletic director, president, owner): your job, and it takes both of you. Good head coaches out of work (+0.5); you with a job (-0.5), your seat hot (+0.5), out of work (+1); your name wanted (-1) or cold (+0.5); his job a step up from yours (+0.5) or down (-0.5).
- Not here: a reporter on your beat (the press's read, LV8). No read yet: a player's or recruit's family (LV4). No read: another team's support staff, a drawn staff member, and someone in your own life.

Respect (the shared rule): a candidate talks to the head coach he'd work for, a college coach to the high school coach whose players he's after, and a draft prospect to an NFL head coach as he would his own, all with the college and high school game's respect.

## Sizes (proposed, not confirmed)

A coach on your staff (`leverage.rs`):
- His unit's points against the usual: within 15% nothing; 15-30% off plus or minus 1; past 30% plus or minus 1.5. A position coach's teaching record plus or minus 0.75.
- The team's record since he came: a winning share of 0.6 or more +0.5, 0.4 or less -0.5.
- The trend: his unit 15% better than the season before +0.5, 15% worse -0.5.
- Three or more signings through him in the last classes +0.25.
- His market: the hottest quarter of his rung +1, the coldest 40% -1. A school courting him now +1. Open jobs like his now +0.25.
- A man on your staff who could step up -0.5. Three or more good coaches out of work at his job -0.5.
- Two or more seasons left on his deal with half or more owed +0.5; his deal ending after this season -0.5.
- Three or more players at "In his corner" or closer +0.5, one or two +0.25. Two or more unsigned commits through him +0.5, one +0.25. A donor at 0.75 warmth or more +0.25.
- Your seat at 0.5 or hotter: -0.5 with a weak case, +0.5 with a strong one.
- Past 60 -0.25. His roots in this state -0.25. Paid over his market -0.25, under it +0.25.
- Case: weak at -1 or less, strong at +1 or more. Hand: weak at -1.5 or less, strong at +1.5 or more.
- A fair challenge: no trust, -0.02 mood for an average man on an item that weighs 1.
- Respect worn at trust 0.2 or under.

Your players (`leverage/player.rs`):
- His film: an average game grade of 68 or more (the fact sheet's good season) +1, 76 or more +1.5; under 54 (its bad season) -1, under 46 -1.5; three graded games to count.
- His place: benched for his play -1, for breaking team rules -0.5, while hurt 0; buried after two seasons -1; a job won in the last month +0.5; starting now or last season +0.5; in the rotation last season +0.25.
- A slump -0.5, his effort flagged -0.5, an award +0.5.
- The portal's market: beating half the starters at his spot at his level +1, a fifth +0.5; half at the level below +0.25; else -0.5. The window open now +0.25 when the market holds something for him. His last college season -0.5.
- The scouts' word: the first round +1, the second or third +0.75, rounds four to seven +0.25, likely undrafted -0.25.
- A high schooler: FBS offers, or committed or signed to an FBS school +0.5; other offers +0.25.
- A pro: dead money of half his cap number or more +0.5; his deal ending with the market paying 1.1 times his deal or more +0.5, under 0.75 times -0.5.
- A starter: the first man behind him within 2 overall points -0.5; none within 6 +0.5.
- A commit at his spot next year: four stars or more -0.5, else -0.25. A transfer your staff has offered at his spot -0.25.
- An open case -1; a suspension or a team rule broken in the last month -0.5.
- A captain +0.5, else the leadership council +0.25. Three or more close friends on the team +0.25. A commit who is close to him +0.25.
- His position coach in his corner +0.25. A parent who called in the last two weeks +0.25. Your seat at 0.5 or hotter: -0.5 with a weak case, +0.5 with a strong one. A high schooler's colleges asking you about him -0.25.
- Grades near or under the line -0.25. Homesick +0.25, else playing in his home state -0.25. Paid under what players like him get +0.25 (+0.5 far under). Snaps needed before the draft -0.25. A pro at 30 or older -0.25.
- The same case and hand bars as a coach's.

Your boss (`leverage/boss.rs`; plus counts for him, minus for you):
- Your season in the job: the first -1, the second -0.5.
- Your last two seasons here against the bar (read as above): 0.12 short +1, 0.3 short +1.5, and the same past it the other way. A national title, a Super Bowl or a state title in your last three seasons -1.5; a conference title or a Super Bowl trip -1.
- Your last judged goals (last season's or this one's): more missed than met +0.5, two or more and all met -0.5. This season on course to miss his wins goal +0.5, to clear it -0.5.
- Your recruiting classes in your first three seasons at 0.6 of a full swing (25%) from the three before you: -0.5 ahead, +0.5 behind.
- Your hot seat +1. A high school boss under his verdict's line (the principal 0.25, the athletic director 0.35) +1, at 0.6 trust or over -0.5.
- Hotter names who'd take your job: five or more +1, none -1. Your buyout at 0.75 of a fifth of its money or more -1, 0.4 or more -0.5, 0.2 or less +0.5. A high school stipend +0.5. An NFL deal with three or more seasons left -0.25.
- An offer waiting -1, else a job you turned down in the last year -0.5. Your market: the hottest quarter -1, the coldest 40% +1.
- Players in your corner and your unsigned commits: LV1's sizes (three or more -0.5, one or two -0.25; five or more commits -0.5, fewer -0.25).
- Your deal ending after this season +0.5. Your seat ripe in season, or the season over with the decision due, +0.5. Past the review or before the opener -0.5.
- Others with a say, each 0.5 either way: the public story at 50 or hotter; the biggest booster or the president at 0.3 trust or under, or 0.7 or over; two or more donors who know you at 0.75 warmth or over, or 0.25 or under; the owner's hurry at 1.2 or over, or 0.8 or under; a high school's other judge under his line or at 0.6 or over; the booster club's president.
- A boss who didn't hire you +0.5.
- Hand: LV1's bars (weak at -1.5 or less, strong at +1.5 or more).
- His yes to an ask: times 1.35 when you hold the better hand (to 0.92 at most), times 0.65 when he holds the cards; an extension while your job is on the line at most 0.02 unless you hold the better hand.

Agents and GMs (`negotiate/leverage.rs`, LV6):
- His number against what the market pays: up to 5% over +1, up to 15% over 0 (the usual room), up to 30% over -0.5, past it -1.
- Three or more other clubs that would bid +1 (+0.5 at most for a man the market pays like a backup, nothing for one it pays the minimum, since any club finds another like him), one or two +0.5, none -1. Another club's offer on the table or terms agreed +1.
- Starters ahead of him at his spot -1, a man within 3 grade points behind him -0.5, nobody who could start +0.5. The tag still open to you -1, the tag gone (deadline passed, used, no room) +0.5, only for a man a club would tag by the AI's own rule (`market::tag_worthy`: a market grade of 80 or more on your club's read, the tag within half again his worth a year). Your tender -1; an offer sheet the old club can match -1. Two or more free agents at his spot within a point of him -0.5. Your cap short of his number in year one -0.5, twice his number or more +0.25.
- The market opening within 30 days (with a bidder) +0.5; the negotiating window or free agency's first week +0.5, more than 30 days in -0.5, camps or the season -1; an extension with two or more seasons left -0.5, a contract year (with a bidder) +0.5.
- His client's top want met at your club (0.5 or more) -0.5, missed +0.5.
- A GM's man he'd keep +1, one reason to move him -0.5, more -1. His need at your man's spot: badly (2.5) -1, a hole (1.2) -0.5, none +1. Three or more other buyers (or two or more sellers of a man within 3 points of yours) +0.5, none -0.5. Your need: badly +1, a hole +0.5, none -0.5; two or more other sellers -0.5; three or more other buyers for your man -0.5; your own reason to move him +0.5.
- His cap room over 10% +0.25, 3% or under -0.5. Your clubs' past trades worth 500 or more on his chart to your side +0.5; a bluff of yours he caught +0.5. The trade deadline within 14 days +-0.5 for the side that needs the deal.
- Case and hand at the staff's bars.

A booster (`booster.rs`):
- Case: the top booster's or biggest giver's gift, or the booster club, +0.5. Your record since you took over: a winning share of 0.6 or more -0.5, 0.4 or less +0.5. Your word broken to him +0.5; a broken word he heard of +0.25; once you've met, his warmth at 0.75 or more -0.5, 0.35 or less +0.5. His payments found out -1.5.
- His other school +0.5 when it pulls 0.3 or more of his giving, else +0.25. His lean to the players' money or buildings past 0.4 while a drive is open +0.25.
- Three or more donors here on his level -0.5, none +0.5. The collective's money falling or a big giver gone +0.25.
- The biggest single giver +1; a share of the collective's money of 0.12 or more +0.5, under 0.06 -0.25. A pledge with half or more still to come +0.5, less +0.25. An old-money circle +0.25. Payments under the table in the last four years +0.5, on your watch +0.75. At a high school, the club's money +0.5, a booster's +0.25.
- The drive counting on his lead gift +0.5.
- The ear of those above you +0.5 for the biggest giver, else +0.25. Your seat at 0.5 or hotter +0.5; a new man -0.25; a safe job on a winning record -0.5. The program caught with boosters paying in the last four years -0.25.
- His kids on your team -0.5. His bond with the school at 0.85 or more -0.25. His first want yours to give -0.25. His fear of his payments coming out -0.25.

Recruits, transfers and their families (`leverage/recruit.rs`):
- His stars: five +1.5, four +1, three 0, two -0.5, unranked -1.
- A transfer's play: starting at his level +1, a shot to start +0.5, starting a level down +0.25, else -0.5 (lane LV2's bars, 0.5 and 0.2 of the starters).
- His other offers against yours: bigger +1, about yours +0.25, none as good -0.5, none at all -1; ten or more +0.25 more.
- Official visits elsewhere +0.25. His top schools without you +0.5. Committed elsewhere +0.5.
- Your commits at his room in his class: two or more -0.5, one -0.25. Others offered there: three or more -0.5, else -0.25 (a transfer: two or more -0.5).
- The best name in your class +0.5; the first four-star or better +0.25.
- Signing day within 45 days: -0.25 with nothing as good as your offer, +0.25 with bigger ones. A transfer's last season -0.25.
- Short of the academic line -0.5. A home want of 0.25 or more: within 250 miles -0.25, 800 or more +0.25.
- His family's money: tight (under 0.25) -0.25, comfortable (0.8 or more) +0.25. A player of yours's options past the team in words at a point either way.
- The same case and hand bars as a coach's. Money weighs 0.3 (weak) and 0.6 (even) while your offer is what rides on it.

## Lanes

- **LV1** (this lane): the shared read, the stance, the fair challenge, asks, gives, wants and line facts; respect for every kind; a coach on your staff filled in; Cain's McNeil talk held by tests on the game's side; the replay on the real model (facet `mcneil`) waits for a valid key (the API rejected it on 2026-12-10).
- **LV2** (built 2026-12-10): your players' factors, a player's stance, his role and draft in the fair challenge, his money on the line; held by `leverage_player_tests.rs` on the game's side. No real-model replay: the API key was rejected (401) on 2026-12-10, so a fresh thread replays a player's talk once a valid key is in.
- **LV5** your boss: built 2026-12-10 (`leverage/boss.rs`; "Your boss" above). The shared read gained a part for his read of you (`Part::YourCase`, `Leverage::judges`), so the card, the stance, the fair challenge and his wants read from his side; his yes to your asks moves with the hand (`folk::boss::chance_with`); the carousel's buyout read and its pool of names are shared with the world (`staff::fire_cost`, `fire_share`, `hotter_names`). Not run on the real model (the key).
- **LV3** recruits and transfers and **LV4** parents (built 2026-12-10, one lane after WA1): held by `leverage_recruit_tests.rs` on the game's side. Their reads set `frame: Frame::Job` and keep their own stances (`recruit::stance`). No real-model replay: the API key was rejected (401) on 2026-12-10.
- **LV7** (built 2026-12-10, thread "Give boosters the leverage read"): boosters and a high school's booster club president, in `talk/booster.rs` (the read, the stance, the case's heading, the stake that is his pass), the booster arm in `leverage::read`, a booster's wants and pass in `leverage::judge`, boosters' respect with the college game's. Held by `tests/booster_leverage.rs` and the game's `booster_tests.rs`; the replay on the real model (facet `booster`) waits for a valid key (the API rejected it on 2026-12-10).
- **LV6** (built 2026-12-10): the agent, or a pro on his own deal, and the other club's GM on a negotiation call, every factor read from the desk's own deal math, their stances, his client's money and the GM's club in the fair challenge; held by `tests/deal_leverage.rs` on the engine's side. Its reads carry two frames of their own, `Frame::Deal` (a contract across the desk) and `Frame::Trade` (a trade between clubs), which pick the card's heading, the stance and the fair challenge. No real-model replay: the API key was rejected (401) on 2026-12-10, so a fresh thread replays an agent's and a GM's call once a valid key is in.
- **LV8** (built 2026-12-10, PR 965): the press, in `leverage/press.rs` ("The press" above).
- **LV9** (built 2026-12-10): everyone else in `talk/everyone.rs`, as "Factors by kind" says, held by `tests::leverage_everyone`. It adds `Leverage::frame` and two answers to who decides, so a lane that builds a `Leverage` by hand sets `frame` (LV1's job talk is `Frame::Job`, and so are your players', the press's and your boss's, whose stances are their own). The replay on the real model waits for a valid key, as LV1's does.
