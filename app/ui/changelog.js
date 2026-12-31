// What's new (Cain, 2026-11-13): the changelog on the opening screen, written
// for players. A few short lines per version, in plain words: what you will
// notice, with no PR numbers, code names or build talk. Newest first. A
// version that changed nothing you can see is left out.
//
// Versions from 0.2.492 on write themselves: .github/scripts/patch_notes.py puts each
// shipped build's panel between the two auto markers below, from the Patch note section
// of its merged pull requests (see docs/patch-notes.md). A build only gets a panel when a
// pull request in it has that section in plain words. Entries under the markers are
// hand-written and frozen; do not add new ones by hand.
//
// `v` is the app number (0.2.<build>), `date` the day it came out, `title` a
// few words on the version, `notes` three or four short lines. The patch notes
// (afm/patch-notes.md) keep the full story for the team.
"use strict";

const CHANGELOG = [
  // auto:start (written by .github/scripts/patch_notes.py, do not edit by hand)
  {
    v: "0.2.1518", date: "31 Dec", title: "Your coach, your way: ten attributes and the Headhunter and 2 more",
    notes: [
      "Summer school now counts for high school players and recruits. Get a boy with a failed class to go, and it can clear him for the fall or for college.",
      "A high school player who gives you his word goes to his state's own summer school, or skips it, by who he is.",
      "He makes up the class he failed first. A pass lifts his GPA and can clear him to play in the fall where his state allows it.",
      "A class he lost credit for by missing too much can be won back there too.",
      "You can ask a recruit too. His counselor tells your staff how he goes.",
      "A signee who is one core course short takes it at home after graduation and joins you once he passes.",
    ],
  },
  {
    v: "0.2.1515", date: "31 Dec", title: "Teams weigh how a man works when they pick who stays and 4 more",
    notes: [
      "Throwing near the goal line is as hard as in real football now, so the good quarterbacks stand out there.",
      "Receivers run their routes to the goal line instead of stopping a few yards short of it.",
      "Coaches call more plays into the end zone, and more bootlegs that get the quarterback on the move.",
      "Quarterbacks scramble around more near the goal and throw the ball away when nobody is open.",
      "A few more drives end in a field goal, close to the real rate in college and the NFL.",
      "When your star asks for something and you say yes, it now counts. It goes on your promises, and he remembers whether you kept it.",
    ],
  },
  {
    v: "0.2.1510", date: "31 Dec", title: "Take a captaincy away for misconduct",
    notes: [
      "You can now take a captaincy away from a player who broke the rules or got arrested, for one game or the season. He, his friends and the whole locker room react to how fair it was.",
      "When you rule on a captain, his captaincy is on the table too, alone or with a benching or suspension.",
      "The game first tells you what it would come to, and only your next choice does it.",
      "Take it over something small and you lose trust with him and the room.",
      "He can earn it back with four clean weeks. His fellow captains may come and ask you for him.",
      "Other head coaches do it too, about as rarely as real ones.",
    ],
  },
  {
    v: "0.2.1509", date: "31 Dec", title: "Answer the NCAA in your own words and 4 more",
    notes: [
      "College coaches in standard careers now move players to new positions about as often as real ones, and your own staff tells you whom it moved. A man stuck behind better players gets a new chance.",
      "Coaches look at who is ahead of a player. Men who don't play are the ones who move; starters mostly stay put.",
      "An edge rusher is no longer taken for a fast receiver: his speed is read for his size.",
      "A player who moves keeps his weight that day, and his new position's program changes it over the years.",
      "Your college staff's moves come to your inbox in one message each fall camp.",
      "NFL clubs now draft each position about as often as real clubs do, so more receivers hear their name called. Your draft board is lined up the same way.",
    ],
  },
  {
    v: "0.2.1504", date: "31 Dec", title: "High school teams run as often as real ones, so passers are sacked as often as real and 12 more",
    notes: [
      "While you're home on doctor's orders, your acting head coach runs the team's day, press conferences included.",
      "No press conferences to answer while you're out.",
      "Your staff takes the team's meetings, and nobody thinks less of you for being home.",
      "A meeting with your boss waits until you're back.",
      "College players on every team now decide for themselves whether to take summer classes, so more of your men stay on track for their degree without you asking.",
      "A player goes to catch up on his degree, to join the summer workouts, or just to get ahead.",
    ],
  },
  {
    v: "0.2.1491", date: "31 Dec", title: "Standard careers: juniors hear the draft round they would really go in and 2 more",
    notes: [
      "Hard workers are worth more everywhere now. Clubs and college staffs ask around about how a man works before they pay him, trade for him or give him a scholarship.",
      "NFL clubs pay a man who works hard a little more, and one who coasts a little less.",
      "A man's own team knows him best, so good workers are kept more often.",
      "College staffs bid more for transfers with a good name in the building, and fight harder to keep their own.",
      "Bad teams want hard workers most. A contender can carry a man who coasts.",
      "Teams only know what people tell them, so they can be wrong.",
    ],
  },
  {
    v: "0.2.1488", date: "31 Dec", title: "Pay cuts count and 5 more",
    notes: [
      "A prospect's character line in the draft room now agrees with what your staff noticed about him.",
      "\"Some questions\" shows when your staff has a worry about him.",
      "\"What your staff noticed\" lists real worries only, not ordinary traits.",
      "\"No concerns\" means someone asked and nothing worrying turned up.",
      "In Open development careers, NFL clubs give their high draft picks a real chance to play, and older linemen, tight ends and corners make room for younger men the way they do in real life.",
      "A club plays the man it took in the first three rounds for what it drafted him to be, until his snaps show what he is.",
    ],
  },
  {
    v: "0.2.1482", date: "31 Dec", title: "College and NFL red zones finish like real ones",
    notes: [
      "Red zones play like real ones: more drives stall near the goal, and field goals matter again.",
      "Safeties and corners come up as the field gets short, so long runs inside the 20 are rarer.",
      "Offenses call different passes near the goal: corners, outs and drags instead of quick throws all the time.",
      "Receivers cut their routes short near the goal line instead of running to midfield depth.",
      "Quarterbacks hold the ball for an open man before they force a tight throw, so there are more sacks near the goal.",
      "College coaches run more on second and third down down there, as real ones do.",
    ],
  },
  {
    v: "0.2.1481", date: "31 Dec", title: "Screens keep up with the season and 4 more",
    notes: [
      "Ask a college player to go to summer school and his yes now earns him real credits. Try it on someone behind on his hours.",
      "He takes one class in each of two summer sessions, up to 6 hours toward his degree.",
      "Whether he signs up and shows up depends on the man and on how he meant it.",
      "His hours and grades count before fall camp, when it is settled who can play.",
      "Your academic staff tells you if he didn't sign up, and how his summer went.",
      "Tell him in June or July and he joins the session still to come.",
    ],
  },
  {
    v: "0.2.1476", date: "31 Dec", title: "Draft room says when nobody has asked",
    notes: [
      "In the draft room, \"No concerns\" on a player's card now means your staff looked into him and found nothing. If nobody has asked, it says so.",
      "A man only watched on film or timed reads \"Not read yet\" for character.",
      "A school call, interview, visit or background check gets you a real answer.",
      "Worries your club has heard or found on his record still show.",
    ],
  },
  {
    v: "0.2.1475", date: "31 Dec", title: "Free agents ask what clubs would pay, and the depth chart decides who starts",
    notes: [
      "NFL jobs change hands more like in real life. Good free agents sign in March, and old backups no longer walk into a starting job in August so easily.",
      "A free agent asks for what clubs would really pay him, and comes down quickly when nobody calls.",
      "Clubs no longer mark an older free agent down twice for his age.",
      "At every position your club's depth chart now decides who starts, not only who dresses.",
      "Men past 30 with a job stay at their club far more often.",
      "When a club drafts a quarterback in round one, last year's starter has no head start on him.",
    ],
  },
  {
    v: "0.2.1474", date: "30 Dec", title: "College staffs weigh who is ahead of a player before they move him",
    notes: [
      "College players in Open development careers now change position when it gets them on the field, all career long.",
      "College coaches look at who is ahead of a player before they move him, so buried players get a new spot and starters stay put.",
      "The moves keep coming in later seasons instead of drying up after five years.",
      "Edge rushers no longer turn into slow, heavy receivers.",
      "A player who moves keeps his weight that day, and his new position's program changes it over the years.",
    ],
  },
  {
    v: "0.2.1473", date: "30 Dec", title: "A new NFL expansion club starts with a normal cap; report on starters signed in March",
    notes: [
      "A new NFL expansion club now starts with a normal salary cap.",
      "Before, it brought along two years of cap room from before it played, almost three times the cap.",
      "It could outbid every other club in its first spring.",
      "It now builds with the same cap as everyone else.",
    ],
  },
  {
    v: "0.2.1472", date: "30 Dec", title: "Pocket Presence wins you games",
    notes: [
      "A quarterback with real pocket presence now makes your offense better. Look for one if your line leaks.",
      "He reads how long he has before the rush gets there, so he stays in a good pocket and moves only when he must.",
      "He slips the man who gets to him far more often than a passer who panics.",
      "He no longer throws plays away he still had time for.",
      "A passer with poor pocket presence bails from men who aren't coming and gets caught by those who are.",
    ],
  },
  {
    v: "0.2.1470", date: "30 Dec", title: "NFL clubs find the room for good starters in March",
    notes: [
      "NFL free agency moves in March now. Clubs write contracts the way real ones do, so they can afford good starters in the first days instead of in May.",
      "New long deals come with a big signing bonus and a small first-year salary, so they count about half their yearly price on this year's cap.",
      "Clubs restructure contracts in March to make room for a starter they want.",
      "Clubs look at next year's cap before they sign a long deal.",
      "An agent's first offer to you is written the same way.",
    ],
  },
  {
    v: "0.2.1468", date: "30 Dec", title: "College teams convert third downs more like real ones",
    notes: [
      "College offenses stay on the field longer. Coaches throw on third and long the way real ones do, and a surprise run there finally finds room.",
      "College teams convert more third downs, close to the real rate, so drives last longer.",
      "Coaches call far fewer hopeless runs on third and long.",
      "A defense that is sure you will pass drops back first, so a draw or a handoff on third and long catches it leaving.",
      "It works against you too: rush the passer and drop everyone, and a good back can punish it.",
    ],
  },
  {
    v: "0.2.1467", date: "30 Dec", title: "Clubs keep and trust the good quarterback they have",
    notes: [
      "NFL clubs hold on to their good starters and stop drafting over a good quarterback. Every spring now looks more like a real one.",
      "Clubs keep the starter they can't replace. More good players re-sign at every position, most of all at tackle, guard, corner and safety.",
      "When cap room is tight, a club can give its own starter a deal with a low first year, as you already could.",
      "Clubs weigh a cut by the money it really saves, so fewer stars are let go for small change.",
      "A club looks at how its quarterback has played before it drafts another, not only at how good he is thought to be. The mock drafts do too.",
      "Clubs that need a quarterback now take one early about as often as real clubs do.",
    ],
  },
  {
    v: "0.2.1466", date: "30 Dec", title: "Who a junior is decides whether he leaves early",
    notes: [
      "In Open development careers more good juniors now leave early for the draft, and it depends on who they are. Get to know yours before December.",
      "A junior now hears the round he would really go in, counting only the men who will be in the draft.",
      "Ambition, ego and money pull a man toward the league. Loyalty, trust in his coaches, school and belief in another year hold him.",
      "A competitor whose team just missed a title may come back to finish the job.",
      "Ask him about the draft and he tells you his real reason. The news and his quotes give the same one.",
      "Turn him in a stay-or-go talk and he says it was your word that decided it.",
    ],
  },
  {
    v: "0.2.1465", date: "30 Dec", title: "Let college coaches switch positions more in Open development",
    notes: [
      "In Open development careers, college coaches try players at new positions more often. Your staff tells you whom it moved.",
      "A player who fits another position a little better now gets moved there.",
      "Staffs still rarely send a man back to a spot he came from.",
      "One inbox message names everyone your staff moved.",
    ],
  },
  {
    v: "0.2.1464", date: "30 Dec", title: "College football at college speed",
    notes: [
      "College games now have as many plays, drives and points as real ones, and a fast offense really feels fast. Check how quickly your next opponent snaps the ball.",
      "College teams run about three more plays a game, with one more point to show for it.",
      "Every coordinator has his own tempo. The fastest teams snap it about eight seconds sooner than the slowest.",
      "The clock starts again after a college player runs out of bounds, as it does in real life, except late in a half.",
      "College teams with a lead drain the clock more and more as the fourth quarter goes on.",
      "Seasons before 2008 play by the clock rules of their time.",
    ],
  },
  {
    v: "0.2.1463", date: "30 Dec", title: "His word on class counts",
    notes: [
      "When a college player tells you he'll go to class or see a tutor, he now really does it, or doesn't, and you can see which. His grades follow.",
      "A yes to going to class gets him to class more, as far as he is a man who keeps his word.",
      "A tutor lifts this term's grades, most for a player who is behind. Study hall counts too.",
      "Your staff keeps the sheet: days of class, tutoring sessions, and whether he kept his word.",
      "He remembers it in later talks, and what you promised him for it can hang on it.",
      "Stopping to talk about his classes now gets him to class more.",
    ],
  },
  {
    v: "0.2.1462", date: "30 Dec", title: "The pocket holds like a real one",
    notes: [
      "NFL quarterbacks get a real one's time to throw, so deep routes have time to open and your line's work shows. Give your passer a deep concept and watch it develop.",
      "Quarterbacks drop to a real depth and stand in the pocket instead of drifting into the rush.",
      "Pass rushers have to win, get there and drag him down. A strong or slippery quarterback can fight on for a second and still get the ball out.",
      "NFL sacks fall to the real number, and most of them now come late in the play instead of right after the snap.",
      "Quarterbacks scramble about as often as real ones, and look downfield on the move before they check it down.",
      "Defensive ends can stay home on a bootleg if they read it.",
    ],
  },
  {
    v: "0.2.1461", date: "30 Dec", title: "Make distance and the home state pull on recruits as in real life",
    notes: [
      "Distance now matters all the way across the country in recruiting. Stars from your own state are no longer yours by default, and a kid 2,000 miles away is a real long shot.",
      "Interest keeps falling past 1,000 miles, so a Florida recruit no longer sees Oregon the way he sees Oklahoma.",
      "Top recruits leave their home state about as often as in real life.",
      "Your coaches build a bond faster with recruits they can drive to, wherever the state line runs.",
      "Transfers care more about being near home again and less about which state it is.",
      "The miles on recruit and portal screens now run from his town to your campus.",
    ],
  },
  {
    v: "0.2.1460", date: "29 Dec", title: "NFL veterans play as long as real ones at edge, and learn early at most positions",
    notes: [
      "Good veterans in the NFL now play on as long as real ones, so a star edge rusher of 32 stays a problem for your tackles.",
      "A veteran decides whether to go on by where he stands at his position, so starters keep playing and men without a job hang it up.",
      "Edge rushers of 31 and older play about half more than before, close to real ones.",
      "Running backs, receivers, tight ends, linebackers, corners and safeties learn the pro game in their first two or three seasons, so your rookies pay off sooner.",
      "Older players at those spots no longer keep learning like rookies.",
    ],
  },
  {
    v: "0.2.1459", date: "29 Dec", title: "College teams look like the places they recruit from",
    notes: [
      "College teams now look like the places they recruit from. A school in the Delta, one in Iowa and one in Utah no longer end up with the same locker room.",
      "A player's background now fits his own hometown, not just his state.",
      "Walk-ons mostly come from the school's own state and nearby, as they do in real life.",
      "Scholarship recruiting works as before.",
    ],
  },
  {
    v: "0.2.1458", date: "29 Dec", title: "Passes get there in time",
    notes: [
      "Passing looks and feels right at every level: more throws are caught, short ones above all, and tight coverage finally makes a catch hard.",
      "Quarterbacks complete about three more passes in every 100, right around real life in high school, college and the pros.",
      "The ball leaves the hand and arrives as fast as it does on Sundays, so defenders have less time to close on an open receiver.",
      "Flat routes are caught at the line again, so the quick game works as an easy completion.",
      "A receiver with a man on him drops or loses far more balls, so separation and good route runners matter more.",
      "Receivers tuck the ball before they run, and laying out for one costs them their feet unless they have great body control.",
    ],
  },
  {
    v: "0.2.1457", date: "29 Dec", title: "A class rule or a warning gets a player back to class",
    notes: [
      "You can now get a player back to class: a strict class rule, a warning or a punishment really changes how often he goes.",
      "A stricter class rule keeps your players in class more, and a loose one lets them drift.",
      "A warning works best on a coachable player who trusts you, and hardly at all on one who has stopped listening.",
      "Words wear off: talk to him again and again with nothing behind it and he stops hearing it.",
      "Sitting a starter gets his attention even when he doesn't care what you say.",
      "Every other college team works the same way.",
    ],
  },
  {
    v: "0.2.1455", date: "29 Dec", title: "Tougher throws into the end zone",
    notes: [
      "Throws into the end zone are now a real fight: defenders hold the goal line, and your receivers have to win the ball.",
      "Safeties near the goal line stay in front of your receivers and let the end line cover what is behind them.",
      "Fades drop by the sideline, where only your man can get them, and passers lift the ball over a defender who stands in the way. Tall receivers and good jumpers win more of those.",
      "A defender between the passer and the receiver now matters more than one trailing him, all over the field.",
      "Throws to a covered man miss more often, and an open man gathers in more balls that are off target.",
      "Fewer trips inside the 20 end in a touchdown, at every level.",
    ],
  },
  {
    v: "0.2.1454", date: "29 Dec", title: "Draft fewer first-round quarterbacks",
    notes: [
      "NFL clubs with a star quarterback stop drafting another one in the first round, so first-round picks go to clubs that need one.",
      "Coaches now see every player on their club, those who left college early too. A quarter of the league was missing from their advice.",
      "At your NFL club your staff's roster advice now covers those players as well.",
      "A good quarterback of 31 to 34 no longer makes his club look for a new one. From 35 it does.",
      "Clubs that are set at quarterback now draft a backup in the late rounds, as real clubs do.",
    ],
  },
  {
    v: "0.2.1453", date: "29 Dec", title: "Skipped classes cost a college player his grades",
    notes: [
      "Skipping class now has real consequences in college: a player who cuts class gets worse grades that term, on your team and on everyone else's.",
      "Every college player has a class attendance record for the term, shown on his page.",
      "Days he skips past what is normal for him pull his term's grades down, and a bad enough term can cost him eligibility.",
      "Players with trouble at home, a low mood or a poor work ethic skip more, so checking in on them matters more.",
      "When your academic adviser says a player skipped class or study hall, he really did.",
      "Class and study hall rule breaks now only happen to players who skipped.",
    ],
  },
  {
    v: "0.2.1452", date: "29 Dec", title: "A lift you see him skip is a lift his training doesn't have",
    notes: [
      "Attendance is real now. When you see a player skip a lift, his training really misses it, and so does a skip nobody noticed.",
      "Every player has one attendance record a week, and his strength, his readiness and what your staff sees all come from it.",
      "He can also be late to a lift or go through the motions, which costs part of it.",
      "Trouble at home makes a player miss more and costs him real strength, so checking in on him matters.",
      "Your strength staff's summer notes now name players who really missed sessions.",
      "Every other team plays by the same rule, and the league as a whole stays as strong as before.",
    ],
  },
  {
    v: "0.2.1451", date: "29 Dec", title: "Lifting builds real strength",
    notes: [
      "The weight room now builds real strength at every position, legs included. How hard your players lift decides who gets stronger.",
      "Squats and leg work raise leg strength for everybody, from tackles to kickers.",
      "Quarterbacks, receivers, corners, safeties, kickers and punters now get stronger through the lifting they do, week by week, instead of all at once in August.",
      "A strength focus now works at every position and gets its time in the weight room, winter and summer included.",
      "Skipped lifts and a lighter weight room now cost strength at every position. Extra lifting pays.",
      "The average player gets as strong as before.",
    ],
  },
  {
    v: "0.2.1450", date: "28 Dec", title: "Room to run after the catch",
    notes: [
      "Receivers get to run after the catch now. A defender has to reach your man before he can bring him down, so short passes turn into real gains.",
      "A defender a step or two away no longer drops a receiver the moment he catches the ball.",
      "Passes gain about what they do in real football, at every level.",
      "Your quick receivers get the most out of it, and so do defenders who close fast and tackle well.",
      "Coaches call plays and pick coverages with the new passing game in mind. You will see more man coverage in the NFL.",
    ],
  },
  {
    v: "0.2.1449", date: "28 Dec", title: "Keep the press conference after a late game",
    notes: [
      "Late games out West now keep their postgame press conference in front of you before the day ends.",
      "The final screen lists the press conference after a late kickoff in Pacific or Mountain time.",
      "\"Finish the day\" warns you before it would skip it.",
      "In Mountain time, a coordinator's morning-after meeting waits for you.",
    ],
  },
  {
    v: "0.2.1448", date: "28 Dec", title: "Draw race from every spot a player may end up at, and make snapping a craft",
    notes: [
      "Rosters look more like real ones: who plays quarterback, tight end and defensive back now matches real college football more closely.",
      "A player's name and face now go with every position he could end up at, not only the one his body suited at 14.",
      "Long snappers are boys who have worked at snapping for years, and the snapping camps find them among those.",
      "Nothing about how good a player is, or how anyone rates him, depends on it.",
      "A team's news page no longer shows another school's news: Western Michigan's stories stay off Michigan's page.",
    ],
  },
  {
    v: "0.2.1447", date: "28 Dec", title: "Let young tackles take over jobs in standard careers",
    notes: [
      "Young offensive linemen now take over jobs in standard careers, instead of waiting behind men of 33 who never slowed down.",
      "Tackles, guards and centers learn the pro game in their first few seasons and are at their best at about 25 to 28.",
      "They start to slow down around 30, as the men they block do, not at 32 or 33.",
      "Fewer linemen of 31 or older start, so a tackle you draft has a real road to the job.",
      "An old lineman who loses his job rarely wins it back.",
      "Open development careers are unchanged.",
    ],
  },
  {
    v: "0.2.1446", date: "28 Dec", title: "One mistake no longer ruins a draft",
    notes: [
      "College players with a suspension on their record now fall about as far in the draft as real ones do, not off the board.",
      "A one-game suspension costs a mid-round prospect about 25 picks. It used to cost him close to a hundred.",
      "What he did, how many games he sat and how long ago it was all count. A dismissal still costs the most.",
      "Clubs differ: a bold general manager takes the risk a careful one passes on.",
      "A player's draft card tells you how many places the trouble on his record costs him.",
      "Your saves keep working; the next draft in your career already uses it.",
    ],
  },
  {
    v: "0.2.1445", date: "28 Dec", title: "Let first-round quarterbacks play in standard careers",
    notes: [
      "First-round quarterbacks now get their chance: they start early, take a clear step in their second season, and old starters finally slow down.",
      "A quarterback drafted high usually plays right away, unless a star is in front of him.",
      "His first pro seasons teach him most, so you see early what you have.",
      "Quarterbacks stay in their prime into their early thirties and fade from about 34.",
      "The depth chart's quarterback is the one who plays.",
      "A club that just drafted its quarterback gives him time and doesn't draft another right away.",
    ],
  },
  {
    v: "0.2.1443", date: "28 Dec", title: "Linebackers get drafted",
    notes: [
      "In Open development careers, clubs now see how much a college player has really played, so good linebackers no longer slip through the draft.",
      "Three-year college starters at linebacker go where they belong, and men who hardly played wait longer.",
      "Every position's playing time counts by what games show it is worth.",
      "Players, ratings and saves stay as they are; the next draft in your career already uses it.",
    ],
  },
  {
    v: "0.2.1442", date: "28 Dec", title: "The star who needs the ball",
    notes: [
      "Some stars pout when the ball doesn't come. You can now call one for him, have a word on the sideline, or stick to your plan and see who he really is.",
      "A receiver, tight end or back with a big ego and little professionalism works less for his teammates the longer he waits for a ball. Most players never do.",
      "He comes to you on the sideline while your defense is out there, with how long he has waited and what your staff would do.",
      "A ball gives you all of him back, a word some of it for a shorter while. It always wears off: next week he's the same man.",
      "Other teams' coaches deal with their own stars in their own way.",
      "The game feed says it when your bench can see it, and why.",
    ],
  },
  {
    v: "0.2.1441", date: "28 Dec", title: "One seed builds one world on every machine",
    notes: [
      "The same seed now builds exactly the same world on every computer, your Mac included. Share a seed and you share the world.",
      "A seed gives the same players, coaches and history on a Mac, on Linux and on any chip.",
      "Your saves and finished worlds load as before.",
      "A seed you used before now builds a new world, with the same realism.",
    ],
  },
  {
    v: "0.2.1440", date: "28 Dec", title: "Find out who he really is",
    notes: [
      "Two players with the same grade can be very different men, and now your staff can tell you. Open a player's scouting file and read the two new lines on his Character tab.",
      "Away from the ball: how hard he goes when the play isn't for him. Film shows it.",
      "In the week: how he works from Monday to Friday. Film never shows it, so send a scout to his school, call his position coach or interview him.",
      "When nobody knows yet, the line says who would, with the button to ask.",
      "New calls: a prospect's position coach, and the coaches a pro or a transfer had before.",
      "Other NFL teams weigh it on their draft boards too, and weak teams want hard workers most.",
    ],
  },
  {
    v: "0.2.1439", date: "28 Dec", title: "Receivers run routes at a real pace",
    notes: [
      "Deep routes now take as long to develop as they do on Sundays, so protection, timing and a quick release matter more.",
      "A receiver is about 14 yards downfield after three seconds on a go route. He used to be at 20.",
      "Far fewer receivers run free. In the NFL it now happens about as often as in real games.",
      "When his ball is in the air a receiver opens up and runs for it, and the quarterback leads him to that spot.",
      "Tacklers come under control instead of flying in, so a good cut buys yards.",
      "Coordinators call games from fresh numbers, with man and zone at their real share.",
    ],
  },
  {
    v: "0.2.1438", date: "28 Dec", title: "College men who will be drafted leave for the NFL again",
    notes: [
      "College stars leave for the NFL when they should again. Expect younger draft classes and more 21- and 22-year-old rookies on the field.",
      "A junior who hears he will be drafted mostly goes, even when his school pays him well.",
      "NIL money still keeps the fringe prospect in school.",
      "A senior close to his degree counts it when he decides whether to leave.",
      "NFL rookies arrive younger, so they have more years ahead of them.",
    ],
  },
  {
    v: "0.2.1437", date: "27 Dec", title: "The old staff's mess stays theirs",
    notes: [
      "Take over a program with an open NCAA case and you answer only for what happens under you.",
      "If the staff before you lied to the investigators about their own time, that is on the coach they worked for.",
      "You no longer get suspended, or fired before your first game, for a cover-up you had no part in.",
      "What you do yourself still counts: lie to the investigators and it is yours.",
      "The case and its penalties on the program still come with the job.",
    ],
  },
  {
    v: "0.2.1436", date: "27 Dec", title: "Clearer player types",
    notes: [
      "New players have clearer personalities: the ones who work hard all week usually play hard too. Look for the men who are both, and for the talented ones who are neither.",
      "A boy's work ethic and his Motor now go together a bit more, at every position.",
      "Exceptions stay: you will still meet a man who works all week and coasts on Sunday, and the other way round.",
      "In Open development careers the work a man puts in on his own builds his Motor, and his Development tab tells you when he does more or less than most.",
      "It is for new players only. Nobody in your save changes, so the world fills with clearer types over the years.",
    ],
  },
  {
    v: "0.2.1435", date: "27 Dec", title: "Hurt players at every position lift what their injury leaves them",
    notes: [
      "Hurt players at every position now keep lifting with the healthy part of their body. Pick \"Film + unaffected strength\" in a hurt player's plan in an Open development career.",
      "Quarterbacks, receivers, corners, safeties, kickers and punters now get the weight room while they are out, like everybody else.",
      "A leg injury leaves a player the upper body to train; a shoulder or hand injury leaves him the legs.",
      "He also lifts in weeks when his own coaching time was film.",
      "Every other team's hurt players do the same.",
    ],
  },
  {
    v: "0.2.1434", date: "27 Dec", title: "Rate the Mike, the Will and the Sam by what the games pay",
    notes: [
      "Your linebackers now line up where they help most. Check who your staff has at Mike, Will and Sam.",
      "Your best two linebackers play the Mike and the Will, the jobs that stay on the field. The Sam comes off when the nickel back comes on.",
      "Each job's rating now comes from what linebackers do in games, so it tells you who will play well there.",
      "A good Will is nearly always a good Mike too: tackling, coverage and quickness count most at both.",
      "The Mike's job asks a little more for zone coverage, Football IQ and strong legs, the Will's a little more for pursuit.",
      "Your own depth order stays as you set it.",
    ],
  },
  {
    v: "0.2.1433", date: "27 Dec", title: "Coaches always know their season",
    notes: [
      "Ask any coach how last season went and he talks numbers, also after an average year.",
      "A position coach whose room finished in the middle of the conference now tells you where it ranked and how his starters did.",
      "Before, he could give you the team's record and nothing on his own players.",
      "What really stood out, good or bad, still comes first.",
    ],
  },
  {
    v: "0.2.1432", date: "27 Dec", title: "Fill a new world's rosters a class at a time",
    notes: [
      "A four-star with the grades now finds a place at a four-year school, even when he decides late.",
      "On signing day, another school can give a commitment's place to a far better recruit who turns up late. A loyal head coach does it less often.",
      "So a commitment you lost out on can come free on signing day, and a rival's class can change at the last minute.",
      "Your own commitments keep their places until you let them go.",
      "New worlds are built with more even class sizes in their early history.",
    ],
  },
  {
    v: "0.2.1431", date: "27 Dec", title: "A hard worker lifts his position room, a coaster pulls it down",
    notes: [
      "Who you put in a room now matters beyond his own play: a relentless worker takes his whole position group along, and a star who coasts drags it down. Only in careers with Open development.",
      "The hardest worker at a spot gets the men beside him to do more on their own, most of all the young ones, if they listen to him and he plays.",
      "A starter who does the least costs his room hours. A strong team picks up most of it, a weak one can't.",
      "Nobody's character changes. Move the worker or the coaster on and his effect goes with him.",
      "A player's Development tab names who moves his hours, once your staff has worked with that man for a month.",
      "The locker room's Groups tab shows who lifts each room and who holds it back.",
    ],
  },
  {
    v: "0.2.1430", date: "27 Dec", title: "Undrafted players can become stars",
    notes: [
      "In Open development careers, an undrafted player can now play his way to the Pro Bowl. Keep an eye on the last men on your roster.",
      "What an NFL player does with his chance counts for much more: his snaps and his own work after practice.",
      "A pro who plays and works pulls away from the pack, and one who does neither falls behind, whatever round he was picked in.",
      "Undrafted rookies start behind the drafted men and earn the job by playing.",
      "A club's own view of its players now decides who starts, not only who dresses.",
      "High school, college and standard careers play as before.",
    ],
  },
  {
    v: "0.2.1429", date: "27 Dec", title: "Receivers stop running free",
    notes: [
      "Defenders now find the open man in zone, so far fewer receivers stand alone and every completion has to be earned.",
      "Receivers with nobody near them are down by about half at every level.",
      "Linebackers and safeties with good zone reading pick up a free route sooner, so those ratings show on the field.",
      "Corners playing deep come up on a receiver who stops in front of them.",
      "Play fakes still open the middle, but linebackers no longer run themselves out of the play.",
      "Passers hit an open man more reliably.",
    ],
  },
  {
    v: "0.2.1428", date: "27 Dec", title: "The Mike's Football IQ, Communication and Traffic matter on the field",
    notes: [
      "Your Mike linebacker now really runs your defense: a smart one who talks gets everyone lined up, and you'll see it on Sundays and Saturdays. Look for brains and a voice when you pick him.",
      "The Mike makes the defense's calls. A good talker means fewer blown assignments and wrong gaps around him.",
      "Football IQ helps linebackers and safeties read the play, see through fakes and break on routes sooner.",
      "Linebackers who are good in traffic get through the pile faster and slip more blocks on the way to the ball.",
      "Film shows a defender's Football IQ in more places, and the Mike's Communication.",
    ],
  },
  {
    v: "0.2.1427", date: "27 Dec", title: "Not everybody changes after he gets paid",
    notes: [
      "What a big contract does to a player now depends on who he is. The ones who love the work keep working, so knowing a man before you pay him matters.",
      "A player who worked to get paid puts in less on his own after a big deal, up to about a third less. Most players don't change at all.",
      "It lasts through his first season on the new money and wears off over the next year. Who he is never changes.",
      "In the last year of a deal, the ones who want the next contract push harder. Others stay as they are.",
      "The franchise tag and one-year deals no longer make anyone comfortable: he is still playing for the next one.",
    ],
  },
  {
    v: "0.2.1426", date: "27 Dec", title: "Signed seniors keep their grades until June; portal and first-morning checks fixed",
    notes: [
      "Star recruits who did the work to qualify now reach campus far more often.",
      "A signed senior's grades no longer drop a whole year's worth between signing day and graduation.",
      "Schools that offer a player early start helping with his grades in his junior year, not only as a senior.",
      "Schools that want a player help him make up a failed class before he graduates.",
      "A player just short of the line can take one more class in the summer and still qualify, as the real rules allow.",
      "When you ask an assistant to study a player's film, his read is in the file that same day, also on a player nobody had seen.",
    ],
  },
  {
    v: "0.2.1425", date: "26 Dec", title: "Receivers', tight ends' and backs' effort counts when the ball isn't theirs",
    notes: [
      "How hard a receiver, tight end or back plays when the ball isn't his now shows on the field, on film and on his page.",
      "A receiver with a high Motor finishes his blocks, runs his decoy routes hard and works back to a scrambling quarterback.",
      "Defenders notice: they look off a man who jogs and help on the throw, and they can't leave one who runs every route at full speed.",
      "Film study has a new question for receivers, tight ends and backs: does he play hard when the ball goes away?",
      "His Data tab shows how many long runs his blocks sprang.",
      "One man wins moments. A whole room that works hard is worth about a point a game.",
    ],
  },
  {
    v: "0.2.1424", date: "26 Dec", title: "Screens at their real share, and a tight end screen",
    notes: [
      "Screens are a change-up again, not the best play in the book. Call one at the right moment and it pays; lean on it and the defense is there.",
      "Every staff calls about half as many screens, as real ones do, and saves more of them for third and long.",
      "A bubble off a run fake no longer beats every defense: the corner in front of him sees it coming.",
      "New play: the tight end screen. He blocks first, lets his man go and slips out behind the guards.",
      "Your blockers each find their own man, and your receiver waits for them before he turns up the field.",
      "Your tight ends see more of the ball on ordinary throws.",
    ],
  },
  {
    v: "0.2.1423", date: "26 Dec", title: "Open development: late risers and position changes",
    notes: [
      "With Open development on, players find their level later, as in real life: a quiet two-star can outwork a class at college, and a man who switches position really learns the new job.",
      "What a boy does on his own says little of who he'll be. Once he's at college the hours are his, and that is where the workers pull away.",
      "A competitive player stuck on the bench works harder instead of letting go. His Development tab says so.",
      "A player who changes position learns what the new spot asks over three years, faster the closer the two jobs are.",
      "Coaches move players more often, to spots that fit them.",
    ],
  },
  {
    v: "0.2.1422", date: "26 Dec", title: "Your week's work follows a game that gets another day",
    notes: [
      "Your game plan now stays with a game when a storm moves it. Everything you set for the week is still there on the new day.",
      "The call sheet, your approvals, your game rules and your film work follow the game to its new day.",
      "A game sent weeks away keeps your plan until it is your next game again, with the open parts drawn from the latest film.",
      "Recruits you invited to a moved home game come on the new day.",
      "Your own practice week moves its game day too.",
      "Careers with a moved game get back what was left behind when you load them.",
    ],
  },
  {
    v: "0.2.1421", date: "26 Dec", title: "Running backs keep their legs as long as real ones do",
    notes: [
      "Running backs keep their legs as long as real ones do. A 26-year-old back is in his prime now, so build around yours with a clear head.",
      "A back's speed, burst, agility and elusiveness hold until about 26, slip a little at 27 and fall clearly from 28. Losing 4 points by 26 is now rare.",
      "At every position, an old body loses about the same each year instead of falling off a cliff.",
      "The rare freak whose body lasts still has his legs at 30 and beyond, and keeps a bigger edge over the usual back than before.",
      "Clubs pay a back as a man in his prime for a year longer, and backs retire about a year later.",
      "The reason behind a rating now names the age it usually starts to fade at his position.",
    ],
  },
  {
    v: "0.2.1418", date: "26 Dec", title: "The back goes to the linebacker on his side in man coverage",
    notes: [
      "In man coverage your running back now goes to the linebacker on his side, so your Mike and your Will both cover backs. Tight ends and fullbacks don't get forgotten any more.",
      "The Mike used to take the back on almost every man call. Now the two inside linebackers share him by the side he is on.",
      "When one linebacker blitzes, the other one picks up the back.",
      "When the back splits out wide, a linebacker walks out with him.",
      "Tight ends are covered on every man call, so they gain less against man coverage.",
      "In the shotgun your back lines up on either side of the quarterback, depending on the play.",
    ],
  },
  {
    v: "0.2.1417", date: "26 Dec", title: "Staff proposals read the schedule and the man before they speak",
    notes: [
      "Your staff now looks at the schedule and the injury list before it brings you an idea. When the trainer wants to rest a man, you talk to the trainer.",
      "Rest requests come only in a real game week with a good part of the season left, never in a bye week, the playoffs or the offseason",
      "Your trainer asks for men who start today and can play, and tells you why: a jump in workload, a part that is still healing, or the wear on an older starter",
      "Coaches push for a young starter only when there is a game ahead to start him in",
      "An idea you never answered comes off your list once its game is played",
      "Your yes or no stands beside the talk the whole time",
    ],
  },
  {
    v: "0.2.1416", date: "26 Dec", title: "High school head coach searches look each town up once",
    notes: [
      "The January day when high schools hire their new head coaches passes much faster.",
      "Continue no longer hangs for many seconds around 20 January.",
      "Who gets hired where stays exactly the same.",
      "New ready-made worlds take a little less time to build.",
    ],
  },
  {
    v: "0.2.1415", date: "26 Dec", title: "World builds: a season in half the time, same results and 1 more",
    notes: [
      "On your first morning in an Open development career, every player's playstyle is read against the men who play his position.",
      "Corners, safeties and linebackers start with their usual share of plays on the ball, and running backs and receivers with their usual share of catches.",
      "A power back is still a power back on day one, and a receiving back a receiving back.",
      "A career you have already started gets it too, on its next Monday.",
      "Continue is quicker on the days recruits make up their minds, and new ready-made worlds take much less time to build.",
      "Summer and fall days when high schoolers commit pass faster.",
    ],
  },
  {
    v: "0.2.1413", date: "26 Dec", title: "Practice that matters",
    notes: [
      "In an Open development career, what a player does in practice now counts for more of who he becomes. Whom he lines up against, how often he hits, and how long you repeat one drill all shape him.",
      "Nobody is born a slow learner anymore. Work, coaches, his own hours and your talks decide how fast a player grows.",
      "Reps against slightly better teammates teach a little more. Your young men get real scout team work in game weeks.",
      "A new drill pays best in its first weeks. The Focus card shows how fresh it is and what another one would pay.",
      "Players who hit a lot get more physical. A back who runs inside grows tougher to bring down than one who mostly runs routes.",
      "One focus for four years still turns a weak skill into a strong one.",
    ],
  },
  {
    v: "0.2.1412", date: "26 Dec", title: "Live talk: show the whole face in his portrait on a wide window",
    notes: [
      "Player portraits in live talks now show the whole face and shoulders, on any window size.",
      "On a wide window the picture no longer zooms in on his forehead.",
      "On a tall window the card is a little bigger.",
    ],
  },
  {
    v: "0.2.1411", date: "26 Dec", title: "A quarterback who gets hit gets rid of the next ball sooner",
    notes: [
      "A quarterback who just got hit feels it: he gets rid of the next ball a little sooner, and his coordinator calls something shorter.",
      "After a sack the next throw is shorter and quicker, with a screen more often, and two dropbacks later it's gone, as with real passers.",
      "A calm passer shrugs it off sooner than a shaky one.",
      "A bad beating follows him a little into the next game. A bye week clears it.",
      "A young, shaky passer who gets hit all year can pick up a bad habit. You're warned in December, and his staff can work it out of him.",
      "The plays you call yourself never change.",
    ],
  },
  {
    v: "0.2.1410", date: "26 Dec", title: "The playstyle card says less man coverage, and the trial has its longer runs",
    notes: [
      "The line on a player's playstyle card reads the way you'd say it.",
      "\"Less man coverage\" and \"more of the ball in the open field\" in place of clumsy wording.",
      "A running quarterback has \"more runs of his own\".",
    ],
  },
  {
    v: "0.2.1409", date: "26 Dec", title: "Your call decides who the quarterback looks at first",
    notes: [
      "The pass you call is now the pass you get: every play shows who your quarterback looks at first, and you can put your best man's name on it.",
      "Every pass, on your call sheet, in the live picker and in the play library, lists who he looks at in order.",
      "Pick \"First look\" on any pass to name one of your men, or whoever their weak corner covers. Your week's plan has a \"Throw to first\" list for your staff's calls.",
      "Your best receiver lines up where the play is looking more often the better he is, sometimes in the slot. A great tight end gets the same.",
      "Go to one man all day and the defense puts a second man on him. That now costs him catches and brings interceptions. Your own bracket on their star can come on every pass or only on third and long.",
      "The film room and the box score show who was looked at first, and why he went somewhere else when he did.",
    ],
  },
  {
    v: "0.2.1408", date: "26 Dec", title: "Open development: what a player does drives his growth",
    notes: [
      "In Open development careers a player becomes what you use him as: hand a back the ball between the tackles and he grows into a power back, throw to him and he grows into a receiver.",
      "Every play he runs, in games and in practice, trains the skills that play uses. That is now most of what he learns.",
      "What he never does goes backward, and a new role changes him over the next seasons.",
      "A player who hasn't played yet learns what your scheme asks of his position, and his staff drills him for the job he has.",
      "Every other team plays by the same rule, and everyone starts your career with what he did over the last two seasons.",
      "His Development tab shows his playstyle: what he does more and less than most men at his spot, and what it teaches him.",
    ],
  },
  {
    v: "0.2.1406", date: "26 Dec", title: "Open development careers draft by what a man has done",
    notes: [
      "In Open development careers the NFL now drafts players on what they've done: film, production, test days and the level they played at. Start a new career and watch a quiet star climb the boards on his season alone.",
      "Every club's board starts from the same evidence you can look up, and clubs still misread it in their own way.",
      "A great season against real opponents lifts a player, wherever he plays.",
      "Your own scouts' files on college players sharpen from film and test days, so a workout can change your mind.",
      "Long snappers can get drafted, the best ones late on day three.",
      "A career you already play picks this up right after its next draft.",
    ],
  },
  {
    v: "0.2.1405", date: "26 Dec", title: "A player's word on his own work is real work, kept or skipped",
    notes: [
      "When a player gives you his word to work on something, he now really does the work or skips it, and you can see which. If you promised him more snaps for it, he has to earn them.",
      "A yes to work on his upper body, his hands, film or his weight starts real sessions, three a week for twelve weeks.",
      "Whether he sticks with it depends on who he is. A hard worker almost always does, others let it slide.",
      "His Development tab has a new sheet with every week's sessions, his test numbers then and now, and what you put up for it.",
      "Your staff tells you when he starts to skip, and a word he kept or broke comes back in your next talks.",
      "A promise you tied to his work comes due only if he keeps his word. \"More snaps\" now means ten points more of the snaps than he plays today.",
    ],
  },
  {
    v: "0.2.1404", date: "26 Dec", title: "Trade after the NFL deadline: agreed now, official in March",
    notes: [
      "You can now trade after the NFL deadline. Shake hands on a deal any day of the winter and it becomes official when the new league year opens in March.",
      "No limit on how many trades you agree: only the other GM, the cap, a contract that runs out, an injury or a failed physical can stop one.",
      "A new Agreed tab shows every deal that waits, both sides of it, the day it becomes official and a Back out button.",
      "Back out of a deal and that GM wants more from you for a year.",
      "Other clubs do it too, about as often as real ones, most of them in the last days before the league year.",
      "Agreed deals already count on next year's cap sheet, and you are warned in time if you are over.",
    ],
  },
  {
    v: "0.2.1403", date: "26 Dec", title: "Focus on any rating",
    notes: [
      "You can now focus a player on any rating his position uses, Upper Body Strength included. The projection beside it shows what to really expect, with and without the focus.",
      "The rating menu on Development, Focus lists every rating his job uses, with upper and lower body strength next to each other.",
      "The projection is a fair expectation now, not one lucky or unlucky year. It shows both sides: with the focus and without it.",
      "When a focus adds little, the card tells you why: his age, his minutes, or how close he is to where he can get.",
      "When age is what lowers a rating, the card says so.",
      "A second focus splits his time, and the card shows how many minutes the first one gives up.",
    ],
  },
  {
    v: "0.2.1402", date: "26 Dec", title: "Players never ask their coach for money; their agent or family does, and you decide",
    notes: [
      "Players no longer walk into your office asking for money. Their agent or family takes it to the front office, your people bring it to you with the numbers, and you decide.",
      "No player on your NFL or college team raises a new deal or more money with you. Ask him yourself and he can still answer.",
      "Requests show on Asking for you with the numbers and your people's view. Talk terms, call back or say not now.",
      "Nobody settles or drops a request for you. It stays on your list until you answer.",
      "A drafted rookie's deal stays shut until after his third season, two if he went undrafted, for every club.",
      "When you send a player out of your office, he says goodbye and leaves.",
    ],
  },
  {
    v: "0.2.1401", date: "26 Dec", title: "Mock drafts and public ranks now talk about the same day",
    notes: [
      "The Mock column now shows where today's mock drafts have a prospect, so it sits sensibly beside his public rank.",
      "Mock used to show the best pick any analyst had given him all winter. A man who had long dropped out of round one still showed as a top-15 pick.",
      "It now shows his pick, or the span of picks, in the analysts' latest mocks, and how many of them have him.",
      "Analysts' boards, public ranks and mocks now value a position the same way, so a quarterback no longer goes 7th in a mock while the same analyst's board has him past 100th.",
      "One analyst can still love a man the others don't. You now see it as \"1 of 3 mocks\".",
    ],
  },
  {
    v: "0.2.1400", date: "26 Dec", title: "Portraits show on every screen, live talks included",
    notes: [
      "Your players' portraits now follow them through the whole game, live talks included.",
      "A player across from you in a live talk shows his portrait, on his card and beside every line he says.",
      "Team and position meetings show each man's face in the list of who's in the room.",
      "The card you get by resting on a name, Compare, the Hall of Fame and pages opened beside the screen show them too.",
      "Every table that lists only your own players has their faces.",
      "A man without a portrait keeps his drawn head, with his expressions.",
    ],
  },
  {
    v: "0.2.1399", date: "25 Dec", title: "Put every NFL scouting and draft page under NFL Ground",
    notes: [
      "As an NFL head coach, your whole draft year now sits in one place, NFL Ground. Plan days at college campuses, keep your own short list, and see which jobs your roster still has to fill.",
      "Every scouting and draft page is in one NFL Ground section, grouped as NFL Ground, On the road and Draft, with your open needs underneath.",
      "Schools & visits shows the schools with men on your lists on a map. Plan a six-hour day there, then work through film, practice and the coaches' doors stop by stop.",
      "My pool is your own short list. Press the star beside any prospect to add him, then order the list, mark luxuries and compare each man's read with the day you added him.",
      "Team needs lists every job with who holds it and why it is open, and you decide when a job is filled.",
      "This week brings together your hours, your days booked, your scouts' work and your next open name.",
    ],
  },
  {
    v: "0.2.1398", date: "25 Dec", title: "Players know what your staff saw them do",
    notes: [
      "Players now know what your staff saw them do, so when you bring up a skipped lift or a missed class you get a real conversation about it.",
      "Confront a player about a skipped lift, a missed class, study hall or a late arrival and he answers for it.",
      "He can own it, play it down, give his reason or keep the reason to himself. He no longer claims he was there.",
      "He remembers it for four weeks, in a check-in or any later talk, at high school, college and the NFL.",
      "A broken team rule that waits on your ruling is on his mind too.",
      "His family hears what your staff saw, never what he told someone in private.",
    ],
  },
  {
    v: "0.2.1397", date: "25 Dec", title: "Stop autosaves crashing on a Mac",
    notes: [
      "Autosaves no longer make macOS show \"afm-app quit unexpectedly\" on some Macs.",
      "The background autosave could crash, mostly on Macs with a slower disk; the game went on but that autosave was lost.",
      "Autosaves now finish on every Mac.",
    ],
  },
  {
    v: "0.2.1396", date: "25 Dec", title: "Open development",
    notes: [
      "You can now start a career where no player has a hidden ceiling. What he becomes comes from his coaches, his snaps, the hours he puts in on his own and the focus you give him.",
      "Turn it on under Your coaching style when you start a career. It is off by default, and the careers you already have play on as before.",
      "A focus takes one skill from 45 to about 70 in four years. Everything else his job uses grows from practice and games, and his page shows his own hours and what moves them.",
      "His page tells where he comes from, what builds the six skills no drill can teach, and why he stands where he does for the draft.",
      "Production now counts on draft boards in every career, so a record season sends a receiver up the board. The portal and a recruit's stars read the season he really played, too.",
      "A hurt player can use the practice he misses for extra film, and for lifting with the healthy half of his body.",
    ],
  },
  {
    v: "0.2.1395", date: "25 Dec", title: "High school names change during careers",
    notes: [
      "High school football's powers rise and fall during your career. Win for years and your school becomes a name families move for; an old power that stops winning fades.",
      "Every career starts with today's real powers on top.",
      "From there each school's name follows its wins, playoff runs and state titles.",
      "A new power takes years to build, and an old one lives on its tradition for a while.",
      "Each state keeps about the same number of big-name programs. Who they are changes.",
    ],
  },
  {
    v: "0.2.1394", date: "25 Dec", title: "Your old club keeps its draft board",
    notes: [
      "Take a new job and you start with your new team's own draft board and scouting work, while everything that is really yours comes along.",
      "Your old club keeps its draft board, tiers, do-not-draft list and visit lists.",
      "Your scouting pools, notes, your own film and visits, and your players all come with you.",
      "Your new club's scouts and doctors have their own reports, and their own track record.",
      "Leave during the draft and your old club finishes its picks without you.",
      "A high school family you talked to no longer follows you to a different school.",
    ],
  },
  {
    v: "0.2.1393", date: "25 Dec", title: "Suspensions told to the press are real",
    notes: [
      "When you tell the press a player is suspended, he is suspended. When you tell him he's back, he's back.",
      "Announcing a suspension in any news story about a player's conduct now sits him, goes on your rulings list and counts for how fair your discipline looks.",
      "The answer is only offered when you can really suspend him. In the NFL it is one game, since clubs can't suspend a man without an end date.",
      "Tell a suspended player in a talk that he's back, confirm it, and he plays again.",
      "A player's page now shows that he is held out, for how long and by whom, at every level.",
      "You can take back a player you suspended for something other than an arrest, from his menu or your rules.",
    ],
  },
  {
    v: "0.2.1391", date: "25 Dec", title: "Watch tab: no film control cut off",
    notes: [
      "Every control under a film can now be clicked, including full screen and all the camera views, on laptop-sized windows.",
      "The controls move to a second line when the window is narrow.",
      "The speed buttons now stay on screen in small windows.",
    ],
  },
  {
    v: "0.2.1390", date: "25 Dec", title: "A saved world carries on the same, and three more full-size world checks fixed and 1 more",
    notes: [
      "You can now see where your own job stands, what your coaches and players hold when you deal with them, and everything you're still waiting on. Open any man on your staff or roster before you sit down with him.",
      "A coach's page shows who needs whom more, what speaks for him and against him, your promises to him and what's still open between you.",
      "A player's People tab shows the same: his place, the market for him and how you left your last talks.",
      "Your boss's page and your contract show what holds your job and what puts it at risk, in plain words.",
      "One list of what you're waiting on: offers out, questions asked, coaches thinking it over, and when each answer comes.",
      "A college player's School tab shows his last term, his hours and whether he's on course to stay eligible.",
    ],
  },
  {
    v: "0.2.1386", date: "25 Dec", title: "Trades for one pick and 16 more",
    notes: [
      "You can order the give, the keep or the pitch on any option, and see after the play who your quarterback read and whether he got it right.",
      "On a live call and on your call sheet, leave an option to your quarterback's read or order the give, the keep or the pitch.",
      "The play log and the film room show the man he read, what that man did and whether the read was right.",
      "When an option team is next, your staff shows who has the dive, the quarterback and the pitch, and who may leave his job.",
      "The scouting report on an option team opens with where the ball goes and how well their quarterback reads it.",
      "The flexbone is on your call sheet, your identity page and your answers for the week.",
    ],
  },
  {
    v: "0.2.1379", date: "25 Dec", title: "Signing day keeps its class page and 27 more",
    notes: [
      "High school players now live where they really do. Texas is the giant it is in real life, and every state's schools carry the number of boys they really have.",
      "Texas has about one in six of the country's high school players, twice as many as before.",
      "A Texas program carries about 140 boys, one in Pennsylvania or New York about 50.",
      "The best recruits still come from each state at their real rate: the extra Texans are mostly ordinary players.",
      "Your save picks this up with each new class of freshmen, so its high schools fill in over four years. A new world has it from day one.",
      "NFL clubs now shop a player around before they trade him, so stars go for what the league would really pay.",
    ],
  },
  {
    v: "0.2.1349", date: "25 Dec", title: "Army, Navy and Air Force run the option and 8 more",
    notes: [
      "When a player agrees to change positions in a talk with you, the game now remembers it, so the move never comes back as a broken promise. Ask one of your backups to try a new spot.",
      "A yes to a new position now counts in every one-on-one, in high school, college and the NFL.",
      "Once he agrees, you can put the move on his practice plan right from the talk.",
      "If he says no later, or you promise him he stays, his yes is gone and you need to ask again.",
      "The practice plan now warns you before a new position breaks a promise you made him.",
      "Your boss now asks for a fair number of eligible players, based on your level and the size of your roster.",
    ],
  },
  {
    v: "0.2.1338", date: "25 Dec", title: "Let college and high school injuries need surgery and 40 more",
    notes: [
      "Cutting an NFL veteran in season now costs what it really costs: with four seasons in the league he's owed the rest of his salary. The release window shows it before you decide.",
      "A veteran cut after your first game gets termination pay: it hits your cap that day and he collects it after the season, once in his career, or twice if the first one was small.",
      "Sign a veteran after week 1 and only part of his deal is protected, so waiting a week can save you money. Other clubs wait too.",
      "When a cut player's deal says so, what his next club pays him comes off what you still owe him, and you get the cap room back.",
      "Other clubs weigh what a veteran is owed before they pick who goes.",
      "Your cap page names each charge: termination pay, and guarantees paid by a man's next club.",
    ],
  },
  {
    v: "0.2.1297", date: "25 Dec", title: "Take a coach's call back in Ground",
    notes: [
      "When a high school coach calls you back, you can now pick up. Take the call and have the talk he was calling for.",
      "The day stops when he calls, and the card has a Take the call button.",
      "Ground's week lists every coach calling you back, with the day and the hour.",
      "A head coach's call opens as a full talk: ask about his kids, tell him where they stand, or invite him to your clinic.",
      "You see what missing him means: a coach who trusts you tries once more, others don't.",
    ],
  },
  {
    v: "0.2.1296", date: "25 Dec", title: "Portraits of your team and 65 more",
    notes: [
      "The Handbook now explains how rules, cases and penalties work at every level. The ? on the compliance and case screens opens it beside you.",
      "How breaks happen, who finds out and what your part is.",
      "What high school, college and the NFL each do differently.",
      "On the Compliance, Cases and Infractions screens, the ? points out what each part shows.",
      "Your boss now sets goals from what your program really lives up to, and a season that beats them earns you something. Win more than anyone expected and ask for your reward.",
      "Your boss tells you what he expects, what would be a good year and what would be a special one.",
    ],
  },
  {
    v: "0.2.1244", date: "24 Dec", title: "Every infractions case in one place and 6 more",
    notes: [
      "As a high school head coach you now run a real staff: recommend teachers and coaches to your principal, let men go, and watch good assistants get hired away.",
      "Your Staff screen lists every assistant with what he teaches, his stipend and your read of him.",
      "Open jobs show who applied; an outside teacher needs a teaching opening in his subject.",
      "Letting a man go ends his stipend, not his classroom.",
      "Each spring some assistants retire, step away, or take a coordinator job at another school in your state.",
      "Your coordinators are real coaches the whole world can hire.",
    ],
  },
  {
    v: "0.2.1243", date: "24 Dec", title: "Open combines",
    notes: [
      "Fourteen open combines a spring now test any high school player who can make the trip, and every result is public. The unrated kid with rare numbers is finally there for you to find.",
      "Combines run on Sundays from February to June in 14 cities, from Las Vegas and Dallas to Atlanta and Chicago.",
      "Every player is measured and timed: forty, jumps, shuttle, cone, height, weight and arms.",
      "The numbers show in Find recruits the same night, even for players with no stars and no file.",
      "Your staff reads every result sheet and brings you the players who stood out, in one letter a stop.",
      "Coaches below the FBS can send a man to the combine when it is a drive away, as the real rules allow.",
    ],
  },
  {
    v: "0.2.1242", date: "24 Dec", title: "Show the injury in surgery decisions and the trainer's report and 6 more",
    notes: [
      "NFL clubs now shape their own 53 at the final cuts, so rosters differ by club and drafted rookies stick like they do in real life.",
      "Each club keeps a different number of players at each position, depending on who is good enough.",
      "Late-round picks get the patience real clubs give them, and fewer undrafted rookies make the 53.",
      "A player cut for the practice squad must clear waivers first, so other clubs can claim him.",
      "Clubs no longer keep a weak player at a thin position while cutting a better one at a deep position.",
      "Once the final cuts are made, Roster moves becomes your in-season roster. You release a player, send him to the practice squad or put him on injured reserve today, and see what it costs before you confirm.",
    ],
  },
  {
    v: "0.2.1241", date: "24 Dec", title: "Every league by its own rules",
    notes: [
      "Each college league now plays by its real rules of the year, from the number of league games to who plays for the title. Follow your own division race on the standings page.",
      "The ACC moves to nine league games in 2026, with five schools playing eight that first year, as in real life.",
      "Division winners meet in the title game for as long as the league had divisions. After that the top two go.",
      "Ties are settled by each league's own steps, so the right team gets the title game spot.",
      "Standings, your schedule and the title odds all show the same race, division by division where a league still has them.",
      "Smaller college leagues play their real number of league games too.",
    ],
  },
  {
    v: "0.2.1240", date: "24 Dec", title: "Pro scouts grade the street, and the club's film passes to the new coach and 59 more",
    notes: [
      "Quarterbacks no longer force the ball to your star on a sideline route when a two-deep zone has it covered. They read out the play instead.",
      "Against Cover 2, passers throw fewer long balls into the safety and take more of what the defense gives them.",
      "Your best receiver is still the first look when a corner has him one on one.",
      "A sharp quarterback spots the look more often than a poor one.",
      "Your June camp now fills up by your name: the bigger you get, the more kids come, and from further away. Look for the unknown kid who shows up and runs.",
      "Any high school kid can sign up for your camp, not only the recruits on your board nearby.",
    ],
  },
  {
    v: "0.2.1176", date: "23 Dec", title: "Ground's calls go to your coordinator until your first winter and 1 more",
    notes: [
      "Defenses now adjust when you keep running on them. Pound the ball and a safety walks down into the box, which leaves grass behind him to throw into.",
      "AI coordinators read how often you run, how well your last eight runs went and how well you throw.",
      "A coordinator who adapts fast answers more. One who reads the game poorly overreacts to a single long run.",
      "Hurt them through the air and they take men back out of the box.",
      "Two receivers no longer always meet seven men in the box.",
      "On your own one-high calls, your staff walks the safety down when the run calls for it. The play's why line tells you when he was there.",
    ],
  },
  {
    v: "0.2.1173", date: "22 Dec", title: "Run-pass options play like real ones and 11 more",
    notes: [
      "Coaches at FCS and smaller colleges now keep their jobs about as long as real ones do, so the lower levels have steadier staffs and fewer firings each winter.",
      "FCS, Division II, NAIA, Division III and junior college coaches are fired and let go at their real rates.",
      "A coach at a small school is no longer let go every time his short deal runs out after an average year.",
      "Division III coaches, who are often on the faculty, are fired rarely.",
      "A family's call about a staff change now stays on the change instead of drifting to money.",
      "A call about a coach leaving or a commitment at his spot doesn't open with money unless money is on the table.",
    ],
  },
  {
    v: "0.2.1160", date: "22 Dec", title: "Extend a kept head coach by his standing, not a full new deal and 6 more",
    notes: [
      "Defenses now mix their coverages the way real coordinators do, with fewer two-deep looks and more Cover 3.",
      "Two-deep safety shells come up about as often as in the real NFL, and less often on short yardage.",
      "Cover 2 and Tampa 2 are called less, Cover 3 more, and every coordinator keeps his own style.",
      "Defenses play a little less man coverage, closer to real.",
      "The service academies now lose their young cadets the way they really do, mostly to the academy life and only a few to the transfer portal.",
      "A coaching change at Army, Navy or Air Force no longer sends dozens of plebes and sophomores into the portal.",
    ],
  },
  {
    v: "0.2.1153", date: "22 Dec", title: "Count a coach's titles and goodwill here once in the vote of confidence and 6 more",
    notes: [
      "A coach's page now shows the same asking number he names in the talk, including what moving his family costs him.",
      "The hiring summary no longer shows a lower number than he says across the table.",
      "Once he has named a salary, the summary says he'd come for that.",
      "Zone defenses now cover the short game the way real ones do, so quick hitches and outs against Cover 3 and quarters are no longer free yards.",
      "The curl-flat defender lines up off the outside receiver instead of a fixed spot from the ball.",
      "Corners in deep zones read a quick drop and sit on the short throws in front of them.",
    ],
  },
  {
    v: "0.2.1146", date: "22 Dec", title: "Read worth over the world's own men on both player tabs",
    notes: [
      "A player's worth now reads the same on the Attributes and Worth tabs, measured against the real starters and backups in your world.",
      "The Attributes tab's worth is now over your level's own next man up, as the Worth tab is.",
      "\"A typical starter\" in the worth words means a typical starter in your world, not a test team.",
      "Each system in the Attributes tab's worth menu reads over that system's own next man up.",
    ],
  },
  {
    v: "0.2.1145", date: "22 Dec", title: "Read a defender's closing speed as a typical starter's in the passer's window and 4 more",
    notes: [
      "When you tell a player how you see his future, he now hears it as your plan, not a promise you'll be held to.",
      "\"I see you as a starter next year if you progress\" is a plan he expects, not a promise on his file.",
      "Words like \"considering\", \"the plan is\" or \"hopefully\" keep a line a plan.",
      "Say it as settled (\"you'll start\") or give your word, and it's still a promise.",
      "The whole plan stays with him for the rest of the talk.",
      "A coach you're hiring now sticks to one number through the whole talk.",
    ],
  },
  {
    v: "0.2.1138", date: "21 Dec", title: "Bring the academies' recruiting classes to real and 6 more",
    notes: [
      "Fast receivers no longer get free room on every short route, so speed wins where it really does: deep, and against a defense that has to respect it.",
      "Corners no longer back off a known burner on every snap; defenses answer him with safeties, the shell and the travelling corner.",
      "A fast receiver's short routes against man come open about as often as anyone's.",
      "Separation on the stat pages now counts the yards to the defender nearest the receiver, as the NFL's tracking does.",
      "Completion and yards-after-catch expectations are fitted again to match.",
      "A player's size no longer quietly decides his technique. Heavy and light players at the same position now come out with the same kind of skills.",
    ],
  },
  {
    v: "0.2.1131", date: "21 Dec", title: "Make high school passes reach real depth and 2 more",
    notes: [
      "Defenses respect a speedy receiver the way real ones do: a little more two-deep help, not a whole new game plan.",
      "A team with a burner no longer pushes every defense into two deep safeties snap after snap.",
      "Your own slow corners draw a small, real-sized lean to two-high, not a big one.",
      "Coverage mixes against fast receivers now match real charting.",
      "Defensive coordinators now send safeties and nickel corners on blitzes as often as real NFL staffs, not only linebackers.",
      "Safeties blitz about three times as often as before, at the real NFL rate.",
    ],
  },
  {
    v: "0.2.1128", date: "21 Dec", title: "Fast slow screens: read the people through a small scan table",
    notes: [
      "Home, the recruiting desks, the cap board, Find and squad needs open much faster, most of all on Macs with 8 GB of memory.",
      "These screens no longer read every person in the world to answer one question.",
      "The legacy strip, cap board and squad needs read about a tenth of what they did.",
      "Home, the recruiting board, the portal desk and Find read about half.",
      "Every number on every screen is the same as before.",
    ],
  },
  {
    v: "0.2.1127", date: "21 Dec", title: "Stop heavy edges losing pressures and 2 more",
    notes: [
      "A room that just lost wants change. A new coach's fire about hating losing lifts it; the coach who went 2-10 gets less patience for the same speech.",
      "After a losing season, fire aimed at losing and rivals from a coach new to the room fires up more of it.",
      "The head coach who coached that losing season finds his fire wears thin: fewer men are lifted, even the ones who like a hard coach.",
      "Other teams' coaches follow the same rule with their own rooms.",
      "Seniors from states where school runs late now show up on your Calendar and tryout room on the day they really arrive.",
      "The \"Freshmen arrive\" bar runs to your last late arrival.",
    ],
  },
  {
    v: "0.2.1124", date: "21 Dec", title: "Academic sits as rare as real: suspension and a second ruling end his time and 8 more",
    notes: [
      "A quarterback's arm now sets how fast his ball travels the way real radar guns read it, so a big arm stands out more and a young passer's throws hang in the air like a teenager's.",
      "Ball speed follows arm strength on real throw-speed data from high school to the NFL.",
      "High school and small college passers throw slower balls, so defenders close more windows on them.",
      "A strong arm is worth more than before at every level.",
      "NFL passing plays as before.",
      "Bosses now judge head coaches against what their program expects, and the goodwill you bank in good years buys you time in a bad one.",
    ],
  },
  {
    v: "0.2.1115", date: "21 Dec", title: "Give a new head coach build years in the boss's wins goal and 14 more",
    notes: [
      "When a coach leaves, only the families whose boy was tied to him call you now, so a new job's first morning isn't a wall of calls.",
      "A family calls about a departed coach only if he coached their son's room, the boy committed to the old staff, or the old head coach hosted his visit or came to their home.",
      "Families of kids your new staff recruited no longer call about a man they never knew.",
      "Families who trusted the man who left still call.",
      "When a family calls about a change at your school, they now stay on what it means for their son and don't jump to money.",
      "A call about a coach leaving is about who coaches him now, whether his offer and his place still stand, and the people around him.",
    ],
  },
  {
    v: "0.2.1100", date: "21 Dec", title: "The depth chart reads a sat year as a year in school",
    notes: [
      "Players who sat out years are no longer held back on the depth chart like true freshmen.",
      "A player who redshirted, sat as a transfer or sat for grades is ranked by his real year in school.",
      "True freshmen and redshirt freshmen are still eased in as before.",
      "Players whose 2020 freshman season didn't count are treated as sophomores the next year.",
    ],
  },
  {
    v: "0.2.1099", date: "21 Dec", title: "Ear purpose EP2: delivery, the room's true point, game day by purpose and 12 more",
    notes: [
      "Coverage stats now charge the defender who was responsible, so a beaten linebacker or corner shows up in his own numbers.",
      "A throw goes to the man covering that receiver, even when he trails far behind.",
      "In zone, the throw goes to the defender whose area it landed in.",
      "Heavier linebackers no longer look like they're avoided in coverage.",
      "Linebackers' targets now match real NFL rates.",
      "Every player page now shows his weakest skills at his job at a glance, and tells you when you've changed him in the editor.",
    ],
  },
  {
    v: "0.2.1084", date: "21 Dec", title: "One number helper for the game's own text and 2 more",
    notes: [
      "Families and recruits who ask for you can now be answered right from Asking for you, and they notice if you leave them hanging.",
      "A family asking about their son's playing time gets a \"Call his family back\" button.",
      "A recruit who calls about a rival's offer gets \"Call him back\" or \"Write to him\".",
      "If you let either wait a week without a call, their trust in you drops a little, just like your own players.",
      "A call that already rang can be taken straight from the card.",
      "Edits in the player editor now show everywhere the moment you save them.",
    ],
  },
  {
    v: "0.2.1081", date: "21 Dec", title: "Cut a player's NIL quietly, told when the season is over and 7 more",
    notes: [
      "Other schools' interim head coaches now get a real shot at the job, just like yours: the athletic director weighs their season before looking outside.",
      "When a coach leaves a school over the summer, the interim who coaches that season can now win the job on his results.",
      "A season well past what the roster should have won makes keeping him likely. A big program still reaches for a bigger name.",
      "The news says when a school removes the interim tag, and when it passes on its interim.",
      "Big, strong pass rushers now get home like real ones do. A heavy bull-rushing end walks the tackle back into the quarterback instead of stalling outside.",
      "Heavier defensive ends no longer lose most of their sacks just for their weight.",
    ],
  },
  {
    v: "0.2.1072", date: "20 Dec", title: "Go to chips follow your seat",
    notes: [
      "The \"Go to\" links under each screen's title now only offer screens your job actually has.",
      "An NFL club, a college, a high school and a club in another league each see only their own screens in the Go to line.",
      "An assistant no longer gets links to the head coach's desks.",
      "At a club in another league, Standings opens your league's table instead of an empty page.",
      "Out of work, the links skip team screens you don't have, and Job market opens your Home.",
    ],
  },
  {
    v: "0.2.1071", date: "20 Dec", title: "Show Ground's sidebar counts on time and 1 more",
    notes: [
      "Coming back to the Depth Chart from another screen now shows the animated field at once instead of after a few seconds.",
      "The animated Depth Chart stays ready for ten minutes after you leave it.",
      "Switching between Depth Chart and other screens no longer shows the plain stadium first.",
      "Ground's sidebar now shows how many leads you have and which of your coaches are being courted from the moment they change, without opening those pages first.",
      "The Leads count in the sidebar is right every day.",
      "The Your men count shows as soon as another school goes after one of your coaches.",
    ],
  },
  {
    v: "0.2.1068", date: "20 Dec", title: "Summer start SS2, part 2: your interim job, the AD's call, the summer welcome, the setup line and 2 more",
    notes: [
      "The transfer portal now lists every entrant, and a search finds anyone, not just the first 400.",
      "Every portal entrant is on the list, however many there are.",
      "Search checks the whole list and the count shows how many matched.",
      "The list loads more rows as you scroll, so it stays light on your Mac.",
      "The job market's open jobs have a Show more button.",
      "The Inbox now shows who is waiting on you: a buried player, a trade ask, a family crisis, an agent's deadline, a recruit with a rival's offer.",
    ],
  },
  {
    v: "0.2.1065", date: "20 Dec", title: "Sort any table by a click on a column's name",
    notes: [
      "Click any column's name in a table to sort by it, and click again to turn it round.",
      "Numbers sort high to low first and names A to Z.",
      "A third click puts the rows back in the order they came in.",
      "Empty cells stay at the bottom, and groups sort inside themselves.",
      "The sort stays while you move around and the table redraws.",
    ],
  },
  {
    v: "0.2.1064", date: "20 Dec", title: "Stop transfers into the service academies and 1 more",
    notes: [
      "Recruiting talks are more honest about what it takes. A transfer with no other offers now cares about your money, a kid can ask for his brother's offer, and nobody asks for money you don't have.",
      "A transfer nobody else wants weighs your money against waiting for another offer, so a strong offer can get him to commit on the spot.",
      "A recruit can name an offer for his brother as part of what would get him to commit, and saying yes offers his brother.",
      "When his number is more than what's left in your NIL budget, he still says it, your staff tells you it's past your budget, and it doesn't go on the table.",
      "Once your offer gets him to commit, he no longer talks as if he's waiting for a visit.",
      "Army, Navy and Air Force now work like the real academies: they take no transfers, so their rosters come from high school and the prep school.",
    ],
  },
  {
    v: "0.2.1062", date: "20 Dec", title: "Stop treating the service academies as scholarship schools",
    notes: [
      "Army, Navy and Air Force now work like the real academies: the academy pays every cadet's way, so there are no football scholarships, no NIL deals and no revenue sharing there.",
      "At a service academy you can't put a walk-on on scholarship: every player's way is already paid.",
      "Academy players take no NIL money, and the academies share no revenue, as service members can't be paid. Talks there never put NIL money on the table.",
      "The academies keep the old roster rules, outside the 105-man limit.",
      "The scholarship screens give your school's real reason when it gives no athletic aid.",
    ],
  },
  {
    v: "0.2.1061", date: "20 Dec", title: "Player talks on the mind: he knows his season and your record, so he weighs what you argue",
    notes: [
      "Your players now know their own numbers and your record when you talk to them, so a true argument lands and a padded one gets called out.",
      "Tell a player what he did this season and he knows whether you're right.",
      "Inflate his numbers and he'll correct you, and trust you a little less.",
      "He knows your team's record, its titles and its draft picks, and how young players have been used at his spot.",
      "He can now quote his own stats back to you.",
    ],
  },
  {
    v: "0.2.1060", date: "20 Dec", title: "Player talks on the mind: what you say you're doing about him runs after one confirm",
    notes: [
      "Tell a player in a one-on-one that you're putting him on scholarship, or starting him on a project, and the game now offers to do it right there.",
      "Saying you're doing something for a player (a scholarship for a walk-on, a project, a focus, a position move, a redshirt) brings one confirm card in the talk.",
      "Confirm it and it's done, and he hears that you followed through.",
      "Turn it down and your word to him still stands.",
      "If it can't be done today, you're told why, and so is he.",
    ],
  },
  {
    v: "0.2.1059", date: "20 Dec", title: "Walk-ons want a scholarship and rarely ask for one and 3 more",
    notes: [
      "Your players talk to you like people in an ordinary one-on-one: a hello gets a hello, not a question about where they stand.",
      "Small talk stays small talk until you bring up football.",
      "A player only presses about his role when it is really in play, like a transfer window or being told he's out of the plans.",
      "Ask about his life and he tells you about it.",
      "Your walk-ons know they pay their own way, so putting one on scholarship lands the way it should.",
      "A walk-on talks like a walk-on: he knows he has no scholarship, and an offer of one means something to him.",
    ],
  },
  {
    v: "0.2.1055", date: "20 Dec", title: "Summer start SS2, first part: the staff you inherit, the window by the rule of its day, AI summer exits and 2 more",
    notes: [
      "College head coaches starting in July can follow their staff's school visits through the fall and take over The Ground on 16 January.",
      "See which coaches your staff have met and the areas they have covered.",
      "Explore the map and replay contacts in order.",
      "Turn on Animated scenes in Settings under Look to see the stadium open on your first visit from 16 January.",
      "Skip the opening or use reduced motion to go straight to your requested page.",
      "See your starting lineup on the field and compare all three strings at a glance. Turn on Animated scenes under Settings → Look to try it.",
    ],
  },
  {
    v: "0.2.1052", date: "19 Dec", title: "Rive scenes: runtime, slot and call-back bridge, Home test scene behind a Settings switch",
    notes: [
      "There is a new switch in Settings for animated scenes. Turn it on and Home shows a small test scene that follows your date, the hour and the weather over your town.",
      "Settings, Look, has an \"Animated scenes\" switch, off by default.",
      "The test scene on Home shows a Jeep that runs its wipers when it is raining where you coach.",
      "The sky behind it changes with the hour of your day.",
      "A scene only draws while you can see it, so it costs nothing when you scroll away or switch windows.",
    ],
  },
  {
    v: "0.2.1050", date: "19 Dec", title: "Bring player talks on the mind back to life",
    notes: [
      "Your players talk like people again in one-on-ones: they answer what you say, react to praise and news, and ask you things back.",
      "A greeting gets a greeting, not a question about his role.",
      "Praise for his family, news about starting or a hard word now lands, and you hear it in his answer.",
      "Ask about his life and he stays on his life.",
      "Quiet players still say little, but they answer you properly.",
    ],
  },
  {
    v: "0.2.1048", date: "19 Dec", title: "World step: Summer 2025 is the default start",
    notes: [
      "New careers now start in the summer of 2025 by default, so your first winter comes with a season of your own behind you. The 1 January and 9 February starts are still there.",
      "The start panel opens on Summer 2025, three weeks before fall camp.",
      "Picking a start your world can't give switches to a world in your library that gives it.",
      "Summer 2025 worlds count as full worlds and are recommended first.",
      "Summer worlds carry a SUMMER 2025 tag in the world list.",
    ],
  },
  {
    v: "0.2.1047", date: "19 Dec", title: "Recruit weights RW6: all of home under Close to home on the race page",
    notes: [
      "A recruit's \"Close to home\" reason now shows all of home in one short line: the miles, whether the school is in his state and whether he grew up a fan of it.",
      "\"Close to home\" names the miles, his state and the team he grew up cheering for",
      "The score counts all three, so a hometown school reads as close as it really is to him",
      "\"His ties and feel\" no longer repeats his state or his team",
    ],
  },
  {
    v: "0.2.1046", date: "19 Dec", title: "Recruit weights RW5: the file grades coaches on recent picks a season",
    notes: [
      "A recruit's file now grades your position coach and coordinator on what they have done lately, so a coach who just sent a first-rounder to the league reads as the selling point he is.",
      "Your position coach is graded on his draft picks in the last ten drafts for each season he has coached the spot, with first-rounders counting most.",
      "The coordinator of the recruit's side of the ball gets a line of his own, graded the same way.",
      "Each line shows how many of his players were drafted, over how many seasons, and the best of them.",
      "A coach in his first season reads as new to the job instead of as weak.",
    ],
  },
  {
    v: "0.2.1045", date: "19 Dec", title: "Recruit weights RW3: home ties follow each recruit's home want",
    notes: [
      "Recruits who don't care much about home no longer feel a strong hidden pull to their home state or the team they grew up cheering for.",
      "A recruit's pull to stay in his state now follows how much he and his family care about home.",
      "The same goes for the school he grew up rooting for.",
      "Families who want him close lean home more than before; kids who put home last lean far less.",
    ],
  },
  {
    v: "0.2.1044", date: "19 Dec", title: "Portal talks: three a day after the opening day",
    notes: [
      "The players who want to talk about the portal no longer all line up at once: after the opening day they come three a day.",
      "The opening day keeps its six talks at their hours.",
      "After it, three men a day ask to see you instead of six.",
      "Each man decides the day after his talk, so the window still runs its course.",
    ],
  },
  {
    v: "0.2.1043", date: "19 Dec", title: "Spread the first days' talks over the first week",
    notes: [
      "Your first days at a new college job are no longer one wall of meetings: the captains, boosters, press, tour and plan come across the first week.",
      "The captains come by over three mornings, a couple at a time.",
      "Boosters come one a day instead of three in one evening.",
      "The beat reporters, the tour and the first weeks' plan wait until the roster's days are done.",
      "Signees who ask to be let out call two a night.",
    ],
  },
  {
    v: "0.2.1041", date: "18 Dec", title: "Live talk mind MT1: donors talk with their own mind and 1 more",
    notes: [
      "Your college players now think for themselves when you talk with them. They decide to stay, leave or wait from what you actually said, and the decision holds.",
      "A player weighs your words as himself, not as a checklist, and answers in his own voice.",
      "What he decides carries into the transfer portal: a stay holds for the window, a wait comes back at a real moment like the spring game.",
      "A promise is only made from your own words, shown right away, and you can take it back.",
      "A promised chance in practice is judged on the reps he actually got.",
      "When you sit down with one of your boosters, he now thinks for himself: he weighs what you ask, names his own terms and his money lands exactly as he said it.",
    ],
  },
  {
    v: "0.2.1038", date: "18 Dec", title: "Recruits read real gaps between schools' pipelines and head coaches (RW2)",
    notes: [
      "Recruits now see how far apart schools really are at sending players to the pros and in their head coaches, so a true NFL factory stands out.",
      "A school sending a dozen players a year to the draft reads far ahead of one sending three; one sending four reads only a little ahead.",
      "A great head coach's résumé counts for more against a weak one's.",
      "The very top schools read alike, so no single program pulls every star.",
      "A new head coach is read on his résumé the day he is hired.",
    ],
  },
  {
    v: "0.2.1036", date: "18 Dec", title: "Editor: a padlock on one skill holds it at its number",
    notes: [
      "The in-game editor can now lock a skill, so an edited number stays put through growth, decline and injuries.",
      "A Lock button sits on every skill row of the Editor tab.",
      "A locked skill is put back to its number after every step of the clock.",
      "Its ceiling and limit never sit under it.",
      "Lock and unlock show in the edit log, each with an Undo.",
      "The lock is saved with your career.",
    ],
  },
  {
    v: "0.2.1035", date: "18 Dec", title: "Recruits read the room they join: position coach and coordinator (RW1) and 2 more",
    notes: [
      "You can now type over any number on any player, for your own tests: a 99 speed receiver, a raised ceiling, a new contract. Turn it on in Settings.",
      "A new In-game editor switch in Settings gives every player an Editor tab.",
      "Change skills, ceilings and limits, hidden traits, personality, tendencies, body, position, age, contract and NIL.",
      "A skill you raise lifts its ceiling and limit too, so he isn't pulled back down.",
      "Every edit is logged and can be undone; a career that used the editor is marked \"Edited\".",
      "Money talks now. Offer a recruit a clear multiple of what other schools offer and he'll usually pick you on the spot. There's no ceiling on how much more money helps.",
    ],
  },
  {
    v: "0.2.1030", date: "18 Dec", title: "Show what each practice gave back on its day and 2 more",
    notes: [
      "Ending a talk properly no longer leaves a red \"still your call\" reminder you can't get rid of, and you can now clear anything from the list of what needs you.",
      "A signee asking out, a star's ask, a second opinion or a booster's test now ends with the talk: what you said is your answer.",
      "Every item under Continue and in the inbox's Needs you has a × to dismiss it.",
      "Dismissing a meeting hands it to your staff, after asking you first.",
      "Old reminders from before this can be cleared the same way.",
      "Your scouting staff can now search the profile databases for kids nobody has ranked, so a raw, unranked prospect with the right size no longer slips past you.",
    ],
  },
  {
    v: "0.2.1026", date: "17 Dec", title: "Show busy sign on menu changes and right-click items",
    notes: [
      "Menus and right-click items now show a busy sign while the game works on your pick, so you know it took.",
      "Changing a menu (game plan limits, NIL term) dims it with the moving line until done.",
      "Right-click menu items show the same sign.",
    ],
  },
  {
    v: "0.2.1025", date: "17 Dec", title: "Live talks: a man's past suspension on his card and in the claim check",
    notes: [
      "Players now own up to their past. Bring up a suspension or arrest from an earlier season and he'll answer to it, and the talk credits you for telling the truth.",
      "A player knows his own record: past suspensions, arrests, dismissals and eligibility rulings, with the year.",
      "Asked about it, he never denies what's on it, though he may not want to dwell on it.",
      "A true claim about a man's past trouble reads as true; a wrong year or \"you've never been in trouble\" to a man with a record reads as false.",
    ],
  },
  {
    v: "0.2.1024", date: "17 Dec", title: "One row for what needs you under Continue",
    notes: [
      "What needs you now sits on one calm line under Continue, so the screen stays yours even when several decisions wait.",
      "The most urgent decision keeps its line and still opens with one click.",
      "The rest are counted beside it instead of stacking row on row.",
      "Hover the count to see what else waits; click it to open them in the inbox.",
    ],
  },
  {
    v: "0.2.1022", date: "17 Dec", title: "Live talks: cache the voice card line to line and 1 more",
    notes: [
      "Boosters now talk about real people. The coach a booster wants you to interview is a real coach with a real tie to your program, and he knows his own giving.",
      "A booster who wants a say in hires names the coach he's followed for years, and says why he knows him.",
      "Ask a booster what he gives and he tells you.",
      "People in talks no longer mention \"the card\" or anything behind the scenes.",
      "Live talks on the stronger voice now cost about 40% less a line, with the same words and the same memory of what you offered and promised.",
      "The person you talk to reads the same card as before, in a new order.",
    ],
  },
  {
    v: "0.2.1020", date: "15 Dec", title: "Live talks: switch who speaks for them between Haiku and Sonnet",
    notes: [
      "You can now pick which Claude model speaks for the people in your live talks, so you can hear the difference between Haiku and Sonnet in the same save.",
      "Settings has a new \"Who speaks for them\" switch on the live talks card.",
      "Haiku 5.5 stays the default; Sonnet 5.5 sounds more like a real person but costs about twenty times as much a line.",
      "The switch takes effect from your next line and holds in every save.",
      "Your own words are still read the same way, and the game still decides every result.",
    ],
  },
  {
    v: "0.2.1019", date: "15 Dec", title: "Fix white player names in inbox letters",
    notes: [
      "Player names in inbox letters are readable again.",
      "Names in a letter's tables now print in the letter's dark ink instead of white.",
      "Works in both the dark and light themes.",
    ],
  },
  {
    v: "0.2.1018", date: "14 Dec", title: "Player page: a Worth tab, what each man is worth at his job and 1 more",
    notes: [
      "The Attributes tab shows every skill's name again, and the sandbox's truth now says in plain words what a ceiling and a limit are.",
      "Every skill row on the Attributes tab has its name back.",
      "With the truth on, a key above the skills shows what now, ceiling and limit mean.",
      "Hover any true number for what each part means.",
      "An overall's true top now reads Potential, so ceiling always means a skill's.",
      "Worth words stay where no exact number replaces them.",
    ],
  },
  {
    v: "0.2.1016", date: "14 Dec", title: "Attributes tab: what each skill is worth at his job",
    notes: [
      "The Attributes tab now tells you what each skill is worth at a player's job, so you can see whether a technician with a weak body fits your scheme.",
      "Every skill shows how much it matters at his job in your system: A lot, Some or Little.",
      "Hover a skill's word to see what the game uses it for at his position and how often it changes his snaps.",
      "A new card shows his worth at the job, with menus for his other jobs and other systems.",
      "Compare says which of two players gives you more at the job.",
      "In Sandbox with the truth switch on, all of it shows in exact points a game.",
    ],
  },
  {
    v: "0.2.1015", date: "14 Dec", title: "Compare shows only the skills in play at the players' positions and 5 more",
    notes: [
      "A new sandbox switch shows every player as he really is, so you can judge development against the truth and flip back to your staff's reads in an instant.",
      "Flip Truth on any player page: every rating on every screen turns into his true number, his ceiling and his limit.",
      "Potential words become his true ceiling, and his size becomes his grown height and weight.",
      "His Overview shows everything hidden: knacks, learning aptitude, when he blooms, skill limits, makeup and flaws.",
      "Flipping is instant, and the world and the AI never see it. Turning it on marks the career as a sandbox career.",
      "Watching a man's tape now teaches you about everyone around him too. His teammates and the men across from him narrow a little, less than him, since your eye is on him.",
    ],
  },
  {
    v: "0.2.1009", date: "14 Dec", title: "Your own star rating on every player page and 2 more",
    notes: [
      "Ticking players in a table is instant now, and the table stays exactly where it is, so picking many players in a row is smooth.",
      "A tick no longer reloads the page. It lands at once, with no wait.",
      "A table you have scrolled down stays scrolled when you tick, sort or page it.",
      "Find recruits' bar for ticked players keeps its place, so the first tick no longer moves the table.",
      "Coaches you bring up from high school or a smaller college now ask for pay that fits their record and how much the step means to them, not what a proven big-time coordinator makes.",
      "A high school coach hired as a coordinator asks a solid raise on his pay, not a seven-figure salary.",
    ],
  },
  {
    v: "0.2.1006", date: "13 Dec", title: "A new head coach's plan for young players is no lie about the staff before him",
    notes: [
      "A new head coach can tell a recruit how he plans to use freshmen without being called a liar over the old staff's habits.",
      "When you're new to a job, a recruit no longer judges your word on young players by what the coach before you did.",
      "Saying \"you won't redshirt, you'll get a real chance to play\" is heard as your promise, with its condition, not a false claim.",
      "\"Heard as\" no longer says a line is both a promise and \"a plan, not a promise\".",
      "Telling a recruit he'll have to earn it no longer reads as doubting him.",
    ],
  },
  {
    v: "0.2.1005", date: "13 Dec", title: "Save writes the career's own save; the autosave never takes it over and 2 more",
    notes: [
      "When you call a recruit or a transfer, he answers the phone and lets you lead the talk.",
      "He says hello and waits for you instead of opening with his own agenda.",
      "The news he heard and what he wants from you come up when you give him room, or as the talk winds down.",
      "His answers follow what you actually said, not what he was going to bring up.",
      "The NIL screen no longer shows a year left for a player who is out of eligibility.",
      "\"Yrs left\" on the NIL screen now counts the July paydays he has left, so a last-season senior reads 0 beside \"Off the payroll\".",
    ],
  },
  {
    v: "0.2.1002", date: "13 Dec", title: "Head searches weigh each man's record as a head coach",
    notes: [
      "Head coaching searches now value men who have run a program and won. A winning head coach gets the call before a hot coordinator.",
      "College and NFL head searches weigh each man's record as a head coach.",
      "More new college head coaches come from head jobs, as in real football.",
      "A record at a smaller level counts for less with a bigger school.",
      "A winning head coach at a smaller school is first in line for a bigger job.",
    ],
  },
  {
    v: "0.2.1001", date: "13 Dec", title: "A room takes a promise man by man and says its real take",
    notes: [
      "When you make a promise to the whole team, the room now answers with how it really takes your word.",
      "The player who speaks for the room says whether the team believes you, is split, or doubts you.",
      "It comes from each player's own belief in your word, the same as in a one-on-one.",
      "When some hold back, he says the reason heard most in the room.",
      "\"Heard as\" names the promise you made to the room.",
    ],
  },
  {
    v: "0.2.1000", date: "13 Dec", title: "Read a man who hasn't played by what shows, never his ratings and 5 more",
    notes: [
      "Players who have used up their college eligibility now show their class in red, so on day one of a new save you can tell a redshirt senior with a year left from a man who is done.",
      "A player with no eligibility left has his class in red on the Squad, depth charts, Training, Eligibility, his player page and the team page.",
      "Seasons left are right from the first morning of a new save, 31 December or 1 January.",
      "The Squad says \"No eligibility left\" under such a player's years.",
      "Your word means something again. Players, recruits and staff take a new coach's promise in good faith, and they doubt it when you've earned it.",
      "A coach with no record is taken at his word.",
    ],
  },
  {
    v: "0.2.994", date: "13 Dec", title: "Promises keep their season and condition; \"stay and you get X\" is a deal",
    notes: [
      "Promises in a talk now keep the season you meant and the condition you set. \"Stay and you'll start next year\" is heard as a deal he weighs, not a threat.",
      "\"Next season\" said in January means the season after the one coming, not the one ahead.",
      "A promise keeps its condition, like \"if he keeps progressing\".",
      "Ask a player to give his word he's staying. He answers from who he is and what you've put on the table.",
      "Heard as names the promise's season and condition.",
    ],
  },
  {
    v: "0.2.993", date: "13 Dec", title: "Players hold back and push back with a head coach's respect",
    notes: [
      "Your players now hold back and push back the way a college player does with his head coach: respectfully.",
      "A player who isn't ready to answer you says so with respect instead of refusing the question.",
      "Pushback on what you say comes with deference, never a retort or your own words thrown back at you.",
      "Asked about himself, one of your own always gives you at least part of the answer, and asking again doesn't shut him down.",
      "A player weighing the portal or the draft tells you he's keeping his options open, instead of acting like he owes you nothing.",
      "Once a relationship turns nasty, the edge comes back.",
    ],
  },
  {
    v: "0.2.992", date: "12 Dec", title: "Your staff knows your players' NIL",
    notes: [
      "Your coaches now know what your own players are paid. Ask a coordinator or your personnel director about a man's NIL and they answer from the books.",
      "Your head coach, coordinators and director of player personnel know every player's deal: the money, the years, the buyout and the split between revenue share and collective.",
      "Position coaches know their own room's pay.",
      "Name a player in a talk with your staff and his deal is on their mind when it matters.",
    ],
  },
  {
    v: "0.2.991", date: "12 Dec", title: "A deal that asks something back, and bring his recruits (talk direction TD8)",
    notes: [
      "When you hire a coach away from another school, you can now ask him to bring his recruits, or make it the condition of the job, and he answers like the man he is.",
      "\"The coordinator job is yours if the kid comes with you\" is heard as one deal: a driven coach takes it, a loyal one takes the job and turns down the condition.",
      "A coach who agrees pushes his commits to follow him once he's on your staff.",
      "Some coaches start working their kids before they leave, and their school can find out and fire them.",
      "Whether he delivered shows up the next time you talk to him.",
    ],
  },
  {
    v: "0.2.990", date: "12 Dec", title: "Talk direction TD10: football's voice (yes sir, owning the ask, his fire)",
    notes: [
      "Your players and young coaches now talk to you like football people talk to their head coach: a \"yes sir\" when you tell them something, owning what you ask, and their fire coming through.",
      "Players and young assistants answer your asks and orders with \"yes sir\" about as often as real ones do, more from Southern men, never every line.",
      "A man who answers to you takes your ask and owns it, says his piece once if he disagrees, then does it your way.",
      "Proud, hot-headed, driven and hard-working men sound like it: the chip on the shoulder, the edge, going after a chance.",
      "Respect stays natural, and nobody curses at you unless the relationship has turned nasty.",
    ],
  },
  {
    v: "0.2.989", date: "12 Dec", title: "Plans and short answers: a plan isn't a promise, a few words answer his line (talk direction TD12)",
    notes: [
      "Telling a player your plans no longer locks you into promises, and a quick one-word answer is heard as your answer.",
      "What you plan for the team or his work is something he expects, not a promise you'll be held to.",
      "A plan built on him falling short stings, instead of sounding like good news.",
      "A reply of a few words right after his line is read as your answer to it, never as flattery.",
      "\"Heard as\" now says \"a plan, not a promise\" and \"your yes to her ask\".",
    ],
  },
  {
    v: "0.2.988", date: "12 Dec", title: "Talk direction TD5: he chooses what to say and asks you back and 16 more",
    notes: [
      "Your team meetings now show how each player really takes what you say: who leans in, who folds his arms, who has his phone out, and who gives you nothing.",
      "Every man in the room has his own body language, from how the meeting is going for him, his history with you and the coach you replaced, and his temperament. A calm pro hides more, a hothead shows it.",
      "After each line the scene names the one or two men who stand out, without repeating a sign he's still holding.",
      "A player with something on his mind, the portal or trouble at home, has his phone out, and puts it away when you speak to him by name.",
      "The man who answers for the room speaks from his own story: his years here, the coaches he has played for and the coach you replaced.",
      "A hard word to the whole room no longer sends players storming out.",
    ],
  },
  {
    v: "0.2.970", date: "11 Dec", title: "Your part in an NCAA case and 13 more",
    notes: [
      "People in your talks keep their whole say now: a family's question about the money \"on paper\" reaches you, and a coordinator who says \"eight hundred thousand\" keeps his answer.",
      "Questions and remarks that mention paper or writing are shown in full.",
      "Figures said aloud, like \"eight hundred thousand\", \"two point eight million\" or \"one-fifteen\", read as the numbers they are.",
      "Once someone lets a question go, only words that press that same question are held back, not every line with \"still\" in it.",
      "Your players now check what you tell them. A true fact about their season or the team's record, said for something they care about, lands harder than warm words alone, and a lie they know costs you.",
      "In a one-on-one, a player knows his own starts, stats and grades, and the team's record, and weighs what you say against them.",
    ],
  },
  {
    v: "0.2.956", date: "11 Dec", title: "Blocks in space land by the man's path past the blocker and 15 more",
    notes: [
      "Kickers now live and die by their kicks: a bad season can cost a kicker his job, and a great one gets him paid.",
      "Clubs judge a kicker on his field goals and extra points against the league's make rate at each distance, not on his ratings alone.",
      "Last season counts most, the season before a little, and a long season says more than a short one.",
      "A kicker who misses too often can lose his job in the spring, and free agent kickers with good years get the calls.",
      "Kicker careers end at more realistic ages, so new kickers break in more often.",
      "Rival coaches no longer get branded liars when a position coach leaves before a recruit has even signed.",
    ],
  },
  {
    v: "0.2.939", date: "11 Dec", title: "Rank coach standing words by place",
    notes: [
      "Coaches' standing now reads like the real trade: only a handful of men are called one of the best in the game, and everyone else is placed by where he ranks among the men at his job.",
      "Only the top 5 head coaches and 10 coordinators a side across FBS and the NFL, and the top 5 coaches of each position room, are called \"One of the best in the game\".",
      "Everyone else reads by where he ranks: highly regarded, well regarded, respected, little known or unproven.",
      "At a high school, your state's best coaches read \"One of the best in Texas high school football\" (in your state's name), and men from above are read as the trade reads them.",
      "A coach's page and your profile say whose view it is, such as \"among FBS and NFL head coaches\".",
      "Every screen and talk uses the same words, from your staff to hiring and \"How the world reads you\" at setup.",
    ],
  },
  {
    v: "0.2.938", date: "11 Dec", title: "Push a commitment by the staff's grade, not his stars and 10 more",
    notes: [
      "Your athletic director, owner or principal now talks to you from where he really stands: after two poor seasons on a hot seat he holds the cards, and after a title with other schools calling, you do.",
      "Your boss weighs your record against what your roster should win, your hot seat, the names he could hire instead and what firing you would cost.",
      "Offers from other schools and your name on the market strengthen your hand with him.",
      "He respects you as the head coach he hired, or found here, and stays direct without talking down to you.",
      "Your hand moves his answer when you ask for money, and he won't extend you while your job is on the line.",
      "Coaches weigh a job offer the way real ones do: a move that is close to even is now a lean, not a hard no.",
    ],
  },
  {
    v: "0.2.927", date: "11 Dec", title: "Keep class places open for the January window and 7 more",
    notes: [
      "Everyone you talk to now knows where they stand, not just your coordinators. A graduate assistant keeps his head down, a coach out of work owns his record to land the job, and an official won't be argued off his call.",
      "Graduate assistants, analysts and your support staff weigh their own position before they ask you for anything.",
      "Coaches you interview know whether they need the job or the job needs them, and talk that way.",
      "High school coaches, a recruit's trainer and feeder coaches know what their players are worth to you.",
      "Draft prospects read where the boards have them: press a late pick on his flaws at the combine and it hits home.",
      "Officials and compliance speak for the rules, and everyone keeps the respect a head coach gets.",
    ],
  },
  {
    v: "0.2.918", date: "11 Dec", title: "In-state searches: college searches call and weigh coaches who know their state and 17 more",
    notes: [
      "Rule-breaking in the world now comes out the way it really does: through the people who know. A booster who feels cheated, a former assistant with a grudge or a reporter can bring a program down.",
      "Everyone who knows about a broken rule keeps it or tells, by their character and where they stand now.",
      "Former staff with a grudge, players who transferred out and boosters who were cut off talk the most.",
      "Reporters break stories about serious violations at big programs and NFL clubs in the news.",
      "NCAA penalty stories now say how the case came out.",
      "A ghost transfer from 2026 on is always found, because it's on the portal's record.",
    ],
  },
  {
    v: "0.2.896", date: "10 Dec", title: "Promises in your own words (custom promises PW1) and 4 more",
    notes: [
      "The coaches on your staff now know where they stand when you sit down with them. A coordinator coming off a bad season owns his numbers instead of arguing, and everyone talks to you with the respect a head coach gets.",
      "A coach on your staff weighs his own hand before a talk: his record against what this level expects, whether his deal is ending, whether anyone else wants him and who decides his future.",
      "Press him on his numbers when they're bad and it hits home: he owns it, and asking costs you no trust.",
      "A coach with a weak hand asks for nothing and will take a smaller deal to keep his job. One with a strong record still pushes back.",
      "Respect for you as head coach runs through every talk, in each person's own way, and wears thin only when the relationship has turned nasty.",
      "Zone defenders now grab, shove and get flagged like real ones, so the flags you see on pass plays come from every coverage, not just man.",
    ],
  },
  {
    v: "0.2.891", date: "10 Dec", title: "NFL front offices hear their coaches before free agency (logic lane L4)",
    notes: [
      "NFL clubs now listen to their coaches before free agency. Veterans the staff won't keep are released in the spring, so more real names reach the market when the league year opens.",
      "Clubs release the men their coaches have moved on from before free agency, when letting him go frees real cap room.",
      "Cheap depth players stay through camp and face the August cut, as on real clubs.",
      "Clubs no longer restructure a deal to find room for a man they plan to release.",
      "Cap cuts count room the way the offseason books do, so clubs clear what they need.",
      "Every club makes its spring and cutdown calls on the same morning, against the same league.",
    ],
  },
  {
    v: "0.2.890", date: "10 Dec", title: "People name the projection (developer's loop lane DL1) and 1 more",
    notes: [
      "Running backs now win their fights after contact on their own legs, balance and power. A tough back breaks tackles week after week, whoever blocks for him.",
      "A back's yards after first contact now depend on his own leg drive, balance, strength and elusiveness as much as on the tackler's skill.",
      "Backs who break tackles keep breaking them from game to game, as real ones do.",
      "Receivers and returners fight the same way after the catch, so a strong, balanced receiver gains more after it.",
      "The people on your ground now tell you about the kid who will be good, not only the kid who is good today, and they tell you why.",
      "A high school coach, trainer or 7v7 man can put a raw kid on his list for what he'll become, and says why: he grew two inches, his frame will carry more, he barely played, he's new to the spot, he runs track.",
    ],
  },
  {
    v: "0.2.888", date: "10 Dec", title: "Minor bugs 425 and 426: a new career's first morning and 11 more",
    notes: [
      "The people in your building are now people you can stop for: a quick word with a player where you are costs none of your week's talk hours and slowly builds the bond.",
      "Stopping for a moment at a stop opens a short talk on the spot, up to four lines, at no talk hour.",
      "A check-in counts toward his bond, and showing up when something hard happened to him counts as being there.",
      "A word about class can lift a struggling student's grades a little each term.",
      "Players close to you drop by your office just to talk, and a player you keep walking past while you stop for his teammates slowly loses trust.",
      "NFL front offices now listen to their coaches at the cutdown, so who makes the 53 reflects what the position coaches see, not only the GM's desk.",
    ],
  },
  {
    v: "0.2.875", date: "10 Dec", title: "Refit the race odds for FBS quarterbacks and defensive backs (engine gaps item 28) and 4 more",
    notes: [
      "Press conferences, the boss's meetings and the parents' night now answer the question you were actually asked, across thousands more questions.",
      "Reporters ask about the whole range again: the play calling, the depth behind a hurt player, the staff, the young players, the officials and more.",
      "Each answer on offer speaks to that question, and still keeps its usual effect.",
      "Injury, trouble and midseason answers still state the real facts first, then answer the question.",
      "The boss's season review and goals meeting answer his actual question too.",
      "College backups and rotation players are now paid like real Power 4 programs pay them, so your revenue share spreads across the roster the way it does in real life.",
    ],
  },
  {
    v: "0.2.870", date: "10 Dec", title: "A pressed button shows the game is working on it (UI lane L6) and 12 more",
    notes: [
      "High school players now change schools the way real ones do, so rosters shift every year and you can win or lose a kid in the summer.",
      "A family that moves takes its son to the high school at its new home, sometimes in another state.",
      "A player stuck behind a starter may leave for a nearby school where he would start, most often as a senior.",
      "Strong programs pull good players by how good they are, not only the very best.",
      "A starter may follow his old coach to a new school, and a suspended player may start over somewhere new.",
      "Each state's transfer rule still decides who sits out.",
    ],
  },
  {
    v: "0.2.852", date: "9 Dec", title: "The passer's movement under pressure: the step up, the slide and the break-out (the pocket lane) and 1 more",
    notes: [
      "Strip sacks now play out like real ones: the quarterback ends up buried under the man who sacked him, and the defense comes up with the ball about half the time.",
      "A quarterback stripped on a sack grabs for the ball as he lands, but can't chase it with a rusher on top of him.",
      "Linemen in pass protection no longer fall on a ball behind their backs they never saw come out.",
      "Defenders scoop and run back more strip sacks, and a few more go the distance.",
      "Fumbled snaps go to the defense a little more often, as in real games.",
      "Quarterbacks now move in the pocket the way real ones do: they step up, slide away from the rush and break out when it closes, so pressure ends in more scrambles, throwaways and escapes, and a poised passer with good pocket feel shows it.",
    ],
  },
  {
    v: "0.2.849", date: "9 Dec", title: "Families choose a high school for football at 14 (HS2) and 2 more",
    notes: [
      "Quarterbacks who can run and backs who can catch now help their team the way they should. A fast or calm passer no longer gives away sacks for nothing, and college zone reads keep their quick throw.",
      "A fast quarterback no longer waits on a free rusher just because he's quick, so his legs win games instead of costing them.",
      "A calm quarterback no longer takes extra sacks for staying calm.",
      "A back who stays in to block or sells a play fake is no longer the passer's first look, so a good receiving back stops pulling throws away from open receivers.",
      "College zone reads can carry a quick throw, the three-way option of real spread offenses.",
      "A muffed punt is now a real scramble for the ball, and it happens about as often as in the NFL. Watch for the punting team pouncing on a dropped punt deep in your end.",
    ],
  },
  {
    v: "0.2.846", date: "9 Dec", title: "Let the sideline's call read the medical staff, the stakes and the score",
    notes: [
      "Sideline calls on hurt players now read the trainers, the game and the stakes, so a star with a sore ankle is likelier to come back in a playoff game and stays on the bench in a blowout.",
      "Every staff's trainers and team doctors read an injury as well as they can: a sharp medical staff sends back the right men, a thin one misreads more.",
      "A playoff game or a close game late makes a staff and its players more willing to go back in.",
      "With the game decided, a man cleared to return is held out, and the halftime report says so.",
      "A high school without an athletic trainer catches fewer concussions than one with a full-time trainer.",
    ],
  },
  {
    v: "0.2.845", date: "9 Dec", title: "Let AI staffs choose kickoffs: deep, a hang kick or a squib (engine gaps item 19's follow-on) and 5 more",
    notes: [
      "Kick returners now make their own fair catch call on kickoffs. A smart returner takes the free 25 when the coverage is on top of him and brings it out when he has room.",
      "A kickoff returner signals for a fair catch by reading how long the kick hangs and how close the coverage is, not by a coin flip.",
      "His decision making, his appetite for risk, the score, your kick return rule and your kneel orders all shape the call.",
      "Where a fair catch only keeps the ball at the catch, as in high school, he signals only when a high, short kick brings the coverage right onto him.",
      "Mis-hit kickoffs now come off low like real line drives, so they are returned for real yardage instead of being smothered.",
      "The end of close games now plays out like real football: teams ahead take a knee only when it really ends the game, and the two-minute warning stops the clock the way it does on Sundays.",
    ],
  },
  {
    v: "0.2.836", date: "9 Dec", title: "Timeouts at the right moments",
    notes: [
      "The end of each half now plays out like real football: teams use their timeouts when real coaches do, so the clock and the drama feel right.",
      "A defense that trails late waits for the two-minute warning before it stops the clock, and how far behind it is matters.",
      "Offenses in the two-minute drill save their timeouts for the last minute instead of spending them right away.",
      "Before halftime, defenses stop the clock to get the ball back at the real moments.",
      "Sharp game managers still stop the clock a little more readily.",
    ],
  },
  {
    v: "0.2.835", date: "9 Dec", title: "Re-injury: a hurt or healing part goes again more easily and for longer (engine gaps item 17)",
    notes: [
      "Playing through an injury is now a real gamble. A hurt or healing body part can go again, and the second time keeps a player out longer than the first.",
      "A player who plays on hurt, or goes back in after the trainers look at him, risks making the same injury worse.",
      "For a few weeks after a player returns from an injury, that spot is likelier to go again, in games and in practice, at every level.",
      "Rushing a player back early now carries the real risk: the less it has healed, the likelier it goes again.",
      "A concussion a player keeps playing on takes longer to heal.",
      "The trainers' notes, the game page and the team doctor tell you when it is the same injury again.",
    ],
  },
  {
    v: "0.2.834", date: "9 Dec", title: "Coach life CS1: the You page and Home's strip and 1 more",
    notes: [
      "Other coaches now live under the same pressure you do. Losing and a hot seat wear on them, some end up on medical leave or step away, and their families weigh on whether they'll move across the country, even for you.",
      "Rival head coaches and coordinators carry stress through the season, and a bad stretch can end in a health scare.",
      "A coach on medical leave misses games while his staff's best man runs the team or calls his plays.",
      "After a doctor's warning a coach may rest the season, coach on, or step down and open his job.",
      "A coach with a teenager in high school, a wife settled in town or a family still settling in is harder to hire away, and he'll tell you why when he says no.",
      "Meet yourself: a new Your life page shows how you are, your week's evenings, your people and your story, and Home now shows your energy and your next night at home.",
    ],
  },
  {
    v: "0.2.832", date: "8 Dec", title: "Coach life CL6: your family in the program and 1 more",
    notes: [
      "When you call a game yourself, your defense now calls the other team's last-second Hail Mary too.",
      "The other side's Hail Mary, end zone shot or lateral play at the end of a half now stops for your defense's call.",
      "Your staff's call is shown first, as on any other snap.",
      "The snap counts as yours on the game page and the morning after.",
      "Your family is now part of your program: your partner hosts recruits' families on official visits, your players eat at your table on Thanksgiving, and your son can grow up to play for you.",
      "Official visit weekends end with dinner at your house, and how your partner gets on with a recruit's family can help or hurt his decision.",
    ],
  },
  {
    v: "0.2.830", date: "8 Dec", title: "Coach life CL5: home reaches work and 1 more",
    notes: [
      "Your coach's life now moves on: get engaged, marry in the offseason, raise children you name, and see your parents grow older. Home matters too, because a marriage strained by the job can end.",
      "Once you're together with someone, the moment to propose comes, and a long wait has a cost.",
      "Weddings fall in the offseason with a honeymoon week, and babies arrive with names you choose.",
      "Anniversaries become a night out when the calendar allows, and she notices when it doesn't.",
      "Your parents' health can fail: fly home or call, and the funeral takes its nights.",
      "Hard stretches at home come more often when you're never there; counseling or keeping a promise can save it.",
    ],
  },
  {
    v: "0.2.827", date: "8 Dec", title: "Lower divisions: a recruit reads a school's name inside its own division (realism audit item 6)",
    notes: [
      "Small-college recruits now pick between their division's winners and losers the way big-time recruits do, so the strong small programs start to pull ahead of the weak ones.",
      "A recruit choosing among FCS, Division II, NAIA, Division III or junior college schools now weighs how big a name each is inside its own division.",
      "The biggest small-college names keep growing past the middle of their division instead of all reading the same.",
      "Big-time college recruiting is unchanged.",
    ],
  },
  {
    v: "0.2.826", date: "8 Dec", title: "Coach life CL3: meeting someone and dating as live talks",
    notes: [
      "Your coach can meet someone now. Single coaches meet people around town, ask them out and date, and every date is a conversation you can type.",
      "Meet people through your staff's wives, friends from home, church, work or an app, more often on evenings you aren't at the office.",
      "A date takes a night from your week. Cancelling for work, or letting the road take it, is something she remembers.",
      "Talk to her in your own words on a date. She is a person with her own job, hometown and wants, not someone from football.",
      "Relationships grow or fade at real-life rates. She'll ask where it's going, and a job move can end it or bring her with you.",
      "The At home panel shows who you're seeing and how it's going.",
    ],
  },
  {
    v: "0.2.824", date: "8 Dec", title: "Your people and 1 more",
    notes: [
      "Defensive backs and receivers now stay in their own rooms. Staffs no longer start a receiver at cornerback, and the nickel goes to the right man for the offense in front of him.",
      "College and pro staffs only play a man both ways when he is a true star at both, about one a decade, as in real football.",
      "A safety who learned the nickel no longer slides into an outside corner job for free.",
      "The nickel corner stays at corner instead of being moved to safety.",
      "Defenses bring on a third safety against heavy sets more often and against spread sets less, like real defenses.",
      "High school teams still play their best athletes both ways.",
    ],
  },
  {
    v: "0.2.820", date: "8 Dec", title: "Coach life CL1: you as a person (readings, evening pool, your health)",
    notes: [
      "Your coach is now a person with a life outside the office: the hours you work decide how many nights you're home, and your health can take you away from the team for a while.",
      "The hours you put in fill your evenings: a heavy film week means late nights at the office, and game nights, the hotel before road and home games, camp and recruiting trips all keep you away.",
      "Your family notices when you haven't been home for dinner in weeks.",
      "Like every coach in the world, you can fall ill: a few days in the hospital, weeks of medical leave, or a scare that has your doctor asking you to step down.",
      "While you're out, your staff's best man coaches your games, and you're back when your doctor clears you.",
      "Your health never ends your career: only you can choose to step away.",
    ],
  },
  {
    v: "0.2.819", date: "7 Dec", title: "J22: the morning after a game is one page",
    notes: [
      "The morning after a game now has its own page: everything the game left behind, in one place, with a door to each full screen.",
      "\"Finish the day\" after your game stops at 8 AM the next morning, once the trainers' list is in.",
      "One page shows the keys checked, your calls against your staff's, the calls that decided it, your plan changes and your fourth downs as the analysts read them.",
      "The team talk, the trainers' list and anything still open from the game (the press conference, the staff meeting, the postgame notes) sit beside them.",
      "It is the first tab on Game day until your next kickoff, and Home's last game opens it.",
    ],
  },
  {
    v: "0.2.818", date: "7 Dec", title: "AI staffs can push a commitment off for a better transfer",
    notes: [
      "Other schools now behave like real staffs in the portal: once in a while, one tells a low commitment there's no room after landing a better transfer at his spot, and it costs them. Your roster's places for next fall now count your unsigned commitments too.",
      "A rival with a full class can still land a transfer who would start, by pulling its weakest commitment at his spot.",
      "Whether they do depends on the head coach (temper, ambition, a hot seat, loyalty) and on how close the kid is to them.",
      "The pushed kid reopens his recruitment, his high school remembers, and the news tells everyone.",
      "Next fall's places on the portal desk and the cap board now include your unsigned commitments and say how many.",
    ],
  },
  {
    v: "0.2.816", date: "7 Dec", title: "Make the engine read lineman footwork, leg drive, protection eyes and snapper nerve and 4 more",
    notes: [
      "Schools now save room for the recruits who committed to them, so a January transfer no longer takes a committed recruit's place.",
      "In the January portal, every school counts its committed recruits when it decides how many transfers it has room for.",
      "Committed recruits keep their places through signing day far more often instead of signing somewhere else.",
      "Your own commitments count against your transfer room too. To take a transfer over a commitment, pull that recruit's offer first.",
      "Home now has a \"Yours this week\" row with what you could still do before the game: the team talk, film, the plan, game rules and the wet sheet. Each has its door, and none of it stops Continue.",
      "Each lever says where it stands, like \"15 of 15 hours left\" or \"5 of 5 on Staff\", and why it matters.",
    ],
  },
  {
    v: "0.2.811", date: "7 Dec", title: "The spring install comes to you first (J18)",
    notes: [
      "The season's systems no longer go in behind your back: a week before spring practice your coordinators bring you what they would install, and you decide.",
      "A staff meeting comes a week before each install: spring practice in college, the new league year in the NFL, summer camp in high school.",
      "Each coordinator makes his case, with your staff's read of how every system fits your players, how well he knows it and how much of the playbook carries over.",
      "What you pick goes in, and the meeting's date is on your list of what needs you three weeks ahead and brings a holiday back.",
      "Leave it to your staff and the next morning's report says what went in and why.",
    ],
  },
  {
    v: "0.2.810", date: "7 Dec", title: "One count for signing day (J15) and 6 more",
    notes: [
      "Find recruits now shows the signs of a late bloomer on any kid's profile, even ones your staff has never looked at. Filter for kids who shot up over the last year and save the search to hear about new ones.",
      "A new \"Signs of growth\" view: his roster listing a year ago next to today's, and how much he grew against a typical boy his age.",
      "See whether a parent played college or NFL football.",
      "A signs score adds up growth past his age, a frame long for his spot, a father who played, being young for his class and playing another sport, the same order your staff's projection assignments work in.",
      "Every sign is a filter and a sort, and a saved search keeps watching for it.",
      "The sideline is calmer now: after a bad stretch, only the costliest mistake comes to you for a word, and your position coaches handle the rest.",
    ],
  },
  {
    v: "0.2.803", date: "7 Dec", title: "J19: a discipline ruling made while you are away is interim and 4 more",
    notes: [
      "Your staff can now hunt for the raw kids anywhere in the country: send a whole search to film study in one click, or tell a coach to look for projection instead of stars.",
      "Tick players in Find recruits and send them to your personnel staff's film study, or take a quick look at each yourself.",
      "Your staff works the film list first every Monday, and each player's projection, frame and room to grow fill in.",
      "A coach or staffer sent to a state or a position group can look for the best now or for projection.",
      "On projection they go after the kids your staff reads as growing past your level, then the long, young, multi-sport kids nobody has seen, never by stars.",
      "The day after every draft the analysts grade each club's class, and three years later they grade it again by what the players became. College recruiting classes get the same look back four years on.",
    ],
  },
  {
    v: "0.2.798", date: "6 Dec", title: "Rise stories for every position (developer loop DL8)",
    notes: [
      "Every position can have a breakout season now. A guard grading as the best in the league gets his story, and the story tells you where he came from.",
      "Breakout, freshman star, walk-on star and late-round gem stories open for any starter, linemen, tight ends, linebackers and corners included, by how they grade at their own position.",
      "A rising player's story says how many stars he had, how many offers, and which program believed in him first.",
      "A late-round gem's story says the round he went in and how many times every club passed on him.",
      "When the player is one of your own finds, the story names you as the coach who offered him first.",
    ],
  },
  {
    v: "0.2.797", date: "6 Dec", title: "Learning aptitude: logic apart from instinct, GPA at about 0.5",
    notes: [
      "Book smarts and football instincts are now separate: a player with poor grades but a feel for the game reads the field just as fast as a straight-A student.",
      "A quick learner picks up the scheme, the calls and communication faster; his decisions get a smaller boost.",
      "Reading plays and anticipating them comes from instinct and reps, never from grades.",
      "A hard worker with poor grades still out-develops a bright player who coasts.",
      "Grades track how fast a kid learns a bit more closely, but home and school still matter.",
    ],
  },
  {
    v: "0.2.796", date: "6 Dec", title: "Family calls: class limit, news since you arrived, urgency",
    notes: [
      "Recruits' families now call when it matters. Your first morning in a new job is no longer a pile of calls about old news, and only a call that can't wait stops the clock.",
      "Only juniors' and seniors' families call until June 15 after his sophomore year.",
      "What happened before you took the job is what you were briefed on, so families don't call about it.",
      "A call stops the clock only when the recruit decides within three weeks and another school is close to you. The memo says why.",
      "Any other call waits in your inbox as a memo to call back this week. Leave it a week and your staff calls them back.",
    ],
  },
  {
    v: "0.2.795", date: "4 Dec", title: "Hidden learning aptitude: in grades, speeds the learned reads",
    notes: [
      "Some players simply learn the game faster. A bright kid picks up reads and recognition quicker than his teammates, and his report card often gives a hint.",
      "Every player now has a hidden knack for learning, set when he is young.",
      "It speeds or slows how fast his football smarts grow, by up to about a tenth, but never changes how high he can go.",
      "Grades and test scores now partly reflect it, so a strong student is a little more likely to be a quick learner, though a bright kid at a struggling school can still carry modest grades.",
    ],
  },
  {
    v: "0.2.794", date: "4 Dec", title: "\"Leave it to...\" does the work (hands-on J13)",
    notes: [
      "Leaving a word to your staff from a letter now really happens: your position coaches sit down with, call or check on each man, and how it lands depends on the coach and how close he is to the player.",
      "\"Leave it to the position coaches\" on the morale memo sends each man's coach to sit down with him.",
      "\"Leave it to the staff\" on draft day has each man's coach call him; \"Leave it to the trainers\" has his coach check on him with the head trainer.",
      "A coach with a good way with people, or one close to the player, lands it better; a player closer to you wanted to hear it from you.",
      "Each hand-off shows the next morning in your staff's report, with the reason.",
    ],
  },
  {
    v: "0.2.792", date: "4 Dec", title: "Rivals reads a kept talent row a person, not every person (speed lane SP4) and 4 more",
    notes: [
      "The cap board and the Squad's needs page open faster and use less memory.",
      "Counting next fall's signees no longer reads through the whole world.",
      "On a Mac short of memory, these pages push less of the game out to disk.",
      "The NIL desk opens three times faster and reads a quarter of the memory it did.",
      "The desk's market prices and the NIL bars now read only the college players, not the whole world.",
      "On a Mac short of memory, opening the NIL desk no longer pushes the rest of the game out to disk.",
    ],
  },
  {
    v: "0.2.787", date: "4 Dec", title: "House-year walk-on designation: only a program's excess over the limit (audit item 20)",
    notes: [
      "College rosters in the first House years now look like the real ones: schools keep only the walk-ons they would otherwise have had to cut outside the 105 limit.",
      "In 2025 each school under the House limit names its designated walk-ons, as many as its roster ran over 105, the best first.",
      "Every other walk-on counts against the 105, so FCS squads sit near real size and FBS squads no longer swell past 130.",
      "A designated walk-on stays outside the limit at any school while he pays his own way.",
      "Saves from before keep their rosters as they were.",
    ],
  },
  {
    v: "0.2.786", date: "4 Dec", title: "Routine reports as one weekly digest; the Inbox badge counts what needs you (sanity check T6)",
    notes: [
      "Your inbox is calmer: routine scouting reports and staff changes on your recruiting ground now arrive as one weekly summary, and the Inbox count shows only what needs you.",
      "Each scout's trip report is now a line in one weekly \"From the road\" summary; a scout who thinks he found someone still writes you right away.",
      "Coaches and counselors who change jobs on your recruiting ground come as one weekly summary.",
      "A high school coach who calls about several kids in a day now makes one call, not one per kid.",
      "The Inbox badge counts what needs your answer; other unread mail shows as a quiet number beside it.",
    ],
  },
  {
    v: "0.2.785", date: "4 Dec", title: "The app update comes in pieces over eight connections and 1 more",
    notes: [
      "After a noon game, the postgame press conference now waits for you at the final whistle, like it does after a later kickoff.",
      "The final whistle's screen lists the postgame press conference for early kickoffs too.",
      "\"Finish the day\" names the press conference before it skips it, whatever time the game kicked off.",
      "The press conference is on the day's list from game morning.",
      "AFM's updates now download several times faster on a fast connection.",
      "A new version comes down over eight connections at once instead of one.",
    ],
  },
  {
    v: "0.2.781", date: "4 Dec", title: "A handed stay-or-go talk carries what you want from it (sanity check J12)",
    notes: [
      "When you hand a player's stay-or-go meeting to your staff, you now choose what you want from it: keep him, let him go, or find out what he wants.",
      "Keeping him has his coach ask him to stay, as before.",
      "Letting him go has the coach tell him the staff won't stand in his way, and nothing is said to change his mind.",
      "Finding out brings back the reason he gave and your staff's read of how set he is and what would keep him.",
      "Each choice shows what it will do before you pick it, and what came of it shows in your People agenda.",
      "Your pick can become your standing order for meetings handed on without the sheet, such as on holiday.",
    ],
  },
  {
    v: "0.2.780", date: "3 Dec", title: "Hand today's routine meetings to your staff from Continue",
    notes: [
      "A morning full of calls no longer means opening each one: Continue can hand today's routine meetings to your staff in one press, and leaves what's yours waiting.",
      "When meetings wait, the routine ones (recruits' and parents' calls, the takeover's briefings) are listed first, each with what the coach who takes it will do.",
      "One button, \"Hand today's routine meetings to my staff\", hands them all on, the ones later today too.",
      "Meetings that are yours, like your boss or a player's own talk, still wait for you.",
      "Handing everything on stays one press away.",
    ],
  },
  {
    v: "0.2.779", date: "3 Dec", title: "Portal opening day: a live board for a window's first day (J8) and 1 more",
    notes: [
      "Your staff now tells you every morning what it did in your name, with its reason and where you can change it.",
      "A morning letter from your chief of staff lists what your staff did yesterday, grouped by duty.",
      "Each line says what was done, how your staff read the man, and links to the screen where you can still act.",
      "Who runs what shows the same list.",
      "The first day of the transfer window now plays like signing day: a board shows the men who want to leave, ranked by what they mean to your team, and you decide whom to sit down with in your six hours.",
      "Your men who asked to see you are ranked by role and stars, with your staff's read of each.",
    ],
  },
  {
    v: "0.2.776", date: "3 Dec", title: "The week names the goal it serves (J14 follow-up)",
    notes: [
      "Your coordinator's Monday letter now tells you which of your goals the week is for, with where that goal stands today.",
      "The letter ends with a \"Serves\" line for each goal the week is for, worst first.",
      "Each line shows the goal's light and its number, the same as your scoreboard.",
      "A week no goal rides on says so.",
    ],
  },
  {
    v: "0.2.775", date: "3 Dec", title: "What moved the class's places (sanity check J7) and 8 more",
    notes: [
      "Your legacy now opens on one scoreboard of everything you're judged by, and each light is the verdict your boss will give on the day he judges it.",
      "Your boss's goals, your class goals, your ambitions, your five chases, and your family's and the fans' hopes sit on one board, each with a light, where it stands, when it's judged and a link to act on it.",
      "Home shows only what's off course, at risk or still to be set, with the next verdict.",
      "Each screen where you act on a goal shows that goal on top.",
      "\"Go to a bowl\" now means a bowl, \"beat the rival\" means this season's game, and \"fill the stadium\" reads your home crowds.",
      "A review you skip is still judged, and the NFL review judges the season you just played.",
    ],
  },
  {
    v: "0.2.766", date: "3 Dec", title: "Tables: pin the name, not only the rank or date beside it (K3 follow-up) and 6 more",
    notes: [
      "Holidays in the offseason run faster: every school's recruiting money is now worked out once for each pass instead of again for every recruit and rival offer.",
      "The recruiting race's daily and weekly reads take a fraction of the time they did.",
      "February and late March holiday weeks on the full-size world finish up to twice as fast.",
      "Nothing about who signs where or for how much changes.",
      "Your staff now watches the transfer portal's tape. On window days your scouts and position coaches watch the entrants at your thin spots, so the portal memo names real fits with real reads, and a staff running the portal for you only chases men it has watched.",
      "On each portal window day your personnel staff and position coaches watch the entrants at the positions your Needs map calls thin or a hole, best first.",
    ],
  },
  {
    v: "0.2.759", date: "3 Dec", title: "Pages that show they are loading and 4 more",
    notes: [
      "Your first week at a new job is now a clear path on Home: every meeting at its hour and everything that waits on you, in the order it comes, whatever your Help setting.",
      "Home opens on your first seven days as a path, a day at a time, with each meeting's hour, place and a button to hold it.",
      "Anything that needs your call sits under today, so nothing waits unseen.",
      "With Help on Full, your No. 2's task for each day sits in the same path.",
      "\"People to know first\" now leaves Home after your first week.",
      "Setup no longer shows notes meant for the developers.",
    ],
  },
  {
    v: "0.2.754", date: "3 Dec", title: "Lean Continue: the inbox and the plan leak read kept lists (speed lane SP3) and 8 more",
    notes: [
      "The Holiday dialog opens almost at once now, and talks and the NIL desk no longer stall while the game sums up every starter's pay bar.",
      "The holiday preview reads each player's money bar once instead of once per meeting.",
      "Talks, the NIL desk and the cap board do the same.",
      "Nothing in your world plays differently: the same seed gives the same results.",
      "When a player leaves your team, his file there closes the same night. No old promises, suspensions, stories or meetings about him linger on your screens.",
      "A transfer who lands at another school drops off your Rules tab, your needs list and your stories the night he lands.",
    ],
  },
  {
    v: "0.2.744", date: "3 Dec", title: "Hand freed memory back after a holiday week and a save (SP1)",
    notes: [
      "The game now gives memory back right after a holiday week or a save, so it stays lighter on smaller Macs.",
      "After a holiday week the game releases the memory the week used straight away.",
      "Saving does the same once the file is written.",
    ],
  },
  {
    v: "0.2.742", date: "2 Dec", title: "Every big action asks first and says what it costs (sanity check lane A1)",
    notes: [
      "Every big move now asks first and tells you exactly what it costs, and taking someone off your own lists can be undone from the toast.",
      "Cuts, releases, tags, tenders, trades, signings, hires, raises, offers made or pulled and visits called off all ask before they happen.",
      "The question names who it hits, what it costs and whether it can be taken back.",
      "A move in the world can't be undone, as in real life, so the question always comes first.",
      "Taking a player off your list or a recruit off your board, or moving a man on your board, comes back with one click on the toast.",
      "Letting a coach go asks at the answer that lets him go, not when you call him in.",
    ],
  },
  {
    v: "0.2.741", date: "2 Dec", title: "Label the level rating where it stands (sanity check O3) and 5 more",
    notes: [
      "When you take a new job, you start it clean. Your old school's meetings, goals and cases stay behind, while your reputation and the people who trust you come with you.",
      "Taking a new job closes the old job's open meetings, the boss's goals, your asks and the open discipline cases.",
      "Your time at a job now counts from its own first day, so your new boss and players judge you on your time with them.",
      "Your names travel with you: a new locker room starts from what it heard of you on the trail.",
      "A new discipline case only weighs the rulings that room saw you make.",
      "Players at a school you join late in the winter now get their coaching-change transfer window.",
    ],
  },
  {
    v: "0.2.735", date: "2 Dec", title: "One menu everywhere and 2 more",
    notes: [
      "Dates and times now read the same way everywhere: day first, like \"Wed 4 Mar\" and \"4 March\", and hours like \"7 PM\" or \"7:30 PM\".",
      "Talks no longer show raw dates like \"2026-03-04\": people say \"by 4 March\".",
      "Deadlines in messages and on the desks read day first, like \"Your NIL deals pay on 1 July\".",
      "Stop cards and schedules write every hour the same way, so a stop reads \"5 AM to 7 AM\".",
      "The Ground report shows its dates again instead of \"Invalid Date\".",
      "Pages with tabs are tidier: each screen shows one row of tabs, and a page's own views sit in a row of pills right under it. The path at the top now starts where you clicked.",
    ],
  },
  {
    v: "0.2.732", date: "2 Dec", title: "Data section: one ranking with a fixed tie-break (sanity check V1) and 2 more",
    notes: [
      "A new job now starts with a clean desk, and your leads close when the kid's story is over. Your recruiting desk stays about the kids you can still get.",
      "When you change jobs, the old job's mail is filed under that job, marked read and kept to read until it is 30 days old, like all mail.",
      "The old program's leads, news and people go with the program. Your own ties and your name come with you.",
      "A lead closes when the kid commits, signs, leaves high school, gets a fourth star or gets your offer, and opens again if he decommits.",
      "A lead nobody has worked for two months goes cold, with your area recruiter's one-line reason, and comes back when there's news on him.",
      "Out of work, the recap starts with how your last job ended, your record and the jobs open to you.",
    ],
  },
  {
    v: "0.2.727", date: "2 Dec", title: "The sidebar from one table (sanity check lane N1) and 1 more",
    notes: [
      "Colours that went missing are back: the signs in the stands are readable again, and a few buttons and tabs that vanished in the light theme show up.",
      "The fans' signs in \"The stands\" are readable again (they were white on white).",
      "A pressed \"Stop for it\" on the handoff page shows its words.",
      "In the light theme, the scouting screen's main button, Ground's ticked blanks and the active Capital tab are readable.",
      "Scouting coverage rows with no looks are the same amber as the note says, and a sideline word that could rattle a player is marked again.",
      "The sidebar is short and calm now: your everyday screens sit on top, and every other section stays folded until you need it. Search finds any screen by its name.",
    ],
  },
  {
    v: "0.2.725", date: "29 Nov", title: "Press and boss questions your answers answer",
    notes: [
      "Press conferences and meetings with your boss now offer answers to the question that was actually asked. Pick the line that fits, and the room hears you answer them.",
      "Each reporter's question comes with answers written for that question, from closing the gap on your rival to a family that wants guarantees.",
      "Your boss's midseason check-in asks things your answers can speak to, and doesn't ask why a good start went wrong.",
      "The panel beside the conversation follows the reporter who is asking.",
      "The note under a reporter's question now says \"she\" for a woman.",
    ],
  },
  {
    v: "0.2.724", date: "28 Nov", title: "A coach's recruiting bond wins at his school's level first (program fortunes lane P3)",
    notes: [
      "A great recruiter now wins the recruits at his own level first, so a rising program can build the best class among its rivals before it takes on the national names.",
      "A coach's recruiting skill counts for more against schools at his program's level and below.",
      "Against a much bigger name, a great recruiter's edge fades until the program has won enough to close the gap.",
      "Recruiting skill matters more overall, with an average coach unchanged against schools at his level.",
    ],
  },
  {
    v: "0.2.722", date: "27 Nov", title: "Talks: a player sees his own game, so a coach's word about his play is judged by it",
    notes: [
      "Players now know their own game. Tell a player something about his play and he answers from how he really plays, so a man who is weak at something doesn't act surprised to hear it.",
      "A player's reply to your comment about his play now reflects his real strengths and weak spots.",
      "A player who is weak at something knows it and may have heard it before.",
      "A proud player reads himself a little high, and a player with a low Football IQ reads himself less clearly.",
    ],
  },
  {
    v: "0.2.720", date: "27 Nov", title: "College quarterback runs: his legs against his league, his runs in every college book, the zone read's read key (realism audit item 3)",
    notes: [
      "College quarterbacks now run like real ones: a quick passer gets his zone reads and his power calls in any offense, and the zone read itself works the way it does on Saturdays.",
      "College staffs of every system call their quarterback's runs, more of them the quicker he is against the men in his league.",
      "On the zone read the backside end is left unblocked for the quarterback to read, and he crashes or waits on him like a real end.",
      "A quarterback who keeps it now runs at full speed around the end instead of jogging behind his back.",
      "Dual-threat college quarterbacks now put up real rushing lines.",
    ],
  },
  {
    v: "0.2.719", date: "27 Nov", title: "The second level: the climber a linebacker beat, the shed that reads the block, the misread fit (realism audit item 3)",
    notes: [
      "Linebackers now make their share of the tackles on running plays, and a defender who guesses his gap wrong opens a lane for the back.",
      "A lineman a linebacker slips is out of the play until he gets his feet back, so quick linebackers who beat blocks show up on the stat sheet.",
      "A defensive lineman getting driven off the ball no longer peels off it to make the tackle as if he were winning.",
      "A linebacker who misreads the run fills the wrong gap and stays there, so a back with vision can find the hole he left.",
      "The running game keeps its real yards a carry in the NFL and college.",
    ],
  },
  {
    v: "0.2.717", date: "27 Nov", title: "Names in live talks are links to the person's page",
    notes: [
      "Names in your talks are now links, so you can jump straight to a player's or coach's page without going through the squad page.",
      "A name a player, recruit or coach says in a live talk opens that person's page",
      "Names in your own typed lines link too",
      "People in a room (a home visit, a position room) link from the list",
      "A quiet dotted line shows which names are links",
    ],
  },
  {
    v: "0.2.715", date: "26 Nov", title: "The NFL cap after 2026 follows league revenue",
    notes: [
      "NFL salary caps in the years ahead now grow with the league's money, so club finances stay realistic in long careers.",
      "From 2027 the salary cap is set from league revenue each year, one cap for every club.",
      "The cap no longer runs away from what clubs earn, so player pay stays about the real share of revenue.",
      "Contracts, rookie deals, tags and the minimum all move with the new cap.",
    ],
  },
  {
    v: "0.2.714", date: "26 Nov", title: "Yards before contact as the charting keeps it, and the linebackers' first tackles traced (realism audit item 3, the front's pursuit)",
    notes: [
      "Yards before and after contact now count the way real charting does, so a back's split reads like a real back's.",
      "A defender who dives at a runner's legs from the side or behind and misses has still made contact.",
      "Pro backs' yards before contact come down from 2.55 to 2.32 a carry and their yards after contact go up from 1.88 to 2.11, right where real backs are.",
      "The elusive rating, the film page and the game day page use the same count.",
      "Every game plays exactly as before.",
    ],
  },
  {
    v: "0.2.712", date: "26 Nov", title: "The helper in the pile: the blocked man a runner falls into is in on the tackle in the NFL's book (realism audit item 3, the front seven's share)",
    notes: [
      "Pro box scores now credit the lineman or linebacker a runner falls into in his block, the way NFL scorers do, so the front seven's tackle totals look like real ones.",
      "A shared tackle in the pros can now be a tackle with an assist: the man who made it keeps his solo tackle and the man beside him gets the assist.",
      "Linemen and linebackers in on short runs get the credit real scorers give them.",
      "A shared tackle for loss goes whole to the man who made it.",
      "Film and scouting reports still praise only the man who made the tackle.",
    ],
  },
  {
    v: "0.2.711", date: "26 Nov", title: "Who is on the field and who gets the tackle: the real table of backs, the third safety, the sideline credit (realism audit item 3)",
    notes: [
      "Defenses now put the right men on the field. They answer your receivers with nickel and dime packages as often as real staffs do, and a third safety can be the extra back when he fits the job better than a corner.",
      "Defenses match one, two, three and four receivers with four, five or six backs as real NFL defenses do on each down.",
      "Every defensive coordinator has his own nickel and dime habits, so some staffs live in dime on third and long and others almost never play it.",
      "A team's third safety now plays as the big nickel or the dime back when he is the better man for the job.",
      "A defender who forces a runner out of bounds gets the tackle in the box score.",
      "Kickers rarely make the tackle on a kickoff now, and punt teams line up like real ones.",
    ],
  },
  {
    v: "0.2.710", date: "26 Nov", title: "Program fortunes measuring pass: size the recruiting bond's curve on four seeds",
    notes: [
      "A great recruiter now changes a program. Your head coach's and position coaches' recruiting ratings decide far more of the close battles for a recruit.",
      "Each point of recruiting skill builds a recruit's bond with a coach faster than before.",
      "A typical head coach recruits as he did; strong recruiters pull clear and weak ones fall behind.",
      "Programs rise and fall more with who coaches them, so eras come and go over ten years.",
      "Transfers weigh a strong recruiter's calls more too.",
    ],
  },
  {
    v: "0.2.709", date: "25 Nov", title: "The four-man rush: the tackle's vertical set and the spare man's eyes (realism audit item 3)",
    notes: [
      "Edge rushers play like edge rushers now: tackles kick back to meet them behind the line, so an end who wins is on the quarterback. Watch the best ends' pressures and sacks climb, while the spare lineman helps where the trouble is.",
      "Tackles take a vertical set against a man rushing round the edge, and meet him two yards behind the line.",
      "An end who beats his man now does it close to the quarterback, so it shows up as pressure.",
      "The spare lineman in a four-man rush helps the block that is losing, not just the one nearest him.",
      "Inside tackles no longer get a free single block on every snap, so edges out-sack them as in the real game.",
    ],
  },
  {
    v: "0.2.708", date: "25 Nov", title: "Give the class's best QB the one franchise chance on draft day (audit item 4) and 1 more",
    notes: [
      "Play callers now judge their players against the players in their own league, so college offenses stop running wide and throwing deep on every down.",
      "A coordinator compares his backs, receivers and passers with the rest of his own league, not with a fixed yardstick, before he leans his calls toward them.",
      "College offenses run outside about a sixth less often, and run games and deep throws land closer to real numbers.",
      "Defenses weigh their linebackers, corners and safeties against their own league when they pick blitzes and coverages.",
      "Saved games and replays keep the same reads.",
      "The top quarterback in a draft class now goes where real ones do, usually first overall when the team picking needs one.",
    ],
  },
  {
    v: "0.2.706", date: "25 Nov", title: "NFL head coaches: a public hot seat before any in-season firing and 1 more",
    notes: [
      "Blitzes now get home like real ones, and pass protection blocks the way real lines are taught.",
      "Linebackers, corners and safeties who blitz creep up before the snap and get to the passer as often as real blitzers do.",
      "Offensive lines pick up the rush man for man across the formation, so an edge rusher no longer runs free because a guard was sent out to him.",
      "Quarterbacks throw hot right away when a blitzer they know is free is coming, and backs check for the blitz at the snap.",
      "A pass rusher's pressures now count every hurry, hit and sack, and his rushes count once a play.",
      "Your NFL owner no longer fires you out of the blue. If your seat gets hot he tells you first, and you get at least a week to turn it around.",
    ],
  },
  {
    v: "0.2.704", date: "25 Nov", title: "NIL deals in later years: the paid set by standing, a deal's school part by standing, keep-him offers only to men a school pays",
    notes: [
      "College pay stays realistic after the first year. Schools now pay players by where they stand on the team, not by who happened to hold a deal first.",
      "A returning redshirt or young backup who has earned a place is paid by his school, even with no deal.",
      "The lowest-paid players on a major roster get a real stipend again, not a token one.",
      "Schools stop making keep-him offers to walk-ons and deep backups they would not pay anyway.",
      "The very top quarterback checks come down into the real range.",
    ],
  },
  {
    v: "0.2.703", date: "25 Nov", title: "High school careers run again and 3 more",
    notes: [
      "Group of 5 schools now differ by conference: American and Mountain West departments earn clearly more than MAC ones, and the money you read on the people screens matches the real books.",
      "A school's athletic budget on the people screens is read from its books, not guessed from its name.",
      "American and Mountain West programs bring in more sponsor and ticket money than MAC and Conference USA ones.",
      "The revenue share a Group of 5 school pays players follows what it earns, so richer conferences pay more.",
      "Group of 5 head coaches' pay follows the new money.",
      "Defensive stars now put up seasons you can believe. The best pass rushers finish with 14 to 20 sacks instead of 30 or 40, and a great one is still worth every snap.",
    ],
  },
  {
    v: "0.2.697", date: "25 Nov", title: "NIL pay by player value",
    notes: [
      "College players are now paid by what each one is worth to his team, not a flat rate for his role. Your stars earn far more than your depth, and a deep backup's going rate is a small one.",
      "A school's revenue share reads each player's own play against his level's starters, his class year and, for a newcomer, his stars.",
      "Deep backups and low-rated signees get a small share, as at real programs, and the money that frees up goes to the players who carry the team.",
      "Your starting quarterback's going rate sits well above every other player's. His backup's does not.",
      "A two-star or three-star recruit no longer expects a starter's money from a power school because the depth chart is thin at his spot.",
    ],
  },
  {
    v: "0.2.696", date: "25 Nov", title: "One store for your coach's ratings (coach ratings lane RE-bug) and 1 more",
    notes: [
      "College coaching pay now follows each school's money, so a Group of 5 head coach earns about what his real counterpart does.",
      "A MAC, Sun Belt or Conference USA head coach now makes around a million a year, not three or four.",
      "Power 4 head coaches stay in the five to ten million range.",
      "A small school can still give a hot coach a raise, but only so far before a bigger school's money wins.",
      "Your coach's ratings now count everywhere the moment they change. Your read of people and your recruiting pitch follow the ratings on your profile.",
      "Your one-on-ones, recruiting talks and hand-offs read your ratings as they are today, not as they were the day you started.",
    ],
  },
  {
    v: "0.2.694", date: "25 Nov", title: "Fix NFL GM tenure (realism audit item 12) and 1 more",
    notes: [
      "College run games now play much closer to real football. Defenders hold up against run blocks the way their size and strength say they should, so backs no longer run wild.",
      "A defender's legs, strength, balance and first step now count when he fights off a run block, the same as they do for the man blocking him.",
      "FBS teams gain about a third of a yard less per carry, and 2,000-yard seasons become rare again.",
      "NFL rushing now sits at the real average.",
      "Strong, athletic defensive linemen are worth more against the run, and pure technicians a little less.",
      "Record books in a world you already play keep their old numbers; games from here on use the new run game.",
    ],
  },
  {
    v: "0.2.691", date: "25 Nov", title: "Let recent results and coaches drive what a recruit reads (program fortunes lane P1) and 1 more",
    notes: [
      "Coaching changes now reshape programs. New head coaches clean house unless your staff is good, and the hottest names are the coaches who win above their talent.",
      "A new head coach keeps an assistant only if he judges him better than the man he could bring in.",
      "Coaches who beat what their rosters should win top the hot lists for big jobs, even at small schools.",
      "A title won with an underdog roster lifts a coach's standing far more than one won with the best roster.",
      "Coordinator searches now weigh play calling, judged through the head coach's eye.",
      "Programs now rise and fall with their coaches and results. A great recruiter wins close battles, a proven coach lifts his new school's classes, and old names fade when they stop winning.",
    ],
  },
  {
    v: "0.2.687", date: "24 Nov", title: "Let a live talk raise or let go a graduate assistant, analyst or QC coach and 1 more",
    notes: [
      "When you take over a program or club, the old staff's graduate assistants, analysts and quality-control coaches now come up in the holdover meeting, so you can keep them or clear them out on day one.",
      "The holdover meeting lists every junior coach left from the last staff",
      "\"Clean house\" lets them all go; \"Keep the recruiters\" keeps those whose room's coach stays",
      "NFL clubs get their own meeting for quality-control coaches",
      "You can now sit down with a graduate assistant, analyst or quality-control coach and give him a raise or let him go in the talk itself.",
      "Your juniors are people you can talk to like the rest of your staff.",
    ],
  },
  {
    v: "0.2.685", date: "23 Nov", title: "Make a recruit sound like his standing, and read an honest call fairly",
    notes: [
      "Recruits now sound like where they really stand: a kid with no offers is thrilled when a big program calls, and an honest read of his game with a plan to fix it counts as the pitch it is.",
      "A recruit's opening on a call or visit now fits his leverage: a kid with no offers, or none near your program's level, is eager and respectful instead of playing hard to get.",
      "A recruit speaking for himself no longer says lines meant for his parents.",
      "Telling a recruit what he needs to fix, with how you'll fix it together, now counts as a development pitch, and an eager kid takes the honest part in stride.",
      "A follow-up question no longer reads \"it didn't move him\".",
      "His replies know whether you've offered and that he has no other offers, and don't mix his high school depth chart up with yours.",
    ],
  },
  {
    v: "0.2.684", date: "23 Nov", title: "Fix a recruit call's contradictions at their causes",
    notes: [
      "Recruit calls now hold together: a senior knows he's a senior, his opening and his replies are one voice, and what he tells you shows up in your read of him.",
      "High school seniors no longer call themselves juniors in the fall.",
      "A recruit's opening lines and his replies come from the same person, so he remembers what he just said.",
      "When a recruit tells you what matters to him, \"What pulls him\" follows what he said.",
      "A pitch he's already heard from you now says so under your line instead of a bare \"it didn't move him\".",
    ],
  },
  {
    v: "0.2.683", date: "22 Nov", title: "Close the \"Still your call\" staff banners when the coach is settled",
    notes: [
      "The red \"Still your call\" banners on your staff screen now clear once you've let the coach go or decided on him.",
      "A holdover, firing, interview or proposal you leave open no longer lingers after you settle it.",
      "The banner names the coach as a link.",
    ],
  },
  {
    v: "0.2.682", date: "22 Nov", title: "Raise, let go and hire graduate assistants, analysts and QC coaches and 1 more",
    notes: [
      "Your recruiting board now counts the places that will really be open. Seniors finishing their eligibility, players about to declare for the draft and expected transfers free their spots, and so do the men you tell aren't in your plans.",
      "A new save on January 1 shows the class room your staff would really plan for.",
      "Telling a player he isn't in the plans frees his place on the board right away.",
      "Fifth-year seniors read as leaving through December and January.",
      "Your graduate assistants, analysts and quality-control coaches are now fully yours: give them a raise, let them go, and hire the next one yourself.",
      "Your staff page lists every graduate assistant, analyst and quality-control coach with his room, years and pay.",
    ],
  },
  {
    v: "0.2.679", date: "22 Nov", title: "Quarterbacks under pressure",
    notes: [
      "Blind-side rushers now get home, and quarterbacks read the blitzer their protection leaves free and get the ball out before he arrives. When a passer breaks out of the pocket, his receivers break off into the scramble drill with him.",
      "A rusher who beats his block behind the quarterback's back now brings him down more often, so sacks come closer to real.",
      "Quarterbacks with a sharp football mind know the free blitzer is coming from the snap; a disguise that fools them leaves them guessing.",
      "When a passer runs out of reads with nobody open, he makes one call: break out of the pocket or stay for the check-down.",
      "Out of the pocket his receivers work toward his side and defenders in zones pick up the nearest man.",
      "On the snaps you hand to your staff in a live game, it sends in your short-yardage back on third and short, as other staffs do.",
    ],
  },
  {
    v: "0.2.678", date: "22 Nov", title: "Staff urgency: coaches who know when to move on from a player",
    notes: [
      "Your coaches now know when it's time to move on from a player, and they tell you before the portal opens.",
      "A coach's advice judges a player against the level, not just your room. He looks at where the player will be when his time runs out.",
      "Coaches know the calendar: on New Year's Eve there is no waiting for winter workouts when the window opens on the 2nd.",
      "Each coach gives one of three calls with his reason: move on now, bring a man in over him, or keep and develop. A loyal coach bends the line and says so.",
      "Your staff brings its list to your first meetings and to a roster meeting before every window.",
      "Other programs move on from players the same way, and the portal stays its real size.",
    ],
  },
  {
    v: "0.2.677", date: "22 Nov", title: "EG6: the red zone",
    notes: [
      "Drives near the goal line now play like real football. Defenses tighten up in the red zone, touchdowns there are harder to come by and field goals matter more.",
      "Man defenders play underneath and inside near the goal line, where there's no deep ball left to guard.",
      "Defenses call more man coverage and Cover 0 near their own goal, and Cover 0 sends four to six rushers instead of seven.",
      "Quarterbacks throw into tighter windows near the goal, so more balls are broken up or picked.",
      "Offenses run more on first down inside the 20, and two-point tries are mostly passes, as in real games.",
    ],
  },
  {
    v: "0.2.676", date: "22 Nov", title: "Scheme fit lane SF11: fit scores from what wins in the engine, job by job",
    notes: [
      "Coaching staffs now judge which offense, front and coverage suit their players, and which recruits suit their systems, by what each skill really wins on the field. Safeties, linebackers and corners are judged for their own jobs.",
      "What each skill is worth in each system now comes from how games actually play out, system by system.",
      "Free and strong safeties, the three linebackers, and outside and slot corners are each judged for their own job.",
      "In spring a staff reads its best starters at the jobs they'd play before it picks its systems.",
      "A recruit's or prospect's scheme fit reads the same way, so the fit you see is the one staffs weigh.",
    ],
  },
  {
    v: "0.2.675", date: "21 Nov", title: "Scheme fit lane SF9b: the open-field tackle for runs, the catch and returns",
    notes: [
      "Long runs now break like real ones: a back who gets to the second level can go the distance, and a fast back's speed finally shows on the big runs.",
      "Runs of 20 yards or more come as often as in real football, with fewer runaway 60-yard sprints.",
      "A fast back beats the pursuit angle; a slow one gets caught from the side.",
      "Safeties play the run by their coverage job: the deep middle man stays home as the last line, and the alley player comes up to fill.",
      "Ball carriers run at their true speed, so linebackers no longer run backs down from behind.",
      "Yards after the catch stay right where real receivers get them.",
    ],
  },
  {
    v: "0.2.674", date: "21 Nov", title: "SF10: the roster shapes the call",
    notes: [
      "AI play callers now build their calls around their own players, so a defense with lockdown corners plays more man and a team with a big arm takes more shots.",
      "Every run, throw, personnel group, coverage and blitz leans toward what the caller's own men do best, and a sharper coordinator leans harder.",
      "Teams with man corners call more man and single-high coverage, so those corners earn their keep.",
      "A passer with a big arm or a strong deep ball gets more deep concepts called for him.",
      "AI staffs bring in a bigger back on short yardage when their starter is a light one.",
    ],
  },
  {
    v: "0.2.673", date: "21 Nov", title: "Third and short",
    notes: [
      "Third and short is a real fight now: linebackers attack the line to stop the back short of the sticks, so a run on third and 1 converts about as often as it does in the NFL.",
      "On third and fourth down with a yard or two to go, linebackers fill short of the line to gain instead of meeting the back past it.",
      "Backs convert those runs about two times in three, like real NFL backs, down from three in four.",
      "Going for it on fourth and short is a little harder, close to the real rate.",
      "Every other down plays as before.",
    ],
  },
  {
    v: "0.2.672", date: "21 Nov", title: "SF8: Blitzing decides the blitz, a quick 3-technique's wins become pressure",
    notes: [
      "Pass rushers now win the way real ones do: a quick defensive tackle who beats his man gets to the quarterback, and a linebacker with a nose for the blitz times the snap and gets home. Try a pass-rushing tackle or a blitzing linebacker and watch the sacks come.",
      "A tackle or edge who wins with quickness now gets round his blocker and into the backfield instead of coming off in front of him.",
      "Blitzing now decides how fast a blitzing linebacker gets home: good blitzers time the snap and beat their blocker more often.",
      "Blockers being worked over give up ground whatever move the rusher uses, so the pocket closes on every kind of rusher.",
      "More sacks and pressure at every level, closer to real football.",
    ],
  },
  {
    v: "0.2.671", date: "21 Nov", title: "SF7: coverage jobs (scheme-fit items 18, 19 and 20)",
    notes: [
      "Lockdown corners now play like lockdown corners, and a blown coverage really leaves a receiver open. A strong safety who can cover no longer gets worse against the run.",
      "The best man-to-man corners read their receiver's break before it comes, so they keep getting better at the very top.",
      "A defender who blows his coverage now leaves his man or his zone open, so missed assignments cost the defense.",
      "A strong safety lines up and fits the run where his coordinator's call puts him; his skills decide how well he plays it.",
      "Scoring, penalties and the league's other totals stay where they were.",
    ],
  },
  {
    v: "0.2.670", date: "21 Nov", title: "Capital lane CS6: the Your seat screen",
    notes: [
      "High school and NFL coaches get their own Capital page: bond night with the town's poll and your work in town, and the owner's report card with your leverage.",
      "Watch a stadium bond's poll move with your season, the crowds and the tax bill, and do a Rotary talk or a phone bank night to help it along.",
      "Ask the school board for a stadium bond once a year.",
      "See your booster club's builds and what it has set aside for the next room.",
      "As an NFL coach, read the players' report card room by room and how likely the owner is to say yes to each room.",
    ],
  },
  {
    v: "0.2.669", date: "20 Nov", title: "Ballhawk safeties and 1 more",
    notes: [
      "Interceptions and pass breakups now come from the right places. Defensive linemen stop picking off passes through the line, deep safeties can play a long ball, and defenders get credit for the passes they knock away.",
      "Linemen still rushing the passer no longer pick off or tip throws in flight; they still bat balls down at the line.",
      "A defender who saw the throw can find the ball over his shoulder on a long pass and catch it.",
      "A second defender at the ball, like a safety coming over the top, gets his own play on it.",
      "Defenders get a hand on more balls, and the breakups on contested and off-target throws are credited to them.",
      "On a fake field goal, your guards and tackles line up where your depth chart puts them.",
    ],
  },
  {
    v: "0.2.667", date: "20 Nov", title: "Let talks get personal: his life away from football, and first meetings that start with a hello",
    notes: [
      "Players now talk about their lives when you ask: their family, where they're from, what they do on a day off. A first meeting starts with a real hello instead of jumping straight to business.",
      "Ask about his family and he tells you about his people by name, and stays on it.",
      "How much he shares depends on his personality and how well he knows you. Push about his troubles too soon and he closes up.",
      "He remembers what he told you and what you told him about yourself. Ask the same thing again and he notices.",
      "Telling him about your own life counts, more when you share something real.",
      "Meeting a player for the first time, he says hello his own way, and your hello never reads as dodging him.",
    ],
  },
  {
    v: "0.2.666", date: "20 Nov", title: "Engine gaps lane EG1: injuries on every collision, strains and the sideline",
    notes: [
      "Injuries now happen the way they do on a real field: linemen get hurt in the trenches, receivers pull hamstrings on deep routes, and a player who gets dinged can come back a few snaps later.",
      "Every collision can hurt both players: tackles, sacks, blocks, piles and big hits at the catch.",
      "Strains, pulled hamstrings and torn Achilles tendons happen with nobody touching him, more often on tired legs and on turf.",
      "A hurt player goes to the sideline and comes back after a few snaps or a series, or he is done for the day.",
      "Concussions follow the rules of their era, and a player checked for one can return once he is cleared.",
      "An injury a player finished the game on still keeps him out afterwards.",
    ],
  },
  {
    v: "0.2.664", date: "20 Nov", title: "Receivers who play like themselves",
    notes: [
      "Your receivers' hands, routes and contested-ball skills now decide their games, and a smart quarterback finds the open man instead of just playing it safe.",
      "Quarterbacks with good decision-making read the field as it is and throw to the right man, so they score more without giving up depth.",
      "Sure-handed receivers drop fewer balls, sharp route runners get open against zone as well as man, and receivers who win contested balls come down with more of them.",
      "Quarterbacks look first to the men who can really catch, not to whoever has the best overall at the spot, so a back's speed or a tight end's blocking no longer pulls throws his way.",
      "In two- and three-tight-end sets your best receiving tight end lines up where the play looks first.",
      "On a last-play lateral, a quarterback who gets the ball back keeps the play alive instead of sliding.",
    ],
  },
  {
    v: "0.2.663", date: "20 Nov", title: "Memory diet lane M2: alumni players packed, leavers and retired coaches kept compact, idle tally rows packed",
    notes: [
      "The game holds less in memory, about a seventh less in season on a small test world, so long careers stay lighter.",
      "Old players, retired coaches and men who left football take less room.",
      "Finished teams' and players' season numbers are packed once their season ends.",
      "Nothing about results, pages or saves changes.",
    ],
  },
  {
    v: "0.2.662", date: "20 Nov", title: "EG4: the end of halves and game management (engine gaps items 15-22, minor bug 407)",
    notes: [
      "Games now end the way real ones do: Hail Marys and lateral chains on the last play, smarter clocks before halftime, and teams that know how to protect a late lead.",
      "On a half's last snap, teams kick, kneel, heave a Hail Mary into a crowd or try a chain of laterals, by the score, the spot and the passer's arm.",
      "Defenses spend their timeouts before halftime to get the ball back, and offenses only hurry when they can reach their kicker.",
      "A team ahead late keeps the ball in bounds, and a runner goes down short of the goal line when a first down wins the game.",
      "Two-point tries come at the real rate, AI staffs fake a punt or a field goal now and then, and a foul as time runs out gives an untimed down where the rules say so.",
      "Your own timeout in a live game now gives back the seconds since the whistle.",
    ],
  },
  {
    v: "0.2.661", date: "20 Nov", title: "Continue stops when a call rings, so you can answer it and 2 more",
    notes: [
      "The kicking game now plays like real football: long field goals are as hard as they really are, kicks get blocked and run back, and returners break long ones more often.",
      "Long field goals are made at the real rate, and coaches try fewer of them, especially into a strong wind or on a freezing day.",
      "Field goals, extra points and punts can be blocked by a real rush, and the loose ball is live: it can be scooped up and returned for a touchdown.",
      "Kick and punt returns break into the open more often.",
      "Flags on returns now count, with the yards, ejections and fines that come with them.",
      "Talks now get things done. Say you're putting a player on a project or a focus and it happens after one confirm. Every talk shows what the other person seems to be after, and coaches and agents now haggle with you round by round.",
    ],
  },
  {
    v: "0.2.658", date: "20 Nov", title: "Engine gaps lane EG5: each level's rule book and the flags",
    notes: [
      "Flags now follow each level's own rule book, so college and high school games mark penalties the way their officials do, and NFL flags come at their real rate and size.",
      "College defensive holding costs 10 yards, and high school pass interference and holding carry no automatic first down (Texas plays college rules).",
      "Fouls near the goal line are marked half the distance, and a hold in your own end zone is a safety.",
      "New calls: illegal contact, illegal hands, neutral zone infractions, twelve men on the field, kickoffs out of bounds or short, and free plays after a defender jumps.",
      "Linemen no longer drift downfield on pass plays, so ineligible man downfield and blocks in the back are rare, as in real games.",
      "Pass interference changes the catch, false starts climb on third and fourth down with the snap count, and offenses take a delay to back up a punt or try a hard count on fourth and short.",
    ],
  },
  {
    v: "0.2.657", date: "20 Nov", title: "Ground lane S6: the rival screen",
    notes: [
      "You can now see the rival staff's men on your ground, the race they run for your commits in dated signs, the claims they make about you and what you can do about it.",
      "A new Rivals page lists the men working your areas, your commits in play and the claims out there.",
      "A rival's page shows his style, his ground on the map, and his history with you.",
      "The race for a kid reads as numbered, dated signs, each with where you heard it.",
      "Answer a wavering commit with a call to the family, or a claim about his program (a risk if it isn't true).",
    ],
  },
  {
    v: "0.2.656", date: "19 Nov", title: "Talk replies that match the game (lane A, items 1-12)",
    notes: [
      "The people you talk to now answer what you actually said: they react to how your words landed, take your promises the way their trust in you says, name their price and hold you to your word.",
      "Promises get a real reaction, and saying the opposite later breaks the promise and he calls you on it.",
      "Coaches you interview name their number when you ask for a ballpark, and saying yes to their counter makes it your offer.",
      "A high school coach you interview names his best players and wants them recruited as part of the hire.",
      "Everyone has their own way of talking, remembers the whole conversation, and \"Heard as\" is shorter.",
      "Ending a talk always closes it; an open decision moves to its screen with a note in your inbox.",
    ],
  },
  {
    v: "0.2.655", date: "19 Nov", title: "EG2: ball security (live fumbles by each level's rules, fumbled snaps, strip sacks, backs' fumbles at the real rate) and 3 more",
    notes: [
      "Talking to your team now feels like talking to a room full of people, not one captain. Each player takes what you say his own way, and the right man speaks up.",
      "A line to the defense, the seniors or the backups lands on them, and the room shows who's with you and who's trading looks.",
      "Captains and leaders pull their friends with them, and calling a man out in front of everyone stings him and his friends harder.",
      "A promise to the team is a promise to every man in it.",
      "Ask a full room if anyone has a problem and it goes quiet, but the man who held back may ask to see you the next day.",
      "Meet each position room once a week with its coach.",
    ],
  },
  {
    v: "0.2.650", date: "19 Nov", title: "Fix minor engine bugs 409-412: the play action leftovers and 7 more",
    notes: [
      "Promising a player he'll be a captain now means something. Keep your word when the team votes, or pay for it.",
      "\"You'll be a captain\" in a talk is now a real promise that shows on your promise list.",
      "It's judged when your team names its captains at camp.",
      "If the vote leaves him out, you name him anyway, and the locker room notices who he jumped.",
      "Your player believes it more when he's already one of the room's leaders.",
      "The game now needs about a gigabyte less memory in season, so clicks wait less on a Mac with 8 GB.",
    ],
  },
  {
    v: "0.2.638", date: "19 Nov", title: "A rotating defensive line and real weather",
    notes: [
      "Defensive tackles now rotate like a real NFL line, and rain and strong wind hurt the passing game as much as they really do.",
      "Staffs rotate their tackles in waves. A star still plays most snaps, while a room of equals shares them.",
      "Rain makes long throws much harder to complete than short ones.",
      "A light breeze barely matters, but a 15-20 mph wind cuts passing the way it does in real games.",
    ],
  },
  {
    v: "0.2.636", date: "18 Nov", title: "Coaches answer with real specifics in live talks",
    notes: [
      "The coaches you talk to now give real answers about their scheme and their recruiting. Ask a coordinator what he'll run, or a recruiter who he's working, and you get specifics.",
      "Coordinators and candidates name their offense or defense, say how well your roster fits it, and say what it would take to switch.",
      "Assistants name the recruits they're working and the players who signed through them.",
      "In the holdover staff meeting, each coach answers for himself, and the right man speaks up.",
      "Coaches no longer act offended by a fair question.",
      "Holdover coaches only boast about what's actually true.",
    ],
  },
  {
    v: "0.2.635", date: "18 Nov", title: "Ground lane G9: the race and the AI on Ground and 2 more",
    notes: [
      "Play action finally works: the run fake freezes linebackers and pass rushers, the line blocks for it, and coaches use it about as often as real NFL teams do.",
      "Any pass play can now come off a run fake, so you'll see play-action crossers, floods and even screens, not just three special plays.",
      "Defenders who read the backfield bite for a moment, longer for an undisciplined one and against a quarterback who hides the ball well.",
      "Play-action passes are no longer sacked one time in five: the back and the line protect the fake, and bootlegs get a pulling guard while the quarterback rolls away from the rush.",
      "Play callers fake most on early downs, in run-first systems like wide zone, and against defenses that keep biting.",
      "Arguments now work at the table: true numbers talk a player down to his real market, recruits hear the truth about your depth chart, and a veteran will take less if you promise to bring in help.",
    ],
  },
  {
    v: "0.2.632", date: "18 Nov", title: "Talks: \"Heard as\" says how a line really went (the landing read) and 5 more",
    notes: [
      "Development projects now belong to the staff that set them, so a player who arrives on your team brings no one else's project and your rooms keep their real number of slots.",
      "A player who transfers, signs or is drafted starts fresh with his new staff.",
      "His last staff's project shows as a note on his Development tab and takes no slot.",
      "Every staff in the world follows the same rule, so rooms never run past their slots.",
      "The people you talk to now know what time of year it is. In January a player talks about winter workouts, spring practice and the portal window, not the next game.",
      "Every conversation knows where your team is in its year and what's coming next.",
    ],
  },
  {
    v: "0.2.625", date: "18 Nov", title: "Coaches walk you through the season from the world's records",
    notes: [
      "Your coaches now really break down a season when you ask them, with the numbers, the games that slipped away and the players who struggled.",
      "Ask a coordinator how the year went and he walks you through it: points and yards against the conference, third downs, red zone, big plays, takeaways.",
      "He names the games that got away and the starters who struggled or stood out at their spot.",
      "A coach hired after last season tells you it wasn't his season, then gives what he saw on the tape.",
      "Push for more and he gives you the rest; sharper coaches see more.",
      "Ask a coach about one of his players and he knows how the player's numbers rank against the conference's starters.",
    ],
  },
  {
    v: "0.2.624", date: "18 Nov", title: "Make the search bar fast and 4 more",
    notes: [
      "A player's card now says which season its stats are from, and shows the season being played so far, so you are not looking at last year's numbers by mistake.",
      "The hover card and compare name the season (\"2024 season\") instead of \"Last season\".",
      "Until a college season's title game is played, its numbers so far show on their own line.",
      "NFL players show this year's numbers so far until the regular season ends.",
      "A pro's card shows his pro seasons, not his old college year.",
      "You can now start development projects for your own players: a skill project with his position coach, or a body project with the strength staff, with your staff's honest read before you commit.",
    ],
  },
  {
    v: "0.2.619", date: "18 Nov", title: "Scheme-fit lane SF3: a blocked man is out of the play and 2 more",
    notes: [
      "Capital now has a Pecking order page: see where the press ranks your conference's facilities each July, how you have moved, and what your donors whisper about rivals' building plans.",
      "Every program in your conference ranked on facilities, with its move since last July, its newest building and why the press rates it there",
      "The drive you know of for each rival: public with how far along it is, a building going up, or a rumor",
      "Your own rank over the years as a line",
      "A list of what your donors have heard about rivals' quiet campaigns",
      "Players now build a real bond with each coach who works with them, from a stranger up to someone who sees you like a big brother, a father or a grandfather. How you handle the hard moments counts most.",
    ],
  },
  {
    v: "0.2.616", date: "18 Nov", title: "Opening a save closes the open world before reading the file",
    notes: [
      "Loading a save is lighter on memory now: the game lets go of the world you had open before it reads the next one, so big worlds load on an 8 GB Mac.",
      "Loading a save while a career or world is open no longer holds two worlds in memory.",
      "Big worlds' saves and autosaves load again on 8 GB Macs.",
      "If a file can't be opened, you land back on the start page instead of a broken career.",
    ],
  },
  {
    v: "0.2.615", date: "17 Nov", title: "Capital lane CS4: the project screen and 3 more",
    notes: [
      "Your capital campaign now has its own page: see how close the goal is, who gave and what moved them, and make the calls that are yours.",
      "The drive page shows the goal, how much is paid in, pledged and still to raise, and the four stages of the campaign.",
      "Every pledge is listed with the moment that brought it, like a top-10 pick or a conference title.",
      "The lead donors who are waiting for you are named, with what they'd give to.",
      "Your AD says where he stands, and you can set the goal, go public early, work the lead donors yourself or push him to borrow.",
      "Capital's Donors screen shows who could fund your next building, how hot donors are for your program, and lets you book a lunch or dinner with one.",
    ],
  },
  {
    v: "0.2.611", date: "17 Nov", title: "Capital lane CS1: the Campus screen and 3 more",
    notes: [
      "The facilities race now has a voice. Rivals' new buildings can cost you recruits and you're told why, your donors pass on what rivals are quietly raising for, and every July the press ranks your conference's facilities.",
      "When a recruit picks a rival, the reasons can name the rival's new weight room, locker room or other room over yours.",
      "Your donors tell you, over dinner or in the suite before kickoff, when a rival is quietly raising money for a new building, and roughly how far along it is.",
      "Rumors from a donor who was in the room are close to the truth. Word heard through friends is vaguer.",
      "Each July the press publishes a facilities pecking order for every conference, with where you stand and how far you moved.",
      "A school visit is now a scene you play: walk the stops, sit down with the head coach, and watch a new name's blanks fill as you go.",
    ],
  },
  {
    v: "0.2.607", date: "17 Nov", title: "Capital lane C4: your week and scenes",
    notes: [
      "Your donors now live in your week. Dinners, the suite before kickoff and the spring caravan sit beside your other scenes, and you choose the rooms a recruit tours on his official visit.",
      "Your development office puts donors worth your time on your week, each with a reason, and you can book your own dinners.",
      "In season your only donor hour is the suite before a home game.",
      "On an official visit you pick the three rooms he sees, and he notices what you skip.",
      "When a donor whose name is on a building lands in scandal, you decide whether the name comes down.",
      "Groundbreakings, reveal videos and ribbon cuttings keep who was on stage, how the recruits took it and the next day's headline.",
    ],
  },
  {
    v: "0.2.606", date: "17 Nov", title: "Capital lane C3: the money and the drive and 2 more",
    notes: [
      "Burners are as rare as in real football now: a 4.2 forty is a once-a-draft event, not a handful every spring.",
      "Very fast prospects at the combine come up about as often as in the real NFL draft.",
      "A player's top speed comes from his body. Hard work in the weight room still trims a little, but no longer turns a 4.5 man into a 4.4 man.",
      "Freaks still exist: the fastest men still run 4.2s, and big men who fly are as common as real ones.",
      "How you talk now matters. Your players, staff, boss and recruits hear your heat, your language and who you aim it at, and they react the way real people would.",
      "Pick how you talk in your coach profile, then let your real words reshape your reputation over a season.",
    ],
  },
  {
    v: "0.2.603", date: "17 Nov", title: "Capital lane C2: the rooms and the campus",
    notes: [
      "Your campus is now made of real rooms, from the locker room to the NFL wall, and each one does something. Build, renovate and watch rivals answer.",
      "Thirteen rooms per program, each with a level, starting from every school's real buildings.",
      "Rooms age and are read against the best in your conference, so a rival's new weight room makes yours look older.",
      "Each room has its own effect: the weight room grows bodies, the recovery center gets hurt players back sooner, the content studio helps your players' deals, the locker room makes visits count.",
      "In the year before a new building opens, your team works in temporary space.",
      "Recruits now care about campus life, some of them a lot.",
    ],
  },
  {
    v: "0.2.602", date: "17 Nov", title: "Talks that know where they stand and what is between you and 1 more",
    notes: [
      "The game no longer freezes for minutes when you press Continue while it autosaves.",
      "Pressing Continue during an autosave now waits a few seconds for the save to finish, then plays.",
      "The button says \"Finishing the autosave…\" while it waits.",
      "Macs with 8 GB of memory no longer run out of memory during an autosave.",
      "The people you talk to now know where they stand and what's between you: a senior talks about the draft, a player you met last week knows you're new, and one you've coached for years remembers your promises.",
      "Players know their eligibility, the draft and their place, and a man in his last season never talks about transferring.",
    ],
  },
  {
    v: "0.2.599", date: "17 Nov", title: "Ground lane S7: your men and your desk (the staff carousel and assistant desk screens)",
    notes: [
      "Your staff now has a home on the Ground menu: see who another school is after, counter before he walks, and see every man's ground, mood and record in one place. Assistants get their own desk.",
      "A warning when another school wants one of your men, with his face, what pulls him each way and your read of him",
      "Three counters (a raise, a title, a promise), each showing how far it reaches and what it costs",
      "Who could take his area, and what your standing loses with him",
      "Every man's areas, mood and record, and the areas nobody works",
      "An assistant's desk: your list, his answers, his memory of you and your goals",
    ],
  },
  {
    v: "0.2.598", date: "17 Nov", title: "Fix the \"Ask in your words\" 400: nullable enums as anyOf, and a check on every schema and 3 more",
    notes: [
      "Ground has a Leads screen: open a kid someone told you about and see who told you, which of the five blanks are filled and by whom, who else is on him, and what to do next.",
      "Your leads sit in a strip; pick one to open his card.",
      "The five blanks show who filled each and when, with a button on the open ones.",
      "A timeline shows who heard about him and who offered, against the day the services update.",
      "Offer him, fill the open blank first, or let him go; each says what it risks.",
      "Once he's your find, the card follows how he blooms.",
    ],
  },
  {
    v: "0.2.593", date: "17 Nov", title: "Ground lane G5: the week's scenes played",
    notes: [
      "Your recruiting week now plays out as real scenes: walk into a high school coach's office, run your own clinic, sit with families on junior day and take the call the morning a kid decides.",
      "A school visit goes stop by stop: the sign-in sheet shows who was in before you, the coach's office gives you his list, and your eye can catch a kid in the weight room nobody listed.",
      "Your clinic, open practices and the state coaches' convention warm many coaches at once, fastest with the ones who run your scheme, and the hallway is where the names come out.",
      "Junior days, visit weekends and the spring game let you sit with families, hear from player hosts and offer on the spot; from 2027 the spring game is yours to hold or skip.",
      "Every scene ends on one line of what you walked away with, and any scene you hand to your coordinator still comes back with his line.",
    ],
  },
  {
    v: "0.2.592", date: "17 Nov", title: "Progression step 4c: no 99 wall, a thin top past 99, the bench by body weight",
    notes: [
      "The best players can now go past 99 under the hood, so true freaks stand out from merely great players. Big men's bench numbers now follow their weight, as they do at the real combine.",
      "Ratings no longer stop at 99. Past the mid-90s each extra point gets harder, so a 100+ arm is about as rare as a 4.25 forty.",
      "Elite prospects are as uneven as anyone else. A top talent can have one standout tool and a weaker spot.",
      "Bench press reps follow body weight, and the strongest men in the weight room can reach the 40-rep club.",
      "Vertical jumps top out near the real record instead of running far past it.",
    ],
  },
  {
    v: "0.2.591", date: "17 Nov", title: "Let updates skip a pending older version and 1 more",
    notes: [
      "Your athletic director now writes down what you commit to. Promise to keep the state's best player home or to win eight games, and it goes on his goals sheet, or he tells you why not.",
      "Commitments to your boss become goals he judges you on, or he says they're already on his list, below his bar or not something he can measure.",
      "Promises to a parent, a coach on your staff or your boss now count, not only promises to players.",
      "\"Heard as\" now says how a line went with each person, on their own scale, and when you didn't answer their question.",
      "People stop asking the same question over and over once you've answered.",
      "Asked why he should keep his job, a coordinator makes his case.",
    ],
  },
  {
    v: "0.2.588", date: "16 Nov", title: "College followers retuned so the biggest stars reach 500,000 and 2 more",
    notes: [
      "At the end of your first spring, Ground writes you a report: your goals as verdicts, the kids you found, where your ground grew and who outworked whom.",
      "Your goals read as Met, Mostly, Partly or Missed, each with why",
      "Your finds show with their faces and how far they have bloomed",
      "Your ground by area, February to August, with lost ground marked",
      "Who outworked whom in each area, counted in signs",
      "The miss, a setback, your AD's word and the paper's",
    ],
  },
  {
    v: "0.2.585", date: "16 Nov", title: "Ground lane G8: a following and famous names (GR42-GR46) and 1 more",
    notes: [
      "The people you talk to now know what the talk means to them, and they answer what you actually said.",
      "A coordinator you inherit fights for his job: he makes his case from his record, asks where he stands and takes bad news his own way.",
      "Everyone knows who you are in the room, so nobody mixes you up with the coach you replaced.",
      "Small talk stays small: ask about the family and he tells you about his family.",
      "An offer gets a real answer before he brings up his own worries.",
      "The talk page now shows what's at stake before you start.",
    ],
  },
  {
    v: "0.2.582", date: "16 Nov", title: "Ground lane G6: the offseason campaign and 2 more",
    notes: [
      "Combine numbers now look like a real combine: real jump averages by position, the odd explosive leaper, and agility records that are hard to touch.",
      "The vertical and broad jump spread like real ones, and strong legs help.",
      "Quarterbacks and backs no longer broad jump like receivers.",
      "The very fastest 3-cones and shuttles are rare, as they are in real life.",
      "Drill results are no longer capped, so a record-breaking day prints as it happened.",
      "Every coach, trainer and family on your ground now has a page: his face, what he keeps of you in his own words, and what your standing gets you.",
    ],
  },
  {
    v: "0.2.579", date: "16 Nov", title: "Ground lane G4: news in order, leads, finds and your board from your ground and 3 more",
    notes: [
      "The people on your recruiting ground now feel like people: coaches, families, counselors, trainers and 7v7 men each remember you, talk to each other and take what you built with them to their next job.",
      "A recruit's family remembers you for his younger brother, and never forgets a lie.",
      "Word gets around: what you do for one coach's kid reaches his staff and his area.",
      "When a coach moves on, your standing goes with him, and his successor may already know you.",
      "Each person tells you a new level in their own words, and their page shows why you stand where you do.",
      "Players now come in the real range of body shapes for their position, so you'll find short-armed tackles, long-armed corners, light receivers and the occasional huge guard.",
    ],
  },
  {
    v: "0.2.575", date: "16 Nov", title: "Ground lane S2: the meeting at the map",
    notes: [
      "Monday's meeting is a screen: your coordinator's letter, a map of where he wants to send each man, and the week day by day, which you can change by dragging.",
      "A new Ground screen, The meeting, with the road days and your free hours for the week.",
      "Each place that wants a man is a numbered stop on the map, with who goes and where you stand there.",
      "Your coordinator puts one call to you each week; make it or leave it to him.",
      "Drag a man to another day to change his road, or hand the whole week to your coordinator.",
    ],
  },
  {
    v: "0.2.574", date: "16 Nov", title: "Ground lane S1: the map screen and the school page and 4 more",
    notes: [
      "The people around the kids now remember you. Every high school coach and counselor you deal with has a standing with your staff, from Stranger to Home, and it moves with the work you put in.",
      "Your evaluation days, calls, camps and campus visits build standing with each kid's coach, his coordinators and his counselor.",
      "When a coach moves up a level he tells you himself, in his own words, after lunch in his planning period.",
      "Ground you stop working fades, and your staff warns you before a level slips, with who was there instead.",
      "Pulling an offer or breaking a promise costs you with his coach for years. His kids starting, graduating and getting drafted with you pays.",
      "Your own high school and hometown know you from day one.",
    ],
  },
  {
    v: "0.2.569", date: "16 Nov", title: "Playing time grade reads next fall's depth chart and 5 more",
    notes: [
      "You can now sign recruits, transfers and your own players to NIL deals of up to four years. Locking in a star costs a buyout for anyone who wants to poach him.",
      "A Years box sits beside every NIL promise and portal offer, and a Term column is on the NIL desk.",
      "Some players value a guaranteed deal and take less a year for it. Others would rather sign year to year and sell themselves again.",
      "A player who transfers out of a multi-year deal owes half of what's left. The school that takes him pays it to you.",
      "Rival schools now lock up their own blue-chips and top transfers, and renegotiate to keep them.",
      "If a new build is too buggy to play, Settings can now put an older one back, and your saves are copied aside first.",
    ],
  },
  {
    v: "0.2.561", date: "16 Nov", title: "Progression step 3: upper and lower body strength, the bench at the real slope, the weight room by body knack and 2 more",
    notes: [
      "You can now end any meeting just by saying goodbye. Nothing is held against you for leaving, and anything you didn't argue stands as it was.",
      "Say goodbye, goodnight or \"that's all\" and the meeting wraps up, or press Wrap it up.",
      "Your boss's goals stand as he set them when you don't argue them.",
      "When a real call is still yours (keeping a holdover, a punishment, a release), the talk ends and that choice waits for you on the page.",
      "The meeting's old answer buttons stay out of the way while you're talking.",
      "Every NFL club now grades draft prospects for its own scheme, so boards split the way real ones do.",
    ],
  },
  {
    v: "0.2.558", date: "16 Nov", title: "Progression update steps 1-2: the split ceiling, knacks, skill projects, AI bets, no yearly cap and 2 more",
    notes: [
      "When you tell a player he's your guy and mean it, he weighs it like a real commitment. Players who trust you take it to heart, and empty praise stops piling up.",
      "A line where you stake yourself on a player now counts for far more than a pile of compliments.",
      "How much he buys it depends on his trust in you, the promises you've kept or broken with him, and where he sees himself on the team.",
      "A player who doesn't trust you shrugs off the big line and trusts you a little less.",
      "Saying it again right away adds nothing, and saying it again soon adds little.",
      "Generic praise counts a little each time and stops adding up after three or four lines.",
    ],
  },
  {
    v: "0.2.555", date: "16 Nov", title: "A world from a newer game says \"update the game\", not a reader error and 2 more",
    notes: [
      "A high school receiver's film now shows the routes he really ran, so a starting tight end's hands and route running read from his tape even when he caught few balls.",
      "Routes on a high school record come from his snaps on pass plays, not his catches.",
      "Tight ends who mostly block but start get their hands and routes read on film.",
      "Backs and receivers are counted by how often each really runs a route.",
      "A pass-heavy school's receivers show more routes than a run-heavy school's.",
      "Small colleges now sign classes the way real ones do: as many as their roster has room and need for.",
    ],
  },
  {
    v: "0.2.552", date: "15 Nov", title: "Player page: when he can sign and his first day with you and 9 more",
    notes: [
      "College programs now spend on their support staff from what they really earn, and strength coaches, trainers and other support heads move between jobs like real people.",
      "The richest athletic departments spend the most on staff and recruiting, with no ceiling per level.",
      "Support staff heads have an age and a salary, and the best get hired away by programs and clubs that pay more.",
      "A new head coach usually brings his own strength coach with him.",
      "An interim head coach leaves the support staff as it is.",
      "The star on a player's page now fills in once he's on your players, so you can tell at a glance.",
    ],
  },
  {
    v: "0.2.541", date: "15 Nov", title: "NFL pay: records can jump, the elite out-earn the top, real markets by era (realism audit 1, 3, 4)",
    notes: [
      "The NFL's money now works like the real market: the very best at a position can set records far above everyone else, and clubs bid against each other for the top free agents.",
      "An elite player is paid for how far he stands above the rest, so the best back costs much more than a good starter.",
      "Free agents with several suitors see clubs top each other's offers, as far as each club's price and cap room go.",
      "Each position's market follows its era: backs were paid far more in the late 90s, quarterbacks and receivers rose in the 2020s.",
      "After today the markets move with the deals your league signs.",
    ],
  },
  {
    v: "0.2.540", date: "15 Nov", title: "Live talks v3: the older meetings play on the conversation, not on chips and 44 more",
    notes: [
      "AI schools now offer and take commitments week by week through spring, summer and fall, not on five fixed dates. Each recruit commits on his own day, or sooner when one school clearly leads.",
      "You can now type straight to the man across the money desks: an agent on a contract, another club's GM on a trade, or a recruit about NIL money. He answers in his own words on a real call.",
      "Typing on a contract page calls his agent, and your words go into that call.",
      "Typing on the trade desk calls their GM about the man you're after.",
      "Typing on a recruit's NIL promise calls him, and the usual contact rules apply.",
      "The old \"bring it up\" fact buttons are gone, so nothing tells you what to say.",
      "Depth chart: a man who is out keeps the place you give him",
      "Film reads what your tape showed: a skill his record barely tested, blocking in space",
      "Plus 37 smaller changes under the hood.",
    ],
  },
  // auto:end
  {
    v: "0.2.492", date: "15 Nov", title: "Talks hear more of what you type",
    notes: [
      "When you type a line in a talk, the game now tells you what it heard beyond the closest option, and the person answers what you actually said.",
      "A pitch like \"you'll get the kicks\" counts as a promise, the way the chip would.",
      "A short \"Heard as\" line under your words shows the extra it caught.",
    ],
  },
  {
    v: "0.2.491", date: "15 Nov", title: "Type your own line in every one-on-one",
    notes: [
      "Every one-on-one now has a box to type your own line. It scores the way a chip does, so wording alone never beats the best chip.",
      "A fact he can check is checked as you say it: injuries, a teammate's status, his case, his place and your record. A false one costs trust.",
      "A line on another point turns the talk to it, just as its chip would.",
    ],
  },
  {
    v: "0.2.490", date: "15 Nov", title: "The game saves itself",
    notes: [
      "About every 10 minutes of play the game saves in the background, without freezing the screen.",
      "A quiet line over the Save button says when it last saved. The autosave sits on the Load page, one per coach.",
    ],
  },
  {
    v: "0.2.489", date: "15 Nov", title: "NFL trade finder",
    notes: [
      "Shop a player around the league over several days, quietly or openly. Offers arrive with their own expiry dates.",
      "Counter, ask for more, or name a rival team. A bluff that gets caught costs a year of trust.",
      "Closing a deal covers owner sign-off, the new contract and the physical, with a draft night step.",
      "It opens from the trades screen, or from \"shop\" on a player.",
    ],
  },
  {
    v: "0.2.488", date: "15 Nov", title: "Typed facts are checked, and a smarter skill hover",
    notes: [
      "Typed facts to a recruit or transfer are checked against what he can see. True facts work like the chip, and a false one costs you.",
      "Typed promises (start, role, position, early chance, no redshirt) ask first, then count as the chip's promise.",
      "Hovering a skill name on a player's page now explains what it does at his position.",
    ],
  },
  {
    v: "0.2.486", date: "15 Nov", title: "Rival coaches make promises, and a focus counts",
    notes: [
      "Rival coaches now promise recruits and transfers, then keep or break the promise. A broken one costs the player's trust and can send him to the portal.",
      "The training focus you set for a player grows that skill: about half again at 30 minutes a week, double at 60, up to his ceiling.",
      "A veteran's focus slows that skill's decline.",
    ],
  },
  {
    v: "0.2.483", date: "14 Nov", title: "Big-moment reveals and one team page",
    notes: [
      "Commitments, signings, hires, firings, titles, records and the Hall of Fame class play as full-screen reveals. Replay any of them on Your career, Big moments.",
      "Every team page now has the same top: four tiles, the three key players, strength by unit and the next four games with win chances.",
      "NFL pages add cap shares and deals ending. College pages add class needs, the portal and the recruiting pipeline by state.",
    ],
  },
  {
    v: "0.2.481", date: "14 Nov", title: "What pulls him, a class filter and a real recruiting budget",
    notes: [
      "Recruit and transfer files show what pulls a player, with a line for your school.",
      "The depth chart has a class filter, and a failed live-talk call no longer loses what you typed.",
      "When your athletic director says yes to a bigger recruiting budget, your recruiting grows and coaches on the road reach a second school.",
      "Promises at the press conference and in first team meetings now count in your reviews, for three seasons in full.",
    ],
  },
  {
    v: "0.2.474", date: "14 Nov", title: "The Attributes tab lines up and zooms",
    notes: [
      "Your read and your staff's read line up digit over digit, red for yours and grey for theirs.",
      "Hover a bar to open a close-up of that skill's marks, four points either side.",
    ],
  },
  {
    v: "0.2.471", date: "14 Nov", title: "December signees count once",
    notes: [
      "A December signee counts once, so February and the late signing days show the real room in each class.",
      "Under the House roster limit, AI programs take January transfers up to their open places.",
      "Recruiting results change, so worlds play differently from this build on.",
    ],
  },
  {
    v: "0.2.470", date: "14 Nov", title: "Call and text recruits, portal exits read the whole player",
    notes: [
      "You can call or text a recruit. A call counts as half a sit-down and a text as a quarter, under each era's real contact rules.",
      "His family calls you when something he cares about changes, like a coach leaving or a better school's offer.",
      "You can promise a recruit a start, a real role, his position or no redshirt. Once he signs, the promise is checked against his first season.",
      "A college player's choice to leave now follows his own view of his future, your promises, his trust in the head coach and his pay.",
      "Hovering your own outlined bar on the rating card opens your read, next to the staff's range.",
    ],
  },
  {
    v: "0.2.467", date: "14 Nov", title: "The Attributes screen, and your own lines in talks",
    notes: [
      "The Attributes tab has a new screen: the eight families with a word each, a reason for each skill in play, and a compare with one of your players.",
      "Your moves and recruit pitches in talks draw on a bank of written lines.",
      "Interview rooms offer your scouts' worst worries as picks, and you can call his coach, a teacher or his trainer as a source.",
      "In a staff meeting you can argue your own case, which can move the plan one step.",
      "A transfer's file has a \u201cWhere you stand\u201d panel, and the depth chart has pills for the next three falls.",
    ],
  },
  {
    v: "0.2.462", date: "14 Nov", title: "Your team's rooms read the facts",
    notes: [
      "The team talk opens on the real day, result, streak and next game. Parent calls name the real complaint, and exit meetings talk about why he is leaving.",
      "A staff read is never narrower than 2 wide, so a very weak skill no longer shows a falsely certain \u201c1\u201d.",
      "The Testing day on the Body tab can show his numbers as of Senior year, the combine or next year in the NFL, and the plot shows his future weight.",
      "The race page's squares narrow as your talks and his words give reasons. A letter and its pop-up come at the same stop.",
      "The desk takes typed questions on the stat finder, squad bar, Find and opponent pages, and the scout box can write a report.",
    ],
  },
  {
    v: "0.2.454", date: "14 Nov", title: "Charted data for every seat, typed lines in the pregame",
    notes: [
      "NFL, FBS and FCS games are charted snap by snap the morning after, for every seat.",
      "Type a line in the pregame and halftime rooms. At halftime it lands only when you confirm.",
      "The Needs map has an \u201cIn the portal\u201d card. The depth chart keeps its familiar plates, and each backup is its own row you can drop a man into.",
      "Once you have looked at a player, your own read of his potential judges him, with the staff's read beside it.",
      "One-on-ones open on what weighs on the player, and an arrest always comes up.",
    ],
  },
  {
    v: "0.2.447", date: "13 Nov", title: "Recruit talks built on the facts, and this page",
    notes: [
      "A home visit, a call or a sit-down opens on what changed, asks what the recruit weighs, then reacts to your answer. His file shows what your talks showed.",
      "AI schools build the same case, so who signs where can change.",
      "After a loss, praise only counts a game from the last 7 days.",
      "An agent whose stated want fits your club can ask for a little less.",
      "The opening screen has this What's new page.",
    ],
  },
  {
    v: "0.2.444", date: "13 Nov", title: "Type your own lines in talks",
    notes: [
      "In a live talk you can type a line and it lands on the closest option, the same as clicking it.",
      "Staff interviews now work from the first question to the last.",
      "Anything you can't take back now asks before it goes through, including “Let the staff coach it”.",
      "Game day links open the tab they name, and a few game page tabs that wouldn't respond work again.",
      "Pros with a recent off-field case cost clubs a little less. This shows in new worlds.",
    ],
  },
  {
    v: "0.2.441", date: "13 Nov", title: "Easier depth chart, sharper boss talks",
    notes: [
      "Drag a player on the depth chart with a plain mouse drag. The spot lights up, and Esc cancels.",
      "In a season review, owning a miss earns a little trust from your boss. Pointing to a goal you hit earns more.",
      "Reporters ask about an arrest or a court date the week before the next step.",
      "The talk boxes are in, and the staff and scouting rooms now speak from your team's real record.",
    ],
  },
  {
    v: "0.2.437", date: "13 Nov", title: "People talk about your season",
    notes: [
      "Bosses, boosters, your old coach and the GM now talk about the season you are really having.",
      "The press asks about a player's actual case, at the step it has reached.",
      "A tackle you put at left tackle stays at left tackle on every snap.",
    ],
  },
  {
    v: "0.2.434", date: "13 Nov", title: "No more talk about old games",
    notes: [
      "Talks and the press only bring up a game from the last week.",
      "Each career keeps its own notebook.",
      "A school with a clearly better offer pulls a money-first recruit harder.",
    ],
  },
];

// The page body: one panel a version, the one you are on marked. `e` escapes.
function changelogBody(list, current, e) {
  return `<div class="pg-body"><div class="pg-col pg-log">${list.map((x, i) => `<section class="pg-panel pg-rel${i === 0 ? " new" : ""}">
      <div class="pg-rh"><span class="v">${e(x.v)}</span><span class="d">${e(x.date)}</span>${x.v === current ? '<span class="pg-tag pro">You are on this one</span>' : ""}</div>
      <h3>${e(x.title)}</h3>
      <ul>${x.notes.map((n) => `<li>${e(n)}</li>`).join("")}</ul>
    </section>`).join("")}</div></div>`;
}
