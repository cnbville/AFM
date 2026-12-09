# Multi-season realism audit: the seed 321 world (2026-11-24)

Read-only. Nothing was fixed and no world was built. Thread "Audit multi-season realism".

Each root cause is the likely one from the docs and a grep of the code. A patch thread measures it before it changes anything.

## Cain's answer (2026-11-24)

"agreed", to the list as proposed:

- **Yes to items 1 to 22, 24 and 25.** No to item 23 (eras in history: history only).
- **Build order:** FBS rushing (1) and freak defenders (3) first, measured on the world's own rosters, since awards (5) and top receivers (8) move with them. Frozen programs (2) as its own design thread. NIL spread (14) after research on the real split by sport.
- **The future run (25) now:** this world played on 10 seasons with the log, about 4 to 5 runner hours plus 40 minutes for its book.
- Each item is one lane in its own fresh thread. The causes and any sizes stay proposed, not confirmed, until its thread has measured them.

### Decisions taken for Cain while he slept (item 3, 2026-11-25)

Cain, 2026-11-24: "i'm giving you permission to make decisions for me als long as you note them down." Each of these is proposed, not confirmed, and his to change.

1. **The block's bend at 20** (`BLOCK_BEND`), read by the pass rush, the run block and the shed's pull alike. It is one block, so it gets one reading; at 20 the FBS sack ladder sits at real from the 2nd best season a year to the 200th.
2. **The shed's pull back to 1.0** (`SHED_RUNNER`; 0.9 since minor bug 253), to hold yards a carry where item 1 left them (5.36 at FBS, 4.49 on the NFL clubs).
3. **Two men to a tackle at most**, and a shared tackle is an assist for both with no solo, as the NCAA's and the NFL's scorers keep it.
4. **A tackle for loss is a loss of half a yard or more**, since the book keeps whole yards.
5. **Kickoffs covered by the bench**: picked on 0.6 Speed, 0.3 Tackling and 0.1 Block Shedding, a starter 30 points down on both kickoff units.
6. **The two-gap read stops at the typical edge's weight**, the lightest men its fit saw.
7. **An athlete from another sport goes on his card at his sport's spot**, and a move takes whenever a man's card and position disagree. A save's men like him move at their staff's next look.
8. **No rusher was lifted to bring the team totals back.** Sacks a team game fell to 1.78 at FBS (real 2.09) and 1.82 on the NFL clubs (2.40), and NFL points rose 0.6. The missing sacks are linebackers' and backs', the next lane; lifting the line again would have put the stars back over real.
9. **Left for later, in `GAPS.md`**: stuffs still reading any loss, a man far lighter than a tackle at tackle, the third linebacker and the nickel on kick units, and the roster, fit, call and analysts' tables (rebuilt once after the defenders' lanes).
10. **The order after it, in the same thread**: linebackers and backs behind the line, who makes the tackle, the play caller's run lean (the coordinator took his yes on it), then items 6, 7, 8, 16 and 19.
11. **No world run.** Everything was measured with `match_check` and `freak_check` on the seed 321 world file.

### Decisions taken for Cain while he slept (item 3, the pass rush lane, 2026-11-25)

The same permission. Each is proposed, not confirmed, and his to change.

1. **Big on big at the snap.** The linemen take the men on the line in order across the formation and the widest is the tackle's; a spare lineman takes a blitzer through his reach. It is how every staff teaches it, and the old nearest-man pairing left the edge with no blocker on 13.8% of his rushes on the NFL clubs.
2. **Every blitzer creeps through the cadence**: a linebacker to 3 yards off the ball (the double-A too), a nickel or a corner to 2.5, a safety to 3, and a back wider than the end comes round him. Sized on PFR's pressures a blitz (linebackers 0.168, real 0.172; corners 0.188, 0.181; safeties 0.155, 0.159).
3. **No timed run-up on top of the creep.** A 0.25 s run-up gave linebackers 7.4 sacks a 100 rushes (real 4.99) and six-man rushes 23.6% sacked (real 9.0%).
4. **The check-release back checks at the snap**, and a back with a route in the call runs it while the passer throws hot. Checking first moved sacks less than 0.01 a team game; it is how backs are taught.
5. **The hot throw before the set from 0.85 s** (0.2 s later under center), when a man the passer knows is free will be on him first. 1.0 s barely differed.
6. **A pressure on a man's line is any hurry, hit or sack**, in the box score and the Data section, as PFR counts them. The play's own pressure flag and the team's count are unchanged. A rush snap is once a dropback he rushed and a rush win once a dropback; a man who rushed has no coverage snap.
7. **The call mix is unchanged.** Linebackers rush a fifth more than PFR's blitzes and safeties a third as often, but there are no college counts and the mix is each staff's; in `GAPS.md`.
8. **No rusher was lifted to bring sacks back.** The NFL clubs have 1.74 a team game (real 2.41) and the FBS teams 1.93 (2.09). The missing sacks are the four-man rush's and the sack a pressure makes, not the blitzers'.
9. **The NFL clubs' best sack seasons were left over real, not capped.** Big on big leaves a team's second-best tackle single-blocked by a guard on every four-man rush, and the best three seasons a year are 24.7, 21.0 and 19.7 (real 19.4, 16.5, 15.8). Rushers are never capped; the cause belongs to the four-man rush, the next lane.
10. **The order after it, in the same thread**: the four-man rush first (it holds most of the missing sacks and the tackles' single blocks), then who makes the tackle, the play caller's run lean, then items 6, 7, 8, 16 and 19.
11. **No world run.** Everything was measured with `match_check` and `freak_check` on the seed 321 world file.

### Decisions taken for Cain while he slept (the play caller's run lean, 2026-11-25)

The coordinator took Cain's yes on the fix itself ("give the engine each league's own typical men, carried in saves and replays"); the rest was decided under the same permission. Each is proposed, not confirmed, and his to change.

1. **The run lean before the four-man rush.** The pass rush lane's list put the four-man rush next; the coordinator asked for the run lean first.
2. **A league is a college division, one state's high schools, the NFL or one other league.** A conference's men would sit closer still, but conferences play each other every September and recruit from the same pool; a division is the field a staff measures its men against.
3. **The typical man is the man the engine seats at the place at kickoff with everyone dressed**, averaged over the league's teams: the same reading of a team's men the lean makes on each snap, so a team like its league's typical one leans nowhere.
4. **Worked out once a season**, at each league's first game day (college at fall camp, a state the day before its season, the NFL and each other league the day before its first game), not weekly: a staff's sense of its league's men doesn't move with one week's injuries.
5. **Carried with every game team**, so a save, a live game and a replay read the same men. A save holds one table a league, a replay of one of your games its two teams' (about 9 KB each before packing).
6. **A world saved before the fix works out its tables at its next dawn**, so an old save's games read their league's men from the next day on.
7. **The defense's two body reads go with it.** The blitz lean by the named linebackers' and corners' weight and the shell lean by the safeties' hitter read had the same fault and now read the league's men, measured as the level's are (every man on the rosters at those positions, the men listed at each safety job). They move little: the FBS blitz rate fell 1.1 points of dropbacks.
8. **Nothing was retuned and no table was rebuilt.** The roster lean's weights are slopes, now read about the league's middle; the test leagues play the same games.
9. **`AFM_LEAGUE=off`** in `match_check` and `ab_check` reads a world's teams about the level's men, for before and after runs.
10. **The order after it, in the same thread**: the four-man rush, then who makes the tackle, then items 6, 7, 8, 16 and 19.
11. **No world run.** Everything was measured with `match_check` on the seed 321 world file.

### Decisions taken for Cain while he slept (the four-man rush, 2026-11-25)

Under the same permission. Each is proposed, not confirmed, and his to change.

1. **The fix is the blocker's set, not the rushers.** The ends were met at the line and won in front of the passer's eyes; real tackles kick back against a wide rusher. No rusher's rating or move was changed.
2. **The set point is 0.3 of the way from the line to the passer's launch point**, on the line from the rusher to it, at 0.4 of the blocker's top speed. Deeper sets gave the edges more pressure, but the world's long-armed power end ran further past the best real seasons: 22.7 sacks a season at 0.3, 23.6 at 0.35 and 29.7 at 0.4 (19.2 before). At 0.3 the best season a year stays where it was (23.9, main 23.8; real 19.4).
3. **Only against a man coming round the edge** (a rusher with an outside contain lane). A man over the blocker and a blitzer through his gap are mirrored as before.
4. **The spare man passes over a man a teammate is on his way to**, unless that man has beaten his blocker or is the plan's rusher. Without it the spare guard chased the end his tackle was setting for; without the plan's exception the slide to the star broke and the best edge ran to 31 to 39 sacks a season.
5. **The spare man helps where the rusher is winning first** (w over 0.2), then the nearest block, from 3.5 yards (2.5 before); a man doubling anyone but the plan's rusher comes off for a block within 2.5 yards whose rusher is winning by half a point more than his own man. Tackles' sacks fell from 0.83 to 0.64 a team game (real 0.52).
6. **Three ideas were tried and dropped.** The end running an arc to a point beside the passer took the best season a year to 50 to 82. A penalty on an inside move with a blocker beside the rusher (no room inside) did little at 3 points and took sacks to 1.57 a team game at 6. A speed win coming off at full speed changed nothing.
7. **Nothing was lifted to bring sacks back.** Sacks went from 1.72 to 1.76 a team game on the NFL clubs (real 2.41). The line's pressures are near real now; the missing sacks are in what turns a pressure into a sack, in `GAPS.md` for its own lane.
8. **The order after it, in the same thread**: who makes the tackle, then items 6, 7, 8, 16 and 19. The sack a pressure makes stays in `GAPS.md` and isn't taken up ahead of them.
9. **No world run.** Everything was measured with `match_check` on the seed 321 world file.

### Decisions taken for Cain while he slept (who makes the tackle, 2026-11-25)

Under the same permission. Each is proposed, not confirmed, and his to change.

1. **This lane makes the men on the field and the credit real first.** The leaders are over real because a team's tackles go to too few men. But two things under that were wrong: who was on the field (a third safety played 9% of the NFL clubs' snaps, real 29%) and who got the credit (44% of the plays that ended out of bounds credited nobody, real 10%). Changing how a tackle is made on top of them would have been sized on the wrong men. So how a tackle is made is the next lane.
2. **A man run out of bounds is the nearest free defender's tackle, within 6 yards.** Real scorers credit a man on 89.9% of those plays. 5 yards gave 87.7% and 6 gives 90.0% (56.4% before).
3. **The backs on the field come from the real NFL table at every level** (nflverse 2023-24: four, five or six backs by the offense's receivers and the down). There is no public count of the kind for college or high school, so they read the NFL's.
4. **Staffs differ by two habits.** The coordinator's nickel habit is worth 1.2 on the odds for each standard deviation, and he has a dime habit of his own now (the sixth back moves 0.6 with his nickel habit and 1.2 with the new one). NFL coordinators are drawn like college ones (0.88 with a spread of 0.08; 0.90 and 0.06 before). Real clubs differ most in the dime: six backs on third and long against three receivers runs from 4% to 91% of snaps between the 10th and the 90th club in a hundred.
5. **All staffs together average the real table.** A lean on the odds moves the average when a chance is far from a half, so the typical staff's chance in each cell is solved for.
6. **The head coach's front ask keeps its old pull**, now on every cell: at full pull a nickel base front plays five backs against two receivers on 85% of early downs (the typical staff 45%) and a 4-3 or 3-4 front on 28%.
7. **A staff teaches its third and fourth safeties the nickel**, and the next safety takes the fifth or sixth back's job from a corner when he plays it better against these receivers. The job counts the slot corner's skills 0.6 against one or two receivers, 0.8 against three and 0.85 against four, and 0.75 for the sixth back, the rest the strong safety's. Safeties on the field: 1.98 to 2.20 a snap on the NFL clubs (real 2.21).
8. **The kicker holds back on a kickoff** while a cover man is still free in front of the returner. His tackles: 0.44 to 0.07 a team game (real 0.03).
9. **The punt team is built like real ones**: three linebackers, a tight end, a safety as the protector, a back and one more cover man, with no offensive linemen, and never a man short when the bench is thin.
10. **Sacks were left 0.17 lower on the NFL clubs** (1.76 to 1.59, real 2.41) and 0.09 at FBS. Base defenses blitz most and are on the field less now; five or more men rush on 26.0% of dropbacks (real 25.8%; 31.8% before). Nothing was lifted to bring the sacks back. They are missing in nickel and dime, in `GAPS.md`.
11. **The leaders' small rise was left.** The sideline credits added about 2 tackles a team game to the same men, so the best seasons rose 2% to 7% on the NFL clubs. That is the scorers' rule. Bringing the leaders down is the next lane's job.
12. **Men out of position in the secondary were left alone.** Receivers play corner and corners receiver by the two-way rule far more often than real (a corner is in an outside receiver's place on 10.6% of FBS snaps), and a safety taught the nickel can be listed at outside corner at no cost. Logged in `GAPS.md` for a small lane of its own.
13. **One real number was corrected.** The NFL's tackle count was read as solo plus assists. The league's count also has the first man of a shared tackle. Real is 62.0 a team game (56.5 was written) and the best seasons a year 183.0, 176.2, 168.0, 160.2 and 145.2.
14. **The Identity tab's expected base share follows the new lean** (a nickel base front takes two thirds of the base snaps at full pull, a 4-3 or 3-4 adds a third), and its usual base share is the measured one: 16% in the NFL, 21% in college and 25% in high school (25%, 35% and a half before).
15. **Old saves aren't migrated.** NFL clubs get the dime habit at once. A save's college staffs call the sixth back as the typical staff does until their next season's teams are built.
16. **One test's premise was isolated, none loosened.** The league-read test slowed its safeties to prove a point about corners; with safeties taught the nickel that changed who was listed at corner, so the test's safeties aren't taught it.
17. **The high school test league's runs are 0.08 a carry shorter** (5.87 to 5.79), left as measured: its defenses carry more backs now, and at that level the fifth back gets to a run sooner than the linebacker he replaces.
18. **The order after it, in the same thread**: the front seven's share of tackles (the pile at the line on short runs, pursuit, the tackle fight read against the level), then the college side (too many tackles in close FBS games), then the small lane on men out of position, then items 6, 7, 8, 16 and 19, then the tables once.
19. **No world run.** Everything was measured with `match_check` on the seed 321 world file.

### Decisions taken for Cain while he slept (the front seven's share, 2026-11-26)

Under the same permission. Each is proposed, not confirmed, and his to change.

1. **The helper is a credit, not a tackler.** A real scorer names the blocked man a runner falls into, and that man didn't stop the runner. So the helper changes only the book: no man moves, nothing draws from the play's random stream, and every game plays as before.
2. **Who can help**: a defender in a run block or a block on a return, not sealed or driven out of it and not rushing the passer, the nearest one whose closest approach over the 0.3 s of the fall is within 1.6 yards, the standing tackle's reach. With sealed and driven men too it was 62.0 tackles a team game on the NFL clubs (61.7 without), and at 2.0 yards 63.4 (real 62.0).
3. **No free helpers yet.** Free men near the fall took the total to 62.8 and 63.6, and much of what they add is on catches, where two men are already in the fight too often. They come with the catch point's lane.
4. **Only the pro book credits him.** The NFL writes a tackle with an assist; the NCAA's and the high school books have one form. College and high school keep their count, since their fights run longer and already give FBS the real share of shared tackles (30.5%, real 30.1%). Credited there, the world's FBS teams went to 71.1 tackles a team game (real 65.9).
5. **The fight's read against the level is its own lane.** Read against each level's typical men, the fight gives college the right shape of tackles, but it takes FBS rushing from 5.21 a carry to 4.75 (real 5.12) and points from 26.5 a team game to 24.1 (27.0), because it shortens the fights after contact, where the world's college backs gain their extra yards (2.50 yards a carry after contact, the NFL clubs' 1.88). The data has no real college split of yards before and after contact, so it goes with finding one, at FBS and in high school.
6. **A shared loss in the pro book is a tackle with an assist**, the first man with the whole tackle for loss, as the NFL writes 97% of them (nflverse 2023). Tackles for loss in all are unchanged; the best seasons moved by a fifth of one or less.
7. **The helper is in on the tackle, no more**: an assist and a small tackling grade, no stop. Growth from results, the tape's tags, the Data section's stops and the film page's "Made the tackle" read only the men who made it; the box score, the Data section's tackles and splits and the play text count both men.
8. **The helper counts on returns too**: a blocked man a returner falls into is in on the tackle, as on a run.
9. **The debug counts stay in the engine** behind the diagnostic switch, for the next lanes.
10. **The real tables were added to the data file**: who makes the tackle by listed position and the play's length, the scorer's two forms by length, the pairs, and the tackles with an assist a team game.
11. **The leaders' rise was left.** The helper took the total to real and the best seasons rose with it (197.9 to 208.7 on the NFL clubs, real 183.0). Spreading a team's tackles over more men is the next lanes' job.
12. **The order after it, in the same thread**: the front seven's pursuit on longer runs, then the college side (the fight read against the level with the yards before contact, too many tackles in close FBS games, two men at the catch), then the small lane on men out of position, then items 6, 7, 8, 16 and 19, then the tables once.
13. **No world run.** Everything was measured with `match_check` on the seed 321 world file.

### Decisions taken for Cain under his proxy (the front's pursuit, 2026-11-26)

Under the same permission. Each is proposed, not confirmed, and his to change.

1. **The linebacker change is not built.** Every way of freeing the linebackers cost 0.4 to 0.6 yards a carry on the NFL clubs, and every way of winning the yards back moved another real number off (two men on a tackled catch 30%, real 20%; points 26.2 a team game, real 22.5; tackles 65.1, real 62.0; the line's first tackles 37.8%, real 43.1%). The cause is measured and written up in `GAPS.md` for a lane of its own.
2. **The longer tackle fight is dropped.** It was sized on the book's old count of contact. On the charting's count the NFL's split before and after contact is already at real.
3. **A miss from the side or behind is contact, a head-on miss is not.** The engine already treats them apart: a dive at his legs from the side or behind trips him (he keeps 72% of his speed), a head-on miss is his move (88%). Counting every miss gave 2.10 and 2.33 on the NFL clubs, none 2.55 and 1.88; this count gives 2.32 and 2.11 (PFR 2.30 and 2.08).
4. **The replay keeps the first hit that held** for a fumble it rules down by contact, so every game plays the same and only the book changes.
5. **The stalk block's grab stays as it is.** A block that lets its man go to chase leaves him for the next blocker, who gets him with the whiff chance's mirror (corners 77%, safeties 66%, linebackers 41%). That is real for a receiver's stalk block on a corner; the linebacker's part goes with the climber's whiff.
6. **The trial code is kept, not merged**: the switches and their read-outs are in the project folder at `afm/item3-linebackers/linebacker-trials.patch` for the lane that takes it up.
7. **The order after it, in the same thread**: the college side (the fight read against the level, now on the charting's count of contact, too many tackles in close FBS games, two men at the catch), then the small lane on men out of position, then items 6, 7, 8, 16 and 19, then the tables once.
8. **No world run.** Everything was measured with `match_check` on the seed 321 world file and the three test leagues.

### Decisions taken for Cain under his proxy (the college side, 2026-11-26)

Under the same permission. Each is proposed, not confirmed, and his to change. The numbers are in `GAPS.md`.

1. **The fight's read against the level is not built.** Read against the level, the fight puts the world's FBS backs' yards after contact at 2.22 a carry (the NFL clubs' 2.11) and, with the helper credited, two men on 30.4% of the tackled plays (real 30.1%, 30.2% today). But FBS rushing falls from 5.21 a carry to 4.75 (real 5.12) and points from 26.4 to 24.2 a team game (27.0). No real college number checks the yards after contact, while the rushing and the points are real numbers, so the change would trade a measured gap for an unmeasured one.
2. **The long runs come first.** With the read on, the backs' runs come near real at every length but 21 yards or more (2.1% of carries, real 3.6%), worth about half a yard a carry, the size of the read's cost. So the read comes after the long runs and is measured with them.
3. **Its form when it comes**: technique only (the tackler's Tackling, the carrier's Leg Drive and Elusiveness), read against the league's own men (`roster_fit::LeagueMen`) as the calls are. Reading strength, balance and weight against the level too changed nothing (2.25 after contact, 4.76 a carry); Tackling is most of it. Its main reason is the read by rating: below the pull's floor Tackling doesn't count, which takes in most high school tacklers.
4. **The helper's credit at college and high school waits with it.** Without the read the college book already shares tackles at real (30.2%), and with the helper and no read it went to 71.1 tackles a team game on the defenders' lines alone (the boxes count 65.9 with every man's).
5. **Talent gaps were ruled out** for the missing long runs: real FBS games between teams within 50 points of pregame Elo still have 3.8% of the backs' carries go 20 or more (cfbfastR 2024).
6. **The run read, the broken tackle and the missed dive read against the level were ruled out**: each moved the runs of 20 or more by a tenth of a point or less. Each level's hash marks are already in.
7. **Misread fits are logged, not built.** They come on 40% of the world's FBS runs and cost almost nothing, since the rest of the defense closes the gap. They go in the second level's lane ("Safeties and linebackers end the wrong runs"), measured at FBS as well as the NFL.
8. **College quarterback runs are logged**: the world's FBS backs carry 29.8 times a team game (real 23.7) and everyone else 3.2 (real quarterbacks 7.0, receivers 1.1). Only the spread option and air raid call a quarterback run.
9. **The close games' extra tackles were traced, not fixed.** The engine credits a man on nearly every play that could end in a tackle, about 55 a team game with the returns, where the college boxes credit at most 50.7; the men on each tackled play are at real. The likely missing plays (slides, kneels, runners down untouched, out of bounds untouched) come with the quarterback runs.
10. **A reading note**: the defenders' lines count only men with a defensive snap, so at FBS they leave out most kick tackles, which the college boxes count. Every man's tackles are about 71 a team game (real 66), not 67.3.
11. **The trial code is kept, not merged**: the switches, their read-outs and the arms are in the project folder at `afm/item3-college/` (`college-trials.patch`, `README.md`).
12. **The order after it, in the same thread**: two men at the catch, then the second level (linebackers who fill downhill, the back who presses the hole, the climber's whiff, misread fits that open the field), then college quarterback runs, then the fight read with the helper's credit at college and high school, then the small lane on men out of position, then items 6, 7, 8, 16 and 19, then the tables once.
13. **No world run.** Everything was measured with `match_check` on the seed 321 world file and the three test leagues.

### Decisions taken for Cain under his proxy (two men at the catch, 2026-11-26)

Under the same permission. Each is proposed, not confirmed, and his to change. The numbers are in `GAPS.md`, "Two men at a short catch".

1. **Two men at the catch is traced, not built.** All of the catch's extra two men are on catches with under 3 yards after them (22.9%, real 11.7%); from 3 yards on the catch is at real. Every change on the tackle side (the man who played the ball held out, the helper kept to arm's length, the helper's own miss, free men near the fall as helpers, the rally aimed ahead of the catch, the hit's angle) also moved the runs' two men, which are already short (35.3%, real 43.1%), or cost yards. What is left is how many defenders are near a short catch, and no real number in the repo sizes it.
2. **The scorer's form stays as it is.** A rule that writes a late man as a tackle with an assist puts the catches near real (44% to 56% of their pairs, real 39%) but the runs far over (68% to 76%, real 39%, where they are today). Real scorers write both at the same 39%, so timing can't be how they decide.
3. **The passer's window is logged, not changed.** It reads only the defender who closes fastest (`scrimmage::window`), so a short ball goes to a man with a second defender close. Changing it moves completions and yards after the catch on every short throw, a passing lane of its own, and it needs the real second-nearest defender at the catch (tracking data, not in the repo) to size it.
4. **The second level holds yards a carry at real without a longer fight.** The longer fight was the trial that took the catch to 30%. The second level wins its yards with linebackers who fill downhill and a back who presses the hole; if that can't hold the yards, it stops and reports, and the catch's crowd is sized first.
5. **The trial code is kept, not merged**: the switches, their read-outs and the scripts are in the project folder at `afm/item3-catch/` (`catch-trials.patch`, `README.md`).
6. **The order after it is unchanged**: the second level, then college quarterback runs, then the fight read with the helper's credit at college and high school, then the small lane on men out of position, then items 6, 7, 8, 16 and 19, then the tables once.
7. **No world run.** Everything was measured with `match_check` on the seed 321 world file, 2,720 games an arm.

### Decisions taken for Cain under his proxy (the second level, 2026-11-27)

Under the same permission. Each is proposed, not confirmed, and his to change. The numbers are in `docs/match-engine.md`, "The second level", and what is left in `GAPS.md`.

1. **The climber a linebacker beat is built.** A climber who whiffs on a linebacker past the phone booth needs his feet back (0.35 to 1.3 s by his Agility and Blocking in Space) and has to get between him and the ball before he can land on him again, the check a beaten pass blocker already has. A real climber the linebacker beat is out of the play.
2. **The linebacker's extra slip goes from 0.4 to 0.2.** Now that a slip counts, 0.4 put linebackers at 27.6% of the first tackles on the backs' runs (real 23.3%) and took yards a carry to 3.83 (real 4.50); 0.2 puts them at 23.3% with the rest built.
3. **The shed's floor holds the yards, not the downhill fill.** Decision 4 of the block above planned to win the yards with linebackers who fill downhill and a back who presses the hole. Neither held them (a nearer fill took the inside runs to 3.46-3.78 a carry, real 4.26; the press moved nothing). The floor was a cause of its own: the shed's pull read the block only past a half-won one, so a man driven off the ball came off his block for the runner as hard as one halfway to shedding his man, and interior linemen made 23.2% of the first tackles (real 18.5%). With the pull reading the block from an even one up (`SHED_FLOOR` 0.5, half the pull for a man even or losing) the backs gain 4.53 a carry (real 4.50); 0.25 gave 4.65 and main's 1.0 4.21 with the climber beaten.
4. **No flat cut to the interior linemen's sheds.** The floor reads the block for every man and puts no rule on a position.
5. **A misread fit commits.** A misfit linebacker fills a gap 2.5 yards past the runner's first spot (the old slide's distance), half a yard past the line, and stays in it until the runner is through the line. It costs the defense 0.10 a carry on the NFL clubs and 0.16 at FBS. The deep backs' misfits stay as they are (`GAPS.md`, "College runs rarely break long").
6. **The nearer fill, the fill timed by his read and the back's press are logged, not built.** The linebackers' stuffs (11.4% of the first tackles on runs for a loss or none, real 23.3%) and their 1-4 yard tackles (31.2%, real 23.9%) wait on why a nearer linebacker costs the inside runs that much, traced first.
7. **The costs are kept and logged.** The tackle leaders go further over (the NFL clubs' best season a year 208.7 to 214.1, real 183.0; FBS 202.8 to 212.2, real 159.5), since the linebackers' new tackles go to the same men, and the edges further short (17.7% to 15.9% of the first tackles, real 25.2%). Each has its own cause in `GAPS.md` ("The tackle leaders are still over real, and the front seven is short"; "Edges make too few tackles on inside runs").
8. **The trial code is kept, not merged**: the switches, their read-outs, the scripts and the arms are in the project folder at `afm/item3-second-level/` (`second-level-trials.patch`, `README.md`).
9. **The order after it**: college quarterback runs, then the fight read with the helper's credit at college and high school, then the small lane on men out of position, then the linebackers' fill and the edges on inside runs (`GAPS.md`), then items 6, 7, 8, 16 and 19, then the tables once.
10. **No world run.** Everything was measured with `match_check` on the seed 321 world file (2,720 NFL games an arm, 12,000 FBS) and the three test leagues.

### Decisions taken for Cain under his proxy (college quarterback runs, 2026-11-27)

Under the same permission. Each is proposed, not confirmed, and his to change. The numbers are in `docs/match-engine.md`, "College quarterback runs and the zone read", and what is left in `GAPS.md`.

1. **His legs are read against his own league's typical starter** (`flow::qb_legs`), not on the pros' scale. On the old scale most college starters read as no runner at all, so their staffs called his runs like a pocket passer's.
2. **Every college system has his runs in its book**, from the gun: a share of the inside zone becomes a zone read (0.35 with a typical runner, all of it for a man about 9 points quicker) and his power comes on top (1.5, or 3.5 in the spread option), each leaning by e^(0.12 × legs). College staffs of every system read the backside end and call the quarterback's power when he can run; before, only the spread option and the air raid did.
3. **The NFL keeps its own book.** Its designed runs are near real in count (1.35 a team game, real 1.62) and the lean was sized on college men. That the NFL's book follows the system, not the man, is in `GAPS.md` for a lane of its own.
4. **The zone read is fixed at every level, the NFL's too.** It was broken in the engine, not a college matter: the line leaves the read key alone, he shows his plan from his first step, crashes flat, and the quarterback keeps at his own speed.
5. **The read key's plan reads the quarterback's legs**: he crashes on 30% of reads against a typical runner, 0.8 points fewer a point of legs. No real count of crash rates was found; the size gives keeps on 30% of FBS zone reads and the zone read half a yard over plain inside zone a call (5.04 against 4.51; 4.63 against 4.55 on main).
6. **The share was picked between two arms**: 0.5 gave 4.56 designed runs a team game and 0.35 gave 4.45, against the estimate of about 4.3. The estimate splits cfbfastR's quarterback runs by the yards each kind gains, since its book doesn't mark scrambles. 0.35 is nearer and leaves more plain inside zone to staffs whose man can't run.
7. **His power gets the same base in every system but the spread option** (1.5, the spread option 3.5). The air raid's own table had 1.0, the others none; a real staff's power call follows the man more than the system, and the lean does that.
8. **The scrambles are left to their own entry.** The world's FBS quarterbacks scramble 0.69 times a team game (real about 2.7) and its NFL clubs' 0.41 (1.95). The cause is in the pocket, not the calls (`GAPS.md`, "Few passers get out of the pocket, and few scramble").
9. **The backs' extra carries are left**: 29.84 to 27.05 a team game (real 23.67). The carries in all are near real, so the rest likely waits on the scrambles: real dropbacks end as the quarterback's runs about two more times a team game.
10. **The NFL clubs' points rose 0.4 a team game** (25.8 to 26.2, real 22.5), with the zone read's gain (3.86 to 5.18 a call) and a new draw on every zone read. It is left: NFL scoring is its own lane.
11. **The kneels and the college spy are logged, not changed**: 1.42 kneels a team game at FBS and 1.33 on the NFL clubs (real about 0.7), and the spy still reads the quarterback on the pros' scale.
12. **The trial code is kept, not merged**: the switches, their read-outs, the scripts and the arms are in the project folder at `afm/item3-qb-runs/` (`qb-runs-trials.patch`, `README.md`).
13. **The order after it**: the fight read with the helper's credit at college and high school, then the small lane on men out of position, then the linebackers' fill and the edges on inside runs (`GAPS.md`), then items 6, 7, 8, 16 and 19, then the tables once.
14. **No world run.** Everything was measured with `match_check` on the seed 321 world file (12,000 FBS games an arm, 2,720 NFL) and the three test leagues.

### The college long runs, traced again and not built (2026-12-07)

Thread "Fix college long runs", stopped by its stop rule (two trial builds, no fix that is real at both levels). Nothing was decided under the proxy.

1. **The wall is at 10 to 15 yards, at both levels.** Of the backs' runs that reach 10, about a third reach 15 (FBS 32%, real 50%; NFL clubs 36%, real 42%): the deep fits meet the runner squared up there. The NFL's share of 20 or more is right only because its runs past 15 go on too easily (59% reach 20, real 51%).
2. **The fight read (decision 3 above) still waits.** On its own it takes the FBS backs from 5.13 to 4.64 a carry (real 5.07) and moves no long runs.
3. **No mix of the 22 arms lands both levels.** What opens the wall at college opens the NFL past real, and each college-only change adds 0.2 to 0.4 points of runs of 20 or more. The numbers are in `GAPS.md`, "College runs rarely break long", and the table in the project folder at `afm/item3-long-runs/README.md`.
4. **Next step (Cain, 2026-12-08: "agree"):** measure these run lengths at both levels in lane GP1 (game planning topic 2, false steps that cost ground), with and without its false steps, before any new open-field work.
5. **No world run.** Everything was measured with `match_check` on the seed 321 world file (6,000 FBS games an arm, 2,720 NFL).

### Men out of position in the secondary (2026-12-07)

Thread "Fix secondary realism", the small lane the order above names, on Cain's "okay start building". Each size is proposed, not confirmed, and his to change. The numbers are in `docs/match-engine.md`, "Men in their own places in the secondary", and what is left in `GAPS.md`.

1. **Two-way play in college and the NFL is for a star at both.** A corner is listed at receiver, or a receiver at corner, only when his rating there, less the cost of the spot he doesn't practice, beats the worst starter by 15 (it was 3, with no cost). Real full-time two-way starters are about one a decade in FBS and none in the NFL since 1962. On the world one FBS corner, a former receiver, still clears it.
2. **High school keeps its own rule for everyone**: 4 points, corners and receivers too (they had 3). Small schools playing their best athletes both ways is real (fix list 3.10).
3. **A man listed at another position pays the cost of the spot he would play there**: the outside spot among the corners, since the nickel is the package's pick. A safety taught the nickel can still start at outside corner where a school's corners are thin, after that cost (6 of the FBS teams' 272 outside corner jobs).
4. **The nickel corner and the third linebacker stay at their own spots**, like every other job the staff names.
5. **The package picks the fifth back either way, and its weights were sized again** on the league's shares by the offense's receivers: the nickel's share of the job 0.3, 0.35, 0.72 and 0.72 against one to four receivers, the sixth back 0.42 (they were 0.6, 0.6, 0.8, 0.85 and 0.75).
6. **The third safety's spread by team is left, by the stop rule.** The pick either way and the new weights moved the league's shares, not the spread (3.03 on the log odds, real 2.40). The cause and a proposal (a coordinator's big nickel habit) are in `GAPS.md`, "A team's third safety plays the nickel nearly always or nearly never".
7. **The NFL clubs' points rose 0.44 a team game** (25.30 to 25.74, real 22.5) and the FBS teams' 0.13 (26.21 to 26.34, real 26.97). They come with the two-way men gone: the receivers who started at corner out-rated the corners who play there now, and nobody plays tired on both sides. NFL scoring is its own entry (`GAPS.md`, "NFL scoring runs 4 to 7 points over real").
8. **No world run.** Everything was measured with `match_check` on the seed 321 world file (2,720 NFL games, 12,000 FBS) and the three test leagues.

### Decisions taken for Cain under his proxy (the linebackers' fill and the edges, 2026-12-07)

Thread "Fix linebacker fill and edges". Each is proposed, not confirmed, and his to change. The numbers are in the project folder at `afm/item3-lb-fill-edges/README.md` and in `GAPS.md`.

1. **The real side is read by PFF role.** `match_check`'s first-tackler tables grouped real tacklers by the depth chart's listing, every DE and OLB at edge, where 35% of listed OLBs' run tackles are off-ball linebackers' and 31% of listed DEs' interior linemen's. By role (nflverse 2024) linebackers end 27.3% of the backs' runs (23.3% by listing), edges 17.1% (25.2%). So the edges are at real on the world's NFL clubs (16.8%) and the linebackers are 4.4 points short (22.9%), not at real.
2. **The engine is not changed.** The item's bar was yards a carry held at real. The fit that puts the first tacklers at real (each linebacker takes a gap from his key, the playside man at the line and the backside man on the cutback, and a back near the line plays his run fit) takes the backs' runs from 4.35 to 4.54 a carry (real 4.36) and points from 25.3 to 26.0, through the wide run.
3. **The wide run comes first.** With linebackers at the line the back bounces more (wide runs 26.2% to 29.1% of the backs' runs, real 20.5%), and wide runs are stuffed 8% of the time (real 23%) and gain 5.7 (4.70), since a block has no leverage side. That is `GAPS.md`'s "Few plays reach the sideline" and "Receivers block corners too well".
4. **The order after it** (proposed): the wide run, then the linebackers' and backs' fit on top of it, measured again, then the edge's squeeze on inside runs only if edges are still short there (15.1%, real 17.6%).
5. **The trial code is kept, not merged**: the switches, read-outs, scripts and every arm are in the project folder at `afm/item3-lb-fill-edges/` (`trial-engine.diff`, `README.md`).
6. **No world run.** Everything was measured with `match_check` on the seed 321 world file's NFL clubs (2,720 games an arm), with Cain's yes to measuring on the world.

### Decisions taken for Cain under his proxy (the lower divisions, 2026-12-08)

Thread "Build realism audit item 6", stopped by its stop rule after one build and one trace. Each size is proposed, not confirmed, and his to change. The numbers are in `GAPS.md`, "The lower divisions score 1.4 to 3.7 over real" and "Lower-division recruits hold one offer each".

1. **The real side, read again.** CFBD, games inside each division (FBS and FCS 2014-2025 without 2020, Division II 2021-25, Division III 2022-25): FCS 26.5 points a team game, Division II 26.4, Division III 26.7; their teams stand 14.1, 15.6 and 21.8 points of margin apart with a season's luck taken out (FBS 13.3), and Division III keeps its order most (a team's margin correlates 0.89 with its last season's, FBS 0.74). `match_check` now plays any division's own programs from a world file and prints these rows (`data/real-world/college_scores.json`).
2. **Two causes, not one.** The extra points come from rosters that lean to offense against the level's typical man, mostly the offensive line, and come in with the freshmen: the same Division III teams with both sides moved to the same gap score 27.4 (real 26.7). The running game that grows as the level falls is part of it (Division III 5.92 yards a carry, 5.67 with both sides at the same gap; FBS 5.25). Teams too alike come from recruiting: a lower division's best and worst names read too close together, and its seniors hold about one offer each.
3. **A recruit reads a school's name inside its own division at full size** (`recruiting::name_read`): only the level's typical name shrinks with the level, as before; how far a school stands from it counts as much at Division III as at FBS. Real small-college kids choose among their division's winners and losers as FBS kids do. Power 4 reads as before; a Group of 5 name moves by under 0.02.
4. **Below FBS a name stops growing at the old leader's own size**, not 85% of it as at FBS (`LOWER_NAME_TIE` 1.0): below FBS 85% of the leader is the middle of the division, and the tie held a fifth to nearly half of each lower division at one name. The 5-star pull, the name a recruit's six parts show and the bond's standing read the same capped name (`brand_of`), added after the measure: below FBS it moves a school's standing by under 0.01, and no lower division boards a 5-star.
5. **The typical name is 0.7** (`NAME_TYPICAL`), FBS's mean.
6. **It is merged though it moves little.** A year on (`play_on`, stand-in games, then `match_check` with 6,000 games a division) Division III's teams went from 7.4 to 7.9 points apart, Division II 6.8 to 7.3 and FCS 8.0 to 8.9 (each against the same year played on without it), and FBS stayed put (17.0 to 17.2). It is the real read, and the next lane needs it.
7. **The rest is left, by the stop rule.** The offense lean needs a trace of how a class's linemen are drawn and who goes where below FBS. The one offer each needs a design round on how lower-division recruiting really runs (how many schools a kid hears from, when he decides, Division III's admission and aid). Both are in `GAPS.md` with their numbers.
8. **No world run.** Measured with `match_check` on the seed 321 world file (12,000 games a division) and two one-year plays of it in the thread's own container (about 20 minutes each).

### Decisions taken for Cain under his proxy (high school scoring, 2026-12-08)

Thread "Build realism audit item 7". Measured with `match_check hs` on the seed 321 world's own 14,078 high schools (12,000 games, ten-game district schedules), against MaxPreps' scores of the 2020s (`data/real-world/hs_scores.json`). Nothing in the engine changed.

1. **The real target is MaxPreps'.** David McKnight's 5.2 million scores: in the 2020s winners score nearly 39, losers nearly 13 and the margin is nearly 26, so 25.9 points a team game. The world: 20.4, winners 27.0, losers 13.9, margin 13.1, 8% of games by 28 or more.
2. **The short part is the winners'.** The losers are at real. So the gap is in how far apart the teams are and what a gap is worth, not in every offense.
3. **The schools are too alike.** Their starters' overall spreads 2.3 points from school to school; the high school test league, set to give real margins, spreads 4.8.
4. **Spread alone doesn't fix it.** Every world team moved twice and two and a half times as far from the mean: margins 16.6 and 18.5, points 20.6 and 20.7. The test league scores 20.8 at its spread. So the engine's high school game is also short at any spread.
5. **Build attempt 1, not kept.** The `pro` knee read a passer's field read, his scramble speed and a receiver's catch radius at a quarter of each point under 68, so a star barely stood out. Read about his level's typical starter, each point in full: points 20.44 to 20.58, the margin unchanged, the NFL clubs' scrambles down. Reverted.
6. **Trace 2: picks.** The world's high school passers are picked on 1.3% of throws (real high school passers about 3%, from MaxPreps' leaderboards; the NFL's real 2.3%). Part of it is the world's safeties, who carry almost no Catching at every level because a safety's overall gives it no weight. At the typical hands: 1.5%, points 20.7. Logged in `GAPS.md`, its own player-model lane.
7. **Stopped by the stop rule** (two attempts, no landed fix). What it needs first: real high school team counts (plays, drives, yards, turnovers a game; maxpreps.com is blocked from the cloud), then a design round on what makes high schools differ.
8. **What merged:** the measuring tool (the world's high schools in `match_check`, the season leaders against the real national ones, `AFM_SPREAD`, `AFM_STRETCH`, `AFM_LINES_ONLY`) and the real figures. No world run.
9. **Follow-up, engine gaps topic F (2026-12-08, thread "Make high schools differ like real"):** item 9 read the real counts (`data/real-world/hs_games.json`: 45.8 plays a team game at 0.58 points a play, winners 0.86 and losers 0.29, picks on 3.9% of passes; the engine plays 55 at 0.37 with picks on 1.3%), so the engine's side is points a play and big plays, not the number of drives. Item 10 designed the world's side: `docs/design/high-school-differences.md`, lanes HS1-HS5, proposed, not confirmed.

## What was read

- The world: seed 321, 30 seasons of history (1996-2025), stopped on 1 January 2026, built 2026-11-22 on main `094635f` (after every scheme-fit and engine-gaps lane). Release `world-2026-seed321-jan2026-094635f` on the worlds page.
- Its book (the World Reader's SQLite file, 7.8 GB): 330 checks against real (122 near, 53 off, 25 far off, 107 with no data because the world has no game log, 23 with no real figure), plus my own queries over every program season, every player season in the stat book, every retired pro's year-by-year history, the last two seasons' games, the money books and the recruiting log.
- Real figures: `data/real-world/` (named with each number). Where I had no sourced figure it says "from memory".

## What this world can't answer

- **Anything after 2026.** The world stops on 1 January 2026. So NIL growth under the House settlement, revenue sharing, the 105 roster limit and rating drift over future seasons are not in it. Collectives carry one year of House-era money and a flat trend.
- **Year-by-year player ratings.** The world log was off. Rating drift is read from program strength by season, NFL starters by season and the careers of kept players, not from every player's yearly row.
- **Game-by-game checks before 2024.** Only the last two seasons' games are stored. Earlier seasons are team and player totals.
- **What a run would cost:** playing this world on 10 seasons on the match engine with the world log on is about 4 to 5 hours of one GitHub runner, plus about 40 minutes for its book (my estimate from the rebuild's 17 minutes a season). It needs Cain's yes first. It would answer NIL and collective growth, the House cap, prestige drift and future rating drift.

## What looks right

These need no patch.

- **FBS games.** 28.4 points a team game (real 27.0 to 27.6), completion 59.5% (60.6%), 7.13 yards an attempt (7.29), 68.2 plays (66.6). Points sd 13.5 (14.0), one-score games 33.5% (36.7%), wins by 28+ 19.7% (21.1%). Win shares miss the Pythagorean line by 0.086 (0.080).
- **No rating drift in college.** FBS program strength averages 61.6 in 1996-99 and 61.9 in 2025, with the same spread (sd 4.2 then, 4.0 now). FCS, Division II and III are as flat.
- **No rating drift in the NFL after the warm-up.** NFL starters (8+ starts) average 80.3 to 80.9 overall in every three-year span from 2004 to 2025. The first years of history start lower (77.6 in 1996) and settle by 2004; that is the hidden history warming up.
- **Development curves.** Retired pros with four or more NFL seasons peak at 28.0 (QB), 27.2 (OL), 26.7 (LB), 26.5 (DL), 26.0 (WR, TE, DB) and 24.6 (RB). Backs fall 1.4 to 2.8 points a year from 28, linemen 0.2 to 1.5 from 30. Growth per year is 5.0 at 18, 2.4 at 21, 1.0 at 23. Starters' ages by position sit within a few points of real (CBs 30 or older 14.5%, real 12.5%).
- **The title count.** 12 different FBS champions in 29 seasons, the most by one school 7 (Georgia), 6 in any 15 years (real 5). No champion from outside the power conferences (real 0).
- **Coaches.** FBS head coach tenure median 4 seasons (real 4), 17.1% of FBS programs with a new head coach a year (17.6%), NFL 7.5 changes a year (6.5).
- **NFL money.** The cap matches every year, league revenue $23.2B in 2024 (real $23.0B), club value $5.84B ($5.9B), top QB deal 21.9% of the cap (21.5%), dead money 8.3% (about 7.5%).
- **College money.** SEC and Big Ten revenue $167M a school (about $200M), Group of 5 $48M ($55M), FBS crowds 38,400 (41,000).
- **Recruiting and the portal.** 2,944 FBS signees a year (real 2,913), 275 four-stars (301) and 41 five-stars (46) a class, FBS portal entrants 2,656 in 2021-22 (2,724) with 62.4% finding a school (62.8%), in-state share 38% (37%).

## The ranked list

Impact is for the player's seat: high (he sees it every season), medium (he sees it in the record books or the market), low (history or a small number).

### High

**1. FBS backs gain 0.7 more a carry in the world than real.**
- World: 205.8 rushing yards a team game and 5.79 a carry (real 171.8 and 5.12, cfbfastR 2022-24). Regular backs (100+ carries, 2021-24): 5.7 a carry at the median, 4.6 at the 10th percentile (real 4.9 and 3.5). 90 thousand-yard backs a year (real 45 to 51). The rushing leader averages 2,272 yards (real 1,809) and 1.9 backs a year pass 2,000 (real about one every two years).
- Likely cause: the engine is tuned on the synthetic FBS test league, where a carry gains 4.76 to 4.82 (`docs/match-engine.md`; `game/synthetic.rs`, `typical_starter`). The world's rosters play 1.0 above that. `GAPS.md` already says "The typical starter isn't the world's" for the NFL; the same holds at FBS. `match_check` can play a world's college rosters (`AFM_ROSTERS`, `tools/rosters/export_rosters.py`), but the engine lanes measured on the test league and on a world's NFL clubs.
- Touches: the match engine, the stat book and records, awards, draft stock for backs, play calling's values (`data/call_values.csv` is built on the typical team).
- Status: new at this size. Trial 7's finding 2 (college stat lines) is parked.
- Built 2026-11-24 (thread "Fix FBS rushing yards per carry"; `docs/match-engine.md`, "The even run block"): measured on this world's own FBS teams and schedule (`match_check fbs`, `AFM_AB_WORLD`), 5.71 a carry before. The cause was a run block that read the blocker's body and not the defender's, so a world's athletes-first college rosters tilted to the blockers; with the defender's body counted the same way they gain 5.36, and this world's NFL clubs 4.47 (4.62 before, real 4.50). Thousand-yard backs in seasons of 13 games with nobody hurt: 106 a year before, 85 after. The 0.24 left sits in the play callers' run lean and in receivers' blocks on wide runs (`GAPS.md`), both past this item. The book shows none of it until the next world rebuild.

**2. Program fortunes are frozen for 30 years.**
- World: an FBS program's strength correlates 0.90 with its own strength a year later, 0.79 ten years later and 0.76 twenty-five years later. Win share: 0.60 at one year (real 0.536), 0.37 at ten, 0.30 at twenty-five. Texas went 358-41 (.896) and Georgia 350-56 (.859) over 30 seasons (real best about .83, Ohio State, from memory). Ten programs with 28+ FBS seasons sit at .300 or under (real: one or two, from memory). Michigan State had no winning season in all 30 years, Kansas none in 28, Kansas State none in 25. 1.13 unbeaten FBS teams a year (real 0.6), 69% of champions unbeaten (52%), a 65-game winning streak (real 47).
- Likely cause: the one the dynasty diagnosis named on 2026-10-28 (`afm/dynasty-layers/diagnosis.md`): talent follows the program, not the coach. A recruit's fixed pulls (home, brand, `FIVE_STAR_PULL`, `utility_fit` in `world/recruiting.rs`) outweigh the staff (`FEEL_SD` 0.07 against a coach's 0.06). Prestige is 39% parts that never move (tradition, fans, facilities in `world/program.rs`, `prestige_of`). Titles themselves are spread, so the count hid it.
- Touches: recruiting, the portal, prestige, coach hiring and firing, schedules and odds, the campaign's goals.
- Status: known (trial 7 finding 3 parked, trial 10 finding 1 waiting). The home fade (`HOME_FADE_FLOOR`) and lane 5 were built since; this is the first read of the whole 30 years on the finished engine.
- Built 2026-11-24 to 28 as lanes P0 to P3 (`docs/design/program-fortunes.md`). Read like for like on 2026-12-09 (thread "Unfreeze frozen programs"): the strength line above set the world's roster strength (talent) against the real SRS (results). Real talent lasts far longer than real results (10 years on: blue chips 0.83, drafted 0.73, SRS 0.49), and the world's roster strength after P3 reads 0.68 to 0.69, so talent is no longer frozen. The program check now reads talent on both sides; results on the engine wait for an engine world on current code (`GAPS.md`).

**3. A few defenders a year post impossible seasons.**
- World (FBS, 2010-24): the sack leader averages 29.9 (real leaders 14 to 17; the record is 24). 3.4 players a year reach 20 sacks and one every three years reaches 30. One defensive tackle had 84.5 sacks in 12 games, after 67.5 as a freshman. The tackles-for-loss leader averages 52.7 (record 32). The tackle leader averages 196 (real 150 to 168), and 15.9 players a year pass 150. The 99th percentile is fine for sacks (10, real 10); it is the top handful.
- Likely cause: the best linemen's edge over ordinary FBS blockers turns into wins too steeply at the very top (the top 1% get 5.2 sacks per 100 rushes and the top three 9.1; the best real seasons are about 3.5 to 4, my estimate from 17 sacks on about 450 rushes). The help rule exists but doesn't bring him back (`game/calling.rs`, `help_on`, `HELP_GAP`; `game/scrimmage.rs`, `slide_to`, `CHIP_W`): one slide or one chip, and the passer doesn't throw sooner. Edges also don't rotate by plan (`GAPS.md`, "Edges' third and fourth men still play only on fatigue"). Tackles not traced.
- Touches: the match engine, records, awards (a defender's line is worth `6 × sacks` to voters, `world/college.rs`, `award_stats`), draft stock.
- Status: trial 10 finding 3 (high school, waiting) is the same at FBS.
- Built 2026-11-25 (thread "Fix freak defender stat lines"; `docs/match-engine.md`, "Defenders' season lines"): measured on this world's own FBS teams and schedule and on its NFL clubs (`match_check`, `AFM_AB_WORLD`, `AFM_DEFENDERS`), against real defenders' lines that are new in `data/real-world/defenders.json`. Six causes, none of them the help on the best rusher. (1) A block read a rating gap in a straight line, so an edge 10 to 20 points over the typical blocker won 52% to 65% of his rushes; it now reads the gap on a log curve that never goes flat (`BLOCK_BEND`), and he wins 38% to 48%. (2) A tackle's get-off read his weight with no floor, and (3) an athlete from another sport stayed at his sport's spot for life, so a 5-9, 167 lb thrower at tackle had 42 sacks a season. (4) Every man in a pile got the tackle, the first of them a solo. (5) Starters and linemen covered kickoffs. (6) A loss of an inch was a tackle for loss. In seasons of 13 games with nobody hurt, the best sack season a year went from 42.2 to 19.2 and the 2nd best from 25.6 to 15.5 (real 15.8 and 15.5), men with 20 sacks from 3.9 a year to 0.4 (real none), the best tackles-for-loss season from 49.2 to 27.8 (real 22.2) and the best tackle season from 205.7 to 185.0 (real 159.5). A 6-0, 240 lb edge with top tools still rushes with the league's best (`freak_check`): nothing is capped. Rushing held (5.36 a carry at FBS, 4.49 on the NFL clubs), and the Heisman voters' read no longer puts a defender on top (item 5). Left, all in `GAPS.md`: sacks and tackles for loss a team game are now short (FBS 1.78 and 4.35 against 2.09 and 5.64; NFL clubs 1.82 sacks against 2.40), because linebackers and backs rarely get home and the stars' extra sacks hid it; the tackle leaders are still 15% to 25% over real, because a team's tackles go to too few men. Both are the next lanes in the same thread. The book and its records show none of it until the next world rebuild.
- Second lane built 2026-11-25 (same thread; `docs/match-engine.md`, "The blitz gets home"): the pass rush, against real blitz counts that are new in `data/real-world/blitz.json` (PFR 2018-24). Four causes. (1) The protection took the nearest man from one sideline to the other, so on an over front a guard was sent out to the end and the edge had no blocker on 13.8% of his rushes; the linemen now take the men on the line in order, big on big. (2) A blitzer started flat-footed from his coverage spot and got there after the ball was gone; every blitzer now creeps through the cadence. (3) The check-release back waited to read a man near him; he now checks at the snap. (4) The passer never threw hot before his set; he now does from 0.85 s when a man he knows is free will be on him first. The book now counts any hurry, hit or sack as a pressure on a man's line, and a rush snap once a dropback. On the NFL clubs linebackers went from 0.086 pressures a rush to 0.168 (real 0.172 a blitz), corners 0.094 to 0.188 (0.181) and safeties 0.026 to 0.155 (0.159). Sacks a team game: FBS 1.78 to 1.93 (real 2.09), NFL clubs 1.82 to 1.74 (2.41), the free edges' sacks gone. Left, all in `GAPS.md`: the four-man rush gets half the real pressure, a pressure becomes a sack two thirds as often as real, a team's second-best tackle is single-blocked by a guard so the NFL clubs' best sack seasons rose to 24.7, 21.0 and 19.7 a year (real 19.4, 16.5, 15.8), and six or more rushers are sacked too often. The four-man rush is the next lane.
- Third lane built 2026-11-25 (same thread; `docs/match-engine.md`, "The four-man rush"): the tackle's set and the spare man's eyes. Two causes. (1) A pass blocker mirrored an end from the snap at the line, as he mirrors a man over him, so the two met 0.8 s after the snap with the end 0.65 yards past the line and 6.8 from the passer, and an end who won came off in front of the passer's eyes; against a man coming round the edge the tackle now kicks back to a set point 0.3 of the way to the passer's launch point, and the two meet at 1.2 s, 2.0 yards past the line. (2) The lineman left over against a four-man rush helped the block nearest him all play, so the other tackle had a guard alone; he now passes over a man a teammate is on his way to and helps where the rusher is winning. On the NFL clubs the edges went from 0.037 pressures a rush to 0.052 (real 0.066) and 0.53 sacks a team game to 0.70 (1.27), the tackles from 0.064 to 0.052 (0.031) and 0.83 to 0.64 (0.52); four-man rushes pressured 13.6% to 15.5% and sacked 3.5% to 3.4% (real 27.2% and 6.0%); sacks 1.72 to 1.76 a team game (2.41). Left, all in `GAPS.md`: a pressure becomes a sack two thirds as often as real, which now holds most of the missing sacks; an inside rusher wins his block as often as an edge; the best sack season a year is still 23.9 (real 19.4), now the long-armed power edge's.
- Fourth lane built 2026-11-25 (same thread; `docs/match-engine.md`, "Who is on the field and who gets the tackle"): who makes the tackle, its first half. Six causes, measured against new real counts in `data/real-world/defenders.json` (nflverse 2023-24: the tacklers on every play, the 22 men on the field, the rushers). (1) A man run out of bounds was nobody's tackle on 44% of those plays (real 10%); the nearest free defender within 6 yards has it now, as a scorer gives it. (2) The backs on the field followed a rule; they now come from the real table by the offense's receivers and the down. (3) Every fifth and sixth back was a corner; a staff's third safety can win the job, and plays 30% of snaps (real 29%; 9% before). (4) Coordinators differed in one habit; they have a dime habit too. (5) The kicker made a tenth of the kickoff tackles (0.44 a team game to 0.07, real 0.03). (6) The punt team carried two guards. One real number was wrong: NFL teams make 62.0 tackles a game, not 56.5. On the NFL clubs tackles a team game went from 55.9 to 58.1 (real 62.0), safeties on the field from 1.98 to 2.20 a snap (2.21) and linebackers from 2.16 to 1.97 (about 2.0); rushing held (4.46 a carry, FBS 5.21). Left, all in `GAPS.md`: the leaders rose 2% to 7% with the sideline credits (the best season a year 197.9, real 183.0; FBS 202.8 against 159.5), since the same men get them; the front seven makes 28.7 tackles a team game (real 35.1) and the backs 28.5 (26.0); two men share a short run's tackle half as often as real; sacks fell to 1.59 on the NFL clubs with fewer base snaps; FBS teams make about six tackles too many a side in close games. The front seven's share is the next lane.
- Fifth lane built 2026-11-26 (same thread; `docs/match-engine.md`, "The helper in the pile"): the front seven's share, its first part. A tackle had only the men in its fight, and half of the NFL's one-man tackles on runs are over within 0.1 s of the hit, so the men in blocks around the runner were never in on one. Real scorers name the blocked man the runner falls into, and the NFL writes him as a tackle with an assist. So in the pro book the nearest blocked defender within 1.6 yards of a falling runner is in on the tackle, with an assist; a shared loss is written the same way, the first man with the whole tackle for loss; and growth, the tape and the Data section's stops read only the man who made it. No game changed. On the NFL clubs tackles went from 58.1 a team game to 61.7 (real 62.0), two men on a tackled run from 22% to 35% (real 43%; 0-3 yards 18% to 35%, real 48%) and the front seven's tackles from 28.7 a team game to 32.0 (real 35.1). Left, all in `GAPS.md`: the leaders rose with the total (the best season a year 208.7, real 183.0), since a team's tackles still go to too few men; piles behind the line are short and there is no free helper; the fight reads every level against the pros' mark, so the helper waits at college and high school; two men are in the fight at the catch too often; safeties make twice the real share of one-man tackles on 6-10 yard runs. The front seven's pursuit on longer runs is the next lane.
- Sixth lane 2026-11-26 (same thread; `docs/match-engine.md`, "Yards before contact as the charting keeps it, and why linebackers make too few first tackles"): the front's pursuit, traced, and the book's count of contact, built. Linebackers were the first tackler on 20.4% of the NFL clubs' designed runs (real 27.8%). Two causes: a climber a linebacker slips tries again a moment later, so 41% of the linebackers a block lets go to chase are in a block again within half a second; and while the runner is behind the line every linebacker fills to one depth just past it and waits, so the back meets him a yard past the line and bounces off into the line. Freeing them put linebackers at the real share and cost 0.62 yards a carry, and winning the yards back with a longer fight broke the catch, points and tackles. The longer fight had been sized on yards after contact 1.88 against PFR's 2.08, but the book counted contact at the first hit that held, where PFR's charting counts a broken tackle's touch: counted that way (a missed dive at his legs from the side or behind) the NFL clubs' backs gain 2.32 before contact and 2.11 after (real 2.30 and 2.08), FBS backs 2.43 and 2.75. So only the book's count is built (no game changed), and the linebackers' fill, the back's read of a free linebacker and the climber's whiff are one lane of their own, in `GAPS.md`.
- The linebackers' fill and the edges 2026-12-07 (thread "Fix linebacker fill and edges"), traced, not built: the real side read by PFF role (linebackers 27.3% of the first tackles on the backs' runs, edges 17.1%), the corrected tables in `match_check`; the fit that puts every group at real costs 0.18 yards a carry through the wide run, which comes first (the decisions block above, `GAPS.md`).

**4. Quarterbacks go first overall less than half as often as real.**
- World: 31% of first picks are quarterbacks (real 73.1%), 11.3% of top-10 picks (19.1%). Several drafts have no first-round quarterback.
- Likely cause: a quarterback is 2 to 3 points behind other positions at draft age and grows longest (among pros with six or more seasons: 68.7 at 21 against 70.6 to 71.8 for linemen and backs, then 78 at 31). The board prices a position by today's grade (`world/recruiting.rs`, `draft_value`, `draft_position_value`: market value rises with `(grade - 66) / 24`), so the quarterback premium arrives after the draft.
- Touches: the draft, mocks (the best mock hits 1 first-round pick, real about 10), rookie deals, quarterback careers.
- Status: trial 7 finding 10, parked.

- Built 2026-11-25 (thread "Fix QBs going first in the draft"), decided by proxy while Cain slept: "the one franchise chance". Measured on the seed 321 world rebuilt on the stand-in (`draft_qb_check 321 30 1.0`, same seed before and after). The likely cause above didn't hold: pros grow nearly alike over a rookie deal (QBs 4.6 over their first four NFL seasons, the field 3.3 to 4.9), so pricing picks on the rookie deal moved nothing. What held: round one already had 3.2 QBs a draft (real 3.0), but the best one lost the first pick to a freak non-QB graded 89 to 106 while his own premium at grades 80 to 86 was 8 to 13 points, and in 12 of 30 drafts the club picking first already had a young QB rated 82+. The fix: until the first QB is taken, in rounds 1-2, a club without a young franchise QB adds the drop from the best QB on its board to the next one to the best one (a starting QB almost never reaches free agency). First picks QBs 33% to 60%, top 5 18% to 25% (real 28.5%), top 10 12% to 17% (19.1%), round one 3.2 to 3.5 (3.0). Size proposed, not confirmed. What's left is in `GAPS.md`: half the clubs have a young 82+ QB, and some classes' best QB sits 40th to 100th on talent.

**5. The Heisman and the MVP go to quarterbacks half as often as real.**
- World: 38% of Heisman winners are quarterbacks (real 80%, from memory) and 24% of NFL MVPs (84%). 46% of Defensive Players of the Year come from the front seven (80%). 0.45 quarterbacks in the jersey top 10 (4).
- Likely cause: the voters' weights are placeholders (`world/college.rs`, `heisman_kind`: QB 1.0, RB 0.84, defenders 0.75, "proposed, not confirmed"), and they read box scores that items 1 and 3 inflate for backs and defenders.
- Touches: awards, fame and NIL, the Hall of Fame, storylines.
- Status: trial 7 finding 9, parked. Measure again after 1 and 3.

### Medium

**6. The lower divisions score 4 to 6 points too many and have too few blowouts.**
- World: FCS 29.2 points a team game (real 26.3), Division II 31.2 (25.9), Division III 31.5 (27.2), junior college 32.5 on 6.8 yards a carry. Wins by 28 or more: FCS 12% (real 21%), Division II 11% (28%), Division III 10% (37%). Average margin in Division III 13.4 (real 23.9).
- Likely cause: two things. The rushing excess of item 1 grows as the level falls. And teams inside a lower division are too alike: Division III strength runs 46 to 57, where real Division III holds everything from Mount Union to winless programs.
- Touches: the match engine, the small-college world, late-bloomer stat footprints the draft reads.
- Status: lane run 2026-12-08 (thread "Build realism audit item 6"). Built: a recruit reads a school's name inside its own division (`recruiting::name_read`). Traced, not built: the extra points come from rosters that lean to offense, mostly the offensive line, and teams too alike from lower-division seniors holding about one offer each. See "Decisions taken for Cain under his proxy (the lower divisions, 2026-12-08)" above and `GAPS.md`.

**7. High school scoring is still 5.5 points short and its record seasons are off.**
- World: 20.5 points a team game (real about 26, from memory; 15.5 at trial 10). Best sack season 82 (real about 40), best receiving season 1,601 yards (real about 2,500), most interceptions 9 (12).
- Likely cause: not traced. Trial 10 findings 2 to 5 are still waiting for a yes or no.
- Touches: high school games, recruits' stat lines, the high school seat.
- Status: traced 2026-12-08 (thread "Build realism audit item 7"), not built, by the stop rule. The losers score at real and the winners don't: the schools are too alike and the engine's high school game turns a gap into points weakly. See "Decisions taken for Cain under his proxy (high school scoring, 2026-12-08)" above and `GAPS.md`. The real counts were read and the world's side designed the same day (engine gaps topic F, items 9 and 10; `docs/design/high-school-differences.md`).

**8. The best FBS receivers draw too little.**
- World: 17 thousand-yard receivers a year (real 28 to 33). Among receivers with 25+ catches the 90th percentile is 834 yards (real 922) and the 99th 1,183 (1,353).
- Likely cause: the passer spreads the ball (`GAPS.md`: "The passer throws to his second read more than his first", "Fast receivers draw too few deep targets").
- Touches: the match engine, receivers' draft stock and awards.
- Status: the two gaps are listed; the world count is new.

**9. Group of 5 head coaches are paid 2.5 to 4 times real.**
- World: MAC head coaches average $3.86M, Conference USA $3.73M, the Sun Belt $3.55M, the Mountain West $4.33M, the American $5.10M (real about $0.8M, $0.9M, $1.0M, $1.6M and $2.3M, USA Today's database from memory). The SEC ($7.15M) and Big Ten ($6.65M) are near real.
- Likely cause: the job's line is `lo × (hi / lo) ^ prestige` with $0.6M to $12M at FBS (`world/staff.rs`, `salary`), so a prestige of 0.5 already pays $2.7M, and item 11 pushes every prestige up.
- Touches: coach contracts and buyouts, college budgets (a Group of 5 school has $48M in all), the carousel (why leave for a small raise).
- Status: built 2026-11-24 (thread "Fix Group of Five coach pay"). The cause was the line's place by prestige and a cap of 7% of a budget also read by prestige, which the market's renewals reached. The line now reads what the department earns on its books and the cap is the line stretched (`money_place`, `PAY_MONEY`, `pay::COLLEGE_STRETCH`). Seed 331 (12 years, stand-in games) in 2025, head coaches: MAC $1.23M, Conference USA $1.13M, the Sun Belt $1.19M, the Mountain West $1.34M, the American $1.49M, the Big 12 $5.04M, the ACC $5.76M, the Big Ten $7.45M, the SEC $8.03M (before: $3-5M across the Group of 5). The Group of 5 average $1.28M (real about $1.3M); the American is low and the MAC high because the books' Group of 5 money is bunched (`GAPS.md`). Sizes proposed, not confirmed.

**10. Prestige drifts up and bunches.**
- World: FBS prestige averages 0.51 in 1995 and 0.60 in 2024. The spread shrinks from 0.19 to 0.14 and the lowest rises from 0.1 to 0.3.
- Likely cause: prestige reads booster money in plain dollars, `sqrt(boosters / $25M)` (`world/program.rs`, `prestige_of`), and money grows with every era.
- Touches: recruiting reach, coach pay and contract length, searches, the footprint. Another 20 seasons of the same drift would crowd the top.
- Status: new.

**11. NFL champions repeat too often.**
- World: 6 back-to-back champions in 28 seasons with two three-peats (real 3 and none). Win share carried to the next season 0.39 (real 0.329).
- Likely cause: not traced. Clubs keep too few of their own free agents and good veterans go unsigned (both in `GAPS.md`), so the same strong rosters stay strong by other means; the draft and the cap don't pull them back.
- Touches: the NFL seat, the cap, free agency, the draft order's worth.
- Status: new as a pattern.

**12. General managers are almost never replaced.**
- World: the average GM has held his job 13.9 years (real 4 to 6, from memory).
- Likely cause: few callers of `replace_gm` (`world/pro/office.rs`); owners fire coaches, rarely the GM.
- Touches: front offices, the NFL seat's job security, item 11.
- Status: built 2026-11-24 (PR #645): the owner's trust fades toward neutral each year, a GM whose head coach is fired loses trust for the hire, and the GM call comes after the coaches' firings. `gm_check 0.1 20 331 8`: GM changes 2.8 a year before, 6.2 after; current GMs' years in the job mean 5.9, median 4 in July 2028 (before 11.3 and 8). GMs judged on their drafts (logic lane L1, 2026-12-09): the owner reads the class his GM drafted when the league re-grades it three years on (`office::draft_trust`); not measured on a world yet. Sizes proposed, not confirmed.

**13. Too few undrafted players in the NFL.**
- World: 27.9% of 53-man rosters went undrafted (real 40.8%, nflverse), 351 undrafted signings a year (about 550), 312 unrestricted free agents a year (about 550).
- Likely cause: not traced. Drafted players last too long (round-one careers 11 years at the median, real 9), so fewer places open.
- Touches: the undrafted rush, free agency, pro scouting, careers.
- Status: new.

**14. NIL is spread too evenly across a power roster.**
- World: 24% of Power 4 players earn under $10,000 a year and 44% of SEC and Big Ten players earn $100,000 or more. A power program pays $27M to $31M in all; the Power 4 total of $1.94B sits beside Opendorse's $1.9B for 2025.
- Corrected 2026-11-24 (`docs/research/nil-split-by-sport.md`, Cain's "sure" to its item 1): the "real 66.5% and about 10%" are Opendorse's Power 4 football figures for July 2024 to August 2025, before revenue sharing began, not the 2025-26 year the world's payday is in. Against the College Sports Commission's 2025-26 pay, real is about 25-30% under $10,000 and about 35-45% at $100,000 or more (Claude's arithmetic, not published figures), so the world's 24% (seed 321, a 2025 payday) is at real; the 44% was one world and one year: the seed 1 world's July 2026 payday reads 66-68% at $100,000 or more in the SEC, Big Ten and ACC, well over real. See the research doc's "Measured" section. Opendorse's $1.9B is its projection for college football players, not every sport, so the totals compare football with football. The gap that stays is the low end of the paid set (real 10th percentile among the paid $17,500-$25,000; the world's $82K-$202K).
- Likely cause: not traced; the paid set and its floors (`world/ncaa.rs`, `nil_market`; `world/program.rs`, `third_party`).
- Touches: NIL, recruiting pulls, the portal, your budget.
- Status: built 2026-11-25 (thread "Spread NIL pay by player value"; researched 2026-11-24, `docs/research/nil-split-by-sport.md`). The cause was the revenue share's three role weights (a starter 1, the rotation 0.45, everyone else 0.25), with a recruit's floor read from the depth at his spot. A paid man's weight is now his own standing × his position's worth (`share_standing`, `share_weight`, `nil_bid::ShareBars`). Seed 1's July 2026 payday, played on the engine before and after: the paid 10th percentile is $21-25K at every position (before $81-200K; real $17,500-$25,000), 44% of a Power 4 roster makes $100,000 or more (66%; real 35-45%), offensive linemen's 90th percentile is $498K (real $512K) and quarterbacks' $1.65M (real $1.611M), and the medians are within 12% of the Commission's but for receivers (−21%) and the defensive line (−22%). The class of 2027's Power 4 three-stars sign for a median $30K (before $122K) and two-stars for $10K ($111K). Open: the medians on a played second season (the stand-in's July 2027 can't read them), deals paid in the program's ratio of its pots, and the third party's quarterback market, each in `GAPS.md`; the research doc's "Item 4, built and measured" has every number. Sizes proposed, not confirmed.

**15. NFL games missed read at a quarter of real.**
- World: 0.28 to 0.34 games missed a player-season (real 1.2).
- Likely cause: a season row leaves out games on injured reserve, where the long absences are (`docs/reference/how-it-works/injuries.md`; `world/pro/games.rs`, `record`). So part of this is the count, not the injuries. Measure both before changing either.
- Touches: injuries, careers, depth, the medical read.
- Status: known as a count.

**16. NFL passing and scoring are still hot.**
- World: 24.9 points a team game in 2025 (real 22.5), 7.8 yards an attempt (7.05), QB EPA 0.147 a dropback (0.070), 11.8 passers a year over 4,000 yards (9.4), time to throw 2.28 s (2.71), pressure rate 21.4% (29.5%).
- Likely cause: in `GAPS.md` ("NFL scoring runs 4 to 7 points over real"). Cain chose on 2026-10-19 to leave NFL passing as it was for now.
- Touches: the match engine, NFL stat lines, contracts by production.
- Status: known. Listed only because every engine lane is now built.

### Low

**17. Stars against the draft.** 5.5% of draft picks were unrated recruits (real 25.2%), 47% were three-stars (35.9%), 72% of five-stars are drafted (63%) and 16% of four-stars (22.1%). Five-stars go to 22.8 programs a class (real 16). Likely cause: the services rate nearly everyone who signs, and the real data has holes for junior college and late players (`world/recruiting.rs`, `star_score`). Status: trial 10 finding 7, waiting.

**18. Kickers play too long.** Drafted kickers last 14 years at the median (real 6). They rise to 84 and stay; nobody loses his job to a bad year. Not traced. Status: new.

**19. The FBS home edge is short, and so are finals by 3 and 7.** Home teams win 54.9% (real 58.5%). 6.7% of games end by 3 (real 9.9%) and 6.2% by 7 (8.6%). Status: built 2026-12-09 (thread "Fix realism audit item 19"). Three causes, each fixed where it starts. (1) The schedule: every Power 4 school booked a Power 4 home-and-home whenever one was free, so the world's Power 4 schools played 1.92 Power 4 opponents a season and bought 0.71 home games (real FBS 2021-25: 1.23 and 1.17), and the late fill hosted by home-game balance. Conference home teams won 54.5% (real 55.4%) but non-conference ones 56.0% (66.6%). The books now fill each kind of date by the real mix (`deals::MIX`) and the bigger program hosts a late fill: on ten years of books a Power 4 school plays 1.18 Power 4 opponents and buys 1.22 home games. On the world's own results by kind of game that mix projects home teams at about 56.5% before the two changes below, which needs a rebuilt world to measure. (2) Blocked kicks: the place-kick rush read raw ratings, and real rosters' tackles carry Power Rush their snappers don't carry in Pass Blocking, so the world's FBS teams blocked 0.37 kicks a team game and 4.8% of extra points (NFL real 0.072); read about each league's typical men they block 0.13 and 1.0%. (3) Two-point tries: college staffs read the NFL's habit (9.8% of tries) where real FBS teams go 6.7% (cfbfastR 2022-25); they now read their own, and weigh college's 44.2% make rate. On 4,000 games of the world's FBS teams on their own schedule (`match_check fbs` with `AFM_AB_WORLD`), 8.6% of finals are now by 3 and 7.7% by 7, against 6.7% and 6.2% in the world's own games (8.0% and 6.8% with the kick fix alone), and home teams win 56.6% (55.9% before) on the old schedule. What is left is in `GAPS.md`. Sizes are real; the readings are proposed, not confirmed.

**20. FBS portal entrants lag the latest real rise.** 3,097 in 2024 (real about 3,700 in 2025, Hudl). Near real for 2021-22. Status: new. Measured again 2026-12-01 on the future run's book (thread "Fix falling FBS portal entries"; `future-run-seed321.md`, "Against real"): Hudl's count is only the entrants it tracked. Like for like, with walk-ons counted as the world counts them, the reports give more than 4,900 FBS entrants for the 2025 cycle and nearly 4,000 for the 2026 cycle, the first under the House limit, a real fall of 18% to 23%. The world reads 3,213 and 3,223, about 34% and 19% under, with no fall. FCS is near real. Cain 2026-12-01: the real target is those counts in place of Hudl's. Read from the pages 2026-12-02: the 4,900 holds (ESPN, "more than"), so the 2025 cycle is at least 34% under; for the 2026 window ESPN gives Division I together, more than 6,700 against the world's 6,261 (7% under, after 22% under the cycle before), and the nearly 4,000 for FBS alone is On3's, still reported. Most of the real fall is players without a scholarship (FBS scholarship entries more than 3,400, then more than 3,200, ESPN). The reader now checks both cycles (`C40.fbs_entrants_2025`, `C40.d1_entrants_2026`). Status: measured, not built.

**21. Draft picks come from too many colleges.** 118 colleges with a pick a year (real 97), 8.2% of picks from FCS (real 6%). Status: new.

**22. Too few in-season NFL trades.** 9.2 a year (real 17.6). Trades in all are near (85, real 91). Status: trial 7 finding 8, parked. Measured 2026-11-24 (thread "Fix in-season NFL trades"): the world was at real and the book read the wrong count. Its check read `deadline_trades`, the trades of deadline week alone (the two calls four days before the deadline and on the day), against the real count from September to November. The world's own count of every trade from kickoff to the deadline (`season_trades`) is 16.4 a year in 2021-2025 (12, 15, 18, 17, 20; real 15, 19, 15, 18, 21, mean 17.6), and 11.5 in 2002-2020 (real 11.1). The check and the trades chart now read `season_trades`, and the chart's "Trades" line counts draft-day trades too, as the real figure does (`crates/afm-reader/src/defs_nfl.rs`, `N9.season_trades`). No game change. Status: fixed (the measure).

**23. History plays one era.** FBS teams throw 29.6 passes a game in 1996-99 and 31.2 in 2020-24, and complete 58.8% then and 60.3% now. Real football changed more. History only. Status: new.

**24. Reader housekeeping (tools).** The known-issues list still shows odd-28 as open, but the code reads the game team now (`world/pro/games.rs`, `record`). "Different FBS champions in 15 years" reads 11.5 because it counts titles of programs that were FCS then. "Median peak age of quarterbacks" reads 24 because it counts every quarterback who ever reached a camp; established ones peak at 28.0. "FBS roster size" reads 1 January, before the trim to 105. The stat book's Division II and III scoring has data in program seasons, but the checks wait for the game log.

**25. The future run.** Play this world on 10 seasons with the log, to read what it can't answer (above). About 4 to 5 runner hours. Needs Cain's yes.

## Systems each high item touches, in short

| Item | Engine | Recruiting and portal | Money | Draft and NFL | Records and awards |
|---|---|---|---|---|---|
| 1 FBS rushing | yes | stat footprints | | backs' stock | yes |
| 2 Frozen programs | | yes | prestige, pay | | streaks |
| 3 Freak defenders | yes | | | linemen's stock | yes |
| 4 Quarterbacks in the draft | | | rookie deals | yes | |
| 5 Awards | | fame, NIL | | | yes |

## Method notes

- Program strength, wins and totals: `programs__seasons` (25,946 rows). Player seasons: `stats__seasons` (1.79 million rows) with `engine_stats` for the columns. Careers: `alumni__player__history` and `people__player__history`. Games: `college__games` and `college_prev__games` (2025 and 2024). Money: `programs` (collectives), `coaches` (contracts), `finance__league`, `market__years`. Flows: `log_history`.
- Real season lines: `college_players.json` (ESPN box scores, 2021-24 means). Real scores: `college_scores.json`, `college_history.json`, `nfl_game_targets.json`, `nfl_history.json`. Real careers: `nfl_careers.json`, `development_injuries.json`. Real NIL and portal: `rates.json`.
- One world is one draw. Title counts and single records swing between seeds; the rates over 3,500 program seasons and 1.79 million player seasons do not.
