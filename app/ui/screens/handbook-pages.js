/* The Handbook's pages (update 3, lane 8: H8, H9; board 38). One plain page
 * per system, written from docs/reference/how-it-works/: what it is, how it
 * works in four points, what each level does differently, where you see it
 * and the related pages. The live parts (your own players, your staff's
 * reads, the dates coming up) come from the game: `l8_page` in
 * crates/afm-game/src/lane_handbook.rs.
 *
 * Adding a page (lanes 7, 9, 10 and 11): call hbAdd({...}) from your own
 * screen file with the fields below, name it as the `help` of your screen's
 * row in nav.js, say what the screen shows with hbScreen(screen, on) if you
 * want it marked, and add its live example as one arm of `live`
 * in lane_handbook.rs (it returns the same shape as the others). A page
 * with no live arm still shows; its "From your save" box just stays out.
 *
 *   id      short key ("film")         group   one of HB.groups, or a new one
 *   title   "Film room"                lede    two sentences at most
 *   how     four [title, text] points  lv      {hs, college, nfl}: one line each
 *   where   [[label, screen, args, levels?]]   rel   related page ids
 */
"use strict";

const HB = { groups: ["The players", "Building the team", "Running the team"], pages: [], screens: {} };
function hbAdd(p) {
  const i = HB.pages.findIndex((x) => x.id === p.id);
  if (i >= 0) HB.pages[i] = { ...HB.pages[i], ...p }; else HB.pages.push(p);
  if (p.group && !HB.groups.includes(p.group)) HB.groups.push(p.group);
}
// What a screen itself shows, for the panel its "?" opens (the page is the
// screen's row in nav.js, `help`): [title, text, pin] where pin is a column
// or label on the screen that the panel marks with its number (found by its
// text).
function hbScreen(screen, on) {
  HB.screens[screen] = on;
}
const hbPage = (id) => HB.pages.find((p) => p.id === id);

// ---------- The players ----------
hbAdd({
  id: "ratings", group: "The players", title: "Ratings",
  lede: "Every player has 67 ratings from 1 to 99, one for each thing he does, on the same scale from high school to the NFL. A position rating weighs the ones that position needs.",
  how: [
    ["One scale for every level", "A 60 is a 60 anywhere. A high school star and an NFL starter sit on the same line, so most high schoolers rate far below the pros."],
    ["Position ratings weigh what the spot needs", "His rating at a position mixes the ratings it uses: a quarterback's arm, accuracy and decisions, a corner's speed, coverage and ball skills. Height and weight don't count in it; they count in how well he fits the spot."],
    ["You see reads, never the number", "Every rating is a range from your staff, with yours beside it from your own looks. Your own players read narrow; other teams' players read wider. Hover a rating's name for what it does and how it grows, and its range for how it moved since last season."],
    ["The level rating ranks him", "\"89 among seniors\" or \"73 among FBS players\" says where your staff's read puts him in his group, from 1 to 99, on a scale pooled over five seasons. It is not his rating: lists show the same read as a range. Hover it to see how many rated above. It is a label for comparing and changes nothing on the field."],
  ],
  lv: {
    hs: "Ratings grow fastest from 14 to 18. Level ratings compare him with every high schooler in his class, nationwide. You see your own players every day; other schools' only on film.",
    college: "Level ratings put every college player on one scale set by FBS seasons; FCS and smaller colleges read a little lower for the competition. Recruits arrive with wide ranges that narrow once your coaches work with them.",
    nfl: "No level rating: a pro is his rating, on the same 1-99 scale. Bodies are mostly done; reads and technique still grow into the late twenties.",
  },
  where: [["Squad", "roster"], ["Player page, Profile › Attributes", "player", { tab: "Attributes" }], ["Depth chart", "depth"], ["Compare players", "compare"]],
  rel: ["body", "scouting", "development"],
});
hbAdd({
  id: "body", group: "The players", title: "Body and speed",
  lede: "A player's body sets what his ratings can do on the field. Speed is his own gift, not a sign of football skill: a burner can be raw and a slow player polished. The forty is what the stopwatch says, from his speed, his acceleration and his weight.",
  how: [
    ["Speed is top speed for his size", "Acceleration is how quickly he gets there. How fast he plays mixes the two by position: linemen lean on burst, receivers and the secondary on top speed. Of two players with the same speed rating, the stopwatch favors the lighter one."],
    ["The forty comes from both and his weight", "Speed counts three times as much as acceleration, and every pound over 220 adds a little time. Lighter than about 175 lb, less weight stops helping."],
    ["Measured or listed", "A forty is exact once someone times him electronically: a camp, spring testing, the combine. Until then your staff shows a range, and school listings run tall and heavy."],
    ["Bodies grow by the date", "Height follows the real growth curve and weight fills out by position, so the oldest in a class are the biggest. Speed grows with the body: a senior has about 96% of his top speed. The weight room adds pounds toward his position's weight, never past it."],
  ],
  lv: {
    hs: "Most forties are hand-timed and run 0.2 to 0.3 seconds fast, so your staff and college coaches discount them. Bodies are still growing, nearly full height by 17 and heavier through senior year: a receiver adds about 20 lb from 14 to 17, a lineman 30 or more.",
    college: "Spring testing and pro days give the times on file; pro day forties run fast, and NFL clubs discount them. Receivers and backs arrive near their grown weight; linemen fill out until about 22, and a late-growing tackle can add 60 lb. More weight at the same speed rating means a slower forty.",
    nfl: "The combine forty is the number everyone quotes. After about 28, speed fades a little each year, and backs and corners feel it first.",
  },
  where: [["Player page, Profile › Body and testing", "player", { tab: "Body and testing" }], ["The speed hover on any player", "roster"], ["Recruiting board, measurables", "recruit_board"], ["Draft board, combine numbers", "draftboard"]],
  rel: ["ratings", "scouting", "development"],
});
hbAdd({
  id: "scouting", group: "The players", title: "Scouting ranges",
  lede: "Your staff never knows a player's true ratings. Every rating you see is a range from the people who watched him: narrow when they know him well, wide when they don't.",
  how: [
    ["Who watched, and how well", "Each coach and scout has his own eye, and so do you. A sharp eye narrows the range and puts it nearer the truth; a weak one misses both ways. Your own read sits beside your staff's and comes only from what you caught, on film or in person."],
    ["More looks help, up to a point", "Each look cuts the random part of a read, but part of every misread is the reader's own lean, and more looks from him won't fix it. A second person's look helps more than a tenth look by the same one."],
    ["Tests measure the test", "Lasers and scales are exact for what they measure, so speed is nearly exact once he's timed. Football skills come only from film, practice and games."],
    ["Potential is words, never a number", "Your staff says how far he can go (\"could start in the Big 12\") and how sure they are. Small schools are harder to read: fewer people see them and the competition tells you less."],
    ["Who he is: two lines", "Away from the ball is how hard he goes when the ball isn't his, and film shows it. In the week is how he works from Monday to Friday, and film never shows that: it takes a school visit, his position coach, the coaches he had before or an interview. Until somebody tells you, the line says who would."],
  ],
  lv: {
    hs: "You see your own players every day, so your ranges are narrow. College coaches see them on visits, at camps and on film, so their reads are wider than yours.",
    college: "Your position coaches and recruiting staff read recruits from film, camps, visits and their high school coaches. Your own players read narrow once your coaches work with them.",
    nfl: "Your scouts and the combine read the draft class; pro scouts read other clubs' players from film. Every club gets the same combine numbers and reads them its own way.",
  },
  where: [["Player page, Reports", "player", { tab: "Reports" }], ["Film room", "film"], ["Scouting department", "scouting"], ["Recruiting board", "recruit_board"], ["Draft board", "draftboard"]],
  rel: ["ratings", "development", "recruiting"],
});
hbAdd({
  id: "development", group: "The players", title: "Development and hidden potential",
  lede: "Players grow toward ceilings nobody can see. Your staff judges how far a player can go in words, never a number, and those judgements can be wrong.",
  how: [
    ["The year decides, the weeks deliver", "Once a year decides how much a player grows; training decides when it lands, week by week, in the skills his position uses."],
    ["Potential moves", "Every rating has its own ceiling, and ceilings move: work ethic, coaching, coachability and playing time push them, injuries pull them down. Young players' ceilings move most; from about 27 they stop rising."],
    ["Coaching, playing time and mood", "Good teaching speeds growth and poor teaching can cost him. Coachable players take more from both. Players who play grow more than players who sit, and a happy player a little faster."],
    ["Breakouts, slumps and age", "Some years a player jumps and some years he slips. Speed and quickness fade from about 27, strength in the early 30s, reading the game last."],
    ["With Open development on", "A switch at the start of a career, off unless you turned it on. Technique and reading the game then have no ceiling. A focus takes one skill from 45 to about 70 in four years, and what nobody works on fades by about 2.5 points a year. The same drill pays less every week and rest makes it fresh again, so two skills side by side stay fresher than one. The best staffs teach about a fifth more than a typical one. His own hours a week, on his Development tab with what moves them, do the same between two players: his job, the fight for it, his mood, home and your talks. A slump's points come back over the next year. Hands and feet slow first; reading the game keeps coming until about 30. His body keeps its limits, and a week he misses teaches nothing."],
    ["Coachable, with Open development on", "A coachable player does what he's told and takes criticism well. He doesn't learn faster for it. How fast a man learns comes from his coaches, his hours and what he does on the field."],
    ["What he does is what he becomes", "With Open development on, the plays he runs in games and practice are what he learns from. A back who runs inside builds Leg Drive and Vision, one who runs routes and catches builds his hands and his routes, and what a man never does goes backward. Bad plays teach too. The more he does of one thing, the less each extra snap of it adds. Your system, the calls, the packages and his snaps decide it, and his staff drills him for the job you gave him. Whom he lines up against in practice counts a little: better men across from him teach him more, and the scout team that gives your starters their look works against the best. His Development tab shows what he does beside most men at his spot and what it teaches him."],
    ["What no drill moves", "With Open development on, no focus goes on Composure, Toughness, Discipline, Motor, Competitiveness or Physicality. What he goes through moves them: close fourth quarters (most for a quarterback, a kicker or a corner), playing hurt, your rules, hard practices, the leaders in his room, a fight for his job. Physicality comes from the weight room and from the hits he gives and takes himself: a back who runs inside gets more of it than one who runs routes, and a starter more than a man who watches. His Development tab says what moved each one this season."],
    ["Where a boy starts", "With Open development on, a 14-year-old's skills come from his past, his body and his own feel for the game. His page says at what age he began, how good his youth coaches were, whether his father played and what else he plays. A boy who began at 14 is about 7 points behind one who began at 7, and by 21 about 2."],
    ["What others see in him", "With Open development on, stars, offers and draft boards rest on what he shows and on a forecast from his age, coaches, own hours and snaps. Scouts can get it wrong."],
  ],
  lv: {
    hs: "Bodies and ratings change fastest from 14 to 18. Technique and the mental game grow more slowly in high school than in college.",
    college: "College coaching speeds technique and the mental game. A redshirt year still grows him, but a starter grows more. Small-college players learn game skills a little slower.",
    nfl: "Most players are near their ceilings. Technique and reads can still grow into the late twenties while speed starts to fade.",
  },
  where: [["Player page, Development", "player", { tab: "Development" }], ["Training", "training"], ["Squad", "roster"]],
  rel: ["ratings", "training", "people"],
});
hbAdd({
  id: "tendencies", group: "The players", title: "Tendencies",
  lede: "A tendency is how often a player tries something, never how well it works. His ratings decide how well; his habits decide how often.",
  how: [
    ["15 habits in 8 groups", "From a quarterback's scrambles to a back's bounce outside, each habit sits on a 1 to 20 scale, with about 10 the typical NFL player."],
    ["Where they come from", "Every player starts with his own habits at 14, nudged a little by his body and his mind."],
    ["They set young", "Results, your staff's style, the scheme, age and big injuries move them each year: fully until about 22, barely after 26."],
    ["Instructions", "You can ask a player to do something more or less often. Disciplined, coachable players who trust you obey more; under pressure, old habits creep back."],
  ],
  lv: {
    hs: "Habits are still forming. What your staff stresses now can stick for a career.",
    college: "Habits still move, but less each year. A new staff's style can reshape a young player.",
    nfl: "Habits are mostly set, so instructions are your main tool. How often he obeys rests on his discipline, his coachability and his trust in you.",
  },
  where: [["Player page, Profile › Tendencies", "player", { tab: "Tendencies" }], ["Plans, instructions", "plans"]],
  rel: ["gameplan", "people", "development"],
});
hbAdd({
  id: "links", group: "The players", title: "Dynamic Links",
  lede: "Dynamic Links are physical gifts that work together: size, reach and leap make a Highpointer. Each is a small edge in its own situations, not a boost to everything.",
  how: [
    ["Two to four body traits", "A link needs every part near the top at his position, on real combine numbers. The weakest part sets its strength, so one elite trait alone makes none."],
    ["It grows smoothly", "A link starts once every part is in about the top 30% at his position and is full near the top 5%. There is no cliff at a number."],
    ["An edge, not a boost", "A full link is worth about five rating points, only in its own situations. His skills still decide how he uses it: a Highpointer with poor hands still drops balls."],
    ["Links stack", "Links that act in different situations each count in full. Two in the same situation: the stronger counts in full, the other at half."],
  ],
  lv: {
    hs: "Rare in high school: most boys are still growing into their frames, so your staff says what a body projects to.",
    college: "Staffs prize them, and spot them before the recruiting sites do: a physical gift can earn a lightly rated player a big offer.",
    nfl: "Common at the top of the NFL. Once he has tested, clubs grade the gift into his draft value.",
  },
  where: [["Player page, Profile › Overview (and More, Dynamic Links)", "player", { tab: "Overview" }], ["Recruiting board", "recruit_board"], ["Draft board", "draftboard"]],
  rel: ["body", "scouting", "draft"],
});

// ---------- Building the team ----------
hbAdd({
  id: "recruiting", group: "Building the team", title: "Recruiting",
  lede: "You find high school players, judge them, win them over and sign them, inside the NCAA's calendar. Stars are the recruiting sites' opinion; your board runs on your staff's grades.",
  how: [
    ["Stars are an opinion", "The sites give stars from what they've seen and where they think he's headed. They see late bloomers and small-school players late, and their misreads last."],
    ["Interest is earned", "A recruit weighs the level, your program's name, playing time, distance from home, academics, development, money and the people he knows. Often a parent's voice decides."],
    ["The calendar decides contact", "Contact, evaluation, quiet and dead periods decide when you can see him and talk to him. Official visits and offers have their own dates."],
    ["Commits and signing", "Most players commit in waves through spring, summer and fall; the early signing period in December and signing day in February make it binding. A commit can flip until he signs."],
  ],
  lv: {
    college: "You recruit on the NCAA calendar, with official visits, offers and two signing periods.",
    hs: "You don't recruit; you help. College coaches visit your practices, and your calls and film help your players get offers.",
    nfl: "No recruiting. The draft and free agency take its place, and your scouts know these players from college.",
  },
  where: [["Recruiting", "recruiting"], ["Recruit board", "recruit_board"], ["Visits", "visits_desk"], ["Calendar", "calendar"]],
  rel: ["scouting", "portal", "calendar"],
});
hbAdd({
  id: "portal", group: "Building the team", title: "Portal and NIL",
  lede: "College players can leave through the transfer portal and earn money from their name, image and likeness. Both decide who stays on your roster.",
  how: [
    ["Why players enter", "Playing time, being buried on the depth chart, mood and a coaching change all push a player toward the portal. Happy players who play rarely leave."],
    ["The windows", "Players enter only in the transfer windows, or when their head coach leaves. Since the 2025 season there is one window, in January (2-16 January in 2026, then ten days from the first business day of the year), and a head coach's change gives his players 15 days from five days after the new hire. From 2022 to 2024 there were two windows, in December and in the spring; before 2022 a player could enter any time."],
    ["Recruiting the portal", "A transfer picks a school by his own wants, like a recruit: playing time, money, the level and the people he knows."],
    ["NIL", "From July 2021 players earn from brand deals and the school's collective. Stars with a big following earn the most."],
    ["High school NIL", "Each state sets its own rule. Most allow deals from local businesses, gear, trading cards and apparel brands, with no school logos, no pay for play and no money to move schools; Alabama, Hawaii, Mississippi, South Carolina and Wyoming bar it. Arkansas and Missouri allow it only once a senior signs with a college in the state, and Texas only with a college, paid after high school. Few high schoolers earn anything: the famous five-star quarterbacks most. A player's page shows his deals and his state's rule."],
  ],
  lv: {
    college: "Your roster changes every winter and spring. Keep players playing and happy, and watch the NIL budget.",
    hs: "No portal at high school. Your players' next step comes through recruiting. Where your state allows it, your stars can earn NIL money of their own; you can't arrange it.",
    nfl: "No portal in the NFL. Free agency, trades and waivers move players, and contracts take NIL's place.",
  },
  where: [["Portal", "portal_desk"], ["NIL", "nil_desk"], ["People", "people"]],
  rel: ["recruiting", "people", "contracts"],
});
hbAdd({
  id: "draft", group: "Building the team", title: "The draft",
  lede: "Each spring the NFL's 32 clubs pick the year's best college players over seven rounds, each from its own board.",
  how: [
    ["Every club has its own board", "A club ranks prospects from its scouts, coaches, the combine and the public's grades. A GM who trusts his staff leans on the public less."],
    ["Need and position", "Quarterbacks and pass rushers are worth more; clubs draft for need, more so after the first two rounds."],
    ["Testing and red flags", "The combine adds the same measurements to every club's file. Physical gifts lift a grade; suspensions and character worries cut it, and small schools are marked down."],
    ["Declaring, and after", "Underclassmen declare by mid-January, mostly the ones graded for the first rounds. Players nobody drafts sign where they see the best path to the 53."],
  ],
  lv: {
    nfl: "You run the board and make the picks on the clock. Draft-day trades are priced on each GM's own value chart.",
    college: "Your players declare or come back. Who gets picked tells recruits what your program does for them.",
    hs: "Years away for your players, but every college coach recruits with it in mind.",
  },
  where: [["Draft board", "draftboard"], ["Pre-draft", "predraft"], ["Scouting department", "scouting"]],
  rel: ["scouting", "contracts", "body"],
});
hbAdd({
  id: "contracts", group: "Building the team", title: "Contracts and the cap",
  lede: "An NFL contract is salary plus bonuses, under a hard cap. A signing bonus is paid at once but counts in equal shares over up to five years.",
  how: [
    ["The cap hit", "What counts this year: his salary plus this year's share of his signing bonus."],
    ["Dead money", "Cut or trade him and every bonus share still to come counts at once, plus any guaranteed salary. After 1 June it splits over two years."],
    ["Tags and tenders", "One franchise or transition tag a year keeps a star, at a price set by the top salaries at his position."],
    ["Free agency", "A free agent's price comes from where he ranks at his position, cut for age. He weighs money after state tax, guarantees, role and the city."],
  ],
  lv: {
    nfl: "Real contracts under the real cap: bonuses, guarantees, tags, extensions and dead money.",
    hs: "No contracts or salaries. Your budget comes from the school district and the booster club.",
    college: "Scholarships and the program's NIL money instead of contracts; players can leave through the portal.",
  },
  where: [["Contracts", "contracts"], ["Salary cap", "fo_cap"], ["Finances", "money"]],
  rel: ["draft", "people"],
});

// ---------- Running the team ----------
hbAdd({
  id: "gameplan", group: "Running the team", title: "The game plan",
  lede: "Your plan sets what your team runs: the offense and defense, how firmly you want them followed, and the opponent's habits you go after. A good plan wins through the players, never instead of them.",
  how: [
    ["Your guidelines, their calls", "You set the system and how firmly you want it. Your coordinators call the plays and lean toward what you asked; down, distance, score and clock still rule."],
    ["A caller's quality", "A better play caller picks better plays for the moment. He gets no bonus on the field: the play still has to win its battles."],
    ["Film study", "Your staff breaks down the opponent's snaps, or you study the tape yourself in the film room: three hours a tape from your week's film hours. More film and a sharper eye find more habits to go after."],
    ["Installs take time", "A system your coordinators know well is called better. Switching costs until the staff and the players learn it."],
  ],
  lv: {
    hs: "As head coach you call both sides unless your coordinators do. Many players go both ways, so plans lean on your best athletes.",
    college: "Coordinators call each side, and NCAA hour limits mean a big install competes with everything else in the week.",
    nfl: "Every snap is scouted. Opponents key your formations, so a habit you never break gets punished.",
  },
  where: [["Plans", "plans"], ["Game day", "gameday"], ["Play designer", "designer"]],
  rel: ["training", "tendencies", "calendar"],
});
hbAdd({
  id: "training", group: "Running the team", title: "Training",
  lede: "Training decides when a player's growth lands and how fresh he is on game day. It doesn't decide how much he grows in a year.",
  how: [
    ["The week", "Each Monday the week's practice runs: strength, speed, conditioning, technique, contact, kicking and the mental side. Recovery and team work grow nothing but keep players fresh."],
    ["The rules", "Every level has its limits: NCAA hours, the NFL's CBA, your state's contact rules. AI staffs keep to them; you can push past on purpose and take the risk."],
    ["Individual plans", "Set a focus for a player and his growth lands there first. A body plan can add or cut weight."],
    ["Practice is a battle too", "Good practice reps move your staff's depth chart a little, and hard contact risks injuries."],
  ],
  lv: {
    hs: "Your state sets contact limits: most allow about 90 minutes of full contact a week in season.",
    college: "In season, 20 countable hours a week, at most 4 a day, with a day off; out of season 8 hours, up to 2 of them film.",
    nfl: "The CBA sets each phase: strength only in phase one, no live contact in OTAs, 14 padded practices across the season.",
  },
  where: [["Training", "training"], ["Plans", "plans"], ["Player page, Development", "player", { tab: "Development" }]],
  rel: ["development", "gameplan", "calendar"],
});
hbAdd({
  id: "people", group: "Running the team", title: "People and morale",
  lede: "Every player and coach is a person, with a personality, friends, a family and a mood. Mood changes how a player grows and whether he stays.",
  how: [
    ["Personality", "Your staff learns who he is over time and writes it in words: how hard he goes away from the ball, how he works in the week, how he takes coaching, his ambition, loyalty, temper and the rest. A man's nature hardly ever changes."],
    ["Mood and morale", "Mood is set at camp each year, then talks, his life and the media move it. A happy player grows a little faster, an unhappy one slower."],
    ["What mood moves", "Unhappy college players lean toward the portal; unhappy pros hold out. A friend leaving hurts."],
    ["Chemistry", "A quarterback and his receivers time throws better after seasons together, and a secondary hands off coverage better."],
  ],
  lv: {
    hs: "Families, grades and jobs after school weigh on your players. Most of them won't play in college, and they know it.",
    college: "Playing time and the depth chart weigh most on mood, and NIL money adds its own pressure.",
    nfl: "Contracts and role weigh most. A grudge from a cut or a trade can last.",
  },
  where: [["People", "people"], ["Staff", "people_staff"], ["Inbox", "inbox"]],
  rel: ["development", "portal", "contracts"],
});
hbAdd({
  id: "calendar", group: "Running the team", title: "The calendar",
  lede: "The world runs on a daily clock with each level's real dates: games, signing days, the portal, the combine, the draft. Continue stops at each part of your day; Next for you plays on to the next thing that is yours.",
  how: [
    ["Two gears", "Continue plays to your next stop: six a day (5 AM, 8 AM, 1 PM, 4 PM, 7 PM and 10 PM on your clock) and every live moment, such as your kickoff. Next for you (Shift+Space) plays the stops with nothing of yours through to the next one that has something: your game and the morning after it, the week's plan when it is in (and the day before the game while parts of it still wait), a meeting or call at its hour, a new decision or one coming due, an answer you were waiting for, a target of your own who picks another school. A long press shows the day it is on, and Stop here ends it. Letters and news wait in your inbox and on the stop's card. Nothing pops up: it lands in your inbox and under Continue."],
    ["Each level's year", "High school runs from summer workouts to the state final; college adds recruiting periods, signing days and the portal; the NFL runs from the combine to the Super Bowl."],
    ["Periods decide contact", "Recruiting has contact, evaluation, quiet and dead periods; the NFL has its own scouting calendar."],
    ["What's coming", "The year strip and Ahead show the next dates that matter, with what each one asks of you."],
  ],
  lv: {
    hs: "Your state association sets the season: first practice, the playoffs and the state final.",
    college: "Recruiting never stops, and the contact calendar decides when you can talk to recruits.",
    nfl: "The league year starts in March with free agency; the draft is in April, camp in July, and the cut to 53 comes before week 1.",
  },
  where: [["Calendar", "calendar"], ["Schedule", "schedule"], ["Inbox", "inbox"]],
  rel: ["recruiting", "training", "draft"],
});

hbAdd({
  id: "rules", group: "Running the team", title: "Rules and infractions",
  lede: "Each level has its own rules, and breaking them can cost money, scholarships, draft picks, games and jobs. Some breaks come out years later, and some never do.",
  how: [
    ["Rules belong to their time", "State associations, the NCAA and the NFL each run their own book, and it changes with the era. From July 2025 the College Sports Commission also rules on the revenue cap and outside deals."],
    ["People break them", "Coaches, players, boosters and agents act from their makeup and the pressure on them. A choice such as going after another school's player, or hearing an agent's number early, says first which rule it breaks, how it's graded and who would know."],
    ["Someone knows", "Whoever knows keeps it or tells, by his own reasons and ties. Paper trails, the press, the law and rivals find some anyway. Not every break leads to a case, and not every charge can be proven."],
    ["Grades count for the team", "In the FBS and FCS each scholarship player earns points for passing and for staying or graduating. A four-year rate under 930 costs the team its postseason and practice hours, whatever its record."],
    ["A case, and your part", "You answer for what you did or knew: tell the truth or don't, accept a ruling or fight it. A lie or a cover-up that's proven makes it far worse, and your boss thinks less of you."],
  ],
  lv: {
    hs: "Your state association rules with its own penalties: the boy sits, games are forfeited, coaches sit, fines, probation, sometimes no playoffs. Your principal brings you what the school found, and you can appeal.",
    college: "Your compliance office reports small slips. As head coach you hear the rest: report it, act on the man, handle it inside or sit on it. The NCAA answers with probation, fines, scholarships, bowl bans, recruiting limits, show-cause orders, suspensions and vacated wins. A suspension is served game by game, by the coach himself, at his next school if he moves. When the College Sports Commission asks about a deal, you say what the staff tells it and whether the player gives the money back, sits or plays, then accept its finding or take it to a neutral arbiter. In July it's also your call what happens with deals NIL Go refused.",
    nfl: "The league office fines clubs, takes draft picks and puts coaches off their sideline. Players' bets and conduct bring suspensions. Your owner sits down with you, and the commissioner hears appeals.",
  },
  where: [["Compliance", "compliance", {}, ["college", "nfl", "hs"]], ["Cases", "compliance_case", {}, ["college", "nfl", "hs"]], ["Infractions, in Data", "infractions"]],
  rel: ["recruiting", "portal", "people"],
});

// ---------- Ground, walk-ons and roster moves ----------
hbAdd({
  id: "ground", group: "Building the team", title: "Ground",
  lede: "Ground is a college's work between seasons: the areas recruits come from, the people in them, and what each of them remembers of you. Your staff works it on the days and hours you give.",
  how: [
    ["Areas and road days", "The country is split into areas the way staffs split it. On Mondays your coordinator drafts the week: who drives or flies where, which schools they see and which scenes are yours."],
    ["People remember", "Coaches, counselors, trainers and families each hold one memory of you: Stranger, Known, Trusted or Home. Visits, calls and kids who do well with you build it; a broken word costs it."],
    ["News, leads and finds", "The people closest to a kid tell the programs they trust first. A lead is a kid with blanks to fill (size, speed, film, grades), and a find is one you saw before the others."],
    ["The campaign", "After signing day your athletic director and staff set goals for the next class. Each is judged before your first game, and you change them only at a Monday meeting."],
  ],
  lv: {
    college: "Head coaches run the whole board; assistants work their own areas from Your desk.",
    hs: "No Ground at high school. College coaches work your halls, and your word about your players counts with them.",
    nfl: "No Ground in the NFL: your scouts cover colleges, and the draft takes its place.",
  },
  where: [["The map", "ground", {}, ["college"]], ["Leads", "groundleads", {}, ["college"]], ["Ground report", "groundreport", {}, ["college"]]],
  rel: ["recruiting", "scouting", "calendar"],
});
hbAdd({
  id: "walkons", group: "Building the team", title: "Walk-ons",
  lede: "A walk-on joins without athletic aid and pays his own way. College rosters are filled out with them, and some earn a scholarship.",
  how: [
    ["How they arrive", "Preferred walk-ons are part of the class plan, local players get walk-on offers in February and on the late signing days, and an open tryout brings students out."],
    ["Your calls", "Who you keep from the tryout is yours. At fall camp your staff names the walk-ons who started or rotated here, and you decide who goes on scholarship where there is room."],
    ["The limit", "From 2025 the limit is on the whole roster, 105 at the top level. Walk-ons already there before that, and the 2025 class's promised ones, don't count against it."],
    ["Why they cost", "A walk-on pays tuition, so money at home matters to him. Where a school gives no athletic aid, as in the Ivy League or at a service academy, nobody is on scholarship."],
  ],
  lv: {
    college: "The tryout and the scholarships are yours as head coach.",
    hs: "No walk-ons at high school. Some of your seniors will walk on in college.",
    nfl: "No walk-ons in the NFL. Undrafted rookies and tryout players fill camp.",
  },
  where: [["Walk-ons", "walkons_desk", {}, ["college"]], ["Squad", "roster"], ["NIL", "nil_desk", {}, ["college"]]],
  rel: ["recruiting", "money", "moves"],
});
hbAdd({
  id: "moves", group: "Building the team", title: "Roster moves",
  lede: "Who stays, who goes and where you'll be thin. Cuts, releases, trades and waivers all cost something: money, roster places or your word.",
  how: [
    ["The needs map", "Your roster spot by spot, this season and the next two, each man compared with the starters at your level, so a hole shows before it opens."],
    ["Planned moves", "A college head coach can plan a cut, and a head coach a staff release, for after the season or a later date. It lands on its day unless you take it off; the list shows the cost and any promise it breaks."],
    ["Waivers and releases", "An NFL release books the dead money. Young players, and after the trade deadline veterans too, go on waivers, where the clubs with the worst records claim first."],
    ["Trades", "Each club prices players and picks by its own chart and its need. An unhappy pro can ask for a trade: you pay him, say no or let his agent look."],
  ],
  lv: {
    hs: "No cuts, waivers or trades. Your roster is the players in your school.",
    college: "A cut player leaves at the next transfer window. At a power-conference school his scholarship stays while he's in school; elsewhere it isn't renewed.",
    nfl: "Cut to 53 before week 1, then a practice squad, injured reserve and a wire every week. The Front office shows who handles what.",
  },
  where: [["Needs map", "needs"], ["Planned moves", "planned"], ["Roster moves", "fo_moves", {}, ["nfl"]], ["Trades", "fo_trades", {}, ["nfl"]]],
  rel: ["contracts", "walkons", "portal"],
});

// ---------- money, facilities, the school and the staff ----------
hbAdd({
  id: "money", group: "Running the team", title: "Finances",
  lede: "Where the program's money comes from and where it goes. What you can spend is only part of what the books show.",
  how: [
    ["The books by level", "A club's published numbers, an athletic department's report or a high school's district budget, gate and fundraisers."],
    ["The football budget", "The part you spend as head coach. The owner, the department or the district keeps the rest."],
    ["Money on people", "Coaches' pay, buyouts and, in college, player money all come out of real budgets. A big action shows its cost before you confirm it."],
    ["Asking for more", "A college head coach can ask the athletic director for a facility; a high school's booster club funds the next room on its wish list."],
  ],
  lv: {
    hs: "District money, gate receipts, an equipment budget you spend and the fundraisers you run.",
    college: "Department and football budgets as published. Private schools show only the federal totals.",
    nfl: "Estimates of the club's money, the gate and its report card. Players' pay sits under the salary cap.",
  },
  where: [["Finances", "money"], ["League money", "money_league", {}, ["college", "nfl"]], ["School office", "school", {}, ["hs"]]],
  rel: ["contracts", "portal", "capital"],
});
hbAdd({
  id: "capital", group: "Running the team", title: "Facilities and donors",
  lede: "Buildings are made of rooms, and rooms are paid for by people. At a college, donors with their own memory decide whether your next building gets built.",
  how: [
    ["Rooms have levels", "Each room is level 1 to 5, read against your conference at a college. A recruit sees it on a visit, the right rooms help growth, and every room ages a little each July."],
    ["Donors are people", "Your development office reads what each could give, in words and never exactly. They talk to each other, so a broken promise travels, and a gift can be tied to you."],
    ["The fever", "Titles, a Heisman, a top pick and big wins make donors likelier to give and to give more. It fades within two years."],
    ["The drive", "A capital campaign for one building: a feasibility study, a quiet phase, a public phase and the close. The building then goes up on its own clock."],
  ],
  lv: {
    hs: "Five rooms and the booster club. Bigger projects go to a district bond vote you can work for in town.",
    college: "Campus, donors, the drive, the project and the pecking order. Your athletic director takes one renovation ask a year.",
    nfl: "The club's rooms are on the players' report card. You ask the owner for the one that needs work.",
  },
  where: [["Campus", "capitalcampus", {}, ["college"]], ["Donors", "capitaldonors", {}, ["college"]], ["The drive", "capitaldrive", {}, ["college"]], ["Your seat", "capitalseat", {}, ["hs", "nfl"]]],
  rel: ["money", "recruiting", "development"],
});
hbAdd({
  id: "school", group: "Running the team", title: "Your high school",
  lede: "A high school coach answers to a principal and an athletic director, lives on a booster club's money and gets players from the schools and youth teams around the school.",
  how: [
    ["Your bosses", "The principal sets the year's goals before school starts and the athletic director adds the program's numbers. You can ask for a meeting."],
    ["The booster club", "It raises money at its events and pays for the next project on its wish list. The ledger shows what came in and went out."],
    ["Feeders", "Middle schools and youth teams send you freshmen. Lending your playbook, a clinic night, an assistant or equipment ties them to your system."],
    ["Athletes in the building", "Your staff keeps an eye out for students playing other sports who could play football."],
  ],
  lv: {
    hs: "This is your seat: the school office and the feeders are both yours as head coach.",
    college: "No school office: your athletic director and boosters take its place.",
    nfl: "No school office: your owner and general manager take its place.",
  },
  where: [["School office", "school", {}, ["hs"]], ["School and feeders", "area", {}, ["hs"]]],
  rel: ["money", "capital", "staff"],
});
hbAdd({
  id: "staff", group: "Running the team", title: "Staff and coaches",
  lede: "Coaches teach, call plays, recruit and scout, and each is a person with a record, a style and ambitions. You see their standing in words; their ratings stay hidden.",
  how: [
    ["Who does what", "Your head coach and coordinators set the plan and call the plays, position coaches teach their rooms, and support staff run strength, health, academics and analysis."],
    ["Hiring", "Candidates weigh the job, the money, the place and you before saying yes. A head coaching job comes with an interview."],
    ["Coaching and players", "A player's growth leans most on his position coach, his coordinator, the head coach and the facilities."],
    ["Coming and going", "Coaches leave for better jobs, retire or get fired, and a firing can leave money owed on the deal."],
  ],
  lv: {
    hs: "A small staff, often teachers, with one man in several jobs at a small school.",
    college: "A full staff with coordinators, position coaches, recruiting and support departments.",
    nfl: "A large staff under the head coach, and a front office with its own scouts beside it.",
  },
  where: [["Staff", "people_staff"], ["Coaches, in Data", "coachdata"], ["Your career", "you"]],
  rel: ["career", "development", "people"],
});

// ---------- you and the world ----------
hbAdd({
  id: "career", group: "You and the world", title: "Your career",
  lede: "Your record follows you from job to job. It decides who calls, what they offer and how long a boss waits.",
  how: [
    ["The job market", "Open jobs, who has called and what you've applied for. A head job means an interview with the people who'd hire you."],
    ["Job security", "Your boss reads your games against what the program is used to. A hot seat is public before anyone is fired during a season."],
    ["Leaving", "You can resign or retire. Out of work you can wait, go on television or take an analyst's post, and searches still call. Coach at another college or in the NFL within a year and your new team buys out the deal you left."],
    ["What you leave behind", "Your career's tabs keep your profile, the story, each season's chapters, your legacy and your office."],
  ],
  lv: {
    hs: "Your principal and athletic director judge the season against what the school usually does.",
    college: "Your athletic director reviews after the regular season; your buyout and what you've built weigh in.",
    nfl: "The owner can fire you during the season or on the Monday after it ends.",
  },
  where: [["Job market", "market"], ["Your career", "you"], ["Legacy", "legacy"]],
  rel: ["staff", "yourlife", "news"],
});
hbAdd({
  id: "coachdev", group: "You and the world", title: "Coach development",
  lede: "You have ten attributes from 1 to 20: 5 is weak, 10 ordinary, 16 one of the best. They are yours alone: no other coach has them. They grow by what you do yourself.",
  how: [
    ["Build your team", "Evaluation is how close your read of a man is. Relationships is how soon he trusts you. Negotiation is what he signs for. Player Development is how fast your players get better. Leadership is how soon your team is over a loss."],
    ["Win you games", "Scheme is how many of your starters fit what you run. Preparation is how many of their favorite plays you know. Adjustments is how soon you find the answer. Game Management is how often the advice on your screen is right. Discipline is how many flags you draw."],
    ["You grow by doing", "Film works on Evaluation, talks on Relationships, your own play calls on Adjustments. It counts every Monday. A week is too short to grow all ten, and what your staff does for you teaches you less."],
    ["Your archetype", "It sets where you start and gives you two abilities nobody else can learn, each better twice as you use it. The Headhunter wins players away from bigger names."],
    ["First Call", "Good players want to play for you before you have called, and some call you every week. It never takes anybody away from you."],
    ["Not Signed Yet", "A player who said yes to somebody else listens to you until he has signed: first when something goes wrong there, later any time."],
    ["Its own page", "The line in the sidebar with your archetype's name shows who the two abilities reach and who listens today, how far each is from getting better, what they won you and what happened."],
  ],
  lv: {
    hs: "All ten count. Both abilities wait, because a high school signs nobody.",
    college: "First Call works on 3- and 4-star players near you, Not Signed Yet on commitments.",
    nfl: "First Call works on good starters other clubs let go, Not Signed Yet in the days between a yes and a signature.",
  },
  where: [["Your archetype", "archetype"], ["Coach development", "coachdev"], ["Your career", "you"]],
  rel: ["career", "staff", "recruiting"],
});
hbAdd({
  id: "yourlife", group: "You and the world", title: "Your own life",
  lede: "You are a person too, with stress, energy and a home. Your evenings are one pool: what the job takes, home doesn't get.",
  how: [
    ["Three readings", "Stress rises with the job's weight and losses and eases with wins. Energy drains with long weeks. Home follows your household and the nights you give it."],
    ["Your evenings", "The day's fixed things come first and your work hours take the rest. Your staff can take a late night off you, at the price of hours and film that week."],
    ["Your people", "A partner, children, parents and old friends, each a person with a life of their own. Weddings, births and losses happen when they happen."],
    ["Your health", "Stress you carry raises the risk. Out sick means no film, no road and no games: your staff's best man runs the team."],
  ],
  lv: {
    hs: "Home is close and the nights are shorter, but the school day comes first.",
    college: "Recruiting takes evenings all year.",
    nfl: "The job weighs the most here, and in season few nights are your own.",
  },
  where: [["Your life", "life"], ["Calendar", "calendar"]],
  rel: ["career", "people", "calendar"],
});
hbAdd({
  id: "news", group: "You and the world", title: "News and stories",
  lede: "What the world is saying, and the stories that build over weeks around you and others.",
  how: [
    ["This week", "Stories you're in, ones you follow and the hottest elsewhere. A story builds, peaks and ends, and what you do moves it."],
    ["What's known", "A story shows what your staff knows against what the public believes. The two can be far apart."],
    ["Meetings", "Some story moments stop Continue and ask for your answer."],
    ["The media", "News is the running record; Media adds the front page, grades, previews and shows."],
  ],
  lv: {
    hs: "Local coverage: your town hears first.",
    college: "Polls, signing days and the portal make their own news all year.",
    nfl: "National coverage all year, with the draft and free agency as loud as the season.",
  },
  where: [["This week", "storylines"], ["News", "news"], ["Media", "media"]],
  rel: ["people", "career", "standings"],
});
hbAdd({
  id: "standings", group: "You and the world", title: "Standings and the postseason",
  lede: "Where you stand and what it takes to play on. Each level and each era has its own way of naming a champion.",
  how: [
    ["The table", "Records by conference, division or district. Ties are broken by the league's own published steps."],
    ["College's field", "Polls only to 1997, the BCS to 2013, then a playoff of four teams, twelve from 2024 and twenty-four from 2027. Bowls take many of the rest."],
    ["Below the FBS", "No bowls: each division has its own ranking every Sunday from October and its own playoff field, picked the day after its regular season. League champions get their places first, the ranking fills the rest."],
    ["The NFL's seeds", "Division winners and wild cards, ties broken head to head, then by division, common games, conference and strength of schedule."],
    ["Other leagues", "Every other league in the world keeps its own table, a tab beside yours."],
  ],
  lv: {
    hs: "State rankings, then the state playoffs: one loss ends the season.",
    college: "The FBS plays conference title games, the playoff and the bowls. Every division below it plays its own playoff.",
    nfl: "Seven seeds in each conference today, and the playoff picture as it stands.",
  },
  where: [["Standings", "standings"], ["Schedule", "schedule"], ["History", "history"]],
  rel: ["gameplan", "calendar", "news"],
});
hbAdd({
  id: "data", group: "You and the world", title: "Stats and data",
  lede: "The world keeps its games and seasons, so you can read any team, player or coach. Stats say what happened; your staff's reads say why.",
  how: [
    ["Game pages", "Each game's score, team stats and player lines, as much as that level keeps."],
    ["Your week's numbers", "Your numbers ranks your team against its level, and Next opponent does the same for the team ahead."],
    ["Leaders and finding", "Leaderboards, Compare, Trends and the Stat finder search players and teams. Hover a stat's name for what it is and which way is better."],
    ["History", "Record books, champions and the Hall of Fame. An era number reads a mark against what an average starter did in the same games."],
  ],
  lv: {
    hs: "Some high school games keep only a box score, so numbers that need every play are missing.",
    college: "Full team and player numbers, with bowls and playoffs counted in the record books.",
    nfl: "Full numbers. The record books count the regular season.",
  },
  where: [["Your numbers", "yournum"], ["Leaderboards", "leaders"], ["History", "history"], ["Glossary", "glossary"]],
  rel: ["ratings", "gameplan", "standings"],
});

// What the main screens themselves show (the panel's "On this screen").
hbScreen("roster", [
  ["Rating", "Your staff's read of how he plays now at his listed spot, as a range: narrow for your own players.", "Rating"],
  ["Class and age", "High school and college players by class, pros by years in the league.", "Class"],
  ["Mood and status", "How he feels about his place, and whether he's hurt, suspended or ineligible.", "Mood"],
]);
hbScreen("depth", [
  ["The order", "Who starts and who's next at each spot. Yours where you set it, else your staff's."],
  ["Reads beside each name", "Your staff's range at that spot, so you can see the gap between a starter and his backup."],
  ["Readiness", "Fresh, sore or hurt: a starter who isn't ready plays worse than his read."],
]);
hbScreen("player", [
  ["Your staff's read", "A range until your staff knows him well; narrow means sure. Speed is exact once he is timed.", "Ratings"],
  ["The level rating", "\"81 among juniors\" ranks your staff's read of him against every high school junior in the country (\"among FBS players\" in college), on a scale pooled over five seasons. Lists show the same read as a range."],
  ["Since last year", "The change since last season, with the reasons on the Development tab.", "Development"],
]);
hbScreen("training", [
  ["The week", "Each day's work by family, and the hours the rules leave you."],
  ["Load", "How hard the week is. Push past the limits and the risk of a practice injury climbs."],
  ["Focus", "A player's own plan: where his growth lands first."],
]);
hbScreen("plans", [
  ["Your system", "The offense and defense you want; your coordinators build the playbook from it."],
  ["How firm", "Firm, a lean or his call: how strongly the coordinators follow your guidelines."],
  ["Instructions", "Ask a player to do something more or less often. He obeys most of the time, not always."],
]);
hbScreen("recruit_board", [
  ["Your grade", "Your staff's grade from film, camps and visits. The board sorts by it; the stars stay for comparison.", "Your grade"],
  ["Interest", "How much he likes you, from contact, visits, playing time and fit. Hover for his top reasons.", "Interest"],
  ["The contact calendar", "Contact, evaluation, quiet and dead periods decide when you can see him and talk to him."],
]);
hbScreen("recruiting", [
  ["Your class", "Who has committed, by position, against the scholarships you have."],
  ["Offers", "Who you've offered and where each one stands."],
  ["The calendar", "The period you're in today decides who you can see and talk to."],
]);
hbScreen("portal_desk", [
  ["Your players in the portal", "Who entered, why your staff thinks he did, and whether he can still be kept."],
  ["Transfers you can chase", "Players in the portal who fit your needs, with your staff's read of each."],
  ["The window", "When players can enter, and how many days are left."],
]);
hbScreen("nil_desk", [
  ["The budget", "What the collective can spend this year, and what is already promised."],
  ["Deals", "Who gets what. Money can keep a player, but it can also stir the room."],
  ["Brand deals", "Money players earn on their own, from their following."],
]);
hbScreen("contracts", [
  ["Cap hit", "What counts against this year's cap: his salary plus this year's share of his signing bonus.", "Cap hit"],
  ["Through", "The last season of his deal.", "Through"],
  ["Room", "The cap, less every contract already signed for that year."],
]);
hbScreen("fo_cap", [
  ["Cap hit", "What counts against this year's cap: his salary plus this year's share of his signing bonus."],
  ["Dead if cut", "What would still count if you cut him in March: every bonus share still to come, plus guaranteed salary."],
  ["Room", "The cap, less every contract already signed for that year."],
]);
hbScreen("draftboard", [
  ["Your board", "Your staff's order of the class, from your scouts, coaches and the combine."],
  ["Grades as ranges", "How sure your staff is: a wide range means few looks or a hard player to read."],
  ["Need", "Where your roster is thin. Clubs draft for need more after the first two rounds."],
]);
hbScreen("scouting", [
  ["Your scouts", "Who reads what, how sharp each one's eye is, and the tastes that tilt his reads."],
  ["Assignments", "Where they go and whom they watch. More eyes on one player narrow the range faster than more looks by one."],
  ["The year", "Fall film, all-star games, the combine and pro days: each adds to your files."],
]);
hbScreen("calendar", [
  ["The year strip", "Your season's phases on one lane and recruiting periods (or the draft year) on the other; the gold line is today."],
  ["Day cells", "Games, things that need you, recruiting or scouting, and the world, at most three a day."],
  ["Ahead", "The next dates that matter, with a countdown."],
]);
hbScreen("inbox", [
  ["Letters", "Every mail with who sent it and why. Some ask for an answer by a date."],
  ["Keywords", "Filter by job, players, recruiting, the portal, injuries, money and more."],
  ["Kept for 30 days", "Mail clears after 30 days unless you save it."],
]);
hbScreen("people", [
  ["Mood", "How each player feels, and the biggest reasons your staff can see."],
  ["Talks", "What you said to whom, and how it landed."],
  ["Ties", "Friends, family and the people around the program."],
]);
hbScreen("gameday", [
  ["The opponent", "Your staff's scouting: their habits and the matchups they want."],
  ["Your plan", "What you'll run at them, and the habits you go after."],
  ["Kickoff", "Watch it, call it yourself, or let your staff call it."],
]);
hbScreen("schedule", [
  ["Results", "Every game with its score and a link to its page."],
  ["What's next", "The next opponent and how your staff reads them."],
  ["The year", "The whole season's dates, including the ones that aren't games."],
]);
hbScreen("compliance", [
  ["Your suspension", "Shows on top while you're out: the games you miss, who has them and the day you're back."],
  ["The office", "Who watches the rules and how much they find. A college head coach picks lean, standard or full backing; a high school has no office.", "The office"],
  ["Where you stand", "Open cases, what earlier ones still hold the team to, and breaks you know of that aren't out. At a college it's Your risks.", ["Your risks", "Where you stand"]],
  ["The rules", "Every rule in force at your level today, what it costs and how a case runs.", "The rules"],
]);
hbScreen("compliance_case", [
  ["Where it stands", "What comes next and who rules. Only what you would really know shows."],
  ["The allegations", "Each rule and when it was broken. While it can still be fought, how firm the charge is.", "The allegations"],
  ["Your choices", "What you did in it, and any meeting still waiting for you.", "Your choices"],
]);
hbScreen("infractions", [
  ["Public cases only", "A college case shows once its notice of allegations is out or it goes to an arbiter, a state's or the league's once ruled."],
  ["The filters", "Level, school or state, rule and penalty. Press a year to see only its cases.", "By year"],
  ["Penalties", "Each in its body's own words, bright while it runs and dim once it is over."],
]);
