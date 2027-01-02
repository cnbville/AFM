# AFM patch notes

One entry per Mac app version that shipped, newest first. The entries write themselves
(`.github/scripts/patch_notes.py`, run by `.github/workflows/patch-notes.yml` when a Mac build
publishes): each covers every PR merged into that build, from the words in the PR's
`## Patch note` section or, without one, its summary. A build that never shipped has no entry;
its changes land in the next one. Do not edit above the marker by hand: change the PR's
`## Patch note` section or `docs/patch-notes/curated.json` and run the workflow again.
The app number is 0.2.<Mac app run>. Entries from 0.2.492 and older are hand-written.

## 0.2.1555 (2 Jan, shipped): NFL clubs hold on to their draft picks (PR #1834), find out what other schools offered (PR #1823), trade history (PR #1832)
**TLDR:** 3 changes ship together. NFL clubs now hold on to their draft picks the way real ones do, so you no longer take over a struggling team with an empty draft. Send a coach to find out what other schools offered a recruit or a transfer. He is back in a few hours with a range for each school. Plus 1 more below.
- NFL clubs hold on to their draft picks (PR #1834): NFL clubs now hold on to their draft picks the way real ones do, so you no longer take over a struggling team with an empty draft.
- Every GM now agrees on roughly what a pile of late picks is worth, so the same clubs don't get drained year after year. (PR #1834)
- The fewer picks a club has left in a draft, the more it wants for each one. A contender can still go all in, at a price that climbs. (PR #1834)
- Rebuilding clubs end up with the most picks and the most first-rounders. (PR #1834)
- Three seventh-round picks no longer buy a player worth a fourth. (PR #1834)
- Trades already made in your career stay as they are; clubs short of picks win them back over the next drafts. (PR #1834)
- Find out what other schools offered (PR #1823): Send a coach to find out what other schools offered a recruit or a transfer. He is back in a few hours with a range for each school.
- Pick "Find out what others offered" on a recruit or a man in the portal. Your coach texts you the same day. (PR #1823)
- He tells you how sure he is and who told him. A coach who knows people at the other schools finds out more. (PR #1823)
- A poor negotiator can be fooled by an offer nobody made, or let a school hear that you want the player. Other programs get fooled too. (PR #1823)
- What he heard stays on the player's file and sets the limit when you send a coach to close the deal. (PR #1823)
- The limit filled in for the best players in the portal now starts from what the market pays for them, and they tell you their number instead of "nothing helps". (PR #1823)
- Trade history (PR #1832): See how every player got to your club, and browse the league's trade history season by season.
- A line under a player's name says when he was traded for or signed, from whom and for what. (PR #1832)
- A new Moves tab lists each club he has been with, with both sides of every trade. (PR #1832)
- A Trade history page shows a season's trades, the whole league's or one club's. (PR #1832)
- A traded pick names the player taken with it once that draft has happened. (PR #1832)
- Look at: the trade finder and your club's picks for the next three drafts. (PR #1834) a recruit's file or a transfer's file, "What others offered him". (PR #1823) a player traded to your club, and Trade history from the Trades screen. (PR #1832)

## 0.2.1552 (2 Jan, shipped): counter offers keep their picks (PR #1830), ask, and they tell you (PR #1827), play on while the game saves (PR #1831)
**TLDR:** 3 changes ship together. Countering a trade offer now starts from what they offered, so you only add what else you want. Everyone you talk to now gives you a straight answer with names and reasons. Ask your GM or your coaches who to trade and they tell you who, what he brings and why. Plus 1 more below.
- Counter offers keep their picks (PR #1830): Countering a trade offer now starts from what they offered, so you only add what else you want.
- Their picks and players come ticked, with your points before and after. (PR #1830)
- Asking for less than they offered asks you to confirm first. (PR #1830)
- Their better offer stays open until it runs out, and you can take it back. (PR #1830)
- An offer an earlier counter replaced comes back if it is still open. (PR #1830)
- Ask, and they tell you (PR #1827): Everyone you talk to now gives you a straight answer with names and reasons. Ask your GM or your coaches who to trade and they tell you who, what he brings and why.
- Your GM, owner, scouts, coaches, trainer, players, recruits, agents and boosters all know what someone in their place would know, and say it. (PR #1827)
- The roster meeting has your general manager and your coaches at the table, and the one your question fits answers. (PR #1827)
- Ask what someone would do and you get his own pick and the reason. (PR #1827)
- Asking never costs you trust, also when you ask again or ask something personal. (PR #1827)
- Players tell you what they want on their next deal when you ask. (PR #1827)
- Play on while the game saves (PR #1831): Saving no longer stops you. Press Save or let the game save itself, and keep playing while it writes.
- Save answers at once. The line over the Save button says when your career is saved (PR #1831)
- Continue works during a save. Right after you press Save it can wait about a second or two (PR #1831)
- Autosaves finish while you play on, instead of starting over (PR #1831)
- "Save and close" still waits until your save is complete, and so does quitting (PR #1831)
- If a save fails or the game stops halfway, your last good save stays as it was (PR #1831)
- Look at: Trade finder, the Talks tab. (PR #1830) ask your general manager or the roster meeting which players you should trade. (PR #1827) press Save, then Continue (PR #1831)

## 0.2.1549 (2 Jan, shipped): send trade offers to your inbox (PR #1829)
**TLDR:** Trade offers for your players now arrive in your inbox, with one click to answer them.
- Each player you shop has his own letter listing every club's offer and how long it stands. (PR #1829)
- Calls from other clubs about your players get a letter too. (PR #1829)
- The letter updates when an offer is withdrawn, runs out or the deal closes. (PR #1829)
- Careers already under way get it as well. (PR #1829)
- Look at: your inbox after shopping a player on the trade finder. (PR #1829)

## 0.2.1548 (2 Jan, shipped): a man who just signed doesn't call himself underpaid (PR #1828)
**TLDR:** A player who just signed is happy with his money and no longer tells you he's underpaid. This works in careers you have already started.
- An extension counts from the day it is signed, before the new money starts. (PR #1828)
- Later in a long deal, he complains only if the market has run far past him. (PR #1828)
- In the last year of a deal, he still wants his next one. (PR #1828)
- Agents, trade requests and holdouts follow the same rule. (PR #1828)
- Look at: a player on your roster who signed an extension before you arrived. (PR #1828)

## 0.2.1547 (2 Jan, shipped): autosaves no longer get stuck, and never hold up Continue (PR #1824)
**TLDR:** An autosave never holds you up any more, and autosaves work again all season. Press Continue whenever you like.
- From the middle of a season on, every autosave got stuck and then failed. That is fixed (PR #1824)
- Continue, Next for you and holidays start at once, also while the game saves itself (PR #1824)
- If you play on while it saves, that autosave is put off and tries again five minutes later (PR #1824)
- An autosave that fails says so quietly and tries again by itself (PR #1824)
- Your last autosave and your own save stay safe either way (PR #1824)
- Look at: the small line over the Save button (PR #1824)

## 0.2.1546 (2 Jan, shipped): an NFL owner leaves your coordinators to you (PR #1826)
**TLDR:** As an NFL head coach, your coordinators stay until you decide otherwise.
- The owner no longer fires your coordinators after the season. (PR #1826)
- You keep the final say on your staff, as you do at a college. (PR #1826)
- A coordinator can still leave for a job elsewhere. (PR #1826)
- Look at: your staff the week after an NFL season ends. (PR #1826)

## 0.2.1545 (2 Jan, shipped): shop several players at once on the trade finder (PR #1825)
**TLDR:** You can now shop several players on the trade finder at once, and each keeps his own offers. Opening it for a player always shows that player.
- Send a second request without closing the first. (PR #1825)
- The Trades screen lists every open request. (PR #1825)
- A new button in the finder takes you to another player. (PR #1825)
- Build a trade starts clean when you open it on a new player. (PR #1825)
- Look at: Trades, then Trade finder. (PR #1825)

## 0.2.1544 (2 Jan, shipped): autosave once an hour (PR #1822)
**TLDR:** The game now autosaves once an hour instead of every 10 minutes.
- The background save runs far less often while you play. (PR #1822)
- Save and the question on quitting work as before. (PR #1822)
- Press ⌘S whenever you want a point to come back to. (PR #1822)
- Look at: the line over the Save button after an hour of play. (PR #1822)

## 0.2.1543 (2 Jan, shipped): your archetype has its own page (PR #1820)
**TLDR:** Your archetype now has its own page in the sidebar. See who your abilities are reaching today and watch them grow.
- The players First Call brings to you, with your staff's read of your offers. (PR #1820)
- Who said yes somewhere else and still listens to you, and why. (PR #1820)
- Your progress to each ability's next step, and everyone the two have won you. (PR #1820)
- A dated log of calls, flips, signings and upgrades from now on. (PR #1820)
- Fixed: Not Signed Yet now needs something to go wrong after a player's yes before he listens. (PR #1820)
- Look at: the Headhunter line near the top of the sidebar. (PR #1820)

## 0.2.1542 (2 Jan, shipped): send a coach to do the talking (PR #1819)
**TLDR:** You can now send one of your coaches to a recruit, a transfer or your own player with a limit and a list of what he may promise. He texts you the deal, and nothing happens until you say yes.
- Pick "Send a coach to talk to him" on any recruit, transfer or player of yours. The game lines up who fits best and why. (PR #1819)
- Your Negotiation and his work together: two good bargainers pay about a tenth less for the same man. (PR #1819)
- If the man wants more than your limit, the text says so. Say yes and the limit goes up for him alone, or say no and your coach can try once more. (PR #1819)
- Coaches make mistakes. They can show how far you'd go, misread a man, or tell him he'll play more than you ever said. (PR #1819)
- The new Coaches out page shows who is out and how the last talks went. (PR #1819)
- Look at: a recruit's page, then Recruiting office, Coaches out. (PR #1819)

## 0.2.1541 (2 Jan, shipped): your GM knows the club's draft picks (PR #1821)
**TLDR:** Your NFL general manager now knows your draft picks. Ask him how to get some back and you get real names, real clubs and a real plan.
- He knows which picks you hold, which are gone, who has them and which trade they went in. (PR #1821)
- He tells you which ways back are open: players who would bring a pick, moving a later pick up, compensatory picks. (PR #1821)
- He and the owner can answer on your needs and your cap room too. (PR #1821)
- Say you have no picks and he checks it against the books instead of talking around it. (PR #1821)
- NFL front offices talk about the club now, not the program, and your GM no longer claims the roster is his call. (PR #1821)
- Look at: a meeting with your general manager. Ask "How do we get draft picks back?" (PR #1821)
- Docs and tooling merged too, no game change: Wipe the old open gaps (PR #1817); Wipe the agreed-but-unbuilt list (PR #1818).

## 0.2.1540 (2 Jan, shipped): a pro's snaps are judged by his own position (PR #1810)
**TLDR:** In careers with Open development, NFL backs, tight ends and defensive linemen who start now grow like the starters they are.
- A starting back's share of the snaps counts as a full season, the same as a safety who never leaves the field. (PR #1810)
- Edge rushers, defensive tackles and tight ends get the same fair reading. (PR #1810)
- It works in careers you already started, from the next NFL game on. (PR #1810)
- Look at: the Development tab of your starting back over a season. (PR #1810)

## 0.2.1539 (2 Jan, shipped): every coach can bargain, or can't (PR #1815)
**TLDR:** Every coach now has his own Negotiation, and you can see it on his page before you hire him. Schools with good bargainers get their players for less, and schools with poor ones overpay.
- A coach's page shows Negotiation beside his recruiting. Like every read, it gets sharper as you learn about him. (PR #1815)
- Ask about money in an interview or a reference call to learn how well he bargains. (PR #1815)
- At other schools the head coach and the assistant who works the player bargain together, so a weak one on either side costs them money. (PR #1815)
- A player with a good agent gets more, and nobody signs for less than the lowest number he would take. (PR #1815)
- Your own offers work as before. (PR #1815)
- Look at: the Negotiation bar on your assistants' pages, and on any coach you are thinking of hiring. (PR #1815)

## 0.2.1538 (2 Jan, shipped): every talk has its owner all year, and position coaches warn you in October (delegation step 3) (PR #1814)
**TLDR:** Your staff now carries its own talks all year, so what reaches you is what needs the head coach. In October your position coaches tell you who in their rooms is drifting, and the better a coach reads people, the more you can trust his word.
- Playing time, effort and mood go to the position coach, role and scheme to the coordinator, small donors and beat reporters to the office. (PR #1814)
- A talk comes to you once it has grown past them: a player who may leave always gets through. (PR #1814)
- Recruits' families call the coach who recruits their son. They call you when he is close to deciding, or when your own commit is wavering. (PR #1814)
- After week 9 every position coach tells you how his room stands. A weak one says everyone is fine until the man asks to see you. (PR #1814)
- Prefer every talk yourself? Pick Full in Settings, under "Who comes to you". (PR #1814)
- Look at: the staff note in your inbox, and your coaches' October letters about their rooms. (PR #1814)

## 0.2.1537 (2 Jan, shipped): NFL careers on Open development run smoothly (PR #1813)
**TLDR:** An NFL career on Open development now moves from day to day without the long wait. Start one on a Gen 2 world and play on.
- The first morning of a new NFL career no longer takes minutes. (PR #1813)
- The same wait each week is gone. (PR #1813)
- What your scouts and your film room say stays exactly the same. (PR #1813)
- Look at: an NFL career on a world tagged Open development. (PR #1813)

## 0.2.1536 (1 Jan, shipped): a coach's talk counts by who he is, yours by how rare it is (PR #1812)
**TLDR:** Sending a position coach to talk to a player is finally worth it: a coach who is good with people and close to the man does as much as you would. Your own talks count double when they are rare.
- What a talk does depends on who has it: how good he is with people and how close the two are. A weak coach the player barely knows can make it worse. (PR #1812)
- Your first talk with a man in two months counts about double, a third in a month about half. The talk page tells you. (PR #1812)
- No more fixed cost for handing a talk over. He only minds when it is yours to say: he wants to leave, something happened at home, his contract, or you took his place. (PR #1812)
- If a player asks to see you about something his coach can answer and you can't make it in a week, his coach sits down with him and you lose nothing. (PR #1812)
- You no longer lose trust with men you never stop for, as long as their position coach looks after them. (PR #1812)
- Value tables measured again: FBS, FCS, NFL, HS on engine 5e3d4fe [skip ci]
- Look at: a hand-off sheet for a one-on-one, with a strong and a weak position coach. (PR #1812)
- Docs and tooling merged too, no game change: Delegation: the agreed spec and Cain's eight answers (PR #1811).

## 0.2.1535 (1 Jan, shipped): your ten attributes are yours alone (PR #1809)
**TLDR:** The ten coach attributes now belong to you and nobody else. Rivals, coordinators and the men you hire coach with their own classic ratings again, and players across the league stop getting better every year.
- Every other coach is back on his own ratings: how he teaches each position, his scheme, his game management, how he recruits. (PR #1809)
- When you hire, your staff tells you how well a man teaches each room, recruits and runs a scheme. (PR #1809)
- Your ten, your growth and the Headhunter's abilities keep their full strength. (PR #1809)
- Careers on Open development hold their level over the years, so a 75 in the NFL stays a 75. (PR #1809)
- A save from the last few days sorts itself out when you load it. (PR #1809)
- Look at: the Staff screen and any coach's page, then Coach development for your own ten. (PR #1809)

## 0.2.1534 (1 Jan, shipped): gen 2 round three: every skill read beside real, and why careers climb (research) (PR #1808)
**TLDR:** Gen 2 round three: every skill read beside real, and why careers climb (research)

## 0.2.1533 (1 Jan, shipped): worlds that grew up on Open development (PR #1806)
**TLDR:** You can now start a career in a world where everybody, stars and veterans included, grew up on Open development. Look for the OPEN DEVELOPMENT tag when you choose your world.
- In these worlds, decades of players became what they did on the field, long before your first day. (PR #1806)
- Every career you start from one plays by the same rule. (PR #1806)
- The first ones will appear in the World step once they are built. (PR #1806)
- Look at: New career, World. (PR #1806)

## 0.2.1532 (1 Jan, shipped): screens gain like real ones again: the man with the ball waits for his blockers (PR #1807)
**TLDR:** Screens are honest again: your back follows his blockers instead of sprinting past the play, so a screen is a good call at the right moment and not free yards.
- The man with the ball on a screen picks his way behind his blockers at a real pace. (PR #1807)
- Fewer screens go for 20 yards or more in college. (PR #1807)
- The play log says when a celebration penalty moves the kickoff. (PR #1807)
- Coaches on every team know what a screen is really worth now and call it accordingly. (PR #1807)
- Look at: any screen in the 2D view of your next game. (PR #1807)

## 0.2.1531 (31 Dec, shipped): real speed in the open field, real screens (PR #1768)
**TLDR:** Long runs, kick returns and screens now play like real ones: nobody runs a track sprint in full pads, so angles, blocks and pursuit decide the big play.
- Ball carriers and the men chasing them reach real NFL game speeds. A runner with a defender on him slows and fights for yards, and with open grass he still pulls away. (PR #1768)
- Defenders who read the play well close faster, so smart linebackers and safeties matter more in the open field. (PR #1768)
- On a screen the ball hangs, the rush turns around and chases, and your back follows his blockers. It is a good call at the right moment, no longer free yards. (PR #1768)
- Jet sweeps and tosses take as long to get outside as real ones, and a fast receiver is worth more on a jet. (PR #1768)
- A pick or a fumble can go the whole 100 yards again: plays used to be whistled dead before a man could get there. (PR #1768)
- Coaches on every team know what each call is really worth and call it that way. (PR #1768)
- Value tables measured again: FBS, FCS, NFL, HS on engine 20fd81b [skip ci]
- Look at: a long run, a kick return or a screen in the 2D view. (PR #1768)

## 0.2.1530 (31 Dec, shipped): open careers: clubs keep their veteran starters (PR #1791), keep your plan until a suspension starts (PR #1805), gen 2: clubs stop drifting to three safeties, and undrafted rookies earn every place (PR #1797)
**TLDR:** 3 changes ship together. In Open development careers, NFL teams hold on to good veterans the way real teams do. A suspension now starts on the day of the first game you miss, so the week before it is still yours. Plus 1 more below.
- Open careers: clubs keep their veteran starters (PR #1791): In Open development careers, NFL teams hold on to good veterans the way real teams do.
- Teams offer good players past 30 a fair new contract instead of letting them walk. (PR #1791)
- Far fewer starters of 30 and older leave for another team. (PR #1791)
- Free agents ask for what teams would really pay, so more of them sign in the spring. (PR #1791)
- Standard careers play as before. (PR #1791)
- Keep your plan until a suspension starts (PR #1805): A suspension now starts on the day of the first game you miss, so the week before it is still yours.
- Your depth chart and game plan stay in your hands until the ban begins, and come back when it ends. (PR #1805)
- No interim head coach card for a suspension. (PR #1805)
- A conference suspension takes only the game days. (PR #1805)
- Gen 2: clubs stop drifting to three safeties, and undrafted rookies earn every place (PR #1797): In Open development careers, NFL clubs pick the men behind their starters like real ones do.
- An undrafted rookie has to prove himself before he gets the nickel job or a place in the tackle rotation. (PR #1797)
- Corners keep the third corner's job, so clubs no longer drift to three safeties over the years. (PR #1797)
- A better safety still wins the job when he really is better than the usual third safety. (PR #1797)
- Undrafted men can still become starters and Pro Bowlers. (PR #1797)
- Look at: your own veterans with expiring contracts in February. (PR #1791) the week before a suspended game. (PR #1805) your club's nickel back and its third safety a few seasons into an Open development career. (PR #1797)

## 0.2.1527 (31 Dec, shipped): block roster moves while you're suspended (PR #1803)
**TLDR:** A suspension now keeps you off roster moves, and your staff looks after what can't wait until you're back.
- Offers, cuts, releases, NIL and trades tell you why they're off and when you can again. (PR #1803)
- Your staff runs your roster during a longer ban and reports what it did. (PR #1803)
- Calls and deals on a clock are answered for you instead of running out. (PR #1803)
- NIL money stays yours. (PR #1803)
- Look at: a suspended coach's player menu. (PR #1803)

## 0.2.1526 (31 Dec, shipped): first downs gain what real ones do, so FBS teams face fewer third and 10s (PR #1764)
**TLDR:** First downs play like real ones: runs grind out 3 to 5 yards more often, and college teams find themselves in third and 10 less.
- Runners fight through contact and fall forward instead of stopping dead when they are hit. (PR #1764)
- Blockers have to win their man to move him, so a better line shows on the field. (PR #1764)
- Tosses and jet sweeps take longer to reach the edge, so fast defenses can run them down. (PR #1764)
- College offenses throw more quick screens and run-pass options on first down. (PR #1764)
- The Data section's expected yards and completions are measured again on the new games. (PR #1764)
- Look at: your first-down runs in the 2D view, and how often you face third and long. (PR #1764)
- Docs and tooling merged too, no game change: Who lasts: the full Open career world beside real careers (PR #1804).

## 0.2.1525 (31 Dec, shipped): let build, injuries and habits decide who lasts (PR #1782)
**TLDR:** You can now see who will last. A player's build, his injuries and how he looks after himself help decide how long his body holds up, so a future iron man can be spotted early.
- A new card on the player page, "How long he'll last", tells you what your doctors, your strength coach, his record and his build say. (PR #1782)
- Players who take care of their bodies hold up longer. It takes years to show. (PR #1782)
- Every season lost to injury since high school takes something off a man's last seasons. (PR #1782)
- Heavy men for their position tend to fade sooner, light ones later. Luck still decides the biggest part. (PR #1782)
- A prospect's medical notes now mention his build and his habits when they stand out. (PR #1782)
- Look at: the Overview tab of your oldest starters and of your best young back. (PR #1782)

## 0.2.1524 (31 Dec, shipped): agents quote believable money (PR #1801), gen 2: extra work counts most in the first two college years, so more juniors go in round one (PR #1795)
**TLDR:** 2 changes ship together. Agents now quote believable money when they turn down a pay cut. In careers with Open development, the best juniors now stand beside the best seniors, so more of them hear their names early in the draft. Get your young players working on their own from day one.
- Agents quote believable money (PR #1801): Agents now quote believable money when they turn down a pay cut.
- The number another club would pay sits close to your cap manager's read. (PR #1801)
- Some agents still talk their man up more than others. (PR #1801)
- Players whose pay really is above the market are now easier to talk down. (PR #1801)
- Gen 2: extra work counts most in the first two college years, so more juniors go in round one (PR #1795): In careers with Open development, the best juniors now stand beside the best seniors, so more of them hear their names early in the draft. Get your young players working on their own from day one.
- Film at night and work after practice teach a college player most in his first two years, and less from the third on. (PR #1795)
- From his third year on, the plays he runs decide more of his growth. (PR #1795)
- More third-year players go in the first round, and a few more late risers get drafted. (PR #1795)
- A college player's Development tab says when extra work pays most. (PR #1795)
- Look at: ask a veteran for a pay cut from his Contract talks screen. (PR #1801) His own hours, on a college player's Development tab. (PR #1795)

## 0.2.1522 (31 Dec, shipped): stop talks you start while suspended or on doctor's orders (PR #1800)
**TLDR:** While you're suspended or home on doctor's orders, you can no longer start the talks your acting head coach has, and the game says when you can again.
- Talks with players, staff and recruits wait until you're back, by the same rules as your meetings. (PR #1800)
- Each button tells you why and gives the date. (PR #1800)
- A game-day ban still leaves your week, and doctor's orders still leave your own calls. (PR #1800)
- Look at: a player's menu while you serve a suspension. (PR #1800)
- Docs and tooling merged too, no game change: The results of undrafted stars in standard careers (PR #1802).

## 0.2.1521 (31 Dec, shipped): let undrafted stars emerge in standard careers (PR #1792), transfers think about the year they would sit out (PR #1777)
**TLDR:** 2 changes ship together. Undrafted players can now grow into NFL starters and stars in standard careers. Look at how your late picks and undrafted men work, not only at where they were drafted. When the rules make a transfer sit out a season, he and every school now weigh that year before he moves, so college rosters look like the real ones in every era.
- Let undrafted stars emerge in standard careers (PR #1792): Undrafted players can now grow into NFL starters and stars in standard careers. Look at how your late picks and undrafted men work, not only at where they were drafted.
- A pro's work, his fit with his coaches and club and his mood now shape how good he gets. (PR #1792)
- For a few pros a year the game slows down, and they take a big step. (PR #1792)
- Two rookies who arrive alike can end up far apart after five seasons. (PR #1792)
- High picks who coast can fade, and hard workers can pass them. (PR #1792)
- Each position keeps its own ages: a receiver stays open to growth longer than a running back. (PR #1792)
- Transfers think about the year they would sit out (PR #1777): When the rules make a transfer sit out a season, he and every school now weigh that year before he moves, so college rosters look like the real ones in every era.
- A player who would have to sit thinks twice, and nobody moves just to sit out his last season. (PR #1777)
- He looks at the new school's depth chart as it will be when he can play. (PR #1777)
- Schools pay less for a player they can't use next fall, and keep looking for someone who can start now. (PR #1777)
- Before 2021 far fewer players change schools, as in real life. Today's transfer numbers stay at real. (PR #1777)
- A head job that is already open in the summer now tells you who left and why. (PR #1777)
- Look at: the undrafted men on your NFL roster after their second and third seasons. (PR #1792) rosters and careers from the 2010s in a newly built world. (PR #1777)

## 0.2.1519 (31 Dec, shipped): punish a skipped lift under your team rules (PR #1756)
**TLDR:** You can now punish a player who skips a lift, and it works: he shows up more. Set how strict you are on lifts under Rules.
- Lifts have their own line in your team rules, from off to strict. (PR #1756)
- When you hear that a player skipped a lift, a "Team rules" button opens his case on the spot. (PR #1756)
- Your strength staff handles the odd one and brings you the men who keep doing it. (PR #1756)
- A strict rule, a talk or a punishment means more lifts made, and more strength over the year. Some players listen better than others. (PR #1756)
- Other head coaches punish skipped lifts too. (PR #1756)
- Look at: People, then Rules, for your line on lifts and how many your team skips. (PR #1756)
- Docs and tooling merged too, no game change: Report: big extensions count like real ones (PR #1799).

## 0.2.1518 (31 Dec, shipped): make high school summer school count (PR #1783), ask for a pay cut from the contract menus (PR #1794), your coach, your way: ten attributes and the Headhunter (PR #1760)
**TLDR:** 3 changes ship together. Summer school now counts for high school players and recruits. Get a boy with a failed class to go, and it can clear him for the fall or for college. You can now ask a player to take a pay cut straight from his contract menus. You see what it frees before you ask. Plus 1 more below.
- Make high school summer school count (PR #1783): Summer school now counts for high school players and recruits. Get a boy with a failed class to go, and it can clear him for the fall or for college.
- A high school player who gives you his word goes to his state's own summer school, or skips it, by who he is. (PR #1783)
- He makes up the class he failed first. A pass lifts his GPA and can clear him to play in the fall where his state allows it. (PR #1783)
- A class he lost credit for by missing too much can be won back there too. (PR #1783)
- You can ask a recruit too. His counselor tells your staff how he goes. (PR #1783)
- A signee who is one core course short takes it at home after graduation and joins you once he passes. (PR #1783)
- His School tab shows the class, the days he missed and his mark. (PR #1783)
- Ask for a pay cut from the contract menus (PR #1794): You can now ask a player to take a pay cut straight from his contract menus. You see what it frees before you ask.
- Pick the new number and watch your cap room change. (PR #1794)
- Say yes to the confirm and his answer comes back at once. (PR #1794)
- If he names his own number, one press asks him at that figure. (PR #1794)
- College coaches see how much NIL money the cut frees. (PR #1794)
- Your coach, your way: ten attributes and the Headhunter (PR #1760): Your coach has ten attributes that each do one clear thing, and they grow from what you do yourself. Start as the Headhunter and win players away from bigger names.
- Ten attributes for every coach in the world, from Evaluation to Discipline. One more point is something you can feel, such as a read one point closer or trust half a week sooner. (PR #1760)
- First Call: good players want to play for you before you have called them, and every week some of them call you. (PR #1760)
- Not Signed Yet: a yes to somebody else doesn't stop you until he has signed. (PR #1760)
- Coach development, a new page under Your career: where you started, where you are today and what to do next to get better. (PR #1760)
- Playing a career already? Your coach carries over, and you can pick the archetype once. (PR #1760)
- Look at: a recruit with a low core GPA. Call him in spring and ask him to go to summer school. (PR #1783) a veteran's Contract talks screen, then "Ask for a pay cut". (PR #1794) Your career, then Coach development. (PR #1760)

## 0.2.1515 (31 Dec, shipped): college red zone throws: routes run to the goal line (PR #1786), your word to a star (PR #1789), summer classes take hours from a player's own football (PR #1790), and 2 more
**TLDR:** 5 changes ship together. Throwing near the goal line is as hard as in real football now, so the good quarterbacks stand out there. When your star asks for something and you say yes, it now counts. It goes on your promises, and he remembers whether you kept it. Plus 3 more below.
- College red zone throws: routes run to the goal line (PR #1786): Throwing near the goal line is as hard as in real football now, so the good quarterbacks stand out there.
- Receivers run their routes to the goal line instead of stopping a few yards short of it. (PR #1786)
- Coaches call more plays into the end zone, and more bootlegs that get the quarterback on the move. (PR #1786)
- Quarterbacks scramble around more near the goal and throw the ball away when nobody is open. (PR #1786)
- A few more drives end in a field goal, close to the real rate in college and the NFL. (PR #1786)
- Your word to a star (PR #1789): When your star asks for something and you say yes, it now counts. It goes on your promises, and he remembers whether you kept it.
- What he asks for fits his job: a receiver wants the ball, a quarterback wants to change plays at the line, a linebacker wants to blitz, a benched star wants his job back. (PR #1789)
- You see what a yes holds you to before you say it, and whether it breaks a promise to someone else. (PR #1789)
- It shows with your other promises, with how it stands and the day it's judged. Keep it or break it, his trust moves with it. (PR #1789)
- Your game plan stays as it was. You make it happen, or turn on the setting beside the promise. (PR #1789)
- Two promises on how you use one player now both stand. The newer one used to erase the other. (PR #1789)
- Summer classes take hours from a player's own football (PR #1790): Summer school now takes real hours from a college player's week. Players in class give up some of their own film and extra work, and players with a free summer pull a little ahead.
- A summer class takes about 30 hours a week, most of it from free time and some of it from football. (PR #1790)
- Driven players protect their football. Players who coast let it go first. (PR #1790)
- The weight room isn't touched, and it works the same for every college team. (PR #1790)
- His School tab says how many hours his classes take. In Open development his own hours on the Development tab show the reason. (PR #1790)
- Extensions count from day one (PR #1757): Extending your stars now works against the cap the way it does in the real NFL. The bonus starts counting the day you sign, and a big deal leaves room in the year you do it.
- A new extension spreads its signing bonus from this season on, not from next year. (PR #1757)
- Your player's current salary can turn into bonus with the deal, so his cap number can drop the day he signs. (PR #1757)
- New: an option bonus. Pay most of next year's salary as a bonus next spring, so the cap spreads it out. (PR #1757)
- Other clubs use the same tools to keep their stars when the cap is tight. (PR #1757)
- Later years of an extension carry less, so your future books look healthier. (PR #1757)
- Teams weigh how a man works when they pick who stays (PR #1793): Hard work now earns roster spots. When two players are close, college staffs and NFL clubs keep the one who puts in the work every day.
- NFL clubs weigh how a man works when they cut to 53, pick the practice squad and fill open squad places. (PR #1793)
- College staffs give a hard worker more patience, and less to a man who coasts, before they move on from him. (PR #1793)
- It only decides between players who are close: talent and starters are safe. (PR #1793)
- Your staff tells you when a man's work made the call, in its roster report and on the Cutdown screen. (PR #1793)
- Your own staff goes by what your people have found out about him. (PR #1793)
- Look at: your quarterback's snaps inside the 20 in the play log. (PR #1786) the next time a star closes your office door, read the line under the yes, then open your promises on the People page. (PR #1789) a player in summer school in June, on his School tab. (PR #1790)
- Docs and tooling merged too, no game change: Report: middling NFL starters through spring 2029 (PR #1798).

## 0.2.1510 (31 Dec, shipped): take a captaincy away for misconduct (PR #1784)
**TLDR:** You can now take a captaincy away from a player who broke the rules or got arrested, for one game or the season. He, his friends and the whole locker room react to how fair it was.
- When you rule on a captain, his captaincy is on the table too, alone or with a benching or suspension. (PR #1784)
- The game first tells you what it would come to, and only your next choice does it. (PR #1784)
- Take it over something small and you lose trust with him and the room. (PR #1784)
- He can earn it back with four clean weeks. His fellow captains may come and ask you for him. (PR #1784)
- Other head coaches do it too, about as rarely as real ones. (PR #1784)
- Look at: a discipline meeting with one of your captains, and Your rulings on the Rules tab. (PR #1784)

## 0.2.1509 (31 Dec, shipped): college coaches switch positions more in standard careers (PR #1788), NFL clubs draft each position like real ones (PR #1773), missed class can cost credit (PR #1781), and 2 more
**TLDR:** 5 changes ship together. College coaches in standard careers now move players to new positions about as often as real ones, and your own staff tells you whom it moved. A man stuck behind better players gets a new chance. NFL clubs now draft each position about as often as real clubs do, so more receivers hear their name called. Your draft board is lined up the same way. Plus 3 more below.
- College coaches switch positions more in standard careers (PR #1788): College coaches in standard careers now move players to new positions about as often as real ones, and your own staff tells you whom it moved. A man stuck behind better players gets a new chance.
- Coaches look at who is ahead of a player. Men who don't play are the ones who move; starters mostly stay put. (PR #1788)
- An edge rusher is no longer taken for a fast receiver: his speed is read for his size. (PR #1788)
- A player who moves keeps his weight that day, and his new position's program changes it over the years. (PR #1788)
- Your college staff's moves come to your inbox in one message each fall camp. (PR #1788)
- NFL clubs draft each position like real ones (PR #1773): NFL clubs now draft each position about as often as real clubs do, so more receivers hear their name called. Your draft board is lined up the same way.
- More receivers get drafted, and fewer players go early just because their position was graded high. (PR #1773)
- Every club weighs the positions by its own scouts' grades, so a run on one position means clubs really need it. (PR #1773)
- Clubs count the free agents still on the market before they decide what the draft has to fill. (PR #1773)
- Careers with Open development draft as before. (PR #1773)
- Missed class can cost credit (PR #1781): High schoolers who miss too much class can lose credit for it, and you hear about it while there is still time to help. Check your boys' School tab.
- Every state or school board has its own limit. In Texas it is a tenth of the days. (PR #1781)
- Your academic office writes to you when a boy gets close to the limit and again when he is past it. (PR #1781)
- He can make the hours up after school and on Saturdays, and a firm class rule or a word from you helps. (PR #1781)
- A boy who loses credit can take the class again at night or in the summer. Until then it can cost him games, his graduation or his place at college. (PR #1781)
- College coaches hear it about their own signees too. (PR #1781)
- Keep suspended coaches off the podium (PR #1787): A suspension now keeps your head coach away from the job, and your acting head coach steps in for the press and the meetings.
- No press conference for you while you are suspended. (PR #1787)
- Your acting head coach takes the meetings you are barred from. (PR #1787)
- Film and recruiting trips wait until you are back. (PR #1787)
- College, pro and high school suspensions each follow their own real rules. (PR #1787)
- Answer the NCAA in your own words (PR #1796): When your compliance director or an investigator needs an answer, you can now simply say it. One card shows what it does, and nothing happens until you confirm.
- "Report it", "we'll cooperate" or "we fight this" now count, in college, high school and NFL cases. (PR #1796)
- Say something unclear, like "I'll take care of it", and they ask what you mean. Nothing is decided on a guess. (PR #1796)
- The answers are beside the box too, each with what it leads to before you say it. (PR #1796)
- End the talk without an answer and they come back tomorrow, once. (PR #1796)
- Your class goals, a booster in the locker room, clinic invites and a few more meetings take your own words as well. (PR #1796)
- Look at: your inbox when fall camp opens, and the history on a moved player's page. (PR #1788) your draft board and the round-by-round results in April. (PR #1773) a high school player's School tab, "Class credit". (PR #1781)

## 0.2.1504 (31 Dec, shipped): your acting head coach meets the press while you're out (PR #1774), players take summer classes (PR #1767), keep the page name readable in the top bar (PR #1776), and 10 more
**TLDR:** 13 changes ship together. While you're home on doctor's orders, your acting head coach runs the team's day, press conferences included. College players on every team now decide for themselves whether to take summer classes, so more of your men stay on track for their degree without you asking. Plus 11 more below.
- Your acting head coach meets the press while you're out (PR #1774): While you're home on doctor's orders, your acting head coach runs the team's day, press conferences included.
- No press conferences to answer while you're out. (PR #1774)
- Your staff takes the team's meetings, and nobody thinks less of you for being home. (PR #1774)
- A meeting with your boss waits until you're back. (PR #1774)
- Players take summer classes (PR #1767): College players on every team now decide for themselves whether to take summer classes, so more of your men stay on track for their degree without you asking.
- A player goes to catch up on his degree, to join the summer workouts, or just to get ahead. (PR #1767)
- Freshmen and transfers on scholarship usually start in the summer. (PR #1767)
- Walk-ons pay their own way, so it depends on what the family can afford. (PR #1767)
- A player with trouble at home is more likely to stay away. (PR #1767)
- His School tab says how many classes he signed up for and why. (PR #1767)
- Keep the page name readable in the top bar (PR #1776): The top bar now keeps the name of the page you're on readable, also in a small window.
- The path, search box and next event shrink before the page's name does. (PR #1776)
- In a small window, search becomes an icon; click it or press ⌘K. (PR #1776)
- The buttons on the right no longer run off the edge. (PR #1776)
- Faster first screens after a start (PR #1769): The first player page, squad or game plan you open after starting the game appears about two seconds sooner. Nothing about the numbers changes.
- The first look at a player's projected test numbers after a start no longer makes you wait for a couple of seconds. (PR #1769)
- Your squad, squad needs, plays and plans and a player's Worth tab open just as quickly the first time. (PR #1769)
- Every projected number is exactly what it was before. (PR #1769)
- The projections still update after every change in your season. (PR #1769)
- Draft card: say what is behind a character concern (PR #1779): A character "Concern" in the draft room now tells you what is behind it.
- See whether it is his record, his temper, how he carries himself, or only talk. (PR #1779)
- A prospect's scouting file now marks only real worries. (PR #1779)
- Ordinary reads are no longer shown as warnings. (PR #1779)
- Make typed answers count when a player, a recruit or a family waits on you (PR #1772): Say it in your own words. When a player, a recruit or a family waits on your answer, what you type now counts just like the button.
- Tell a signee "I'll let you go" and he's free, or tell him no and he stays signed. (PR #1772)
- Answer your star's ask, name a captain or rule on a player in trouble by typing it. (PR #1772)
- Say "two games" and it's two games. (PR #1772)
- Offer a scholarship out loud to a family visiting campus. (PR #1772)
- A card always shows what your answer does first, and nothing happens until you confirm. (PR #1772)
- A calmer first month (PR #1775): Your first month in a new college job is calmer. You spend it on the people who matter most, and your staff takes the rest and tells you about it.
- Players who may leave are on one page. Your staff suggests who to see yourself, and you decide who gets his position coach. (PR #1775)
- Your staff takes the small meetings and calls, and writes you one note a day about them. (PR #1775)
- Nobody loses trust in you for having to wait in the first month. Your boss still expects you on time. (PR #1775)
- You can take any meeting back from your staff by opening it. (PR #1775)
- Prefer it all on your own desk? Choose Full when you start a career, or switch any day in Settings. (PR #1775)
- A yes to special teams now means something (PR #1762): When a player says he'll cover kicks, play through an injury or be at camp, he now really does it, if he's the kind of man who keeps his word.
- A starter who agrees to play special teams shows up on your kick units, and comes off them in a week he coasts. (PR #1762)
- A hurt player who promised to play through it goes if your medical staff clears him and he's tough enough. He won't be all the way himself. (PR #1762)
- Nobody plays on a concussion or a torn knee, whatever he promised. (PR #1762)
- A pro who gives you his word to report skips fewer voluntary workouts and is less likely to hold out. (PR #1762)
- His Development tab keeps count, and he remembers it in later talks. (PR #1762)
- Film that knows the position (PR #1770): Film now judges every player against others at his own position, so a good tackle's feet finally look good and a scout's praise tells you something about the man.
- Every skill on tape is read beside players at the same position, not one mark for everybody. (PR #1770)
- Recruits are read beside the class your level signs, and draft prospects beside the draft class. (PR #1770)
- Film questions about "our level" compare him with starters at his spot on your level. (PR #1770)
- Scouts' letters and reports name what truly stands out in him, good and bad. (PR #1770)
- Show the deal on the table and what you can promise in live talks (PR #1778): Negotiating by talking is easier to follow: your offer and his counter now sit side by side on the talk page. Try calling an agent and naming a number.
- An NFL contract talk shows your offer beside the agent's counter, line by line, with the rows you still disagree on in gold. (PR #1778)
- Below it you see what your offer costs against the cap each year and the room it leaves. (PR #1778)
- Trades, recruits' offers and staff deals get the same table once an offer is made. (PR #1778)
- When you talk with a player about his role, you see what you can promise a man at his position, and which promises he already has from you. (PR #1778)
- Click a promise to put the words in your box, then change the number to yours. (PR #1778)
- Quicker answers during live games (PR #1785): When you call plays yourself, the game gets to the next snap a little faster, most of all late in the game.
- Your answer at a stop now takes about half the work it did. (PR #1785)
- It counts for every stop: play calls, fourth downs, tries and the coin toss. (PR #1785)
- Every game still plays out exactly as before. (PR #1785)
- Middling starters find a club in March (PR #1780): Solid NFL starters now sign in the first weeks of free agency at real prices, so there are more useful men to bid on and fewer good ones left over in May.
- Every position has its own pay scale. A second receiver, a guard or a safety no longer costs like an edge rusher. (PR #1780)
- Clubs keep money for more than the first few signings, so the middle of the market moves in March. (PR #1780)
- Clubs with little room for next year can still sign a man for one season. (PR #1780)
- The biggest stars cost what they did. (PR #1780)
- Gen 2 careers play as before. (PR #1780)
- High school teams run as often as real ones, so passers are sacked as often as real (PR #1766): High school teams now run the ball as often as real ones, so your quarterback gets sacked about as often as a real high school passer.
- High school coaches call about 36 passes in every 100 plays, down from 42. (PR #1766)
- Passers go down about 1.6 times a game, down from 1.9. (PR #1766)
- Teams that fall behind still throw more, as real ones do. (PR #1766)
- High school defenses now start the week expecting the run. (PR #1766)
- Look at: the days after your doctor sends you home. (PR #1774) a player's School tab in June. (PR #1767) any player page with the window made narrow. (PR #1776)

## 0.2.1491 (31 Dec, shipped): teams weigh how a man works in free agency, trades, recruiting and the portal (PR #1759), player files that fit the man (PR #1771), standard careers: juniors hear the draft round they would really go in (PR #1749)
**TLDR:** 3 changes ship together. Hard workers are worth more everywhere now. Clubs and college staffs ask around about how a man works before they pay him, trade for him or give him a scholarship. A player's file now reads like the man in front of you, from high school kid to grown pro, and his comparison shows the whole name. Plus 1 more below.
- Teams weigh how a man works in free agency, trades, recruiting and the portal (PR #1759): Hard workers are worth more everywhere now. Clubs and college staffs ask around about how a man works before they pay him, trade for him or give him a scholarship.
- NFL clubs pay a man who works hard a little more, and one who coasts a little less. (PR #1759)
- A man's own team knows him best, so good workers are kept more often. (PR #1759)
- College staffs bid more for transfers with a good name in the building, and fight harder to keep their own. (PR #1759)
- Bad teams want hard workers most. A contender can carry a man who coasts. (PR #1759)
- Teams only know what people tell them, so they can be wrong. (PR #1759)
- Player files that fit the man (PR #1771): A player's file now reads like the man in front of you, from high school kid to grown pro, and his comparison shows the whole name.
- Pros no longer have boyhood lines about school, offers or recruiting on their file. (PR #1771)
- College families talk about his games, not his offers. (PR #1771)
- The "Plays like a young..." card shows the full name and team. (PR #1771)
- A comparison to a retired player no longer looks like a button. (PR #1771)
- Standard careers: juniors hear the draft round they would really go in (PR #1749): In a standard career, good juniors now hear the draft round they would really go in, so more of them leave early for the NFL, as real ones do.
- A junior's projected round no longer counts the players ahead of him who are going back to school. (PR #1749)
- More early entrants fill the draft, and more places open up on college rosters. (PR #1749)
- When a player leaves or stays, his notes give his own reason for that choice. (PR #1749)
- Careers with Gen 2 player development already worked this way and don't change. (PR #1749)
- Look at: free agency in March, and which of your hard workers other schools come after. (PR #1759) a free agent's scouting file, on the Character tab and the comparison card. (PR #1771) the notes and projected rounds of your best juniors in December. (PR #1749)

## 0.2.1488 (31 Dec, shipped): draft room: the character line agrees with what your staff noticed (PR #1761), open careers: high picks get time, and linemen, tight ends and corners age earlier (PR #1744), high schoolers' skipped classes count (PR #1758), and 3 more
**TLDR:** 6 changes ship together. A prospect's character line in the draft room now agrees with what your staff noticed about him. In Open development careers, NFL clubs give their high draft picks a real chance to play, and older linemen, tight ends and corners make room for younger men the way they do in real life. Plus 4 more below.
- Draft room: the character line agrees with what your staff noticed (PR #1761): A prospect's character line in the draft room now agrees with what your staff noticed about him.
- "Some questions" shows when your staff has a worry about him. (PR #1761)
- "What your staff noticed" lists real worries only, not ordinary traits. (PR #1761)
- "No concerns" means someone asked and nothing worrying turned up. (PR #1761)
- Open careers: high picks get time, and linemen, tight ends and corners age earlier (PR #1744): In Open development careers, NFL clubs give their high draft picks a real chance to play, and older linemen, tight ends and corners make room for younger men the way they do in real life.
- A club plays the man it took in the first three rounds for what it drafted him to be, until his snaps show what he is. (PR #1744)
- First-round picks who used to sit and never develop now get the snaps they learn from. (PR #1744)
- Tackles, guards, centers, tight ends and corners learn most in their first pro years and slow down earlier. (PR #1744)
- Quarterbacks, receivers, safeties and the other positions age as they did. (PR #1744)
- Careers with standard development play exactly as before. (PR #1744)
- High schoolers' skipped classes count (PR #1758): High school players who skip class now pay for it, in their grades, on Friday nights and at signing time. Your rules and your word can get them back in their seats.
- Every high school player has his own attendance each semester, on his state's real school year. Seniors skip the most. (PR #1758)
- Skipped days lower his grades, can fail him at the next grade check during the season, and can cost a senior his scholarship. (PR #1758)
- A firm class rule, a talk or a punishment gets most boys back to class. Boys who listen to you change more. (PR #1758)
- Teachers tell you about a skipped class only when it really happened. (PR #1758)
- It works the same for every other high school team, so a recruit's grades tell you more about him. (PR #1758)
- Live talk: keep it readable in narrow windows (PR #1765): Live talks stay readable in a small window: the conversation keeps a wide column of its own.
- The talk and the box you type in stay in view while you scroll the rest beside it. (PR #1765)
- What the talk stands at, and your ideas, sit next to the conversation. (PR #1765)
- Clicking a tab about him no longer jumps you back to the top. (PR #1765)
- Captains are voted once camp is behind them (PR #1763): Teams vote for captains at the end of camp now, as real ones do, so your captains are men who will be there for the opener.
- College teams vote about a week and a half before their first game. NFL teams vote in the week of theirs, once the roster is set. (PR #1763)
- Last season's captains who are back lead the room through camp. (PR #1763)
- A player badly hurt in camp is no longer voted captain. (PR #1763)
- Your calendar shows the day of the vote, and your inbox brings you the names. (PR #1763)
- If you promised a player he'd be a captain, he waits for the vote before he judges you. (PR #1763)
- Pay cuts count (PR #1755): Ask a player or a coach to take less money, and when he agrees his deal really changes. Try it on a veteran who makes more than he's worth.
- An NFL player's pay for the year comes down and your cap space goes up. (PR #1755)
- Give him guaranteed money or incentives to get him to a yes. (PR #1755)
- A college player who agrees plays for less from the next 1 July, and you can hand that money to someone else. (PR #1755)
- Ask without a number and he names his own. (PR #1755)
- A player whose money is guaranteed, or who would get as much elsewhere, tells you no and why. (PR #1755)
- Look at: the Medical tab of a prospect's file in the draft room. (PR #1761) your club's rookies on the depth chart in an Open development career. (PR #1744) a high school player's School tab, and the class rule under Team rules. (PR #1758)

## 0.2.1482 (31 Dec, shipped): college and NFL red zones finish like real ones (PR #1746)
**TLDR:** Red zones play like real ones: more drives stall near the goal, and field goals matter again.
- Safeties and corners come up as the field gets short, so long runs inside the 20 are rarer. (PR #1746)
- Offenses call different passes near the goal: corners, outs and drags instead of quick throws all the time. (PR #1746)
- Receivers cut their routes short near the goal line instead of running to midfield depth. (PR #1746)
- Quarterbacks hold the ball for an open man before they force a tight throw, so there are more sacks near the goal. (PR #1746)
- College coaches run more on second and third down down there, as real ones do. (PR #1746)
- Look at: your next first and goal, and how the defense lines up from the 15 in. (PR #1746)

## 0.2.1481 (31 Dec, shipped): make agreed summer school earn credits (PR #1748), film tells you who keeps his head (PR #1752), answer staff ideas in your own words (PR #1751), and 2 more
**TLDR:** 5 changes ship together. Ask a college player to go to summer school and his yes now earns him real credits. Try it on someone behind on his hours. Your film room now judges a player's character fairly, so you can tell the calm, tough and disciplined ones from the rest. Watch two players with the same grade and compare what the tape says about them. Plus 3 more below.
- Make agreed summer school earn credits (PR #1748): Ask a college player to go to summer school and his yes now earns him real credits. Try it on someone behind on his hours.
- He takes one class in each of two summer sessions, up to 6 hours toward his degree. (PR #1748)
- Whether he signs up and shows up depends on the man and on how he meant it. (PR #1748)
- His hours and grades count before fall camp, when it is settled who can play. (PR #1748)
- Your academic staff tells you if he didn't sign up, and how his summer went. (PR #1748)
- Tell him in June or July and he joins the session still to come. (PR #1748)
- Film tells you who keeps his head (PR #1752): Your film room now judges a player's character fairly, so you can tell the calm, tough and disciplined ones from the rest. Watch two players with the same grade and compare what the tape says about them.
- Composure, discipline and toughness are compared with players at his position who are as good as he is. So are concentration, competitiveness and physicality. (PR #1752)
- Before, nearly everybody looked bad at them, stars too. Now a warning on tape means something. (PR #1752)
- Film questions such as "Does he play hard when the ball goes away?" and "Does he hang in the pocket?" give fair answers. (PR #1752)
- Scouts' letters and the combine follow-up question use the same fair comparison. (PR #1752)
- Answer staff ideas in your own words (PR #1751): Answer your staff in your own words and it happens. Tell your trainer "Yes, rest him" and he sits this week.
- Ideas your staff brings you can now be settled by typing: resting a player, starting a young one, your coordinator's change to the plan. (PR #1751)
- It works in the reports of your first days too: who calls the commits, who talks to the players who may leave, study hall, and which coaches you keep. (PR #1751)
- One card shows what your answer does before it happens, and nothing changes until you confirm it. (PR #1751)
- Asking a question or thinking out loud settles nothing. (PR #1751)
- Your trainer now accepts that playing a cleared man is your call. (PR #1751)
- Name captains who play the season (PR #1754): Your team's captains are now men who play that season.
- A player ruled out for grades or sitting out as a transfer is no longer voted captain. (PR #1754)
- Neither is a man hurt or suspended for the season. (PR #1754)
- A short injury or a short suspension keeps nobody off. (PR #1754)
- If you promised such a man a captaincy, you can still name him. (PR #1754)
- Screens keep up with the season (PR #1753): Player projections and level ratings now keep up as your players grow, and each career shows only its own numbers.
- Where a player is heading updates once fall camp growth lands. (PR #1753)
- Projected test numbers do the same. (PR #1753)
- How a rating compares with his level is read fresh each day. (PR #1753)
- Loading another career or an older save no longer shows numbers from the one before. (PR #1753)
- Look at: His word to you on his Development tab, and the School tab over the summer. (PR #1748) the film room, on any player you're thinking about signing. (PR #1752) the next time your trainer wants a player rested, just tell him yes or no. (PR #1751)

## 0.2.1476 (31 Dec, shipped): draft room says when nobody has asked (PR #1750)
**TLDR:** In the draft room, "No concerns" on a player's card now means your staff looked into him and found nothing. If nobody has asked, it says so.
- A man only watched on film or timed reads "Not read yet" for character. (PR #1750)
- A school call, interview, visit or background check gets you a real answer. (PR #1750)
- Worries your club has heard or found on his record still show. (PR #1750)
- Look at: the draft room, a player's card, Medical tab. (PR #1750)

## 0.2.1475 (31 Dec, shipped): free agents ask what clubs would pay, and the depth chart decides who starts (PR #1747)
**TLDR:** NFL jobs change hands more like in real life. Good free agents sign in March, and old backups no longer walk into a starting job in August so easily.
- A free agent asks for what clubs would really pay him, and comes down quickly when nobody calls. (PR #1747)
- Clubs no longer mark an older free agent down twice for his age. (PR #1747)
- At every position your club's depth chart now decides who starts, not only who dresses. (PR #1747)
- Men past 30 with a job stay at their club far more often. (PR #1747)
- When a club drafts a quarterback in round one, last year's starter has no head start on him. (PR #1747)
- Value tables measured again: FBS, FCS, NFL, HS on engine fd9ef43 [skip ci]
- Look at: free agency in March, and the depth charts of AI clubs at safety and receiver. Gen 2 careers are unchanged. (PR #1747)
- Docs and tooling merged too, no game change: Good starters signed: NFL points a game in the report (PR #1745).

## 0.2.1474 (30 Dec, shipped): college staffs weigh who is ahead of a player before they move him (PR #1740)
**TLDR:** College players in Open development careers now change position when it gets them on the field, all career long.
- College coaches look at who is ahead of a player before they move him, so buried players get a new spot and starters stay put. (PR #1740)
- The moves keep coming in later seasons instead of drying up after five years. (PR #1740)
- Edge rushers no longer turn into slow, heavy receivers. (PR #1740)
- A player who moves keeps his weight that day, and his new position's program changes it over the years. (PR #1740)
- Look at: the August message from your staff that names the players it moved. (PR #1740)

## 0.2.1473 (30 Dec, shipped): a new NFL expansion club starts with a normal cap; report on starters signed in March (PR #1743)
**TLDR:** A new NFL expansion club now starts with a normal salary cap.
- Before, it brought along two years of cap room from before it played, almost three times the cap. (PR #1743)
- It could outbid every other club in its first spring. (PR #1743)
- It now builds with the same cap as everyone else. (PR #1743)
- Look at: a new club's cap page in its first March. (PR #1743)

## 0.2.1472 (30 Dec, shipped): pocket Presence wins you games (PR #1742)
**TLDR:** A quarterback with real pocket presence now makes your offense better. Look for one if your line leaks.
- He reads how long he has before the rush gets there, so he stays in a good pocket and moves only when he must. (PR #1742)
- He slips the man who gets to him far more often than a passer who panics. (PR #1742)
- He no longer throws plays away he still had time for. (PR #1742)
- A passer with poor pocket presence bails from men who aren't coming and gets caught by those who are. (PR #1742)
- Look at: your quarterback's Pocket Presence on the Attributes tab, and his sacks under pressure. (PR #1742)

## 0.2.1471 (30 Dec, shipped): gen 2 fine-tuning, round two: the report and its tools (PR #1741)
**TLDR:** Gen 2 fine-tuning, round two: the report and its tools

## 0.2.1470 (30 Dec, shipped): NFL clubs find the room for good starters in March (PR #1739)
**TLDR:** NFL free agency moves in March now. Clubs write contracts the way real ones do, so they can afford good starters in the first days instead of in May.
- New long deals come with a big signing bonus and a small first-year salary, so they count about half their yearly price on this year's cap. (PR #1739)
- Clubs restructure contracts in March to make room for a starter they want. (PR #1739)
- Clubs look at next year's cap before they sign a long deal. (PR #1739)
- An agent's first offer to you is written the same way. (PR #1739)
- Look at: the cap hits of a deal you're offered, year by year. (PR #1739)

## 0.2.1469 (30 Dec, shipped): test: a commitment's letter may be the day's list (PR #1738)
**TLDR:** Test: a commitment's letter may be the day's list

## 0.2.1468 (30 Dec, shipped): college teams convert third downs more like real ones (PR #1737)
**TLDR:** College offenses stay on the field longer. Coaches throw on third and long the way real ones do, and a surprise run there finally finds room.
- College teams convert more third downs, close to the real rate, so drives last longer. (PR #1737)
- Coaches call far fewer hopeless runs on third and long. (PR #1737)
- A defense that is sure you will pass drops back first, so a draw or a handoff on third and long catches it leaving. (PR #1737)
- It works against you too: rush the passer and drop everyone, and a good back can punish it. (PR #1737)
- Look at: call a run on third and 8 and watch the linebackers. (PR #1737)

## 0.2.1467 (30 Dec, shipped): clubs keep and trust the good quarterback they have (PR #1736)
**TLDR:** NFL clubs hold on to their good starters and stop drafting over a good quarterback. Every spring now looks more like a real one.
- Clubs keep the starter they can't replace. More good players re-sign at every position, most of all at tackle, guard, corner and safety. (PR #1736)
- When cap room is tight, a club can give its own starter a deal with a low first year, as you already could. (PR #1736)
- Clubs weigh a cut by the money it really saves, so fewer stars are let go for small change. (PR #1736)
- A club looks at how its quarterback has played before it drafts another, not only at how good he is thought to be. The mock drafts do too. (PR #1736)
- Clubs that need a quarterback now take one early about as often as real clubs do. (PR #1736)
- Look at: who re-signs before free agency opens, and which clubs take a quarterback in round one. (PR #1736)

## 0.2.1466 (30 Dec, shipped): who a junior is decides whether he leaves early (PR #1734)
**TLDR:** In Open development careers more good juniors now leave early for the draft, and it depends on who they are. Get to know yours before December.
- A junior now hears the round he would really go in, counting only the men who will be in the draft. (PR #1734)
- Ambition, ego and money pull a man toward the league. Loyalty, trust in his coaches, school and belief in another year hold him. (PR #1734)
- A competitor whose team just missed a title may come back to finish the job. (PR #1734)
- Ask him about the draft and he tells you his real reason. The news and his quotes give the same one. (PR #1734)
- Turn him in a stay-or-go talk and he says it was your word that decided it. (PR #1734)
- Look at: a live talk with one of your draftable juniors in late December. (PR #1734)

## 0.2.1465 (30 Dec, shipped): let college coaches switch positions more in Open development (PR #1733)
**TLDR:** In Open development careers, college coaches try players at new positions more often. Your staff tells you whom it moved.
- A player who fits another position a little better now gets moved there. (PR #1733)
- Staffs still rarely send a man back to a spot he came from. (PR #1733)
- One inbox message names everyone your staff moved. (PR #1733)
- Look at: your inbox when fall camp opens. (PR #1733)

## 0.2.1464 (30 Dec, shipped): college football at college speed (PR #1735)
**TLDR:** College games now have as many plays, drives and points as real ones, and a fast offense really feels fast. Check how quickly your next opponent snaps the ball.
- College teams run about three more plays a game, with one more point to show for it. (PR #1735)
- Every coordinator has his own tempo. The fastest teams snap it about eight seconds sooner than the slowest. (PR #1735)
- The clock starts again after a college player runs out of bounds, as it does in real life, except late in a half. (PR #1735)
- College teams with a lead drain the clock more and more as the fourth quarter goes on. (PR #1735)
- Seasons before 2008 play by the clock rules of their time. (PR #1735)
- Look at: the tempo line of a new coordinator before you hire him, and how many snaps a hurry-up team gets. (PR #1735)

## 0.2.1463 (30 Dec, shipped): his word on class counts (PR #1732)
**TLDR:** When a college player tells you he'll go to class or see a tutor, he now really does it, or doesn't, and you can see which. His grades follow.
- A yes to going to class gets him to class more, as far as he is a man who keeps his word. (PR #1732)
- A tutor lifts this term's grades, most for a player who is behind. Study hall counts too. (PR #1732)
- Your staff keeps the sheet: days of class, tutoring sessions, and whether he kept his word. (PR #1732)
- He remembers it in later talks, and what you promised him for it can hang on it. (PR #1732)
- Stopping to talk about his classes now gets him to class more. (PR #1732)
- Look at: a college player's Development tab, Progress, "His word to you", after you ask him to go to class. (PR #1732)

## 0.2.1462 (30 Dec, shipped): the pocket holds like a real one (PR #1731)
**TLDR:** NFL quarterbacks get a real one's time to throw, so deep routes have time to open and your line's work shows. Give your passer a deep concept and watch it develop.
- Quarterbacks drop to a real depth and stand in the pocket instead of drifting into the rush. (PR #1731)
- Pass rushers have to win, get there and drag him down. A strong or slippery quarterback can fight on for a second and still get the ball out. (PR #1731)
- NFL sacks fall to the real number, and most of them now come late in the play instead of right after the snap. (PR #1731)
- Quarterbacks scramble about as often as real ones, and look downfield on the move before they check it down. (PR #1731)
- Defensive ends can stay home on a bootleg if they read it. (PR #1731)
- Look at: an NFL game in the 2D view, with your line against a strong edge rusher. (PR #1731)

## 0.2.1461 (30 Dec, shipped): make distance and the home state pull on recruits as in real life (PR #1730)
**TLDR:** Distance now matters all the way across the country in recruiting. Stars from your own state are no longer yours by default, and a kid 2,000 miles away is a real long shot.
- Interest keeps falling past 1,000 miles, so a Florida recruit no longer sees Oregon the way he sees Oklahoma. (PR #1730)
- Top recruits leave their home state about as often as in real life. (PR #1730)
- Your coaches build a bond faster with recruits they can drive to, wherever the state line runs. (PR #1730)
- Transfers care more about being near home again and less about which state it is. (PR #1730)
- The miles on recruit and portal screens now run from his town to your campus. (PR #1730)
- Look at: a five-star from your state and one from across the country, side by side in Find recruits. (PR #1730)

## 0.2.1460 (29 Dec, shipped): NFL veterans play as long as real ones at edge, and learn early at most positions (PR #1729)
**TLDR:** Good veterans in the NFL now play on as long as real ones, so a star edge rusher of 32 stays a problem for your tackles.
- A veteran decides whether to go on by where he stands at his position, so starters keep playing and men without a job hang it up. (PR #1729)
- Edge rushers of 31 and older play about half more than before, close to real ones. (PR #1729)
- Running backs, receivers, tight ends, linebackers, corners and safeties learn the pro game in their first two or three seasons, so your rookies pay off sooner. (PR #1729)
- Older players at those spots no longer keep learning like rookies. (PR #1729)
- Value tables measured again: FBS, FCS, NFL, HS on engine ce074fa [skip ci]
- Look at: your club's edge rushers over 30 after the Super Bowl, and the growth of last year's draft picks. (PR #1729)

## 0.2.1459 (29 Dec, shipped): college teams look like the places they recruit from (PR #1723)
**TLDR:** College teams now look like the places they recruit from. A school in the Delta, one in Iowa and one in Utah no longer end up with the same locker room.
- A player's background now fits his own hometown, not just his state. (PR #1723)
- Walk-ons mostly come from the school's own state and nearby, as they do in real life. (PR #1723)
- Scholarship recruiting works as before. (PR #1723)
- Look at: the hometowns of the walk-ons on your roster. (PR #1723)

## 0.2.1458 (29 Dec, shipped): passes get there in time (PR #1728)
**TLDR:** Passing looks and feels right at every level: more throws are caught, short ones above all, and tight coverage finally makes a catch hard.
- Quarterbacks complete about three more passes in every 100, right around real life in high school, college and the pros. (PR #1728)
- The ball leaves the hand and arrives as fast as it does on Sundays, so defenders have less time to close on an open receiver. (PR #1728)
- Flat routes are caught at the line again, so the quick game works as an easy completion. (PR #1728)
- A receiver with a man on him drops or loses far more balls, so separation and good route runners matter more. (PR #1728)
- Receivers tuck the ball before they run, and laying out for one costs them their feet unless they have great body control. (PR #1728)
- Look at: your quarterback's completion percentage and short passing after a few games. (PR #1728)

## 0.2.1457 (29 Dec, shipped): a class rule or a warning gets a player back to class (PR #1725)
**TLDR:** You can now get a player back to class: a strict class rule, a warning or a punishment really changes how often he goes.
- A stricter class rule keeps your players in class more, and a loose one lets them drift. (PR #1725)
- A warning works best on a coachable player who trusts you, and hardly at all on one who has stopped listening. (PR #1725)
- Words wear off: talk to him again and again with nothing behind it and he stops hearing it. (PR #1725)
- Sitting a starter gets his attention even when he doesn't care what you say. (PR #1725)
- Every other college team works the same way. (PR #1725)
- Look at: the class rule under Team rules, which now shows how many days your players have skipped, and the "Going to class" line on a player's page after you warn him. (PR #1725)

## 0.2.1456 (29 Dec, shipped): gen 2 fine-tuning: 40 worlds against real careers (tools and report, no size changes) (PR #1727)
**TLDR:** Gen 2 fine-tuning: 40 worlds against real careers (tools and report, no size changes)

## 0.2.1455 (29 Dec, shipped): tougher throws into the end zone (PR #1726)
**TLDR:** Throws into the end zone are now a real fight: defenders hold the goal line, and your receivers have to win the ball.
- Safeties near the goal line stay in front of your receivers and let the end line cover what is behind them. (PR #1726)
- Fades drop by the sideline, where only your man can get them, and passers lift the ball over a defender who stands in the way. Tall receivers and good jumpers win more of those. (PR #1726)
- A defender between the passer and the receiver now matters more than one trailing him, all over the field. (PR #1726)
- Throws to a covered man miss more often, and an open man gathers in more balls that are off target. (PR #1726)
- Fewer trips inside the 20 end in a touchdown, at every level. (PR #1726)
- Look at: a drive that gets inside the 10 in the 2D view, and which receivers win the fades. (PR #1726)

## 0.2.1454 (29 Dec, shipped): draft fewer first-round quarterbacks (PR #1718)
**TLDR:** NFL clubs with a star quarterback stop drafting another one in the first round, so first-round picks go to clubs that need one.
- Coaches now see every player on their club, those who left college early too. A quarter of the league was missing from their advice. (PR #1718)
- At your NFL club your staff's roster advice now covers those players as well. (PR #1718)
- A good quarterback of 31 to 34 no longer makes his club look for a new one. From 35 it does. (PR #1718)
- Clubs that are set at quarterback now draft a backup in the late rounds, as real clubs do. (PR #1718)
- Look at: the first round of an NFL draft, and your staff's roster calls at an NFL club. (PR #1718)

## 0.2.1453 (29 Dec, shipped): skipped classes cost a college player his grades (PR #1724)
**TLDR:** Skipping class now has real consequences in college: a player who cuts class gets worse grades that term, on your team and on everyone else's.
- Every college player has a class attendance record for the term, shown on his page. (PR #1724)
- Days he skips past what is normal for him pull his term's grades down, and a bad enough term can cost him eligibility. (PR #1724)
- Players with trouble at home, a low mood or a poor work ethic skip more, so checking in on them matters more. (PR #1724)
- When your academic adviser says a player skipped class or study hall, he really did. (PR #1724)
- Class and study hall rule breaks now only happen to players who skipped. (PR #1724)
- Look at: a player's grades on his page during a term, and the "Going to class" line. (PR #1724)

## 0.2.1452 (29 Dec, shipped): a lift you see him skip is a lift his training doesn't have (PR #1722)
**TLDR:** Attendance is real now. When you see a player skip a lift, his training really misses it, and so does a skip nobody noticed.
- Every player has one attendance record a week, and his strength, his readiness and what your staff sees all come from it. (PR #1722)
- He can also be late to a lift or go through the motions, which costs part of it. (PR #1722)
- Trouble at home makes a player miss more and costs him real strength, so checking in on him matters. (PR #1722)
- Your strength staff's summer notes now name players who really missed sessions. (PR #1722)
- Every other team plays by the same rule, and the league as a whole stays as strong as before. (PR #1722)
- Look at: the stop card on a lifting day, and Training. (PR #1722)

## 0.2.1451 (29 Dec, shipped): lifting builds real strength (PR #1721)
**TLDR:** The weight room now builds real strength at every position, legs included. How hard your players lift decides who gets stronger.
- Squats and leg work raise leg strength for everybody, from tackles to kickers. (PR #1721)
- Quarterbacks, receivers, corners, safeties, kickers and punters now get stronger through the lifting they do, week by week, instead of all at once in August. (PR #1721)
- A strength focus now works at every position and gets its time in the weight room, winter and summer included. (PR #1721)
- Skipped lifts and a lighter weight room now cost strength at every position. Extra lifting pays. (PR #1721)
- The average player gets as strong as before. (PR #1721)
- Value tables measured again: FBS, FCS, NFL, HS on engine e168caf [skip ci]
- Look at: Training, then a player's Development tab with a strength focus. (PR #1721)

## 0.2.1450 (28 Dec, shipped): room to run after the catch (PR #1716)
**TLDR:** Receivers get to run after the catch now. A defender has to reach your man before he can bring him down, so short passes turn into real gains.
- A defender a step or two away no longer drops a receiver the moment he catches the ball. (PR #1716)
- Passes gain about what they do in real football, at every level. (PR #1716)
- Your quick receivers get the most out of it, and so do defenders who close fast and tackle well. (PR #1716)
- Coaches call plays and pick coverages with the new passing game in mind. You will see more man coverage in the NFL. (PR #1716)
- Look at: yards after the catch on your slot receiver's page after a game or two. (PR #1716)
- Docs and tooling merged too, no game change: Stop the Mac builds failing on a broken pipe (PR #1720).

## 0.2.1449 (28 Dec, shipped): keep the press conference after a late game (PR #1719)
**TLDR:** Late games out West now keep their postgame press conference in front of you before the day ends.
- The final screen lists the press conference after a late kickoff in Pacific or Mountain time. (PR #1719)
- "Finish the day" warns you before it would skip it. (PR #1719)
- In Mountain time, a coordinator's morning-after meeting waits for you. (PR #1719)
- Look at: the final screen after a 7:30 PM game out West. (PR #1719)

## 0.2.1448 (28 Dec, shipped): draw race from every spot a player may end up at, and make snapping a craft (PR #1714)
**TLDR:** Rosters look more like real ones: who plays quarterback, tight end and defensive back now matches real college football more closely.
- A player's name and face now go with every position he could end up at, not only the one his body suited at 14. (PR #1714)
- Long snappers are boys who have worked at snapping for years, and the snapping camps find them among those. (PR #1714)
- Nothing about how good a player is, or how anyone rates him, depends on it. (PR #1714)
- A team's news page no longer shows another school's news: Western Michigan's stories stay off Michigan's page. (PR #1714)
- Look at: any college roster in a new world. (PR #1714)

## 0.2.1447 (28 Dec, shipped): let young tackles take over jobs in standard careers (PR #1717)
**TLDR:** Young offensive linemen now take over jobs in standard careers, instead of waiting behind men of 33 who never slowed down.
- Tackles, guards and centers learn the pro game in their first few seasons and are at their best at about 25 to 28. (PR #1717)
- They start to slow down around 30, as the men they block do, not at 32 or 33. (PR #1717)
- Fewer linemen of 31 or older start, so a tackle you draft has a real road to the job. (PR #1717)
- An old lineman who loses his job rarely wins it back. (PR #1717)
- Open development careers are unchanged. (PR #1717)
- Look at: the age of your starting tackles, and whether the next one is on your roster. (PR #1717)

## 0.2.1446 (28 Dec, shipped): one mistake no longer ruins a draft (PR #1715)
**TLDR:** College players with a suspension on their record now fall about as far in the draft as real ones do, not off the board.
- A one-game suspension costs a mid-round prospect about 25 picks. It used to cost him close to a hundred. (PR #1715)
- What he did, how many games he sat and how long ago it was all count. A dismissal still costs the most. (PR #1715)
- Clubs differ: a bold general manager takes the risk a careful one passes on. (PR #1715)
- A player's draft card tells you how many places the trouble on his record costs him. (PR #1715)
- Your saves keep working; the next draft in your career already uses it. (PR #1715)
- Look at: the draft card on the page of a prospect who was suspended in college. (PR #1715)

## 0.2.1445 (28 Dec, shipped): let first-round quarterbacks play in standard careers (PR #1709)
**TLDR:** First-round quarterbacks now get their chance: they start early, take a clear step in their second season, and old starters finally slow down.
- A quarterback drafted high usually plays right away, unless a star is in front of him. (PR #1709)
- His first pro seasons teach him most, so you see early what you have. (PR #1709)
- Quarterbacks stay in their prime into their early thirties and fade from about 34. (PR #1709)
- The depth chart's quarterback is the one who plays. (PR #1709)
- A club that just drafted its quarterback gives him time and doesn't draft another right away. (PR #1709)
- Look at: your young quarterback's second season. (PR #1709)

## 0.2.1444 (28 Dec, shipped): the test league draws from many classes, and the engine's baseline (PR #1713)
**TLDR:** _Generated by Claude Code_

## 0.2.1443 (28 Dec, shipped): linebackers get drafted (PR #1711)
**TLDR:** In Open development careers, clubs now see how much a college player has really played, so good linebackers no longer slip through the draft.
- Three-year college starters at linebacker go where they belong, and men who hardly played wait longer. (PR #1711)
- Every position's playing time counts by what games show it is worth. (PR #1711)
- Players, ratings and saves stay as they are; the next draft in your career already uses it. (PR #1711)
- Look at: your draft board in the spring, linebackers first. (PR #1711)

## 0.2.1442 (28 Dec, shipped): the star who needs the ball (PR #1710)
**TLDR:** Some stars pout when the ball doesn't come. You can now call one for him, have a word on the sideline, or stick to your plan and see who he really is.
- A receiver, tight end or back with a big ego and little professionalism works less for his teammates the longer he waits for a ball. Most players never do. (PR #1710)
- He comes to you on the sideline while your defense is out there, with how long he has waited and what your staff would do. (PR #1710)
- A ball gives you all of him back, a word some of it for a shorter while. It always wears off: next week he's the same man. (PR #1710)
- Other teams' coaches deal with their own stars in their own way. (PR #1710)
- The game feed says it when your bench can see it, and why. (PR #1710)
- Look at: the sideline card in a live game when your top receiver hasn't seen a ball for a quarter. (PR #1710)
- Docs and tooling merged too, no game change: Four-stars at junior colleges: read a class with its luck, and all classes together (PR #1712).

## 0.2.1441 (28 Dec, shipped): one seed builds one world on every machine (PR #1708)
**TLDR:** The same seed now builds exactly the same world on every computer, your Mac included. Share a seed and you share the world.
- A seed gives the same players, coaches and history on a Mac, on Linux and on any chip. (PR #1708)
- Your saves and finished worlds load as before. (PR #1708)
- A seed you used before now builds a new world, with the same realism. (PR #1708)
- Look at: start a new world from a seed you like and note it down to use again. (PR #1708)

## 0.2.1440 (28 Dec, shipped): find out who he really is (PR #1707)
**TLDR:** Two players with the same grade can be very different men, and now your staff can tell you. Open a player's scouting file and read the two new lines on his Character tab.
- Away from the ball: how hard he goes when the play isn't for him. Film shows it. (PR #1707)
- In the week: how he works from Monday to Friday. Film never shows it, so send a scout to his school, call his position coach or interview him. (PR #1707)
- When nobody knows yet, the line says who would, with the button to ask. (PR #1707)
- New calls: a prospect's position coach, and the coaches a pro or a transfer had before. (PR #1707)
- Other NFL teams weigh it on their draft boards too, and weak teams want hard workers most. (PR #1707)
- Look at: a prospect's scouting file, Character tab. (PR #1707)

## 0.2.1439 (28 Dec, shipped): receivers run routes at a real pace (PR #1706)
**TLDR:** Deep routes now take as long to develop as they do on Sundays, so protection, timing and a quick release matter more.
- A receiver is about 14 yards downfield after three seconds on a go route. He used to be at 20. (PR #1706)
- Far fewer receivers run free. In the NFL it now happens about as often as in real games. (PR #1706)
- When his ball is in the air a receiver opens up and runs for it, and the quarterback leads him to that spot. (PR #1706)
- Tacklers come under control instead of flying in, so a good cut buys yards. (PR #1706)
- Coordinators call games from fresh numbers, with man and zone at their real share. (PR #1706)
- Look at: any game in the 2D view, and watch the deep routes. (PR #1706)

## 0.2.1438 (28 Dec, shipped): college men who will be drafted leave for the NFL again (PR #1703)
**TLDR:** College stars leave for the NFL when they should again. Expect younger draft classes and more 21- and 22-year-old rookies on the field.
- A junior who hears he will be drafted mostly goes, even when his school pays him well. (PR #1703)
- NIL money still keeps the fringe prospect in school. (PR #1703)
- A senior close to his degree counts it when he decides whether to leave. (PR #1703)
- NFL rookies arrive younger, so they have more years ahead of them. (PR #1703)
- Look at: your own juniors on draft boards in December, and what they decide in January. (PR #1703)

## 0.2.1437 (27 Dec, shipped): the old staff's mess stays theirs (PR #1705)
**TLDR:** Take over a program with an open NCAA case and you answer only for what happens under you.
- If the staff before you lied to the investigators about their own time, that is on the coach they worked for. (PR #1705)
- You no longer get suspended, or fired before your first game, for a cover-up you had no part in. (PR #1705)
- What you do yourself still counts: lie to the investigators and it is yours. (PR #1705)
- The case and its penalties on the program still come with the job. (PR #1705)
- Look at: a college job whose file names an open NCAA case. (PR #1705)

## 0.2.1436 (27 Dec, shipped): clearer player types (PR #1704)
**TLDR:** New players have clearer personalities: the ones who work hard all week usually play hard too. Look for the men who are both, and for the talented ones who are neither.
- A boy's work ethic and his Motor now go together a bit more, at every position. (PR #1704)
- Exceptions stay: you will still meet a man who works all week and coasts on Sunday, and the other way round. (PR #1704)
- In Open development careers the work a man puts in on his own builds his Motor, and his Development tab tells you when he does more or less than most. (PR #1704)
- It is for new players only. Nobody in your save changes, so the world fills with clearer types over the years. (PR #1704)
- Value tables measured again: FBS, FCS, NFL, HS on engine da6bfe3 [skip ci]
- Look at: the work ethic and the Motor of the boys in your next recruiting classes. (PR #1704)

## 0.2.1435 (27 Dec, shipped): hurt players at every position lift what their injury leaves them (PR #1702)
**TLDR:** Hurt players at every position now keep lifting with the healthy part of their body. Pick "Film + unaffected strength" in a hurt player's plan in an Open development career.
- Quarterbacks, receivers, corners, safeties, kickers and punters now get the weight room while they are out, like everybody else. (PR #1702)
- A leg injury leaves a player the upper body to train; a shoulder or hand injury leaves him the legs. (PR #1702)
- He also lifts in weeks when his own coaching time was film. (PR #1702)
- Every other team's hurt players do the same. (PR #1702)
- Look at: a hurt player's Development tab, Plan, During injury. (PR #1702)

## 0.2.1434 (27 Dec, shipped): rate the Mike, the Will and the Sam by what the games pay (PR #1700)
**TLDR:** Your linebackers now line up where they help most. Check who your staff has at Mike, Will and Sam.
- Your best two linebackers play the Mike and the Will, the jobs that stay on the field. The Sam comes off when the nickel back comes on. (PR #1700)
- Each job's rating now comes from what linebackers do in games, so it tells you who will play well there. (PR #1700)
- A good Will is nearly always a good Mike too: tackling, coverage and quickness count most at both. (PR #1700)
- The Mike's job asks a little more for zone coverage, Football IQ and strong legs, the Will's a little more for pursuit. (PR #1700)
- Your own depth order stays as you set it. (PR #1700)
- Look at: your depth chart's linebackers, and the Needs map. (PR #1700)

## 0.2.1433 (27 Dec, shipped): coaches always know their season (PR #1701)
**TLDR:** Ask any coach how last season went and he talks numbers, also after an average year.
- A position coach whose room finished in the middle of the conference now tells you where it ranked and how his starters did. (PR #1701)
- Before, he could give you the team's record and nothing on his own players. (PR #1701)
- What really stood out, good or bad, still comes first. (PR #1701)
- Look at: a talk with a position coach at the start of a career, asked how his group did last season. (PR #1701)

## 0.2.1432 (27 Dec, shipped): fill a new world's rosters a class at a time (PR #1698)
**TLDR:** A four-star with the grades now finds a place at a four-year school, even when he decides late.
- On signing day, another school can give a commitment's place to a far better recruit who turns up late. A loyal head coach does it less often. (PR #1698)
- So a commitment you lost out on can come free on signing day, and a rival's class can change at the last minute. (PR #1698)
- Your own commitments keep their places until you let them go. (PR #1698)
- New worlds are built with more even class sizes in their early history. (PR #1698)
- Look at: Signing day and the recruiting board. (PR #1698)

## 0.2.1431 (27 Dec, shipped): a hard worker lifts his position room, a coaster pulls it down (PR #1696)
**TLDR:** Who you put in a room now matters beyond his own play: a relentless worker takes his whole position group along, and a star who coasts drags it down. Only in careers with Open development.
- The hardest worker at a spot gets the men beside him to do more on their own, most of all the young ones, if they listen to him and he plays. (PR #1696)
- A starter who does the least costs his room hours. A strong team picks up most of it, a weak one can't. (PR #1696)
- Nobody's character changes. Move the worker or the coaster on and his effect goes with him. (PR #1696)
- A player's Development tab names who moves his hours, once your staff has worked with that man for a month. (PR #1696)
- The locker room's Groups tab shows who lifts each room and who holds it back. (PR #1696)
- Look at: People, Locker room, Groups. Then open a young player in a room somebody lifts and read why he works what he works. (PR #1696)

## 0.2.1430 (27 Dec, shipped): undrafted players can become stars (PR #1697)
**TLDR:** In Open development careers, an undrafted player can now play his way to the Pro Bowl. Keep an eye on the last men on your roster.
- What an NFL player does with his chance counts for much more: his snaps and his own work after practice. (PR #1697)
- A pro who plays and works pulls away from the pack, and one who does neither falls behind, whatever round he was picked in. (PR #1697)
- Undrafted rookies start behind the drafted men and earn the job by playing. (PR #1697)
- A club's own view of its players now decides who starts, not only who dresses. (PR #1697)
- High school, college and standard careers play as before. (PR #1697)
- Look at: the Development tab of an undrafted player on your NFL roster, his own hours and his snaps. (PR #1697)

## 0.2.1429 (27 Dec, shipped): receivers stop running free (PR #1699)
**TLDR:** Defenders now find the open man in zone, so far fewer receivers stand alone and every completion has to be earned.
- Receivers with nobody near them are down by about half at every level. (PR #1699)
- Linebackers and safeties with good zone reading pick up a free route sooner, so those ratings show on the field. (PR #1699)
- Corners playing deep come up on a receiver who stops in front of them. (PR #1699)
- Play fakes still open the middle, but linebackers no longer run themselves out of the play. (PR #1699)
- Passers hit an open man more reliably. (PR #1699)
- Look at: any pass play in the 2D view, and your linebackers' zone coverage. (PR #1699)

## 0.2.1428 (27 Dec, shipped): the Mike's Football IQ, Communication and Traffic matter on the field (PR #1694)
**TLDR:** Your Mike linebacker now really runs your defense: a smart one who talks gets everyone lined up, and you'll see it on Sundays and Saturdays. Look for brains and a voice when you pick him.
- The Mike makes the defense's calls. A good talker means fewer blown assignments and wrong gaps around him. (PR #1694)
- Football IQ helps linebackers and safeties read the play, see through fakes and break on routes sooner. (PR #1694)
- Linebackers who are good in traffic get through the pile faster and slip more blocks on the way to the ball. (PR #1694)
- Film shows a defender's Football IQ in more places, and the Mike's Communication. (PR #1694)
- Look at: your Mike's Football IQ, Communication and Traffic on his Attributes tab. (PR #1694)
- Docs and tooling merged too, no game change: World builds pass over GitHub's slow processors (PR #1695).

## 0.2.1427 (27 Dec, shipped): not everybody changes after he gets paid (PR #1692)
**TLDR:** What a big contract does to a player now depends on who he is. The ones who love the work keep working, so knowing a man before you pay him matters.
- A player who worked to get paid puts in less on his own after a big deal, up to about a third less. Most players don't change at all. (PR #1692)
- It lasts through his first season on the new money and wears off over the next year. Who he is never changes. (PR #1692)
- In the last year of a deal, the ones who want the next contract push harder. Others stay as they are. (PR #1692)
- The franchise tag and one-year deals no longer make anyone comfortable: he is still playing for the next one. (PR #1692)
- Look at: a pro's own hours on the Development tab after he signs, and the reason beside them. (PR #1692)
- Docs and tooling merged too, no game change: A world build's later jobs log where the time goes, and on which processor (PR #1693).

## 0.2.1426 (27 Dec, shipped): signed seniors keep their grades until June; portal and first-morning checks fixed (PR #1689)
**TLDR:** Star recruits who did the work to qualify now reach campus far more often.
- A signed senior's grades no longer drop a whole year's worth between signing day and graduation. (PR #1689)
- Schools that offer a player early start helping with his grades in his junior year, not only as a senior. (PR #1689)
- Schools that want a player help him make up a failed class before he graduates. (PR #1689)
- A player just short of the line can take one more class in the summer and still qualify, as the real rules allow. (PR #1689)
- When you ask an assistant to study a player's film, his read is in the file that same day, also on a player nobody had seen. (PR #1689)
- Look at: your signees in June, when the final transcripts come in. (PR #1689)

## 0.2.1425 (26 Dec, shipped): receivers', tight ends' and backs' effort counts when the ball isn't theirs (PR #1691)
**TLDR:** How hard a receiver, tight end or back plays when the ball isn't his now shows on the field, on film and on his page.
- A receiver with a high Motor finishes his blocks, runs his decoy routes hard and works back to a scrambling quarterback. (PR #1691)
- Defenders notice: they look off a man who jogs and help on the throw, and they can't leave one who runs every route at full speed. (PR #1691)
- Film study has a new question for receivers, tight ends and backs: does he play hard when the ball goes away? (PR #1691)
- His Data tab shows how many long runs his blocks sprang. (PR #1691)
- One man wins moments. A whole room that works hard is worth about a point a game. (PR #1691)
- Look at: the film room on a receiver, and the Data tab of a tight end who blocks. (PR #1691)

## 0.2.1424 (26 Dec, shipped): screens at their real share, and a tight end screen (PR #1684)
**TLDR:** Screens are a change-up again, not the best play in the book. Call one at the right moment and it pays; lean on it and the defense is there.
- Every staff calls about half as many screens, as real ones do, and saves more of them for third and long. (PR #1684)
- A bubble off a run fake no longer beats every defense: the corner in front of him sees it coming. (PR #1684)
- New play: the tight end screen. He blocks first, lets his man go and slips out behind the guards. (PR #1684)
- Your blockers each find their own man, and your receiver waits for them before he turns up the field. (PR #1684)
- Your tight ends see more of the ball on ordinary throws. (PR #1684)
- Look at: the tight end screen in the play library, then call it on third and long. (PR #1684)

## 0.2.1423 (26 Dec, shipped): open development: late risers and position changes (PR #1672)
**TLDR:** With Open development on, players find their level later, as in real life: a quiet two-star can outwork a class at college, and a man who switches position really learns the new job.
- What a boy does on his own says little of who he'll be. Once he's at college the hours are his, and that is where the workers pull away. (PR #1672)
- A competitive player stuck on the bench works harder instead of letting go. His Development tab says so. (PR #1672)
- A player who changes position learns what the new spot asks over three years, faster the closer the two jobs are. (PR #1672)
- Coaches move players more often, to spots that fit them. (PR #1672)
- Look at: the Development tab of a backup in his second year. (PR #1672)
- Docs and tooling merged too, no game change: The world tools compile on every core, 15 minutes instead of 66 (PR #1690).

## 0.2.1422 (26 Dec, shipped): your week's work follows a game that gets another day (PR #1688)
**TLDR:** Your game plan now stays with a game when a storm moves it. Everything you set for the week is still there on the new day.
- The call sheet, your approvals, your game rules and your film work follow the game to its new day. (PR #1688)
- A game sent weeks away keeps your plan until it is your next game again, with the open parts drawn from the latest film. (PR #1688)
- Recruits you invited to a moved home game come on the new day. (PR #1688)
- Your own practice week moves its game day too. (PR #1688)
- Careers with a moved game get back what was left behind when you load them. (PR #1688)
- Value tables measured again: FBS, FCS, NFL, HS on engine 9476aa1 [skip ci]
- Look at: the week's plan the morning a storm moves your game. (PR #1688)

## 0.2.1421 (26 Dec, shipped): running backs keep their legs as long as real ones do (PR #1679)
**TLDR:** Running backs keep their legs as long as real ones do. A 26-year-old back is in his prime now, so build around yours with a clear head.
- A back's speed, burst, agility and elusiveness hold until about 26, slip a little at 27 and fall clearly from 28. Losing 4 points by 26 is now rare. (PR #1679)
- At every position, an old body loses about the same each year instead of falling off a cliff. (PR #1679)
- The rare freak whose body lasts still has his legs at 30 and beyond, and keeps a bigger edge over the usual back than before. (PR #1679)
- Clubs pay a back as a man in his prime for a year longer, and backs retire about a year later. (PR #1679)
- The reason behind a rating now names the age it usually starts to fade at his position. (PR #1679)
- Look at: the Attributes tab of your running backs between 25 and 29. (PR #1679)

## 0.2.1420 (26 Dec, shipped): playstyle growth: the last runs with everything in (PR #1686), nightly walks of the staffs' open promises run on every core (PR #1687)
**TLDR:** 2 changes ship together. Playstyle growth: the last runs with everything in Nightly walks of the staffs' open promises run on every core
- Playstyle growth: the last runs with everything in (PR #1686): no summary in the PR
- Nightly walks of the staffs' open promises run on every core (PR #1687): no summary in the PR

## 0.2.1418 (26 Dec, shipped): the back goes to the linebacker on his side in man coverage (PR #1681)
**TLDR:** In man coverage your running back now goes to the linebacker on his side, so your Mike and your Will both cover backs. Tight ends and fullbacks don't get forgotten any more.
- The Mike used to take the back on almost every man call. Now the two inside linebackers share him by the side he is on. (PR #1681)
- When one linebacker blitzes, the other one picks up the back. (PR #1681)
- When the back splits out wide, a linebacker walks out with him. (PR #1681)
- Tight ends are covered on every man call, so they gain less against man coverage. (PR #1681)
- In the shotgun your back lines up on either side of the quarterback, depending on the play. (PR #1681)
- Look at: your two inside linebackers' coverage numbers after a few games. (PR #1681)

## 0.2.1417 (26 Dec, shipped): staff proposals read the schedule and the man before they speak (PR #1683)
**TLDR:** Your staff now looks at the schedule and the injury list before it brings you an idea. When the trainer wants to rest a man, you talk to the trainer.
- Rest requests come only in a real game week with a good part of the season left, never in a bye week, the playoffs or the offseason (PR #1683)
- Your trainer asks for men who start today and can play, and tells you why: a jump in workload, a part that is still healing, or the wear on an older starter (PR #1683)
- Coaches push for a young starter only when there is a game ahead to start him in (PR #1683)
- An idea you never answered comes off your list once its game is played (PR #1683)
- Your yes or no stands beside the talk the whole time (PR #1683)
- Look at: a staff proposal on your People list in a game week (PR #1683)

## 0.2.1416 (26 Dec, shipped): high school head coach searches look each town up once (PR #1685)
**TLDR:** The January day when high schools hire their new head coaches passes much faster.
- Continue no longer hangs for many seconds around 20 January. (PR #1685)
- Who gets hired where stays exactly the same. (PR #1685)
- New ready-made worlds take a little less time to build. (PR #1685)
- Look at: Continue through the third week of January. (PR #1685)

## 0.2.1415 (26 Dec, shipped): the first morning reads every man's playstyle beside the men at his spot (PR #1678), world builds: a season in half the time, same results (PR #1680)
**TLDR:** 2 changes ship together. On your first morning in an Open development career, every player's playstyle is read against the men who play his position. Continue is quicker on the days recruits make up their minds, and new ready-made worlds take much less time to build.
- The first morning reads every man's playstyle beside the men at his spot (PR #1678): On your first morning in an Open development career, every player's playstyle is read against the men who play his position.
- Corners, safeties and linebackers start with their usual share of plays on the ball, and running backs and receivers with their usual share of catches. (PR #1678)
- A power back is still a power back on day one, and a receiving back a receiving back. (PR #1678)
- A career you have already started gets it too, on its next Monday. (PR #1678)
- World builds: a season in half the time, same results (PR #1680): Continue is quicker on the days recruits make up their minds, and new ready-made worlds take much less time to build.
- Summer and fall days when high schoolers commit pass faster. (PR #1680)
- The mid-June day when high school players change schools passes faster. (PR #1680)
- Nothing about any result changes: the same world plays out the same way. (PR #1680)
- Look at: a player's Development tab in a new Open development career, His playstyle. (PR #1678) Continue through a recruiting week in July. (PR #1680)

## 0.2.1413 (26 Dec, shipped): practice that matters (PR #1676)
**TLDR:** In an Open development career, what a player does in practice now counts for more of who he becomes. Whom he lines up against, how often he hits, and how long you repeat one drill all shape him.
- Nobody is born a slow learner anymore. Work, coaches, his own hours and your talks decide how fast a player grows. (PR #1676)
- Reps against slightly better teammates teach a little more. Your young men get real scout team work in game weeks. (PR #1676)
- A new drill pays best in its first weeks. The Focus card shows how fresh it is and what another one would pay. (PR #1676)
- Players who hit a lot get more physical. A back who runs inside grows tougher to bring down than one who mostly runs routes. (PR #1676)
- One focus for four years still turns a weak skill into a strong one. (PR #1676)
- Look at: a player's Development tab, Focus and Progress (PR #1676)

## 0.2.1412 (26 Dec, shipped): live talk: show the whole face in his portrait on a wide window (PR #1682)
**TLDR:** Player portraits in live talks now show the whole face and shoulders, on any window size.
- On a wide window the picture no longer zooms in on his forehead. (PR #1682)
- On a tall window the card is a little bigger. (PR #1682)
- Look at: a one-on-one with a player who has a portrait. (PR #1682)

## 0.2.1411 (26 Dec, shipped): a quarterback who gets hit gets rid of the next ball sooner (PR #1675)
**TLDR:** A quarterback who just got hit feels it: he gets rid of the next ball a little sooner, and his coordinator calls something shorter.
- After a sack the next throw is shorter and quicker, with a screen more often, and two dropbacks later it's gone, as with real passers. (PR #1675)
- A calm passer shrugs it off sooner than a shaky one. (PR #1675)
- A bad beating follows him a little into the next game. A bye week clears it. (PR #1675)
- A young, shaky passer who gets hit all year can pick up a bad habit. You're warned in December, and his staff can work it out of him. (PR #1675)
- The plays you call yourself never change. (PR #1675)
- Look at: the play card right after your quarterback is sacked, and "How often he goes down" on his page. (PR #1675)

## 0.2.1410 (26 Dec, shipped): the playstyle card says less man coverage, and the trial has its longer runs (PR #1677)
**TLDR:** The line on a player's playstyle card reads the way you'd say it.
- "Less man coverage" and "more of the ball in the open field" in place of clumsy wording. (PR #1677)
- A running quarterback has "more runs of his own". (PR #1677)
- Look at: a player's Development tab in an Open development career, His playstyle. (PR #1677)

## 0.2.1409 (26 Dec, shipped): your call decides who the quarterback looks at first (PR #1674)
**TLDR:** The pass you call is now the pass you get: every play shows who your quarterback looks at first, and you can put your best man's name on it.
- Every pass, on your call sheet, in the live picker and in the play library, lists who he looks at in order. (PR #1674)
- Pick "First look" on any pass to name one of your men, or whoever their weak corner covers. Your week's plan has a "Throw to first" list for your staff's calls. (PR #1674)
- Your best receiver lines up where the play is looking more often the better he is, sometimes in the slot. A great tight end gets the same. (PR #1674)
- Go to one man all day and the defense puts a second man on him. That now costs him catches and brings interceptions. Your own bracket on their star can come on every pass or only on third and long. (PR #1674)
- The film room and the box score show who was looked at first, and why he went somewhere else when he did. (PR #1674)
- Look at: the First look menu on a pass during a game, then "Throw to first" in your week's plan. (PR #1674)

## 0.2.1408 (26 Dec, shipped): open development: what a player does drives his growth (PR #1671)
**TLDR:** In Open development careers a player becomes what you use him as: hand a back the ball between the tackles and he grows into a power back, throw to him and he grows into a receiver.
- Every play he runs, in games and in practice, trains the skills that play uses. That is now most of what he learns. (PR #1671)
- What he never does goes backward, and a new role changes him over the next seasons. (PR #1671)
- A player who hasn't played yet learns what your scheme asks of his position, and his staff drills him for the job he has. (PR #1671)
- Every other team plays by the same rule, and everyone starts your career with what he did over the last two seasons. (PR #1671)
- His Development tab shows his playstyle: what he does more and less than most men at his spot, and what it teaches him. (PR #1671)
- Look at: a player's Development tab, "His playstyle". (PR #1671)

## 0.2.1407 (26 Dec, shipped): draft prices from two filmed seasons (PR #1673)
**TLDR:** Draft prices from two filmed seasons

## 0.2.1406 (26 Dec, shipped): open development careers draft by what a man has done (PR #1670)
**TLDR:** In Open development careers the NFL now drafts players on what they've done: film, production, test days and the level they played at. Start a new career and watch a quiet star climb the boards on his season alone.
- Every club's board starts from the same evidence you can look up, and clubs still misread it in their own way. (PR #1670)
- A great season against real opponents lifts a player, wherever he plays. (PR #1670)
- Your own scouts' files on college players sharpen from film and test days, so a workout can change your mind. (PR #1670)
- Long snappers can get drafted, the best ones late on day three. (PR #1670)
- A career you already play picks this up right after its next draft. (PR #1670)
- Look at: a prospect's page in the spring, under where he stands for the draft. (PR #1670)

## 0.2.1405 (26 Dec, shipped): a player's word on his own work is real work, kept or skipped (PR #1669)
**TLDR:** When a player gives you his word to work on something, he now really does the work or skips it, and you can see which. If you promised him more snaps for it, he has to earn them.
- A yes to work on his upper body, his hands, film or his weight starts real sessions, three a week for twelve weeks. (PR #1669)
- Whether he sticks with it depends on who he is. A hard worker almost always does, others let it slide. (PR #1669)
- His Development tab has a new sheet with every week's sessions, his test numbers then and now, and what you put up for it. (PR #1669)
- Your staff tells you when he starts to skip, and a word he kept or broke comes back in your next talks. (PR #1669)
- A promise you tied to his work comes due only if he keeps his word. "More snaps" now means ten points more of the snaps than he plays today. (PR #1669)
- Look at: ask a player in a talk to work on something, then open his Development tab after the next Monday. (PR #1669)

## 0.2.1404 (26 Dec, shipped): trade after the NFL deadline: agreed now, official in March (PR #1665)
**TLDR:** You can now trade after the NFL deadline. Shake hands on a deal any day of the winter and it becomes official when the new league year opens in March.
- No limit on how many trades you agree: only the other GM, the cap, a contract that runs out, an injury or a failed physical can stop one. (PR #1665)
- A new Agreed tab shows every deal that waits, both sides of it, the day it becomes official and a Back out button. (PR #1665)
- Back out of a deal and that GM wants more from you for a year. (PR #1665)
- Other clubs do it too, about as often as real ones, most of them in the last days before the league year. (PR #1665)
- Agreed deals already count on next year's cap sheet, and you are warned in time if you are over. (PR #1665)
- Look at: the Trades screen after the deadline, and its Agreed tab. (PR #1665)

## 0.2.1403 (26 Dec, shipped): focus on any rating (PR #1667)
**TLDR:** You can now focus a player on any rating his position uses, Upper Body Strength included. The projection beside it shows what to really expect, with and without the focus.
- The rating menu on Development, Focus lists every rating his job uses, with upper and lower body strength next to each other. (PR #1667)
- The projection is a fair expectation now, not one lucky or unlucky year. It shows both sides: with the focus and without it. (PR #1667)
- When a focus adds little, the card tells you why: his age, his minutes, or how close he is to where he can get. (PR #1667)
- When age is what lowers a rating, the card says so. (PR #1667)
- A second focus splits his time, and the card shows how many minutes the first one gives up. (PR #1667)
- Look at: a player's page, Development, Focus. (PR #1667)

## 0.2.1402 (26 Dec, shipped): players never ask their coach for money; their agent or family does, and you decide (PR #1668)
**TLDR:** Players no longer walk into your office asking for money. Their agent or family takes it to the front office, your people bring it to you with the numbers, and you decide.
- No player on your NFL or college team raises a new deal or more money with you. Ask him yourself and he can still answer. (PR #1668)
- Requests show on Asking for you with the numbers and your people's view. Talk terms, call back or say not now. (PR #1668)
- Nobody settles or drops a request for you. It stays on your list until you answer. (PR #1668)
- A drafted rookie's deal stays shut until after his third season, two if he went undrafted, for every club. (PR #1668)
- When you send a player out of your office, he says goodbye and leaves. (PR #1668)
- Look at: Asking for you, for a player's agent or family asking about his money. (PR #1668)

## 0.2.1401 (26 Dec, shipped): mock drafts and public ranks now talk about the same day (PR #1664)
**TLDR:** The Mock column now shows where today's mock drafts have a prospect, so it sits sensibly beside his public rank.
- Mock used to show the best pick any analyst had given him all winter. A man who had long dropped out of round one still showed as a top-15 pick. (PR #1664)
- It now shows his pick, or the span of picks, in the analysts' latest mocks, and how many of them have him. (PR #1664)
- Analysts' boards, public ranks and mocks now value a position the same way, so a quarterback no longer goes 7th in a mock while the same analyst's board has him past 100th. (PR #1664)
- One analyst can still love a man the others don't. You now see it as "1 of 3 mocks". (PR #1664)
- Look at: your draft board's Mock column beside Public, and the draft outlook at a college. (PR #1664)

## 0.2.1400 (26 Dec, shipped): portraits show on every screen, live talks included (PR #1666)
**TLDR:** Your players' portraits now follow them through the whole game, live talks included.
- A player across from you in a live talk shows his portrait, on his card and beside every line he says. (PR #1666)
- Team and position meetings show each man's face in the list of who's in the room. (PR #1666)
- The card you get by resting on a name, Compare, the Hall of Fame and pages opened beside the screen show them too. (PR #1666)
- Every table that lists only your own players has their faces. (PR #1666)
- A man without a portrait keeps his drawn head, with his expressions. (PR #1666)
- Look at: call one of your players in for a talk. (PR #1666)

## 0.2.1399 (25 Dec, shipped): put every NFL scouting and draft page under NFL Ground (PR #1663)
**TLDR:** As an NFL head coach, your whole draft year now sits in one place, NFL Ground. Plan days at college campuses, keep your own short list, and see which jobs your roster still has to fill.
- Every scouting and draft page is in one NFL Ground section, grouped as NFL Ground, On the road and Draft, with your open needs underneath. (PR #1663)
- Schools & visits shows the schools with men on your lists on a map. Plan a six-hour day there, then work through film, practice and the coaches' doors stop by stop. (PR #1663)
- My pool is your own short list. Press the star beside any prospect to add him, then order the list, mark luxuries and compare each man's read with the day you added him. (PR #1663)
- Team needs lists every job with who holds it and why it is open, and you decide when a job is filled. (PR #1663)
- This week brings together your hours, your days booked, your scouts' work and your next open name. (PR #1663)
- Look at: NFL Ground › Schools & visits, then Visit school. (PR #1663)

## 0.2.1398 (25 Dec, shipped): players know what your staff saw them do (PR #1662)
**TLDR:** Players now know what your staff saw them do, so when you bring up a skipped lift or a missed class you get a real conversation about it.
- Confront a player about a skipped lift, a missed class, study hall or a late arrival and he answers for it. (PR #1662)
- He can own it, play it down, give his reason or keep the reason to himself. He no longer claims he was there. (PR #1662)
- He remembers it for four weeks, in a check-in or any later talk, at high school, college and the NFL. (PR #1662)
- A broken team rule that waits on your ruling is on his mind too. (PR #1662)
- His family hears what your staff saw, never what he told someone in private. (PR #1662)
- Look at: the stop card, then Check in or a one-on-one with the player it names. (PR #1662)

## 0.2.1397 (25 Dec, shipped): stop autosaves crashing on a Mac (PR #1661)
**TLDR:** Autosaves no longer make macOS show "afm-app quit unexpectedly" on some Macs.
- The background autosave could crash, mostly on Macs with a slower disk; the game went on but that autosave was lost. (PR #1661)
- Autosaves now finish on every Mac. (PR #1661)
- Look at: play past an autosave and check the sidebar says it saved. (PR #1661)

## 0.2.1396 (25 Dec, shipped): open development (PR #1483)
**TLDR:** You can now start a career where no player has a hidden ceiling. What he becomes comes from his coaches, his snaps, the hours he puts in on his own and the focus you give him.
- Turn it on under Your coaching style when you start a career. It is off by default, and the careers you already have play on as before. (PR #1483)
- A focus takes one skill from 45 to about 70 in four years. Everything else his job uses grows from practice and games, and his page shows his own hours and what moves them. (PR #1483)
- His page tells where he comes from, what builds the six skills no drill can teach, and why he stands where he does for the draft. (PR #1483)
- Production now counts on draft boards in every career, so a record season sends a receiver up the board. The portal and a recruit's stars read the season he really played, too. (PR #1483)
- A hurt player can use the practice he misses for extra film, and for lifting with the healthy half of his body. (PR #1483)
- Look at: New career, Your coaching style, then the Overview and Development tabs of one of your receivers. (PR #1483)

## 0.2.1395 (25 Dec, shipped): high school names change during careers (PR #1526)
**TLDR:** High school football's powers rise and fall during your career. Win for years and your school becomes a name families move for; an old power that stops winning fades.
- Every career starts with today's real powers on top. (PR #1526)
- From there each school's name follows its wins, playoff runs and state titles. (PR #1526)
- A new power takes years to build, and an old one lives on its tradition for a while. (PR #1526)
- Each state keeps about the same number of big-name programs. Who they are changes. (PR #1526)
- Look at: your state's top high schools ten years into a career. (PR #1526)
- Docs and tooling merged too, no game change: Compare two players in the A/B tool (PR #1660).

## 0.2.1394 (25 Dec, shipped): your old club keeps its draft board (PR #1659)
**TLDR:** Take a new job and you start with your new team's own draft board and scouting work, while everything that is really yours comes along.
- Your old club keeps its draft board, tiers, do-not-draft list and visit lists. (PR #1659)
- Your scouting pools, notes, your own film and visits, and your players all come with you. (PR #1659)
- Your new club's scouts and doctors have their own reports, and their own track record. (PR #1659)
- Leave during the draft and your old club finishes its picks without you. (PR #1659)
- A high school family you talked to no longer follows you to a different school. (PR #1659)
- Look at: the draft board on your first day at a new NFL club. (PR #1659)

## 0.2.1393 (25 Dec, shipped): suspensions told to the press are real (PR #1646)
**TLDR:** When you tell the press a player is suspended, he is suspended. When you tell him he's back, he's back.
- Announcing a suspension in any news story about a player's conduct now sits him, goes on your rulings list and counts for how fair your discipline looks. (PR #1646)
- The answer is only offered when you can really suspend him. In the NFL it is one game, since clubs can't suspend a man without an end date. (PR #1646)
- Tell a suspended player in a talk that he's back, confirm it, and he plays again. (PR #1646)
- A player's page now shows that he is held out, for how long and by whom, at every level. (PR #1646)
- You can take back a player you suspended for something other than an arrest, from his menu or your rules. (PR #1646)
- Look at: a story about a player in trouble, then his page. (PR #1646)

## 0.2.1392 (25 Dec, shipped): the college sports law's rules, matched to its own text (PR #1657)
**TLDR:** The college sports law's rules, matched to its own text

## 0.2.1391 (25 Dec, shipped): watch tab: no film control cut off (PR #1658)
**TLDR:** Every control under a film can now be clicked, including full screen and all the camera views, on laptop-sized windows.
- The controls move to a second line when the window is narrow. (PR #1658)
- The speed buttons now stay on screen in small windows. (PR #1658)
- Look at: a finished game's Watch tab. (PR #1658)
- Docs and tooling merged too, no game change: Lift the hold on the Mac downloads (PR #1656).

## 0.2.1390 (25 Dec, shipped): know where you stand (PR #1591), a saved world carries on the same, and three more full-size world checks fixed (PR #1654), end the clubs' scouting year with the draft's last pick (PR #1655)
**TLDR:** 3 changes ship together. You can now see where your own job stands, what your coaches and players hold when you deal with them, and everything you're still waiting on. Open any man on your staff or roster before you sit down with him. Loading a save changes nothing you didn't do, and draft-night trades no longer cost a far-off first for a small move. Save, load and play on: the world carries on just as if you had never stopped. Plus 1 more below.
- Know where you stand (PR #1591): You can now see where your own job stands, what your coaches and players hold when you deal with them, and everything you're still waiting on. Open any man on your staff or roster before you sit down with him.
- A coach's page shows who needs whom more, what speaks for him and against him, your promises to him and what's still open between you. (PR #1591)
- A player's People tab shows the same: his place, the market for him and how you left your last talks. (PR #1591)
- Your boss's page and your contract show what holds your job and what puts it at risk, in plain words. (PR #1591)
- One list of what you're waiting on: offers out, questions asked, coaches thinking it over, and when each answer comes. (PR #1591)
- A college player's School tab shows his last term, his hours and whether he's on course to stay eligible. (PR #1591)
- A saved world carries on the same, and three more full-size world checks fixed (PR #1654): Loading a save changes nothing you didn't do, and draft-night trades no longer cost a far-off first for a small move. Save, load and play on: the world carries on just as if you had never stopped.
- A career plays on exactly the same after a save and a load, in season and at New Year. (PR #1654)
- Players who sat a whole CFL or spring league season now show that year on their page. (PR #1654)
- Clubs only put picks two drafts away into moves for a first-round pick. (PR #1654)
- New high school classes match their home state's and position's real mix more closely. (PR #1654)
- End the clubs' scouting year with the draft's last pick (PR #1655): no summary in the PR
- Look at: the Profile tab of one of your coordinators, then "You're waiting on" on Home. (PR #1591) the draft's trades, and a player page with a year in another league. (PR #1654)
- Docs and tooling merged too, no game change: Push a finished build's tag with git, so GitHub never refuses it (PR #1651).

## 0.2.1386 (25 Dec, shipped): call the option your way (PR #1642), give each state's high schools their real sizes (PR #1625), commit-by dates on offers (PR #1604), and 17 more
**TLDR:** 20 changes ship together. You can order the give, the keep or the pitch on any option, and see after the play who your quarterback read and whether he got it right. High schools now have the real sizes of their own state, so Texas has its tiny country schools and its giants. Start a high school career in Texas and look at who is on your schedule. Plus 18 more below.
- Call the option your way (PR #1642): You can order the give, the keep or the pitch on any option, and see after the play who your quarterback read and whether he got it right.
- On a live call and on your call sheet, leave an option to your quarterback's read or order the give, the keep or the pitch. (PR #1642)
- The play log and the film room show the man he read, what that man did and whether the read was right. (PR #1642)
- When an option team is next, your staff shows who has the dive, the quarterback and the pitch, and who may leave his job. (PR #1642)
- The scouting report on an option team opens with where the ball goes and how well their quarterback reads it. (PR #1642)
- The flexbone is on your call sheet, your identity page and your answers for the week. (PR #1642)
- Give each state's high schools their real sizes (PR #1625): High schools now have the real sizes of their own state, so Texas has its tiny country schools and its giants. Start a high school career in Texas and look at who is on your schedule.
- Every state's schools match the real spread of student numbers, from Iowa's small towns to Florida's big suburbs. (PR #1625)
- Schools read the real sizes in their own town, so Allen, Texas, is one school of nearly 7,000 students. (PR #1625)
- Bigger schools bring deeper rosters and bigger staffs, and small ones have to get by with fewer. (PR #1625)
- Your existing saves pick up the new sizes when you load them. Every player stays at his school. (PR #1625)
- Every small-state recruit now has film to watch, even with no school of his size nearby. (PR #1625)
- Commit-by dates on offers (PR #1604): You can give a recruit until a day to take his place, or put a bigger number or a promise on the table until then. Other staffs do it too, so a kid now has to ask himself whether the place will still be there.
- His file has "Commit by a date": pick the day and what hangs on it, and your recruiting coordinator tells you how it would go, and why, before you set it. (PR #1604)
- Your class holds his place until the day. He may ask for a week more: give it, or hold him to the day. If it passes without his word, the offer is gone and the place is open again. (PR #1604)
- No date beats a school he likes better. Pride, short notice, a family that wants time and visits he hasn't had yet all work against it, and a yes he was pushed into is softer for two months. (PR #1604)
- When another school gives one of your targets a date, you hear about it in time to call him or get him on campus. (PR #1604)
- In a talk you can name the day in your own words, such as "I need to know by Friday". (PR #1604)
- Playing for the winning kick (PR #1577): The last two minutes of a tied game now play out like the real thing. Get into field goal range and your team can milk the clock and win it on the final kick.
- A team in range of the winning field goal runs the ball, stays in bounds and lets the clock go down before it kicks. (PR #1577)
- Some teams kneel to center the ball for their kicker. (PR #1577)
- A defense about to lose on a field goal spends its timeouts to get the ball back. (PR #1577)
- A kicker with a big leg lets his team play for the kick from farther out. (PR #1577)
- More close college and high school games go to overtime. (PR #1577)
- Keep the plans you promise players (PR #1614): Your staff now keeps the snaps you promise or plan with a player, starter or backup. What you tell a room, a recruit or a coach counts too, and so does "we'll blitz more".
- Give a player a number of snaps, carries or touches and your staff works him in through the game until he has it. (PR #1614)
- A limit works too: tell him "no more than 40" and he comes out in time. (PR #1614)
- Say you'll blitz more, play more man, run more or go no-huddle, and your coordinators call it. Your men judge you on it over the season. (PR #1614)
- A plan told to a whole room, a recruit or one of your coaches is remembered, and breaking it costs trust. (PR #1614)
- Snaps wiped out by a flag now count toward his number, as they do in the box score. (PR #1614)
- High school coaches quit, retire early and move into school administration (PR #1624): High school coaches now leave the way real ones do. Some retire on a teacher's pension, some become principals or athletic directors, and some give up coaching to teach.
- A coach's age, stress, ambition and children at home decide whether he stays. (PR #1624)
- Some coaches who step down come back after a year or more. (PR #1624)
- A coach's page tells you when he is in school administration or teaching. (PR #1624)
- A school whose coach left on his own is likelier to promote one of its coordinators. (PR #1624)
- High school jobs open a little more often, mostly for reasons other than a firing. (PR #1624)
- Life after a firing (PR #1615): Getting fired is now a real moment, and the hunt after it feels like one. Your old boss faces you, your old staff know you, and job offers come as letters you can weigh.
- The man who let you go sits down with you. Ask him why, ask to tell your players yourself, or ask him to speak for you with other teams. (PR #1615)
- Coaches you worked with stay on your list of people who know you, and that helps when a job opens where they are. (PR #1615)
- Each job offer is a letter with the deal and the day they need your answer. Only the best one on your table stops the clock. (PR #1615)
- With no team, your calendar shows interviews, answers due and the days searches decide, not signing days. (PR #1615)
- Every interview asks questions that fit that school or club. (PR #1615)
- NFL scouting: a head coach's day at a college (lane NF3) (PR #1636): no summary in the PR
- Draft boards react to workouts (PR #1638): A great combine or pro day now moves a prospect up the public draft boards, and a poor one drops him. Watch the boards the week after the combine.
- Boards, mock drafts and public ranks react to published workout results. (PR #1638)
- A man is judged against others ranked where he is, so most prospects move little. (PR #1638)
- The talk cools as the draft gets closer, and part of the move stays. (PR #1638)
- A new list on the pre-draft page shows who moved most and the results behind it. (PR #1638)
- Public boards no longer shuffle from week to week without news. (PR #1638)
- His answer to your case points only to what he knows (coordinator's desk, DK1 follow-up) (PR #1643): Your head coach's answer when you make your case now only points to things that are true that week.
- Early in a season he talks about how well your men suit the plan, not about numbers that don't exist yet. (PR #1643)
- If you coached somewhere else last season, he says your side fell short there. (PR #1643)
- What he decides stays the same. (PR #1643)
- Holidays you can watch (PR #1603): A holiday now shows the day it is on and you can come back whenever you like. It also knows your team's own big games, so you are back in time for them.
- The holiday screen counts the days, "Day 5 of 30", with the date and a bar that fills. (PR #1603)
- Come back now, or Escape, ends the holiday where it stands. (PR #1603)
- Your bowl, playoff and title games are on the list at every level, high school and lower divisions included, and you are back that morning, before kickoff. (PR #1603)
- Playoff rounds your team can still reach are listed too: you are back only if your team plays. (PR #1603)
- Each date has one row and one switch. (PR #1603)
- Coach of the Year at every level (PR #1610): Coaches now win real awards in college and high school, and players below the FBS have their own trophies. Win one and your name grows on the job market.
- Every conference and every high school state names its coach of the year, and the AP, the coaches' association and the Broyles Award pick the best in the country. (PR #1610)
- Votes follow the season: winning, how far you turned a team around and where you finished ranked. (PR #1610)
- The Walter Payton, Buck Buchanan, Harlon Hill, Gagliardi and more are handed out on their real days, along with each conference's players of the year. (PR #1610)
- High school has Gatorade players of the year, and all-state teams now go to the best seasons. (PR #1610)
- An award lifts a coach's reputation, so rivals may come for your best coordinator. (PR #1610)
- Coaching moves read the program's own lists, not everyone (PR #1635): Winter days with many coaching moves play faster.
- When a coach changes schools, the game now looks only at his own players and recruits, not at everyone in the world. (PR #1635)
- Who follows him, who reopens his recruitment and who stays is exactly as before. (PR #1635)
- Clearer words on your contract (PR #1645): The Contract tab tells you which season a new deal starts with and what this season can still pay you.
- A deal you sign in December starts with the next season, and the page says so. (PR #1645)
- It says when your boss will talk about the next one: once you've coached a game in that season. (PR #1645)
- Under your bonuses, the most the season can pay leaves out the steps your team can't reach any more. (PR #1645)
- The college sports law's missing rules, off until it is signed (PR #1623): Scholarships are now safe at every Division I school, not only in the big conferences, as in real life since 2024. The rest of the new college sports law is ready for the day it is signed.
- Cut a scholarship player at any FBS or FCS school that gives athletic aid and he keeps his aid while he stays in school. (PR #1623)
- The same goes for a walk-on you put on scholarship. (PR #1623)
- Ready for the law, and off until it is signed: head coaches finish their season before another head job, and new buyouts stop at a year's pay. (PR #1623)
- The screens' check fails on names that exist nowhere (PR #1641): no summary in the PR
- FBS head coaches move on what they did in the job they hold (PR #1640): Head coaches move up the way real ones do. A coach who just took over a program mostly stays, and the men who keep winning at smaller schools get and take the big calls.
- A head coach hired last winter is judged on what he has done at his new school. His old wins no longer sell him to the next program a year later. (PR #1640)
- In his first year a head coach seldom listens to another program: he has just signed a class and hired a staff. Only a much bigger job moves him. (PR #1640)
- Coaches who have won for a few years at a smaller school say yes to big programs as often as real ones do. (PR #1640)
- A coach who has been out of work for years isn't hired off old wins any more. (PR #1640)
- The names in the rumors about an open head job follow the same view of each coach. (PR #1640)
- Fix two full-size world checks and three screen tests, and give the longest nightly test more time (PR #1634): An NFL player's page now says when he signed during camp or the season.
- "Signed in camp, after a week to weigh it" instead of a line that reads like a spring signing. (PR #1634)
- The same for free agents signed once the games have started. (PR #1634)
- Compile the Mac apps on Linux and link them on a Mac (PR #1618): no summary in the PR
- Trades for one pick (PR #1650): Most NFL players now go for one pick, or a sixth for him and your seventh, not a pile of late picks years away. Shop a veteran and see how clean the offers read.
- Most players go for one pick in the next draft or the one after. (PR #1650)
- A club can offer a better pick and ask for a late one of yours with him. (PR #1650)
- Good players, worth a fourth-round pick or more, can still cost several. (PR #1650)
- If a club's doctors find something at the physical, its pick drops to a later one instead of vanishing. (PR #1650)
- When a club raises its offer, the new one is always worth more to you. (PR #1650)
- Look at: Game day, the live game's calls; Game plan, the call sheet; the film room. (PR #1642) the school pages of a big and a small Texas program. (PR #1625) your recruiting board, a recruit's file, "Commit by a date". (PR #1604)
- Docs and tooling merged too, no game change: Exploding offers on the shared lists: decided, listed, off the gaps (PR #1652); Compile every workflow's tools with memory to spare (PR #1628).

## 0.2.1379 (25 Dec, shipped): give each state its real share of players (PR #1576), NFL clubs shop a player around before they trade him (PR #1608), talk a player out of skipping the bowl (PR #1599), and 27 more
**TLDR:** 30 changes ship together. High school players now live where they really do. Texas is the giant it is in real life, and every state's schools carry the number of boys they really have. NFL clubs now shop a player around before they trade him, so stars go for what the league would really pay. Plus 28 more below.
- Give each state its real share of players (PR #1576): High school players now live where they really do. Texas is the giant it is in real life, and every state's schools carry the number of boys they really have.
- Texas has about one in six of the country's high school players, twice as many as before. (PR #1576)
- A Texas program carries about 140 boys, one in Pennsylvania or New York about 50. (PR #1576)
- The best recruits still come from each state at their real rate: the extra Texans are mostly ordinary players. (PR #1576)
- Your save picks this up with each new class of freshmen, so its high schools fill in over four years. A new world has it from day one. (PR #1576)
- NFL clubs shop a player around before they trade him (PR #1608): NFL clubs now shop a player around before they trade him, so stars go for what the league would really pay.
- A club that wants to move a man calls the others first, and he goes to the best offer. The news names who else bid. (PR #1608)
- When you ask another club for a man, he costs what the other clubs would pay for him. The GM tells you when others would give more. (PR #1608)
- GMs who use different pick charts now price players and picks on the same scale, so late picks no longer buy stars. (PR #1608)
- Clubs hold back when they like a man far more than the rest of the league does. (PR #1608)
- Rebuilding clubs now buy young players too. (PR #1608)
- Talk a player out of skipping the bowl (PR #1599): Your draft-bound players come to you before they skip the bowl, and a good talk can keep them.
- A player who thinks of sitting out asks to see you first. (PR #1599)
- He decides after the talk. Trust in you matters, and first-rounders are the hardest to keep. (PR #1599)
- Leave him waiting and he sits out. (PR #1599)
- Two crashes fixed: scouts who have left, NIL appeals (PR #1597): Two crashes are gone: one when an NFL club cut its scouting staff after a scout had left, one when a school took a refused NIL deal to the arbiter.
- A scout who has left keeps his name, his eye and his sources on the reports he wrote, however small his old club's staff gets. (PR #1597)
- When your scouts split on a prospect, the strength of a former scout's opinion shows again. (PR #1597)
- A college's appeal over a refused NIL deal now looks at the right deals in its past. (PR #1597)
- Careers saved since the new scouting year load as they are. (PR #1597)
- News and reports that say why (PR #1569): News, staff reports and your calendar now say who they are about and why. Play a week and read your Monday inbox.
- Your coordinators ask for a change only when the last game gave them a reason, and give it time to work. (PR #1569)
- A story about a lost locker room tells you what the players hold against the coach. (PR #1569)
- News about a death in a player's family is told with care, in its own words. (PR #1569)
- Night calls name the best few kids, each a link to his page. (PR #1569)
- Planning a holiday shows the meetings with your boss it would miss. (PR #1569)
- AI staffs recruit on every national channel (PR #1539): Rival staffs now recruit the whole country the way you do, so expect company on the kids you find far from home.
- Rival schools plan their road by where the talent is and where their name pulls, not only by the states around them. (PR #1539)
- In June they work satellite camps at other schools' campuses, by the rules of the day. (PR #1539)
- They hear about kids from old players, 7v7 coaches, trainers, junior college coaches, clinics and combine sheets. (PR #1539)
- Kids send their film to schools anywhere, and pick summer camps by the school's name, the drive, the cost and who has offered them. (PR #1539)
- Autosaves that never get stuck (PR #1606): Autosaves can no longer get stuck. A very rare one never finished, held your next day up for 90 seconds and was lost.
- The background autosave now always runs to its end, whatever else the game is doing. (PR #1606)
- Continue no longer waits for an autosave that would never finish. (PR #1606)
- Your older autosave was never at risk, and still isn't. (PR #1606)
- The draft room knows who you just drafted (PR #1612): On draft night, "Our needs" now counts the players you have already picked, so the list always shows what your team is still missing.
- Draft a tackle early and tackle drops down your needs right away. (PR #1612)
- A pick in the first three rounds fills a starting job. A later pick fills the place behind the starters. (PR #1612)
- The "Top need" mark on the board follows the new list. (PR #1612)
- It holds through all three nights of the draft. (PR #1612)
- Count the staff's pre-draft visits by places, so pull requests can pass again (PR #1629): no summary in the PR
- Kicks, flags and the clock (PR #1621): NFL games keep time like real ones, and the kickoff is worth watching again: more kicks come back, fewer end in a touchback, and returners have to secure the ball first.
- NFL touchbacks on kickoffs fall from 28% to 19%, as in real games. (PR #1621)
- Kickoff returns come back 2 to 3 yards shorter at the NFL and a yard or two shorter in college and high school. (PR #1621)
- Punts, turnovers and failed fourth downs take the time off the clock they really take, so NFL teams get slightly fewer drives. (PR #1621)
- NFL officials call more holding and pass interference, close to the real rate. (PR #1621)
- Now and then an NFL kickoff rolls past the returner into the end zone, and the ball comes out to the 20. (PR #1621)
- Junior college players move up again (PR #1619): Junior college players now get both of their seasons and a real shot at a four-year school. Check the junior college list in Find recruits after the season: far more of them stay in the game.
- A player who sat out a year at a junior college goes back for the season he has left instead of quitting football. (PR #1619)
- Finished players find places again, most of them at Division II and NAIA schools, and they can sign with one in December. (PR #1619)
- Division II, Division III and NAIA schools now fill their classes from September into spring, so bigger schools can still win a recruit late. (PR #1619)
- A player with a season left weighs your offer against going back. A letter tells you when he turns you down for it. (PR #1619)
- Division III gives no athletic scholarships, so only some players can afford a place there. (PR #1619)
- More draft prospects sit out their bowl (PR #1622): More seniors headed for the draft now skip their bowl, about as many as in real life.
- About 60 players sat out in a full test season, up from 37. (PR #1622)
- Most are first- to fourth-round prospects. (PR #1622)
- A senior's draft stock is now read against the players who are really leaving, not juniors who stay in school. (PR #1622)
- Open films, team money pages and case pages again (PR #1630): The 2D and 3D films open again, and so do two pages that stayed blank.
- Every 2D and 3D film of a game or a play opens again. (PR #1630)
- A team's Money page in the Data section opens with its chart of money against wins. (PR #1630)
- An infractions case page opens after you have given your interview, and says what your men's answers wait for. (PR #1630)
- Defenses answer a pass you keep going back to (PR #1551): Defenses now take away a pass you keep going back to. Mix it in and it stays a good play; lean on it and it wears out.
- Their coordinator sees which pass is hurting him, and a sharp one sees it within the series. (PR #1551)
- He changes the coverage, sends help to the man doing the damage, and his defenders sit on the routes. (PR #1551)
- Sitting on one play opens others: a play that starts the same and breaks another way beats them. (PR #1551)
- Your own coordinators do the same on both sides, and tell you when they see it. (PR #1551)
- A play's why says when a defender sat on it. (PR #1551)
- A coordinator plans his own side of the week (coordinator's desk, lane DK1) (PR #1617): As a coordinator you now build your own side's game plan all week, for a head coach who has his own ideas about it. Follow him, or make your case and see if he comes around.
- The call sheet, the week's plan, packages, line rotation and self-scout of your side are yours to change, in college and the NFL, and stay yours when your head coach is fired or suspended. (PR #1617)
- A plan card shows your week: what is ready each morning, and the day your head coach reads all of it. (PR #1617)
- He may ask for more two tight end sets, more man coverage or fewer blitzes. You see everything he weighs before you argue. (PR #1617)
- Going against him costs trust and he can overrule you. When your way works on Saturday, he says so and trusts you more. (PR #1617)
- For every coach: the Report, Film room, Game plan and Calling tabs on Game day open again between games. (PR #1617)
- Grades count for the whole team (PR #1611): Grades now count for the whole program: the NCAA scores your team every year, and a program that keeps losing players to failed classes pays for it. The new Progress rate tab on Compliance shows where you stand.
- Each fall and spring, every scholarship player earns points for staying eligible and for coming back to school. (PR #1611)
- In May the NCAA rules on your last four years. Under 930 costs practice hours and the postseason, and a second bad year costs spring practice too. (PR #1611)
- Every FBS and FCS program lives by the same rules, with the real rules of each season back to the 2000s. (PR #1611)
- Your academic staff writes you when the rate slips and when the ruling comes. (PR #1611)
- When bowls run short of winning teams, five-win teams get in by their progress rate. (PR #1611)
- Your own contract, negotiated (PR #1593): You can negotiate your own contract now, at a new school and at the job you have. What you agree is what you sign.
- Talk terms on any job offer: pay, length, what they owe you if they let you go, what you owe for leaving, bonuses, staff money and a building project. (PR #1593)
- Say what matters most to you and trade the rest for it. He answers with one deal, and he may be bluffing about his last number. (PR #1593)
- Hire an agent who reads the man across the table and can do the talking for you. (PR #1593)
- Your boss puts a new deal in front of you after a big season or when yours runs out. Ask him for one, or take another team's offer to him. (PR #1593)
- Bonuses pay out the day the season gets there, and a good season can add a year to your deal. (PR #1593)
- Option schools look for option coaches (PR #1631): A school that runs the option now looks for another option coach when its head coach moves on, so more option programs last.
- After a firing the school wants a change and looks at everyone. (PR #1631)
- Army, Navy and Air Force no longer go after each other's head coaches. (PR #1631)
- An academy keeps the option while its offensive coordinator's job is open. (PR #1631)
- Seniors decide, and transfers find the right level (PR #1555): College rosters turn over more like real life, and every senior now decides whether to play his fifth season.
- Seniors weigh one more year by their role, their love of the game, their money and their injuries. Some stop, and you hear about yours on New Year's Day or after your last game. (PR #1555)
- Transfers can come as depth, not only as starters, so more Power 4 backups find another Power 4 school. (PR #1555)
- Coaching staffs compare the men in the portal and call the best ones their open places can take. (PR #1555)
- Your class plan counts on some seniors leaving. (PR #1555)
- Stop building the tools' 123 programs on every quick check (PR #1616): no summary in the PR
- Keep NFL clubs under the cap all year (PR #1626): Every NFL club now stays under the salary cap all year from the day the league year opens in March, as in real life, and next year's cap room reads right in the trade screen.
- A deal a club has agreed to counts against its room at once, so it can't spend the same money twice. (PR #1626)
- Clubs make room for their draft class and for a tagged player's long-term deal. (PR #1626)
- The clubs' own trades follow the same cap rules as yours. (PR #1626)
- If you are over the cap you hear by how much before the league year opens. Whatever is still missing then, your cap manager finds for you. (PR #1626)
- Next year's room no longer counts money you only carried into this year. (PR #1626)
- Hold an NFL career in about 0.7 GB less memory (PR #1605): NFL careers need about 0.7 GB less memory at their busiest, so the game stays smoother on an 8 GB Mac.
- The season takes less memory week by week, so there is less to swap in and out. (PR #1605)
- Friday evenings, when recruits everywhere weigh their schools, need a third less extra memory. (PR #1605)
- Saves and autosaves hardly add any memory while they write. (PR #1605)
- Your saves load as before, and the same world plays out the same way. (PR #1605)
- Keep every block on the play record (PR #1602): Your blockers now get credit for every block they make. Open the Data section after a game and see who really cleared the way.
- Blocks downfield, on screens and on the climb to a linebacker used to be missing. They all count now. (PR #1602)
- The second man of a double team is on the record too. (PR #1602)
- A blocker's snap counts once, as real charting does it, however many men he blocked on it. (PR #1602)
- Film, grades and growth from games read the same full record. (PR #1602)
- Linebackers make the stops again (PR #1632): Linebackers now fill their own gaps and meet the back at the line, and pass rushers chase the ball once it's thrown. Defenses look and count like real ones, so your front seven's work shows up in the numbers.
- Each linebacker reads his keys and takes a gap, so he meets the runner at the line instead of waiting behind it. (PR #1632)
- Safeties stay behind the front and clean up, instead of running at the line on every handoff. (PR #1632)
- Linemen come off their blocks for a runner beside them, and pass rushers run down short throws and screens. (PR #1632)
- Tackles spread the way they do in real football: more for linebackers and the line, fewer for safeties. (PR #1632)
- NFL teams score about a point less a game, closer to real life. (PR #1632)
- Let small colleges change leagues or drop football (PR #1609): The college map below the FBS is alive now. Small schools change leagues, climb a level and start new conferences, and some drop football for good, each for reasons you can read.
- A school far from its league mates looks for a league closer to home. A league that runs short of members refills or ends, and a Division III league of six keeps its playoff place, as in real life. (PR #1609)
- Winning programs can move up a level, and leagues outside the power conferences call up FCS schools. (PR #1609)
- Small colleges that lose students and money can close or drop football. Their players, commits and coaches go free, so there is new talent in the portal every winter. If it is your school, its board writes to you first. (PR #1609)
- A school that brings football back starts with its new level's name and crowd. Colleges like Caltech hardly ever start a team. (PR #1609)
- On kicks, a quarterback you benched stays on the bench instead of coming back to hold, and high school film shows the lineman who snaps. (PR #1609)
- Every college staff watches transfers before it offers them (PR #1627): Every college staff now watches transfers before it offers them, so rivals can miss on a man, or find one you didn't.
- Rival staffs work through the portal with their own people and hours, like yours. A big staff gets to about 1,500 men in January, a small one to about 700. (PR #1627)
- Each staff makes its own grade of a man, so two schools seldom agree on him. Some transfers turn out less than their new school told them. (PR #1627)
- In a man's first days anyone may call. After that only the schools that watched his tape are still after him. (PR #1627)
- Your own evaluators get through six men a day, a real staff's pace, and also check the portal on Mondays through the spring. (PR #1627)
- Storms move games (PR #1637): Blizzards and hurricanes now move real games on your schedule, and a game lightning stops at night is finished another day. Watch your schedule and your inbox when snow is coming.
- NFL games wait a day or two, or go to a stadium with a roof. They are never called off. (PR #1637)
- College games move to another day, or don't count when no day is left. High school playoffs move a whole round at once. (PR #1637)
- When it gets too late to go on, you decide whether to end your game there or finish it another day. (PR #1637)
- Your own game waits at the exact play where it stopped, with the same score and clock. (PR #1637)
- Rain leaves the ball wet for a while after it stops, longer on grass than on turf. (PR #1637)
- Make NFL trade prices real (PR #1644): NFL clubs now pay for players what real clubs pay: a late pick for a useful starter, a high one only for a star. Shop a solid veteran or go after a star and see the difference.
- An ordinary starter goes for a fifth, sixth or seventh, however cheap his contract is. (PR #1644)
- Stars money can't buy still cost seconds and firsts. (PR #1644)
- Rebuilding clubs keep a young star with years left on his deal. (PR #1644)
- In cutdown week clubs trade the men they would cut, for late picks. (PR #1644)
- Small deals get done: a GM no longer wants a fifth on top of a man worth a sixth. (PR #1644)
- Defensive backs' hands decide what they pick off (PR #1648): Your ballhawks finally earn their money. A defensive back with great hands now turns the balls he reaches into interceptions, and one with stone hands drops them.
- Good hands decide who picks a ball off and who only knocks it down. (PR #1648)
- Safeties make far more of the interceptions, linebackers fewer, as in real football. (PR #1648)
- Ball Tracking shows: a good tracker is at the spot when a deep ball comes down, a poor one misjudges it. (PR #1648)
- Linebackers no longer knock down balls that fly over their heads. (PR #1648)
- Safeties and other players in your save get skills back that were cut when they were made. (PR #1648)
- Signing day keeps its class page (PR #1586): Signing day keeps its class page: who signed, who held off, who you lost, and the real reason for each. Force Sign now works for transfers too.
- The signing day page stays after the day is over, with December and February side by side. (PR #1586)
- Every commitment who held off and every recruit you lost has his real reason: grades, no place in the class, a flip, or the thing the other school beat you on. (PR #1586)
- Force Sign takes a ready transfer's yes even when your roster is full. You make room before the season. (PR #1586)
- Your staff never takes your class past its total on signing day, and never signs a man it first offered that same morning. (PR #1586)
- A recruit who calls you with his decision now does it before the news breaks. (PR #1586)
- Look at: Find recruits by state, or the roster of a big Texas high school. (PR #1576) the trade news in the weeks before the deadline, and any star you try to buy on the Trades screen. (PR #1608) Asking for you, in the days after Selection Day. (PR #1599)
- Docs and tooling merged too, no game change: Hold the Mac downloads at 0.2.1297 until the career crashes are fixed (PR #1613); Junior college moves: the measured page on the final rule, with a third winter (PR #1633); Junior college moves: the third winter on main as merged (PR #1639); The option offense: the merged code measured on three worlds (PR #1647).

## 0.2.1349 (25 Dec, shipped): his yes to a new position counts (PR #1542), make your boss's grades goal fair (PR #1600), show arrest rulings with your other rulings, and reinstate a suspended man before his court day (PR #1584), and 8 more
**TLDR:** 11 changes ship together. When a player agrees to change positions in a talk with you, the game now remembers it, so the move never comes back as a broken promise. Ask one of your backups to try a new spot. Your boss now asks for a fair number of eligible players, based on your level and the size of your roster. Plus 9 more below.
- His yes to a new position counts (PR #1542): When a player agrees to change positions in a talk with you, the game now remembers it, so the move never comes back as a broken promise. Ask one of your backups to try a new spot.
- A yes to a new position now counts in every one-on-one, in high school, college and the NFL. (PR #1542)
- Once he agrees, you can put the move on his practice plan right from the talk. (PR #1542)
- If he says no later, or you promise him he stays, his yes is gone and you need to ask again. (PR #1542)
- The practice plan now warns you before a new position breaks a promise you made him. (PR #1542)
- Make your boss's grades goal fair (PR #1600): Your boss now asks for a fair number of eligible players, based on your level and the size of your roster.
- The grades goal allows more players ruled out on big college rosters than before. (PR #1600)
- Transfers sitting out their year no longer count against you. (PR #1600)
- Your boss says the number in the goals meeting. (PR #1600)
- Show arrest rulings with your other rulings, and reinstate a suspended man before his court day (PR #1584): You decide when a man you suspended indefinitely comes back, and every arrest ruling now stands beside your other rulings.
- Reinstate a suspended player on the Rules tab any day while his case runs. (PR #1584)
- You see how many games he has sat and how that fits the charge before you decide. (PR #1584)
- Bring him back too soon and the room notices; his court day still counts the games he missed. (PR #1584)
- Arrests waiting for your ruling sit at the top of "Your rulings". (PR #1584)
- Tell the press he's suspended indefinitely and it now holds until you say otherwise. (PR #1584)
- Fewer letters, same news (PR #1588): The week's calls about recruits arrive as one list, and a big commitment day is one letter.
- The coaches who ring you about kids are gathered into one list each Monday. (PR #1588)
- Several commitments on the same day come in one letter, with a row for each recruit. (PR #1588)
- From that letter you can call every one of them, send each a note, or leave it to your staff. (PR #1588)
- Your day on the Ground map (PR #1590): Every morning the Ground map now tells you who warmed to you, who slipped and why. When a coach picks up your call, you get the full talk.
- The map has a new Your day tab: who moved overnight and why, the calls you missed, and what is still to come. (PR #1590)
- Your men's road is there too, man by man, with what each said on his night call. (PR #1590)
- The morning stop card names who moved and whose call you missed, with a way to see why. (PR #1590)
- A head coach who picks up your call now opens the same talk as when he calls you back. One full talk a week each. (PR #1590)
- Missed a call? Call him back from the same list. (PR #1590)
- Make Mac builds publish every time (PR #1574): no summary in the PR
- Write the extra swap file once, so GitHub's test machines stop freezing (PR #1598): no summary in the PR
- A hurt starter has to win his job back (PR #1595): An injury can now open a door: the man who fills in can play well enough to keep the job. Your staff makes the case, and your depth chart has the last word.
- When a starter is healthy again, his staff weighs both men instead of handing the job straight back. (PR #1595)
- A long absence, a new starter who plays well and a winning team all help the man who filled in. A settled star is still very safe. (PR #1595)
- It counts at every position, in high school, college and the pros. (PR #1595)
- Your staff tells you the day he is healthy when it wants to stay with the new man. An order you set yourself always stands. (PR #1595)
- He can win the job back later when the new man slips. (PR #1595)
- Weather that changes during games (PR #1607): The weather can now change in the middle of a game. Rain starts and stops, the wind turns, and lightning can clear the field at every level.
- Rain and snow come and go during a game, and your play calls, throws and kicks change with them. (PR #1607)
- Lightning stops play in college, the NFL and high school until 30 minutes after the last strike. (PR #1607)
- After a delay both teams are fresh, but legs are stiff for the first snaps and some fans have gone home. (PR #1607)
- A college or high school game that runs too late is finished the next day, or ends there if the lead is safe. (PR #1607)
- The schedule, the live game and the film view show when the weather turned. (PR #1607)
- The real future schedules (PR #1601): Your school's real future opponents are on its schedule. The 2026 season is the real one, and the years after it start from the games the schools have already announced.
- All of 2026's opponents are the real ones, at the real stadiums. (PR #1601)
- From 2027 to 2037 the games schools have already signed and announced are on the books, and your athletic director fills the rest. (PR #1601)
- League opponents the SEC, Big Ten, Big 12 and ACC have announced are played as announced. (PR #1601)
- USC and Notre Dame get their game again once the series is back. (PR #1601)
- Smaller schools play seven home games about as often as they really do. (PR #1601)
- A career still in its 2025 or 2026 season gets the announced games when you load it. The games you booked yourself stay. (PR #1601)
- Army, Navy and Air Force run the option (PR #1594): The service academies now play the triple option every week, the way they do in real life. In your current save they switch next spring.
- Army, Navy and Air Force run the ball on about four plays in five, and each staff has its own mix of under center and shotgun. Navy adds the Wing-T. (PR #1594)
- The offense follows its coaches. A school that hires an option coach may start running it, and one that loses him may drop it. (PR #1594)
- Option schools carry more running backs and linemen and fewer receivers, and they look for quarterbacks who can run. (PR #1594)
- Coaching an academy? Your staff offers you the option at the spring install meeting. It goes in only if you say yes. (PR #1594)
- Look at: a player's Development tab, "Learn a new position". (PR #1542) the grades goal on your scoreboard. (PR #1600) People, the Rules tab, "Sitting now" and "Your rulings". (PR #1584)

## 0.2.1338 (25 Dec, shipped): pay cut NFL veterans what they're owed (PR #1532), your saves and your notes are safer (PR #1547), refused NIL deals don't just disappear (PR #1523), and 38 more
**TLDR:** 41 changes ship together. Cutting an NFL veteran in season now costs what it really costs: with four seasons in the league he's owed the rest of his salary. The release window shows it before you decide. Your notebook and depth chart plans now stay with your career, whichever save you open. AFM also asks before anything could cost you a career. Plus 39 more below.
- Pay cut NFL veterans what they're owed (PR #1532): Cutting an NFL veteran in season now costs what it really costs: with four seasons in the league he's owed the rest of his salary. The release window shows it before you decide.
- A veteran cut after your first game gets termination pay: it hits your cap that day and he collects it after the season, once in his career, or twice if the first one was small. (PR #1532)
- Sign a veteran after week 1 and only part of his deal is protected, so waiting a week can save you money. Other clubs wait too. (PR #1532)
- When a cut player's deal says so, what his next club pays him comes off what you still owe him, and you get the cap room back. (PR #1532)
- Other clubs weigh what a veteran is owed before they pick who goes. (PR #1532)
- Your cap page names each charge: termination pay, and guarantees paid by a man's next club. (PR #1532)
- Your saves and your notes are safer (PR #1547): Your notebook and depth chart plans now stay with your career, whichever save you open. AFM also asks before anything could cost you a career.
- Notes and plans you made after an autosave show when you load it, and saving keeps them. (PR #1547)
- Deleting or renaming a save no longer takes your notes and plans from a career that still needs them. (PR #1547)
- Save asks before it replaces a save this career didn't come from, and tells you whose it is. (PR #1547)
- Quit from the Dock, logging out and shutting down now ask you to save first. (PR #1547)
- If a save won't open, your current career stays open with every day you played. (PR #1547)
- Refused NIL deals don't just disappear (PR #1523): When NIL Go refuses a deal, the people around it now decide what happens next. Schools, donors and players can all make a choice that ends up in front of the College Sports Commission.
- Some staffs go around the revenue cap and pay a refused deal another way, and the Commission can investigate them for it. (PR #1523)
- A donor may pay a refused deal himself, and now that can happen at your program behind your back. (PR #1523)
- A player can take his refused deal to a neutral arbiter and win it back. (PR #1523)
- Your director of compliance brings you your refused deals on July 1: leave them, go to the arbiter, or break the rule knowingly. (PR #1523)
- Other schools now fight thin Commission findings instead of always accepting them. (PR #1523)
- Flags on the try count (PR #1541): A penalty on a two-point try or an extra point is now enforced the way the real rules do it, and you decide what to do with it.
- A flag that wipes out a two-point try has it played again from the new spot. It no longer counts as a failed try. (PR #1541)
- After a foul on an extra point you can switch to going for two from closer, or kick again. (PR #1541)
- If they foul on your good kick, keep the point or take it off the board and go for two. (PR #1541)
- Other coaches make the same choices from the new spot and the score. (PR #1541)
- The NFL, college and high school each follow their own rule book. (PR #1541)
- Smaller schools get their own race (PR #1545): Coaching below the top level now feels like its own world. Your job is judged by your division's playoff and league title, and every division has its own weekly ranking to climb.
- Your boss asks for a playoff place, not a bowl game nobody at your level plays. (PR #1545)
- Every division has its own top 25 from October, with who would be in the playoff today. (PR #1545)
- Late-season games are big when a league title or a playoff place is on the line. (PR #1545)
- Coaches at smaller schools keep or lose their jobs about as often as in real life. (PR #1545)
- Schools that give no scholarships now offer a roster place. (PR #1545)
- Bowl opt-outs follow this year's draft grades (PR #1566): From the 2027 season, players decide whether to skip their bowl on the draft grade they earned this year.
- A player who climbs into the first three rounds this fall can now sit out his bowl. (PR #1566)
- A player whose grade fell since last year no longer sits out on the old one. (PR #1566)
- An underclassman's choice follows this year's plan to declare or stay. (PR #1566)
- Draft boards keep everyone until the deadline (PR #1535): Big boards, mocks and public ranks now keep every prospect who can still declare, right up to the deadline. January's boards read like the real ones.
- Seniors and undecided juniors keep their public rank through December and early January. (PR #1535)
- A player on a team still in the playoff keeps his until his own later day. (PR #1535)
- A player who goes back to school leaves the boards that day, and nobody "rises" just because he left. (PR #1535)
- Find prospects, the prospect card, the draft outlook and player talks all agree on who can still come out. (PR #1535)
- All-America and all-conference teams earned on the field (PR #1527): The honor teams now go to the players who had the best seasons. Watch December to see which of your men made a team.
- All-America and all-conference teams are picked position by position from the season's stats and film, with first and second teams, and third teams in the top division. (PR #1527)
- The news names the players, and your inbox lists every one of yours with his spot and team. (PR #1527)
- The Doak Walker, Biletnikoff and the other position awards now name finalists in rivalry week, and the winner comes from them. (PR #1527)
- Junior colleges have their own All-America teams. (PR #1527)
- A player's page shows each team he made, and History has a new Honor teams view for every season. (PR #1527)
- Leaving a college job has a price (PR #1536): Resigning before you take another college or NFL job no longer skips your buyout. You see what your next team would pay before you decide.
- Resign or retire and your next college or NFL team still buys out your old deal for up to a year. (PR #1536)
- The price shrinks as you wait, and ends with your old deal. (PR #1536)
- The question before you resign says who pays, how much and until when. (PR #1536)
- Computer coaches follow the same rule, and schools weigh the cost when they call them. (PR #1536)
- Hiring a coach who just walked away from a school can cost you too: the Hiring screen shows it. (PR #1536)
- Bring back college football's long runs (PR #1522): College backs break long runs as often as real ones. Defenders who read the game slowly now get beaten by a good cut.
- A runner's cut can leave a defender on the wrong angle. Smart, quick-reading defenders recover fast, slow readers get left behind. (PR #1522)
- College backs go 20 yards or more about a third more often, and college teams score at real rates. (PR #1522)
- NFL runs lose the extra 8 to 12 yard gains they had, because safeties now come up to meet the run sooner. (PR #1522)
- A receiver hit right as he catches the ball goes down more often instead of always squeezing out a few yards. (PR #1522)
- Coaches call plays from what works in these games. (PR #1522)
- Your say on the week's plan (PR #1540): You can now take, change or drop each thing your coordinators want to do differently this week, and see why they want it.
- Five things have their own row: two tight ends or more, runs from the gun, motion, man coverage and blitzes. (PR #1540)
- Each row says why your coordinator wants it, your usual share this season and about where the plan puts it. (PR #1540)
- Your pick holds on game day and ends after that game. Your identity stays as it is. (PR #1540)
- Open parts of the call sheet are drawn up again to match. Parts you approved keep their plays. (PR #1540)
- After the game, your changes come back with how often they showed and what they gave. (PR #1540)
- Blockers leave the man who is already making the tackle (PR #1571): Blockers no longer waste themselves on a defender who already has your runner. They go and get the next man instead.
- Linemen and lead blockers pick up the next free defender when a tackle has started. (PR #1571)
- Backs gain a little more after first contact, most of it on runs of 3 to 9 yards. (PR #1571)
- Blocking stats are fairer: a lineman no longer gets credit for holding the man who made the tackle. (PR #1571)
- It works the same on screens and kick returns. (PR #1571)
- The real recruiting calendar (PR #1514): Recruiting now follows the real NCAA calendar, and every level has its own. Plan your visits, junior days and road trips around the same dates real staffs do.
- FBS and FCS run on their real published calendars, day by day, from 2021 to 2027. (PR #1514)
- Division II has its own calendar. Division III, the NAIA and junior colleges have no closed periods, so you can visit and call all year. (PR #1514)
- Junior days fall in late January and March at FBS, when campuses are open. (PR #1514)
- Small-college staffs now go out on the road to see recruits. (PR #1514)
- The Calendar, Compliance, Visits, Ground and Schedule screens show your own division's periods. (PR #1514)
- NFL contract pages on the game's own money (PR #1528): Every NFL player's page now has a full Contracts & Finances section: his deal year by year to the dollar, what he has been paid this season, what a release or a trade would cost, and everything he has earned.
- Contract: base, cash, cap hit and what is still guaranteed each year, the deal's terms, the fifth-year option and what kind of free agent he'll be. (PR #1528)
- Release or trade today: dead money now and next year, the cap saved, the injury settlement, a June 1 designation, and what the buyer takes and the seller keeps. (PR #1528)
- Financials: pick a year for his cash and the club's cap charge side by side, and this season's checks paid and to come. (PR #1528)
- Career earnings: what he was paid each season, with every club he played for and his service time. (PR #1528)
- How he came into the league now shows under his name; click it to open his contract. (PR #1528)
- NFL clubs change course in season (PR #1543): NFL clubs now change course during the season. A losing contender starts selling before the trade deadline, and a surprise winner starts buying.
- Every week each club looks again at its record, injuries, quarterback and the age of its core, and decides whether it is chasing a title or playing for next year. (PR #1543)
- The news tells you when a club starts listening to offers or calling around for help. (PR #1543)
- Injuries now count in a club's playoff odds, so losing key players changes what it will pay. (PR #1543)
- Clubs can trade players they signed this year, from training camp on. (PR #1543)
- The Trades screen no longer lists players on injured reserve, and marks hurt players who can't be traded. (PR #1543)
- A calmer inbox (PR #1519): Your inbox now sums things up in one letter with a list, so the mail that needs an answer stands out.
- Your recruiting coordinator sends one list on Mondays with every recruit you are about to lose your head start on. (PR #1519)
- When several players plan to leave, one letter shows who, why, and what would keep each of them. (PR #1519)
- Nobody asks to talk about his future in the locker room minutes after your season ends. (PR #1519)
- Outside a transfer window, portal entries and landings come once a week. (PR #1519)
- Slipping recruiting areas come as one memo a month. (PR #1519)
- Late draft picks go to backups, not to kickers (PR #1549): Clubs now use late draft picks on backups and depth, the way real clubs do, instead of on kickers and punters.
- About two or three kickers and as many punters go in a draft, down from about five and four. (PR #1549)
- A club drafts a kicker only when he is clearly better than the one it could sign for nothing after the draft. (PR #1549)
- From round 4, clubs look at how thin they are behind their starters, most of all where backups play a lot. (PR #1549)
- A pick's reason now tells you when a club was thin behind its starters. (PR #1549)
- Each college division plays by its own academic and eligibility rules (PR #1565): Every college level now plays by its own real academic rules, so small-college rosters hold real students and your signees have to finish the job in class.
- Division III and NAIA schools have admission standards of their own, from an open door at a C+ to MIT. (PR #1565)
- A signee's last term counts: he can miss out, sit his first year or finish strong and play right away. (PR #1565)
- Pass fewer than 9 hours in the fall in Division I and you miss the first four games next season, unless summer school wins them back. (PR #1565)
- Redshirts and seasons follow each division's real rules, and Division II players now get five seasons in five years. (PR #1565)
- Your staff tells you when your own admissions office won't take a recruit. (PR #1565)
- Let an injury end a college career (PR #1570): Some college players now have their careers ended by an injury, as in real life. A third concussion or a badly torn knee can be the last one.
- Every injury is weighed: what it is, what he has been through before, whether he plays and how much he loves the game. (PR #1570)
- Starters nearly always come back. Men who rarely play walk away more often. (PR #1570)
- Doctors decide on heads, necks and backs, so a player can stay out for weeks before you know. (PR #1570)
- Your trainers write to you when a career is over and tell you if he keeps his scholarship. (PR #1570)
- His place opens at once in the offseason, and the next season if your roster was already handed in. (PR #1570)
- A real triple option (PR #1575): High schools that call the triple option now run the real play: hand it to the diving back, keep it, or pitch it outside.
- The quarterback reads two defenders, one after the other, and a sharp reader picks right more often. (PR #1575)
- A back trails him for the pitch, on the correct side. (PR #1575)
- Every defender has one man to take, and an undisciplined one can lose his. (PR #1575)
- This is the first step toward Army, Navy and Air Force running their real offense. (PR #1575)
- Next for you stops for your game week, and a long press can be watched and stopped (PR #1564): Next for you now stops for your game week: the plan when it is ready, the day before the game if you still have parts to check, and the morning after.
- One stop when your staff's game plan is in, with a door to the call sheet and a way to leave it to them for the week. (PR #1564)
- The morning after your game opens on its own, with Continue as well. (PR #1564)
- A recruit you are chasing yourself who picks another school stops Next for you, and so does a commitment who flips. (PR #1564)
- A long press shows the day it is on, and Stop here ends it where it stands. (PR #1564)
- Handing the game to your staff tells you how many parts of the plan you haven't checked. (PR #1564)
- College money from the real schools (PR #1563): College budgets now follow the real schools, so money feels right wherever you coach. A program its university backs, such as UConn or James Madison, has far more to work with than Louisiana-Monroe.
- Each university gives its athletic department what the real one does. (PR #1563)
- Smaller schools earn, travel and pay for scholarships like their real selves. (PR #1563)
- When you agree to buy out a player in the portal, the money leaves your budget only when he signs with you. (PR #1563)
- In contract talks, a player's numbers count from the whole season, even if you took the job halfway through it. (PR #1563)
- Coaches at the biggest schools now get a raise written into every year of their deal. (PR #1563)
- Hide the head coach's buttons from assistants (PR #1572): As an assistant you now see your own job, not your head coach's. Buttons you could never use are gone, and your first week gives you your own work.
- Hiring, NIL deals, the draft board and the scouting department show where things stand, without the head coach's buttons. (PR #1572)
- As an NFL coordinator, your club now runs its own draft. You no longer land in the war room. (PR #1572)
- Your first week at a new job covers your depth chart, your side of the game plan and your players' plans. (PR #1572)
- The staff page knows you arrived as an assistant and no longer says you took the program over. (PR #1572)
- Your film, your trips, your interviews and your word on your players are still yours. (PR #1572)
- The job hunt answers you (PR #1544): After you lose or leave a job, the hunt for the next one now works the way it should. Every school you talk to gives you an answer, and your old one stays in the past.
- When a job you wanted goes to someone else, you get a letter the next morning with who they hired and why he had the edge. (PR #1544)
- An interview you hadn't had yet is called off if the school hires someone first, or if you take another job. (PR #1544)
- A school that fired you, or that you resigned from, won't call you again this hiring season or the next. (PR #1544)
- Your old team's stories move to its next head coach. The ones about you come with you. (PR #1544)
- Mail from jobs you left has its own list in the inbox, "From past jobs". (PR #1544)
- High school head coaches are fired at a real rate (PR #1582): High school head coaches keep their jobs about as long as real ones. The yearly turnover on the coaching market is back to a realistic size.
- About 8% of high schools now fire their head coach in a year, down from about 16%. (PR #1582)
- About 18% of head jobs open each year, close to real counts from Texas, Florida and Southern California. (PR #1582)
- A coach whose team meets expectations is safe. One bad year costs a job about one time in four, not one in two. (PR #1582)
- Most new head coaches still come from within 50 miles. (PR #1582)
- One move on your draft board moves one man, and new reports still move the rest (PR #1562): Move a prospect on your draft board and only he moves. Everyone else keeps rising and falling with your scouts' new reports.
- A player you move holds the number you gave him until you move someone past him. (PR #1562)
- Players you moved carry a "You" mark with your staff's own rank for him. (PR #1562)
- One click gives a player back to your staff's order. (PR #1562)
- Left to pick for you, your staff takes the player you put on top, then drafts for value and need. (PR #1562)
- "Your board" ranks show on prospect cards and at the combine from day one, not only after your first move. (PR #1562)
- Who got no NIL money (PR #1567): After the 1 July NIL payday you now see exactly who got nothing and who took it badly, by name. Your collective's total is the donors' money alone.
- One letter on payday lists every scholarship player who was paid nothing, with what a man in his role usually gets. (PR #1567)
- The NIL desk keeps that list, and marks anyone who has left since. (PR #1567)
- The payday reminder counts your signees who have no deal yet, not only the players already on campus. (PR #1567)
- "Your collective" shows what donors gave. The school's revenue share has its own line. (PR #1567)
- Good NFL veterans find a club (PR #1579): NFL clubs with cap room now spend it, and good veterans sign for real money before the season instead of sitting at home all summer.
- Free agency stays open through training camp, right up to the first game. (PR #1579)
- A club with far more cap room than it needs pays over the usual price, so rebuilding teams rent good veterans for a year. (PR #1579)
- Clubs restructure a deal or let a backup go when a clear upgrade is still on the market. (PR #1579)
- A veteran who signs in August gets a fair price, not the minimum. (PR #1579)
- Speed up days with recruiting visits (PR #1573): Fall weekends with recruiting visits play faster.
- Fridays full of official visits no longer stop to look up every school again for each visit. (PR #1573)
- Winter days with home visits are quicker too. (PR #1573)
- Visits, promises and commitments come out exactly as before. (PR #1573)
- Pay NFL players for the playoffs (PR #1581): NFL players now get paid for the playoffs, with the league's real amounts for every round. Open a champion's Career earnings tab to see what his run was worth.
- Every man who qualifies gets the same amount: in the 2026 season $64,500 for a divisional game and $188,000 for winning the Super Bowl. (PR #1581)
- The league pays it, so it never touches your cap. (PR #1581)
- Injured men, late signings and men who left during the season are paid by the real rules. (PR #1581)
- Past playoff runs in your save are added to career earnings the first time you load it. (PR #1581)
- Both clubs' cap in your trades, this year and next (NFL-003 part 1) (PR #1583): Your trades before the season now read the cap the way the league does, so a deal the cap allows is no longer turned down.
- Before the first game only a club's 51 biggest cap hits count, and your trades now follow that rule for both clubs. (PR #1583)
- A player who comes in can push a smaller contract off the count, so he may cost less room than his cap hit. (PR #1583)
- Both clubs are checked on the same numbers the new trade screen will show. (PR #1583)
- Throw NFL deep balls with a real arc so NFL scoring comes down (PR #1587): NFL games score closer to real ones, because deep passes now have to be dropped over the coverage instead of being fired in flat.
- NFL passers complete 38% of their throws of 20 yards or more, as real ones do. It was 45%. (PR #1587)
- NFL teams score about 1.4 points a game less. (PR #1587)
- Safeties and corners have time to get to a long ball, so more of them are broken up or picked. (PR #1587)
- A big arm still drives the medium throws and still reaches farther down the field. (PR #1587)
- College and high school games stay about where they were. (PR #1587)
- Your scouts work all year (PR #1568): At an NFL club your scouts now work the whole year, day by day. The next draft class opens in May, and every look lands on the day it was made, so you can act on it.
- The spring meetings bring your area scouts' own names in May. They film their lists in June and late July. (PR #1568)
- School visits run from mid August to Thanksgiving week, then your national scouts and your director check the top of your board week by week. (PR #1568)
- Top-30 visits come a few a week in March and April. The names on your list go first, and your staff fills the rest. (PR #1568)
- A player who goes back to school keeps his file, your notes and your tier for next year. (PR #1568)
- Scouts may only speak to seniors, declared players and up to five underclassmen a school names. Calling another underclassman's family can bring in the league office. (PR #1568)
- Keep your seniors, classes and numbers through January (PR #1580): January now plans like a real staff: your seniors with a year left stay in next fall's plan, and a playoff team keeps its numbers and classes until its last game.
- The portal desk and your needs map no longer count a player with a season to come as already gone. (PR #1580)
- Players keep their jersey numbers for as long as they are on your team, whoever leaves or arrives. (PR #1580)
- A team still in the playoff keeps this season's class years until its run ends. (PR #1580)
- The portal's opening day page tells you when the window is open, when it closes, and takes you to the portal desk. (PR #1580)
- Bowls picked the real way (PR #1589): Bowls pick the team that fits them, teams and players can say no, and the playoff committee notices a lost quarterback.
- Bowls weigh fans, distance and last year's guests, not only the ranking. (PR #1589)
- A team can turn its bowl down. The next team asked plays, and a power league fines the school. (PR #1589)
- You decide on your own bowl until Tuesday, on the letter or the schedule page. (PR #1589)
- The committee drops a team that lost its starting quarterback for the season. (PR #1589)
- Players from the whole draft board skip bowls now, not only early picks. (PR #1589)
- One decision for a high schooler's other sports (PR #1546): High school players now have one clear set of other sports, and everything in the game agrees on it. A kid listed at track has the meet times to go with it.
- A player can play one sport in the winter and one in the spring, such as basketball and track, and he keeps them as he grows. (PR #1546)
- Basketball and wrestling are now common, where almost every multi-sport kid used to play baseball. (PR #1546)
- Better athletes play more sports: about three in four of the best recruits do. (PR #1546)
- Big men on the track team throw the shot, and your scouts no longer call them sprinters. (PR #1546)
- Your current save keeps the sports and times it has already shown you. (PR #1546)
- Compliance for high schools and NFL clubs (PR #1585): High school and NFL coaches now have a Compliance screen of their own, and if you're suspended it tells you exactly which games you miss and when you're back.
- See how long you're out, who has your games and the first game you get back, at every level. (PR #1585)
- High schools: what your state hands out for recruiting a player, who is ruled out, probation and the playoffs. (PR #1585)
- NFL: the club's compliance office, forfeited picks, players sitting and the league's rules. (PR #1585)
- Press a case to see where it stands, at NFL clubs too. (PR #1585)
- A suspended high school coach no longer calls his own game live: your staff has it. (PR #1585)
- Medical worries reach the mock drafts (PR #1578): Mock drafts and public boards now hear when clubs' doctors worry about a prospect, so a big draft-day fall comes with a warning.
- From the week after the combine, word gets out when a club's doctors fail a prospect or have a major concern over an old injury. (PR #1578)
- The more clubs say it, the further he drops on public boards, in mock drafts and in your staff's own mock. (PR #1578)
- The news names the injury and how many clubs are worried. Your own club's doctors never talk. (PR #1578)
- Clubs still make up their own minds, so one worried club doesn't stop another from taking him early. (PR #1578)
- Your facts count in talks (PR #1548): When you make a point with a real fact in a talk, the person across now weighs it for what he cares about. Bring your record, your numbers and the market, and use them.
- Say it your way: "we won ten games", "10-3" and "five wins to ten" all count. (PR #1548)
- Coaches, your boss, agents and other clubs' GMs now feel the facts you put in front of them. (PR #1548)
- A good number is heard as praise, because everyone in the talk knows where it ranks. (PR #1548)
- National ranks, sacks, turnovers, single-game scores and the polls are now checked, so a made-up one gets caught. (PR #1548)
- Ask your boss whether he is behind you, and he answers that. (PR #1548)
- The new NFL trade screen: both clubs side by side (NFL-003 part 2) (PR #1592): Trading in the NFL now happens on one screen with both clubs side by side. You can see each club's cap this year and next before you ask.
- Your club and theirs each get a board with cap room now, the change and room after the trade, plus next year's line. (PR #1592)
- Draft picks are tickets you tap and players are cards with faces, search and a position filter. (PR #1592)
- Open the cap figures for a full breakdown of both clubs' money in the deal. (PR #1592)
- Ask their GM for an answer, call him, or add a condition that moves one of your picks up a round. (PR #1592)
- Calls from other clubs, your trading block and your trade history have their own tabs. (PR #1592)
- Let college and high school injuries need surgery (PR #1596): College and high school players can now suffer the injuries that need surgery, so losing a man for the season is no longer only about torn ACLs.
- A shoulder, foot, neck, hip, knee or broken bone can need an operation and cost most of a season. (PR #1596)
- Players aren't hurt more often: some of the injuries they already had are now the serious kind. (PR #1596)
- High school players need surgery less often than college players. (PR #1596)
- Your trainers tell you when a player needs surgery. (PR #1596)
- A long injury opens a roster place, stays on his record and reaches the NFL's doctors at the draft. (PR #1596)
- Look at: release a veteran backup in October and read the cost before you confirm. (PR #1532) load an autosave and open the notebook. (PR #1547) your compliance meeting on July 1, then the world's cases on the Infractions page. (PR #1523)

## 0.2.1297 (25 Dec, shipped): take a coach's call back in Ground (PR #1561)
**TLDR:** When a high school coach calls you back, you can now pick up. Take the call and have the talk he was calling for.
- The day stops when he calls, and the card has a Take the call button. (PR #1561)
- Ground's week lists every coach calling you back, with the day and the hour. (PR #1561)
- A head coach's call opens as a full talk: ask about his kids, tell him where they stand, or invite him to your clinic. (PR #1561)
- You see what missing him means: a coach who trusts you tries once more, others don't. (PR #1561)
- Look at: leave a coach a message in the morning, then press Continue. (PR #1561)

## 0.2.1296 (25 Dec, shipped): a Handbook page on rules and infractions (PR #1488), goals that fit your program (PR #1370), a defensive foul on a touchdown is enforced on the try, the kickoff or the next series (PR #1388), and 67 more
**TLDR:** 70 changes ship together. The Handbook now explains how rules, cases and penalties work at every level. The ? on the compliance and case screens opens it beside you. Your boss now sets goals from what your program really lives up to, and a season that beats them earns you something. Win more than anyone expected and ask for your reward. Plus 68 more below.
- A Handbook page on rules and infractions (PR #1488): The Handbook now explains how rules, cases and penalties work at every level. The ? on the compliance and case screens opens it beside you.
- How breaks happen, who finds out and what your part is. (PR #1488)
- What high school, college and the NFL each do differently. (PR #1488)
- On the Compliance, Cases and Infractions screens, the ? points out what each part shows. (PR #1488)
- Goals that fit your program (PR #1370): Your boss now sets goals from what your program really lives up to, and a season that beats them earns you something. Win more than anyone expected and ask for your reward.
- Your boss tells you what he expects, what would be a good year and what would be a special one. (PR #1370)
- Only what he expects counts against you. Missing a special year costs nothing. (PR #1370)
- Beat the bar and he calls you in to talk about a new deal, money, facilities or your staff. (PR #1370)
- The press, recruits, players and donors judge you against your own program's history, so seven wins mean something different at every school. (PR #1370)
- Raise expectations in public and you'll be held to them. (PR #1370)
- A defensive foul on a touchdown is enforced on the try, the kickoff or the next series (PR #1388): A late hit on your touchdown now costs them. Take the yards on the try and go for two from the 1, or push their return back on the kickoff.
- Fouls by the defense on a touchdown are no longer thrown away. (PR #1388)
- You choose where the yards go: the extra point or two-point try from half the distance, or the kickoff. (PR #1388)
- In college and high school overtime you can make their next series start farther back instead. (PR #1388)
- Rival coaches choose the way real ones do, and the rules follow the level and the season you play in. (PR #1388)
- The play-by-play says who fouled and where the yards went. (PR #1388)
- Make overtime play by its real rules (PR #1397): Overtime now plays like the real thing. A team that's behind fights for the points it needs until the last snap.
- A team down a touchdown in overtime goes for it on fourth down and never kicks its season away. (PR #1397)
- An interception or kick returned for a touchdown in overtime ends the game on the spot. (PR #1397)
- No more extra points once the game is won. (PR #1397)
- Your fourth-down chart and your staff's advice now work in overtime and know what you need. (PR #1397)
- Time of possession reads right after an overtime game. (PR #1397)
- Call fourth downs by the score, the clock and the exact yards (PR #1469): Fourth downs are called like real ones: teams play the first quarter like a first quarter, and with the game on the line they do what keeps it alive.
- A team down a field goal with a minute left kicks when it is in range and goes for it when it isn't, instead of punting the game away. (PR #1469)
- Teams down two scores no longer gamble early, and go for it far more once time runs short. (PR #1469)
- Fourth and a long yard is judged as what it is, not as fourth and 3. (PR #1469)
- Bold head coaches go for it clearly more often than careful ones, and a strong offense or a weak kicker changes the call too. (PR #1469)
- Your analyst's win chances and your fourth-down chart now count the score, the clock and the timeouts. (PR #1469)
- Change your lineup during a game (PR #1417): You can now bench a struggling player, switch quarterbacks, rest a tired starter or give a young player snaps while the game is being played. The coaches across from you do it too.
- A new Lineup panel at every stop and at halftime shows your men and their day so far. Sit someone for a series or the rest of the game, choose who takes his place, or put him back in. (PR #1417)
- Your staff tells you when it wants a change and why. Make it, or keep him in. (PR #1417)
- AI coaches pull a quarterback about as often as real ones do, mostly from halftime on and nearly always when they are behind. (PR #1417)
- A back who loses the ball may sit a series, and a corner who keeps getting beaten may lose his place. (PR #1417)
- Players remember it. A benching a player earned stings less than one he didn't, and the man who came in is glad you trusted him. (PR #1417)
- Bring college runs, sacks, short throws and picks to real (PR #1412): College football plays more like the real thing: runs have to be earned, quarterbacks get rid of screens in time and turnovers count again.
- College and high school tacklers finish their tackles, so running backs no longer gain a yard too much every time they touch the ball. (PR #1412)
- Quarterbacks throw the screen before the rush gets there, and the ones who feel pressure do it best. (PR #1412)
- Quarterbacks in your league are judged against each other, so a good college passer sees the blitz in time. (PR #1412)
- Short tosses to backs and receivers are caught as often as they should be. (PR #1412)
- Interceptions happen as often as in real college and pro games. (PR #1412)
- Your defense plays the coverage you asked for (PR #1462): Your word on coverage now holds on the field: ask for 95% two-high and your defense plays 95% two-high, rain or shine.
- Promises of two-high, single-high, robber or man coverage are kept in full. (PR #1462)
- Your weekly answers to an opponent's groups (how much man, how often five or more rush) are played as you set them. (PR #1462)
- Your coordinator drafts his call sheet to your word and never swaps it out. (PR #1462)
- He still makes his own call at the goal line, on short yardage and when protecting a lead, and those snaps no longer count against a promise. (PR #1462)
- Promise a quarterback no designed runs and none are called. (PR #1462)
- Bring running back numbers back to real (PR #1472): College rosters carry the right number of players at every position again, and coaches stop shuffling whole groups between positions every fall.
- Running back rooms are back to a normal size, and receiver rooms are full again. (PR #1472)
- A coach moves the player who gains most from a switch, then looks at the room again before moving anyone else. (PR #1472)
- About one returning college player in twenty now changes position in a year, as in real life. It had been about one in eight. (PR #1472)
- Linebacker, tight end and safety rooms sit closer to real rosters too. (PR #1472)
- Help that matches the screen (PR #1492): The ? on every screen now opens the help for that screen. The Handbook has new pages on Ground, donors and facilities, walk-ons, roster moves, standings, your career and more.
- Press ? on any screen to read how it works without leaving it. (PR #1492)
- New Handbook pages for the screens that had none. (PR #1492)
- On screens with tabs, the ? follows the tab you're on. (PR #1492)
- The page on game day talks is back. (PR #1492)
- Better player heads (PR #1490): Player heads look a lot more natural: real skin tones, real hair colours and nobody's hair cut off at the top. Open your roster and look at a few familiar faces.
- Lighter skin no longer looks grey, and brows and beards match a man's hair. (PR #1490)
- Afros, locs and other tall hair fit in the picture. (PR #1490)
- Hairlines and beards have soft, natural edges, and stubble blends into the skin. (PR #1490)
- Scars, broken noses, earrings and neck tattoos now show on the head. (PR #1490)
- Heads are drawn again as you come across them, so your players keep their own faces. (PR #1490)
- Make recruits choose by the room at their spot (room read RR2) (PR #1420): Recruits now pick schools by how they really stack up against the players at their position, the same way they talk about it.
- A top recruit isn't scared off by a big room of players he's better than. (PR #1420)
- A senior ahead of him counts as one season in his way, not his whole career. (PR #1420)
- Confident recruits shrug off a close rival. Unsure ones worry about him. (PR #1420)
- Transfers judge a new school's depth chart the same way. (PR #1420)
- Staffs plan ahead for players who may leave (PR #1415): Your staff now plans your recruiting class around the players who are likely to leave, starters included. When a restless starter may be gone by January, his spot shows up as a need while there is still time to fill it.
- A starter who may leave for more money or a bigger school now counts as a spot you may need to fill. (PR #1415)
- Backups and redshirts are read man by man too, not all the same. (PR #1415)
- The read is your staff's best guess: coaches who know their players well see it coming sooner. (PR #1415)
- Other schools plan their classes the same way. (PR #1415)
- Coaches build through the portal their own way (PR #1468): College staffs now save room for transfers the way their head coach likes to build. Some schools reload in January, others grow their own.
- Every head coach has a habit: how much of his class he wants from the portal. (PR #1468)
- A new head coach turns over far more of his roster, and one who stays leans more on high schoolers each year. (PR #1468)
- A recruit good enough to play right away can still take a place a school was saving. (PR #1468)
- Power conference schools now bring in about 22 transfers a year, up from 8, close to real life. (PR #1468)
- Your own class stays yours to plan. (PR #1468)
- Force Sign: take a ready recruit past the plan or a full class (PR #1467): You decide who joins your class. Press More, then Force Sign on any recruit who is ready to say yes, and he commits on the spot.
- Force Sign works past your staff's plan at his position and past a full class, and he keeps his place through signing day. (PR #1467)
- Before you confirm, you see how far over the class goes and how many players have to leave or be cut. (PR #1467)
- Your staff now goes up to two past its plan at a position for a better recruit, so fewer yeses wait while you have places. (PR #1467)
- The letter, your to-do list and the board now say whether the class is full or the call is simply yours. (PR #1467)
- One roster count, and who has to go (PR #1440): Your roster count now reads the same on every page, and a new Roster count page shows exactly who counts, why your limit is what it is and who your staff would cut. Open it whenever a page says you are over.
- Every page that shows your roster against the limit uses one number and one sentence, and opens the same page. (PR #1440)
- The page names everyone who doesn't count and why: men in the portal, in their last season, exempt under the House settlement and more. (PR #1440)
- If the NCAA took places away, you see how many, through which season and when it was ruled. (PR #1440)
- Your staff lists who has to go and why. Keep a man, plan his cut or cut him now. If you are still over the evening before your first game, your staff cuts to the limit by that list. (PR #1440)
- A walk-on starter can get his scholarship even when the roster is full. (PR #1440)
- Make official visit days fast (PR #1463): Continue moves faster through recruiting season. Try it on a visit weekend in the fall.
- Official visit days no longer slow down as more schools get punished by the NCAA. (PR #1463)
- Every day of a college career takes a little less time. (PR #1463)
- A recruit's page opens faster when your own program is under a visit cut. (PR #1463)
- Nothing about recruiting itself changed. (PR #1463)
- Let families disagree with their son (PR #1451): Recruits' families now have minds of their own. Find out who wants what before signing day.
- Parents, grandparents and trainers want what their own life makes them want: money when it's tight, a son close to home, a degree, their old school. (PR #1451)
- They sometimes want a different school than he does, and how much they count depends on the family and the boy. (PR #1451)
- In talks and calls both sides say so, and once you know who decides, his file shows what the family wants. (PR #1451)
- After a campus visit your staff tells you when the family saw it differently than he did. (PR #1451)
- Ground's Leads page: your staff sorts the pile and brings a short list (PR #1430): Your staff now sorts your Ground leads for you and brings a short list with a reason for each name, and the Leads page opens on a real lead.
- Your personnel staff reads every lead's reel on Mondays and tells you who clears your level. (PR #1430)
- A short list of the best twelve, each with why: the read, who told you, your class's need and the clock. (PR #1430)
- Every lead in one table you can filter by your staff's read, position, class and who told you, search and sort. (PR #1430)
- A senior's next step no longer sends you to a June camp after he has left school. (PR #1430)
- Ask once, and offer to save, when a career closes (PR #1453): Closing your career now asks once and can save for you. If a save fails, your career stays open and tells you why.
- Choose Save and close or Close without saving, with the time of your last save. (PR #1453)
- The close button, ⌘Q and Restart now ask first too. (PR #1453)
- Starting a new career no longer asks twice. (PR #1453)
- Loading your own save never writes over it first. (PR #1453)
- Filters that say so (PR #1457): Hover cards now leave when their page does, and an empty list tells you which filters emptied it, with one button to clear them.
- A player's hover card goes away when the page changes, his row goes or something opens over it. (PR #1457)
- The Inbox names the filters that hide your mail and offers "Clear filters". (PR #1457)
- The squad, boards, player finder, recruit search and other filtered lists do the same. (PR #1457)
- Coaches everywhere look after their players (PR #1452): Head coaches in the NFL and high school now sit down with their unhappy players, and losing a close friend is felt on every team, so other teams' locker rooms feel as alive as yours.
- NFL and high school head coaches talk to their two unhappiest players every week of the season. (PR #1452)
- A coach who reads people well usually helps. One who doesn't can make it worse. (PR #1452)
- When a player is traded, cut or moves on, the friends he leaves behind feel it on every college and NFL team. (PR #1452)
- If you work under a head coach, you can see when his talk lifted or upset one of your players. (PR #1452)
- Make teammates' pay matter in the room (PR #1471): Players now notice what the man beside them makes. A starter who hears a backup is getting far more money can sour on it, and you can sit down with him about it.
- College players only know what they heard in the locker room, so the number can be off. (PR #1471)
- NFL contracts are public, so a pro knows exactly. (PR #1471)
- Greedy or proud players mind it most. Loyal men and leaders let it go. (PR #1471)
- Your staff tells you whose money is bothering him, and you can open the talk with it. (PR #1471)
- A raise, or the other man leaving, ends it. (PR #1471)
- Promise a position change and keep it (PR #1459): Promise a player a new position and moving him now keeps your word. Tell him he stays where he is, and that is what he holds you to.
- Name the new spot in a talk and it is logged as a move, with a day it has to be done by. (PR #1459)
- Making the move earns his trust. Never making it breaks the promise. (PR #1459)
- A move still on his practice plan when the day comes gets the time to finish. (PR #1459)
- If he agrees to a move, an older promise that he stays put no longer counts against you. (PR #1459)
- His other promises follow him to the new spot, so a promised start still counts there. (PR #1459)
- Give every player real life events (PR #1461): Life now happens to every player in the country, not only to yours. A sick parent or a hard first fall away from home can bring a player back closer to his family.
- Players at every school can lose someone, have a parent fall ill or get homesick, at real rates. (PR #1461)
- A transfer may leave to be closer to home, and he says so. (PR #1461)
- A recruit with trouble at home cares more about staying near it, so distance can win or lose him. (PR #1461)
- Your recruiter may hear about it first and write you a memo. (PR #1461)
- Your own players still tell you themselves, once they trust you. (PR #1461)
- Name every sit-down choice and answer in plain words (PR #1484): Sit-downs with your boss, staff, doctor and boosters now show real choices and real answers when live talks are off.
- Every button says what it asks: "Where you stand", "Staff money", "Booster backing", "The rules", "Wrap it up". (PR #1484)
- Your athletic director answers what's allowed right now instead of dodging it. (PR #1484)
- Your doctor gives you a hurt player's chart in one clear answer. (PR #1484)
- A booster tells you how he sees the program. (PR #1484)
- Your part in College Sports Commission cases (PR #1497): When the College Sports Commission asks about a deal at your school, you now run the response. Get the player to give the money back and you can keep him on the field.
- Your director of compliance brings you the Commission's letter, and you say what the staff tells it. (PR #1497)
- The player who was paid can give the money back, sit until it's settled or keep playing. He can say no. (PR #1497)
- You accept the finding or take it to a neutral arbiter, who can throw out thin proof. (PR #1497)
- Reporting it yourself, cooperating and getting the money back all make the ruling lighter. A lie goes to the NCAA. (PR #1497)
- Take over a school with an open Commission case and it is yours to answer. (PR #1497)
- Junior college moves take a real season (PR #1487): Players who drop down to a junior college now stay and play there before they can move back up.
- A player who leaves your team for a junior college plays a fall there before a four-year school can sign him. (PR #1487)
- Junior colleges take only players with one season or less behind them, as the real rule says. (PR #1487)
- Signing day classes no longer fill up with last year's roster. (PR #1487)
- Find recruits and your board list only true junior college players. (PR #1487)
- Game plans that change from week to week (PR #1500): Game plans now change from week to week. Every coordinator, yours included, studies the opponent and decides what to show more and less of this Saturday.
- One week a team leans on two tight ends and runs from under center, the next it spreads you out from the gun. (PR #1500)
- Defenses change too: more man and more blitzes against one team, more zone against another. (PR #1500)
- Creative coordinators change more than careful ones, so scouting last week's film tells you less about them. (PR #1500)
- Your own identity, promises and standing calls still come first. (PR #1500)
- Open an offseason save with an interim NFL coach (PR #1501): Every offseason save opens again, also when an NFL club is still run by an interim head coach.
- A save made in the summer could crash while loading. (PR #1501)
- It happened when an interim NFL head coach was still on the books from the season before. (PR #1501)
- Nothing in your save was lost: the same file opens now. (PR #1501)
- Tidier haircuts (PR #1499): Short haircuts look like real haircuts now, so your players' faces are easier to see. Have a look at anyone with a fringe.
- Fringes are cut level above the brows and no longer hang down between the eyes. (PR #1499)
- Hair in a man bun is pulled back cleanly, with no loose hairs on the forehead. (PR #1499)
- Older players' beards are described with the grey you can see in them. (PR #1499)
- Start NFL jobs in a summer world on 1 January (PR #1491): Pick an NFL job in a summer world and your career now starts on 1 January, with the whole offseason ahead of you. College jobs still start in the summer.
- The game plays the world on to 1 January for you, once, and keeps your coach and the club you picked. (PR #1491)
- The played-on world is saved next to the summer one, so the next NFL career in it opens right away. (PR #1491)
- Assistant jobs in the NFL, expansion clubs and the other pro leagues work the same way. (PR #1491)
- College, high school and starting without a job keep their July start. (PR #1491)
- An NFL job's file on 1 January shows this season's record and the coming combine, free agency and draft dates. (PR #1491)
- Put high school assistants on their head coach's coaching tree (PR #1493): Coaching trees now reach down to high school. Every high school coordinator belongs to the head coach who hired him, so you can follow a coach's men from Friday nights to the college game.
- High school head coaches everywhere now have a tree of their own. (PR #1493)
- A coordinator who becomes a head coach shows who he learned under. (PR #1493)
- Your current save gets this too: assistants join the coach they started under. (PR #1493)
- Your own coordinators no longer show twice on your tree. (PR #1493)
- Balanced college schedules (PR #1495): College schedules now flow like real ones, with home and road games mixed through the fall. Open your next season's schedule and see the difference.
- Long road trips are rare: a power conference team almost never plays three road games in a row, and smaller schools do as often as in real life. (PR #1495)
- Power conference teams play six or seven home games in nearly every season. (PR #1495)
- Home-and-home series start at the school that needs the home game. (PR #1495)
- Notre Dame now plays a real mix of home and road games against power conference opponents. (PR #1495)
- A season already under way keeps its dates; the next one uses the new schedule. (PR #1495)
- A benched quarterback can lose his job (PR #1503): Pulling a quarterback now matters past the final whistle: the man who came in can keep the job, as in real life.
- After a benching, each coaching staff decides who starts next week, in the NFL, college and high school. (PR #1503)
- A quarterback who has started all season is likelier to get his job back than one who just won it. (PR #1503)
- A good day in relief, or a win, helps the new man keep the job. (PR #1503)
- Your own quarterback order always stands. Your staff tells you who it would start. (PR #1503)
- Rank recruiting classes by one formula everywhere (PR #1509): Your recruiting class now has one rank, the same on every page, and great recruits count for more than a big pile of signees.
- Classes are scored the way the real recruiting services do it: ten four-stars beat twenty two-stars. (PR #1509)
- Your rank no longer drops when your best signees move onto campus in January. (PR #1509)
- Your boss's class goal, the recruiting board, the signing day page and the Data section all show the same place. (PR #1509)
- Saved careers get their past classes ranked again the new way when you load them. (PR #1509)
- Cut player button on a player's page (PR #1482): You can now cut a player straight from his page.
- A Cut player button sits beside More on every player of yours, in college and the NFL. (PR #1482)
- Pick today, or after the season for a college player. He isn't told until the day. (PR #1482)
- The game always asks first and says what the cut costs. (PR #1482)
- When a cut can't be made, the button is greyed out and says why. (PR #1482)
- The playoffs, shown right (PR #1489): The playoff bracket is complete from Selection Sunday, and every screen now knows your next playoff game, where it is and what it's called. Selection Sunday is big news in your inbox.
- The bracket shows every seed, bye, date and place from the day it is set. (PR #1489)
- With a bye or after a playoff win, the top bar, Home, your calendar and your schedule show the round you wait for. (PR #1489)
- Bowls and title games are called by their name and city, not "at home" or "on the road". (PR #1489)
- Your athletic director reviews the season after your last game, and the season card counts your real quality wins. (PR #1489)
- A Group of 6 title game you may turn down is a row on your schedule. (PR #1489)
- Hire any coach onto your high school staff from his page, with a reason when it's a no (PR #1496): As a high school head coach you can now go after any coach you like, not just the ones who applied. He weighs the job himself, and if it's a no you're told why.
- Recommend a coach from his own page, the right-click menu or an interview. (PR #1496)
- His page shows the stipend, what he'd teach, and anything that stands in the way before you ask. (PR #1496)
- The school needs a teaching opening in his subject; a coach with no high school background can only come for the stipend. (PR #1496)
- Coaches in a job can say yes, for a coordinator's seat or a position room, but nobody leaves his team in the middle of a season. (PR #1496)
- Every no gives its reason, such as a step down, a pay cut or a son in his senior year. (PR #1496)
- Portraits step 3: the library, the worker and the monthly limit (PR #1504): no summary in the PR
- Banned years are judged on the field (PR #1498): A postseason ban no longer counts as a missed bowl when your job is judged. Win your games in a banned year and your boss, the donors and the press give you credit for them.
- Your season is measured on its record when the postseason is closed, and your boss says so at the review. (PR #1498)
- Computer coaches are judged the same way, in college and high school. (PR #1498)
- Losing under a ban still counts against you. (PR #1498)
- A ban handed down during a season now applies to that season's postseason. (PR #1498)
- NFL players are paid week by week (PR #1505): NFL players now get paid week by week, like in real life, so cap room, cash and career earnings are right all season long.
- Cut a player in October and he keeps the money he earned. Your club saves only the weeks still to come. (PR #1505)
- Sign a player in December and he costs a few weeks of salary, not a full year. (PR #1505)
- Trade for a player and each club pays its own weeks, even if he moves twice. (PR #1505)
- Career earnings now match the season by season list, and earned incentives reach the player. (PR #1505)
- Your save carries over: earnings that didn't add up are repaired when you load it. (PR #1505)
- Fix the lints Rust 1.101.0 adds (PR #1512): no summary in the PR
- Draft and free agency read the club's own plans (Codex's NFL-001 redone on main) (PR #1518): NFL clubs now draft and sign like real front offices: they plan around the picks they already made, keep room for their rookies and stop collecting quarterbacks.
- A club that drafts a quarterback early no longer takes a second one later the same night. (PR #1518)
- A club with a young Pro Bowl quarterback no longer spends an early pick on another. (PR #1518)
- Free agency no longer piles dozens of veterans or a crowd of quarterbacks onto one club before the draft. (PR #1518)
- Clubs with no kicker or punter now find the money to sign one. (PR #1518)
- The draft carries on even when a club runs out of men it wants. (PR #1518)
- Quote a lead's real forty, with how it was clocked (PR #1508): A lead's forty now matches everywhere, and you can see whether it was run on a laser or timed by hand.
- His coach, trainer or old teammate quotes the time that is really out on him. (PR #1508)
- Every lead's card says how it was clocked, and that hand times run about a quarter of a second fast. (PR #1508)
- When your camp times him on the laser, his coach's hand time is judged fairly, not as if it were a laser time. (PR #1508)
- Find recruits shows the same forty and track times as the player's page. (PR #1508)
- Injuries free a roster place (PR #1516): A player whose season is over before your first game no longer costs you a healthy one. His place under the roster limit opens up.
- A man out for the season by the day before your first game takes no place under the limit. (PR #1516)
- He can still rehab with the team, but he can't play again until next season, bowls and playoffs included. (PR #1516)
- If he might be back for the postseason, you can hold his place on the Roster count page. (PR #1516)
- Other schools now cut down the day before their first game instead of at the start of fall camp. (PR #1516)
- Draft data: the coming NFL draft's whole class (PR #1502): Draft data now lists the whole coming NFL draft class, every eligible and declared college player with his numbers, so you can find the producers the public board hasn't caught up with.
- Leaderboards for receiving, passing, rushing, pass rush, coverage, blocking, special teams and more, each with its qualifying minimum. (PR #1502)
- A stat finder: stack conditions, rank by any of 171 numbers, add columns, save searches and export the list. (PR #1502)
- Kickers and punters are in the class too. (PR #1502)
- The public rank shows only for men on the public's published board. (PR #1502)
- Coach deals in that year's dollars, so a firing is weighed at its real cost (PR #1513): Coach contracts and buyouts now move with the times. Schools weigh a firing against what it really costs that year.
- Contracts, buyouts and news about coaches show that year's money, not 2024's. (PR #1513)
- An athletic director far into your career sees the full price of firing a coach. (PR #1513)
- Assistants who re-sign get what the job pays now, not what it paid years ago. (PR #1513)
- Your saves carry over: every deal is converted once when you load. (PR #1513)
- Suspended coaches miss the right games (PR #1517): A suspended college head coach now misses exactly the games he was given, wherever he coaches next. Schools and conferences can also sit a coach themselves.
- A late August opener counts toward a suspension, and an open week doesn't. (PR #1517)
- A coach who leaves with games to serve sits them at the next college that hires him as head coach. (PR #1517)
- Some schools sit their own coach once he's charged, and those games come off the final ruling. (PR #1517)
- Refuse the College Sports Commission's questions and you sit until you answer them. (PR #1517)
- At a high school with no coordinator, the assistant who led the team gets the games on his record. (PR #1517)
- Your job, told to your face (PR #1485): Big news about your own job now reaches you in person, and you get a say. Take a college job in the summer and see what your athletic director offers you in December.
- Lose your job and everything stops that day, even on holiday, with your boss's reasons and what you are still owed. (PR #1485)
- As an interim you get a real offer to sign, push for more, or turn down. Home shows your interim status until then. (PR #1485)
- A new athletic director sits down with you first, and you decide whether last summer's goals still count. (PR #1485)
- Goals you talked down show what they were and what they are now, and a boss you just met no longer "loses patience" on day one. (PR #1485)
- The job market tells you when a seat waits for its head coach, and a high school coach finishes the school year before a new job starts. (PR #1485)
- Shop a player to all NFL teams from the trade finder (PR #1507): Shop a player to all 31 other clubs at once and get their offers within a few hours. Compare them side by side and bargain with the clubs you like.
- Ask from the Trades page or the player's Roster menu. (PR #1507)
- Clubs answer with players, picks, conditional picks or a new contract for him. (PR #1507)
- Counter an offer, or tell a GM a rival offers more. (PR #1507)
- Your cap is checked before you say yes, and the confirmation shows what the trade costs. (PR #1507)
- Trades now close at 4 PM ET on deadline day, and Continue stops an hour before. (PR #1507)
- Bring college punts, extra points and kickoff returns to real (PR #1520): Kicking plays like real football now: fewer punts come back, extra points go through, and a kickoff return can break open.
- Punts bounce, get downed, sail out of bounds or are fair caught, and about a third come back. (PR #1520)
- Extra points in college go in about 97% of the time, and long field goals are blocked far less often. (PR #1520)
- Your returner's judgment, hands and nerve decide what he fields, what he lets bounce and when he signals. (PR #1520)
- Your punter's leg, placement and nerve decide how far, how high and how close to the sideline he punts. (PR #1520)
- Kickoff returns have a lane to run to behind a real wall of blockers, so a few go all the way. (PR #1520)
- Weigh what you say to staff, bosses, agents, GMs and the press (WA5) (PR #1515): What you say to your coaches, your boss, agents and other clubs now gets checked against what they really know. Bring real numbers and you'll get further.
- A coach knows his own unit's numbers: a true one helps your case, a made-up one costs you trust. (PR #1515)
- An agent knows which clubs have called on his player, so you can't bluff him about the market. (PR #1515)
- Tell your boss other schools want you and he has to take your word for it. If it isn't true, he finds out later. (PR #1515)
- At a press conference, firing back at your critics goes down better when your record backs you. (PR #1515)
- A stat about a player's role no longer turns into haggling over his price. (PR #1515)
- Trace the endless high school title runs (PR #1525): no summary in the PR
- Why nobody drafted him (PR #1486): When one of your players goes undrafted, you now hear what happened to him and why. Old injuries that healed no longer end a good prospect's career.
- After the draft you get one letter on your players nobody picked: who signed where, and whose football is over. (PR #1486)
- A player's page says why clubs passed on him, such as doctors failing his physical or worries about his character. (PR #1486)
- Club doctors now judge an old injury by how it healed, so clubs disagree on a hurt prospect as real ones do. (PR #1486)
- Only doctors who examined a player can fail him. (PR #1486)
- Two tight ends like real offenses (PR #1521): NFL and college offenses now use two and three tight ends as often as real ones, in every system, so your second tight end earns real snaps.
- Air Raid and spread teams have two tight end sets too, as real ones do. (PR #1521)
- Coaches match their groups to the moment: three receivers on third and long, heavier sets when protecting a late lead. (PR #1521)
- Three receivers now stay on the field for about half of short-yardage plays, as in the NFL. (PR #1521)
- Every play caller has his own taste for tight ends, so teams differ more by who calls the plays. (PR #1521)
- Running into heavier boxes brings NFL yards a carry closer to real. (PR #1521)
- College seasons start on time (PR #1531): College football now starts when it really does. Week 0 is a handful of games again, and from 2027 the whole country kicks off together a week earlier.
- Through 2026 only a few top-level games are played in Week 0, as in real life, with Hawaii nearly always in one. (PR #1531)
- From 2027 every top-level team can open that weekend, and it is called Week 1. (PR #1531)
- The second tier starts together from 2026 and plays 12 games a season. (PR #1531)
- With the longer season, top-level teams have two open weeks to rest and prepare. (PR #1531)
- A season already under way keeps its dates; the next one uses the new start. (PR #1531)
- Your photos stay with your career (PR #1494): Your own player photos and logos now stay with your career, whichever save you open.
- Loading an autosave shows all your photos and logos, and saving afterwards keeps them. (PR #1494)
- Renaming or deleting a save no longer takes them from the autosave you still have. (PR #1494)
- Photos you added while playing from an autosave are brought back into your career. (PR #1494)
- The copy made before going back to an older version now includes them. (PR #1494)
- Treat neutral-site games as neutral everywhere (PR #1529): Neutral-site games now read as neutral, and a coach hired in January sees the team's real playoff résumé.
- The Super Bowl and games abroad no longer read as home or road games in recaps and schedules. (PR #1529)
- Recruits and players no longer talk about a neutral game as if it were at home or away. (PR #1529)
- The playoff résumé shows the team's ranking and wins from the whole season, whoever coached it. (PR #1529)
- Player splits list neutral-site games on their own line. (PR #1529)
- Fall Fridays go by faster (PR #1530): High school Fridays, the longest days of the season, pass faster. Every result stays exactly the same.
- About 6,000 high school games are played every fall Friday, and they now finish sooner. (PR #1530)
- The win chance behind every fourth down is worked out much faster, with the same number. (PR #1530)
- States that kick off together are now played together, so your Mac's cores never sit waiting. (PR #1530)
- Your worlds and saves play on exactly as they did before. (PR #1530)
- Seat your high school position coaches in the staff talk and their rooms (PR #1510): Your high school coaches now show up to your meetings. The staff you inherit is in the room by name, and every position room has its coach at the board.
- The first talk with the staff you took over seats each assistant, and you can ask any of them a question by name. (PR #1510)
- In a position room your coach there backs you up in front of his players, or cuts in if things between you have gone bad. (PR #1510)
- If a room has no coach, the coordinator on that side runs it. (PR #1510)
- At a full team meeting your whole staff stands along the wall. (PR #1510)
- A position coach who moves up to coordinator remembers how you treated him. (PR #1510)
- Give the college test world real rosters (PR #1533): no summary in the PR
- Get main's engine checks green: overtime ties, late openers, a doubled blitzer's anchor (PR #1550): College overtime always finds a winner, and college teams open their seasons on time again.
- A two-point shootout now counts the two points a defense scores by running a turnover back. Run back the first team's try and you've won. (PR #1550)
- College teams open on time again. Before, a few sat idle through early September and then played 12 weeks in a row. (PR #1550)
- Film now shows how well a blitzing linebacker or defensive back holds up against a double team. (PR #1550)
- College schedules look like real ones (PR #1556): Power 4 schools host an FCS team nearly every fall again, and home schedules come out as full as real ones.
- A ninth league game no longer costs a school its FCS visitor. About five in six Power 4 schools host one. (PR #1556)
- Eight home games in a season are rare now, about one Power 4 school in thirty. Seven is the usual most. (PR #1556)
- When a league adds a game, a school drops the kind of opponent it has too many of. (PR #1556)
- Notre Dame always fills its twelve games. (PR #1556)
- Weigh a coach's move by the miles, so high schools hire nearby (PR #1537): Coaches now think about how far a job really is. A good coach across town is much easier to bring to your high school.
- A coach who can drive to your school keeps his house, so his family no longer holds him back. (PR #1537)
- A job far away still means moving his home, and he tells you about how many miles. (PR #1537)
- High school teams hire more of their coaches from nearby, as in real life. (PR #1537)
- High school head coaches bring in men who learned under them. (PR #1537)
- Coaches who don't teach apply only where the state allows it, so not at Texas public schools. (PR #1537)
- Keep every talk going after you ask a question (PR #1559): Talks no longer run dry when you ask a question. You can ask your athletic director why he picked a goal and still answer him.
- Asking "Why that one?" about your athletic director's goal keeps every answer open. (PR #1559)
- Having a booster meet a coaching candidate over lunch no longer ends the interview, and it doesn't use up one of your questions. (PR #1559)
- An interview never offers a question you already asked. (PR #1559)
- At the spring game, the coaches' suite stays open after you sit with a family. (PR #1559)
- A visit to a high school with no head coach tells you the job is open. (PR #1559)
- Keep your staff's top-30 visits when you choose, and call off a workout you take off the list (PR #1557): Pick the prospects you want to see and your scouts still bring in the rest: your top-30 visits are always a full 30.
- Names you put on your top-30 visit list go first, and your staff fills the open places. (PR #1557)
- Take a player off the private workout or medical recheck list and it's called off. (PR #1557)
- A workout or recheck you ask for from a player's file now shows on your pre-draft lists. (PR #1557)
- The Pre-draft page tells you how many places your staff will fill, and when. (PR #1557)
- Staffs bench struggling quarterbacks between games (PR #1538): Coaching staffs now bench a quarterback who has struggled for weeks, not only one who falls apart during a game. Watch the depth charts of losing teams change as the season goes on.
- Every staff follows how its quarterback has played over his recent games. (PR #1538)
- The backup, the time of year and the head coach's eye all count, and a first-round pick gets more patience. (PR #1538)
- A high pick waiting behind a struggling veteran gets his chance sooner. (PR #1538)
- A starter who was out hurt gets his job back when he is healthy. (PR #1538)
- Your own quarterback order always stands. Your staff tells you what it would do. (PR #1538)
- Make college career days quick again (PR #1524): Playing on from day to day in a college career is quick again.
- Days in the summer and fall no longer hang while the recruiting world works in the background. (PR #1524)
- Recruits, offers and transfers behave exactly as before. (PR #1524)
- Portraits of your team (PR #1534): Your own players can now have portraits that look like real team photos. Switch it on in Settings with your own OpenAI key, and you see the price before anything is paid.
- Each man's portrait is made from his drawn head, so it is still the same face. About 4.3 cents each, about $4.50 for a full college roster. (PR #1534)
- You set a monthly limit. It starts at $10, and nothing is made past it. (PR #1534)
- Portraits show on player pages, in your lists and beside the depth chart. Click one to see it large. (PR #1534)
- In an NFL camp you pay only for the men who would make the team. (PR #1534)
- Without a key or the internet, every player keeps his drawn head, and those now sit better in the small round pictures. (PR #1534)
- Look at: the ? on the Infractions screen in Data. (PR #1488) your boss's goals before the season. (PR #1370) a live game where they rough your quarterback on a touchdown throw. (PR #1388)
- Docs and tooling merged too, no game change: Pin the Rust version in every workflow (PR #1506); Design: Army, Navy and Air Force run the option (PR #1554); Docs: the spring game design, agreed (PR #1553); Design the NFL scouting season (proposed) (PR #1552); Design: the coordinator's desk (PR #1558); GAPS: trim the old sanity-check summaries to what is still open (PR #1560).

## 0.2.1244 (24 Dec, shipped): hire, let go and lose your high school assistants (PR #1426), hire Division II head coaches from the right places (PR #1436), walk away on your own terms (PR #1441), and 4 more
**TLDR:** 7 changes ship together. As a high school head coach you now run a real staff: recommend teachers and coaches to your principal, let men go, and watch good assistants get hired away. Small colleges now hire their head coaches the way real ones do, so the coaching ladder below the FCS looks real. Plus 5 more below.
- Hire, let go and lose your high school assistants (PR #1426): As a high school head coach you now run a real staff: recommend teachers and coaches to your principal, let men go, and watch good assistants get hired away.
- Your Staff screen lists every assistant with what he teaches, his stipend and your read of him. (PR #1426)
- Open jobs show who applied; an outside teacher needs a teaching opening in his subject. (PR #1426)
- Letting a man go ends his stipend, not his classroom. (PR #1426)
- Each spring some assistants retire, step away, or take a coordinator job at another school in your state. (PR #1426)
- Your coordinators are real coaches the whole world can hire. (PR #1426)
- Hire Division II head coaches from the right places (PR #1436): Small colleges now hire their head coaches the way real ones do, so the coaching ladder below the FCS looks real.
- Division II schools hire assistants from bigger programs and promote their own staff far more often. (PR #1436)
- Division III and NAIA winners no longer fill most Division II head jobs. (PR #1436)
- An FCS or FBS assistant can now land a head job a level down. (PR #1436)
- Walk away on your own terms (PR #1441): You can now resign or retire whenever you like, and life without a job has real choices. Go on television, join a staff as an analyst, take a year out, or wait for the right call.
- Resign or retire from your contract page or the job market. The game shows what it costs that day before you decide. (PR #1441)
- Out of work, a big enough name gets you a television desk that keeps you in people's minds. (PR #1441)
- Colleges offer you analyst posts, and the head coach there gets to know you for his next opening. (PR #1441)
- Take a year out and no one calls, or retire and come back whenever you want. (PR #1441)
- Fired head coaches around the country now take time off or go on the air too, as real ones do. (PR #1441)
- Credit each game to the coach who led it (PR #1447): Wins and losses now go to the coach who was really on the sideline. When a head coach is suspended or leaves during the season, his stand-in earns his own record, and nobody is judged on games he didn't coach.
- A suspended head coach, you included, no longer takes the wins or losses of the games he misses. (PR #1447)
- His stand-in gets them, shown as "acting" on his coach page. (PR #1447)
- Athletic directors, owners and principals judge a coach only on the games he led. (PR #1447)
- An NFL coach fired during the season keeps his own record, and his interim starts from zero. (PR #1447)
- A coach out sick still keeps his team's games, as in real life. (PR #1447)
- Make coaches' pay and buyouts real money (PR #1450): Coaches' contracts are now real money. Your whole staff's pay is on your books, and hiring or firing a coach costs what it costs in real life.
- Your assistants' salaries now count in your coaches' pay, at a college and in the NFL. (PR #1450)
- Fire a coach and you pay him month by month until his deal would have ended. If he finds a new job, it can come off your bill. (PR #1450)
- Hire a coach away from another college and you pay his school to get him out of his deal. Lose one and the money comes to you. (PR #1450)
- Other schools think about that cost too, so a long deal helps you keep a man. (PR #1450)
- The case you walk into (PR #1458): Take over a program in trouble and the trouble is now yours to handle. You hear about it before you sign, and you get a real say in how it ends.
- The job file and every offer tell you about an open rules case and what the last ruling still costs. (PR #1458)
- Your boss raises it at your first meeting, and you get the interviews, the notice and the choice to agree or fight. (PR #1458)
- If the NCAA closes the postseason, your boss stops asking for a bowl or a title until it is over. (PR #1458)
- The ruling comes as a letter with every penalty in numbers, and big steps stop the clock. (PR #1458)
- It works the same for a state association at a high school and the league office in the NFL. (PR #1458)
- Every infractions case in one place (PR #1466): You can now look up every infractions case in the world, from NCAA decisions to NFL and state rulings. See who paid what price, and what still hangs over a rival.
- A new Infractions page in the Data section, open from every job and between jobs. (PR #1466)
- Filter by year, level, division or state, the rule broken and the penalty, or show only penalties still running. (PR #1466)
- College cases show up once the notice of allegations is out, on their own tab. (PR #1466)
- Your own cases are marked and open their full page. (PR #1466)
- A compliance meeting now has a link straight to its case. (PR #1466)
- Look at: Your staff, then the Hiring tab, at a high school job. (PR #1426) the head coach changes at Division II schools after a season. (PR #1436) the Job market, or the Contract tab of Your career. (PR #1441)

## 0.2.1243 (24 Dec, shipped): open combines (PR #1444)
**TLDR:** Fourteen open combines a spring now test any high school player who can make the trip, and every result is public. The unrated kid with rare numbers is finally there for you to find.
- Combines run on Sundays from February to June in 14 cities, from Las Vegas and Dallas to Atlanta and Chicago. (PR #1444)
- Every player is measured and timed: forty, jumps, shuttle, cone, height, weight and arms. (PR #1444)
- The numbers show in Find recruits the same night, even for players with no stars and no file. (PR #1444)
- Your staff reads every result sheet and brings you the players who stood out, in one letter a stop. (PR #1444)
- Coaches below the FBS can send a man to the combine when it is a drive away, as the real rules allow. (PR #1444)
- Look at: Find recruits, the Body and testing columns, and the new "Tested at (open combine)" filter. (PR #1444)

## 0.2.1242 (24 Dec, shipped): make NFL final cuts like real (PR #1438), run your NFL roster in season (PR #1446), fill NFL injured reserve like real (PR #1473), and 4 more
**TLDR:** 7 changes ship together. NFL clubs now shape their own 53 at the final cuts, so rosters differ by club and drafted rookies stick like they do in real life. Once the final cuts are made, Roster moves becomes your in-season roster. You release a player, send him to the practice squad or put him on injured reserve today, and see what it costs before you confirm. Plus 5 more below.
- Make NFL final cuts like real (PR #1438): NFL clubs now shape their own 53 at the final cuts, so rosters differ by club and drafted rookies stick like they do in real life.
- Each club keeps a different number of players at each position, depending on who is good enough. (PR #1438)
- Late-round picks get the patience real clubs give them, and fewer undrafted rookies make the 53. (PR #1438)
- A player cut for the practice squad must clear waivers first, so other clubs can claim him. (PR #1438)
- Clubs no longer keep a weak player at a thin position while cutting a better one at a deep position. (PR #1438)
- Run your NFL roster in season (PR #1446): Once the final cuts are made, Roster moves becomes your in-season roster. You release a player, send him to the practice squad or put him on injured reserve today, and see what it costs before you confirm.
- Every player on the 53 shows his dead money this year and next, what a release saves, and whether he leaves by waivers or as a free agent. (PR #1446)
- Send a player to your practice squad in one step: if no club claims him off waivers, he signs back the next morning. (PR #1446)
- A new Injured reserve tab shows who can come back, when, and how many returns you have left. (PR #1446)
- A hurt player you release is now owed an injury settlement, shown before you confirm. (PR #1446)
- Cutting a player in September no longer waits for next year's cutdown. (PR #1446)
- Fill NFL injured reserve like real (PR #1473): NFL injured reserve now fills up like the real thing, so depth and the injured list matter from week 1 to week 18.
- More players get seriously hurt in training camp, as in real life. (PR #1473)
- A serious injury is either a month or two or the whole season, so fewer players come back late. (PR #1473)
- A player you cut while he is badly hurt goes back on your injured list for the year. (PR #1473)
- Clubs out of the playoff race shut down players who won't be fit again before the season ends. (PR #1473)
- Clubs no longer put a player on the list for a one-week injury; they call up practice squad players first. (PR #1473)
- Price top draft picks like real (PR #1454): Moving up in the draft now costs what it costs real clubs. A top pick takes a real haul, so the teams at the top mostly keep their pick.
- Clubs pay the price real draft trades go for, at the top of the draft as in the middle. (PR #1454)
- A trade can now hold several picks: this year's, next year's and the year after's. (PR #1454)
- When two clubs want the same player, they bid against each other and the price goes up. (PR #1454)
- The calls you get on your pick, and what you're asked to move up, follow the same prices. (PR #1454)
- There are fewer first-round trades: about four or five a draft instead of ten. (PR #1454)
- Projections and mock drafts value positions like the clubs' boards (PR #1456): Mock drafts and projected rounds now value positions the way NFL clubs do. Use them to judge where your prospect or your draft target will really go.
- Projected rounds, big boards and mock drafts agree with how clubs build their boards. (PR #1456)
- Mocks show corners and quarterbacks where clubs take them, and fewer tackles. (PR #1456)
- Mocks know about traded picks and pick for the club that owns them. (PR #1456)
- Your staff's odds that a man is still there at your pick count what his position is worth. (PR #1456)
- Analysts still miss, as real ones do. (PR #1456)
- Resting starters and trying young quarterbacks (PR #1407): The last week of an NFL season now plays like the real one. When your seed is locked you choose who sits, and beaten teams give their young quarterback a look.
- Teams with nothing left to play for hold regulars back in the last week, some of them everyone, some of them nobody, by their head coach. (PR #1407)
- Your coordinator tells you what the last game can still change and who he would sit. You can take his list, give everyone a series or two, or play to win. (PR #1407)
- The week's plan has a list where you set each man: he sits, plays a series or two, or plays as usual. (PR #1407)
- The betting line moves when a team rests its starters, and the news says so. (PR #1407)
- A team out of the race may hand the job to its young quarterback, and your staff will suggest it to you. (PR #1407)
- Show the injury in surgery decisions and the trainer's report (PR #1431): Injury decisions now tell you what you're deciding. The trainer names the injury and shows how long each choice keeps him out and how risky his return is.
- The second-opinion meeting names the injury, his position and who starts while he's out. (PR #1431)
- A table shows each choice's time out, day back and the chance the injury comes back. (PR #1431)
- The choices are called by what they do: Second opinion, Our doctors' plan, Back early. (PR #1431)
- At a college or high school, sending him to a specialist or rushing him back now really changes when he returns. (PR #1431)
- The trainer's report on a new job lists who is actually hurt today and when each man is back. (PR #1431)
- Look at: your rival clubs' rosters after the final cuts, and the waiver wire on cut day. (PR #1438) Front office, Roster moves, during the season. (PR #1446) your injured list after the final cuts, and the lists of teams out of the race in December. (PR #1473)
- Docs and tooling merged too, no game change: Prove one seed builds one full world, with a check anyone can rerun (PR #1455).

## 0.2.1241 (24 Dec, shipped): every league by its own rules (PR #1464)
**TLDR:** Each college league now plays by its real rules of the year, from the number of league games to who plays for the title. Follow your own division race on the standings page.
- The ACC moves to nine league games in 2026, with five schools playing eight that first year, as in real life. (PR #1464)
- Division winners meet in the title game for as long as the league had divisions. After that the top two go. (PR #1464)
- Ties are settled by each league's own steps, so the right team gets the title game spot. (PR #1464)
- Standings, your schedule and the title odds all show the same race, division by division where a league still has them. (PR #1464)
- Smaller college leagues play their real number of league games too. (PR #1464)
- Look at: the standings page and your schedule in a league with divisions, such as the Sun Belt. (PR #1464)
- Docs and tooling merged too, no game change: Quick check: engine unit tests on their own machine, a memory fence, fewer slots (PR #1442).

## 0.2.1240 (24 Dec, shipped): keep the matchup look off a deep route over a cloud corner, so passers stop forcing it into Cover 2's half safety (PR #1360), your camp draws by your name (PR #1369), find decimals added up in a random order before they split a seed (PR #1368), and 62 more
**TLDR:** 65 changes ship together. Quarterbacks no longer force the ball to your star on a sideline route when a two-deep zone has it covered. They read out the play instead. Your June camp now fills up by your name: the bigger you get, the more kids come, and from further away. Look for the unknown kid who shows up and runs. Plus 63 more below.
- Keep the matchup look off a deep route over a cloud corner, so passers stop forcing it into Cover 2's half safety (PR #1360): Quarterbacks no longer force the ball to your star on a sideline route when a two-deep zone has it covered. They read out the play instead.
- Against Cover 2, passers throw fewer long balls into the safety and take more of what the defense gives them. (PR #1360)
- Your best receiver is still the first look when a corner has him one on one. (PR #1360)
- A sharp quarterback spots the look more often than a poor one. (PR #1360)
- Your camp draws by your name (PR #1369): Your June camp now fills up by your name: the bigger you get, the more kids come, and from further away. Look for the unknown kid who shows up and runs.
- Any high school kid can sign up for your camp, not only the recruits on your board nearby. (PR #1369)
- Your program's prestige and your own name decide how many come. Families with money fly in; the rest drive. (PR #1369)
- Every camper is measured and timed on the laser that day. (PR #1369)
- Your position coaches stop for the best kids who walked up, and those go on your leads. (PR #1369)
- One letter that evening tells you how many came, from how many states, and who stood out. (PR #1369)
- Find decimals added up in a random order before they split a seed (PR #1368): no summary in the PR
- Plan a player's cut or a coach's release ahead (PR #1367): You can now decide in the fall who won't be back, and let it happen on its own day. Plan a player's cut or a coach's release ahead and the game makes the move for you unless you change your mind.
- Plan a player's cut for after the season or for any date, from his right-click menu or his page. (PR #1367)
- Plan to let a coach go after your last game, when his contract ends so you owe nothing, or on a date. (PR #1367)
- A new Planned moves screen lists them all, with a switch to turn each one off and on. (PR #1367)
- Neither of them hears about it early. You get a reminder a week ahead and again that morning. (PR #1367)
- Next fall's open places count your planned cuts right away, so you can recruit into them. (PR #1367)
- Weight comes from the frame (PR #1363): A player's weight now comes from the body he was born with, and his programs build him up as he turns into a better prospect. Big no longer means better, and light late bloomers are worth a longer look.
- Two boys with the same frame weigh the same at 14, however talented they are, and high schoolers weigh what real rosters list. (PR #1363)
- The weight room follows how good a player can be today, so a late bloomer keeps filling out and a small-school player stays lighter. (PR #1363)
- The draft no longer takes heavier players early just for being heavier. (PR #1363)
- Kickers and punters fill out too, and a player who changes position keeps the weight he has put on. (PR #1363)
- In talks, "do you have a sister?" gets an answer about his sister, not his dad's job, and prying too deep always costs patience. (PR #1363)
- Let college starters leave for money or a bigger stage when that's who they are (PR #1371): Good starters now leave for real money or a bigger stage when that's who they are, so keeping your best players is a real job every winter.
- A greedy starter listens when another school would pay him far more. (PR #1371)
- An ambitious one looks at a bigger program, even when he already starts for you. (PR #1371)
- A loyal one stays through offers that would move someone else. (PR #1371)
- Matching the market, keeping your word and earning his trust all hold him. (PR #1371)
- Small schools now lose their stars to bigger ones, as in real life. (PR #1371)
- Bring FBS passing closer to real: screens that work and deep shots on first down (PR #1373): College offenses throw the ball more like the real thing: screens work, and coaches take their deep shots on first and 10.
- Screens are completed more often, because the rushers they let through no longer ruin the throw (PR #1373)
- Coordinators go deep on first down and near the opponent's 30 more often, and less on second and long (PR #1373)
- College staffs take more first-down shots than the pros do (PR #1373)
- Coaches read better which plays work against which defense (PR #1373)
- High school associations rule on broken rules, by each state's own penalties (IF7) (PR #1372): High school football now has real state associations. Recruit a boy from another school and it can come out, and what it costs depends on your state's own rules.
- Rivals, parents and players report broken rules, and the association rules within weeks. (PR #1372)
- Rulings follow each state's real penalties: a boy sits, games are forfeited in the standings, coaches are suspended, and some schools lose the playoffs. (PR #1372)
- As a high school coach you decide what to do when your principal brings you a violation: report it, sit the boy, handle it inside or keep quiet. (PR #1372)
- You write the school's answer to the association, and you can appeal a hard ruling. (PR #1372)
- Powerhouses that pull transfers face the same rules you do. (PR #1372)
- Find ties a hash map's order settles, and fix the ones left (PR #1378): no summary in the PR
- Compliance screen (infractions lane IS1) (PR #1366): Your college's compliance office has a page of its own. See who works there, what they catch, what you are exposed to and which rules hold today.
- Choose how much you back the office: lean, standard or full. A bigger office teaches your staff more and catches more, and it costs money every month. (PR #1366)
- Your risks lists open cases, limits on your program, breaks you know about and what your school's record would do for you in a new case. (PR #1366)
- The rules shows every recruiting period with what you may do in it, and each rule in plain words with what it costs to break. (PR #1366)
- Every violation the school has reported is there, with what came of it. (PR #1366)
- You can call in the compliance director from the page. (PR #1366)
- Bring June camp crowds to real (PR #1383): Your June camps now fill the way real ones do, and the recruits who want you are the ones who show up.
- Small schools draw real crowds, even beside a giant: unrated kids go where they can be found. (PR #1383)
- Big programs open more camp dates in June when sign-ups outgrow two Saturdays. You run the Saturdays, your staff runs the rest and writes you after each one. (PR #1383)
- Kids you offered come far more often, and your own commits most of all. (PR #1383)
- A kid you invite still comes on your next Saturday, when you are there. (PR #1383)
- Read the room at a recruit's spot against him, not by headcount (RR1) (PR #1374): Recruits now judge the depth chart by who is actually better than them, so a blue chip no longer fears a full room he would walk past. Promise a start to a kid who is clearly better than your men and he believes you.
- A room full of men he is better than reads open, and it is never a weak spot in your pitch. (PR #1374)
- One better man at a one-man spot still blocks him, however few players you have there. (PR #1374)
- Quarterbacks look at how close your passers are to them, not at how many stars they once had. (PR #1374)
- Telling a kid he won't start is honest when better men are ahead of him, and a lie only when nobody is. (PR #1374)
- Other schools' head coaches read their own rooms the same way before they promise a start. (PR #1374)
- Make defenses guess run or pass from the look like real ones (PR #1384): Defenses now read your formation like real ones do. Mix up what you run from each look and you'll keep them guessing.
- Line up under center and defenses expect the run, so they bring a safety into the box more often. (PR #1384)
- In the two-minute drill they expect a pass and leave the box lighter. (PR #1384)
- They remember how you use each look, on film and during the game, and react if you give your plays away. (PR #1384)
- Sharp coordinators read you far better than poor ones. (PR #1384)
- Play action from a run look pays off more. (PR #1384)
- Suspend your high school assistants by name when a ruling is on them (PR #1386): When a high school assistant of yours breaks a recruiting rule, the state association now suspends him by name, and your team feels it.
- A short suspension keeps him off the sideline on game night; he still coaches the week. (PR #1386)
- A year's suspension takes him off the practice field too, and someone else on your staff covers his room. (PR #1386)
- Losing a good coordinator hurts more than losing a weak one. (PR #1386)
- The staff screens show when he's back, and an appeal can bring him back sooner. (PR #1386)
- Replace captains who leave the team (PR #1398): Lose a captain in season and your room gets a new one, and you decide how he's picked.
- When a captain leaves or is lost for the season, one of your leaders comes to see you about it. (PR #1398)
- Let the players vote, name your own man, or play on with the captains you have. (PR #1398)
- Name a man the room has further down its list and the players he jumped will feel it. (PR #1398)
- An injured captain keeps his title while someone steps in beside him. (PR #1398)
- Every other college and NFL team replaces its captains too. (PR #1398)
- Taller isn't better by default (PR #1390): A prospect's height no longer gives away how good he will be, so you can find a star in any size.
- Two college prospects with the same build are now as tall whatever their talent. (PR #1390)
- Taller tackles, guards and safeties no longer go early in the draft just for their inches. (PR #1390)
- High school players are now as tall as real varsity players at each position, with a wider mix of sizes. (PR #1390)
- In a saved career every player keeps his height; new classes get the change. (PR #1390)
- Add the college sports law, switched off until it is signed (PR #1401): no summary in the PR
- The 2026 rules are here (PR #1402): Your games now play by the real 2026 rules, in the NFL, in college and in Texas high schools. Watch for a free kick at the posts after a fair catch late in a half.
- After a fair catch near the end of a half, you can try a free kick for three points with nobody rushing it. College gets this rule in 2026. (PR #1402)
- College coaches start with two challenges and earn a third by winning one. (PR #1402)
- A college player's first targeting ejection of the season no longer costs him part of the next game. His second one does. (PR #1402)
- NFL teams can declare an onside kick at any time, even with a lead. (PR #1402)
- Texas high schools play overtime from the 25, like college teams do. (PR #1402)
- Repair old NCAA penalties when an older world loads (PR #1403): Bowl season is open again. In worlds where the NCAA had banned almost every big program, those old penalties are reviewed when you open your save.
- Old NCAA cases are judged again by today's fairer rules, once, when the world loads. (PR #1403)
- Postseason bans, lost scholarships and coaches' show-cause orders that no longer hold are lifted. (PR #1403)
- Seasons you already played stay as they were, and so does any case you caused yourself. (PR #1403)
- Each old ruling says what the review changed, and the news reports it. (PR #1403)
- Morale follows the season (PR #1408): Your locker room now lives through the season with you. Win and it lifts, lose games you should have won and it sours, and a man who loses his job lets you know.
- Every result moves your players' mood, and a loss as the favorite hurts far more than one nobody expected you to win. (PR #1408)
- A player who loses his starting job is upset at every team, not only yours. One who wins a bigger role is lifted. (PR #1408)
- A losing coach can now lose his locker room, in college and in the NFL. (PR #1408)
- Good and bad feelings fade over the off-season, so a rough year is not held against you forever. (PR #1408)
- Your people and the locker room board tell you when the season is behind a mood. (PR #1408)
- Compare the NFL's undrafted share with the real 53 (PR #1379): no summary in the PR
- Promote more head coaches from within (PR #1405): Teams promote from within like real ones now. When a head coach leaves for a bigger job, watch his coordinators: one of them may well get the office.
- A school whose head coach left on his own often hands the program to a man on his staff. (PR #1405)
- A team that fired its head coach still looks outside most of the time. (PR #1405)
- Position coaches can become head coach at their own school, mostly at smaller colleges. (PR #1405)
- NFL coordinators stay until the new head coach arrives, so a club can promote one of them. (PR #1405)
- A coach offered the top job where he already works seldom says no. (PR #1405)
- Fix the high school career crash on visit weekends (PR #1411): High school careers no longer crash on official visit weekends.
- The colleges recruiting your players carry on through the fall without stopping the game. (PR #1411)
- Several cards and news lines no longer mix up your high school with a college. (PR #1411)
- Other schools now weigh what a recruit wants from his talks with them, not from yours. (PR #1411)
- Your first summer morning reads right (PR #1392): Take over in summer 2025 and the whole game now knows you are the interim: your title, the news, the press day and your boss's welcome all say so.
- Your title reads "Interim head coach" everywhere until the athletic director decides on the job. (PR #1392)
- The welcome letter tells you where you stand, and that the whole team is there on report day. (PR #1392)
- The list of what's coming gives the real length of your players' transfer window: 30 days in July 2025. (PR #1392)
- The coach you replace shows the seasons he really coached. (PR #1392)
- Your boss's goal shows once on People and the NIL desk, not twice. (PR #1392)
- Unhappy NFL players ask for trades (PR #1406): Unhappy NFL players now ask for a trade, tell you why, and wait for your answer. Let his agent look around, pay him, or stand firm and live with it.
- Players ask out over their role, too much losing, lost trust in the coach, their contract or a sick parent, sooner when their mood is low. (PR #1406)
- Other clubs answer too: some pay their man, some refuse, some let his agent find a trade, so more veterans change teams for a reason. (PR #1406)
- A quiet request stays between you and him. Once it's public, other clubs offer less. (PR #1406)
- Answer him from Asking for you, from his page, or in the talk itself. Two weeks with no answer and he takes it as a no. (PR #1406)
- He can also change his mind when he gets his job back, his new deal or a coach he trusts. (PR #1406)
- Never drop an open meeting from the meeting list (PR #1414): Meetings on your calendar now always come. A busy stretch of calls can no longer erase your first team meeting or a ruling you owe.
- An open meeting is never dropped from the list, however many calls pile up. (PR #1414)
- Meetings you don't take still go to your staff on their day, with their record. (PR #1414)
- Only finished meetings are cleared to make room. (PR #1414)
- Stop bad NFL waiver claims: a claim beats the man it costs (PR #1421): Your NFL staff no longer turns your roster over on waivers. Claims now come at a real rate, and you hear who left as well as who came.
- Clubs claim a cut player only when they are sure he beats the man he would replace, and they count what their own men know of the playbook. (PR #1421)
- A thin position is filled once, never by cutting the men already there. (PR #1421)
- Your staff asks you before a claim would cost you a starter or a captain, and it waits a day for your answer. (PR #1421)
- The morning letter lists each claim with the player who came and the player who left, side by side. (PR #1421)
- Injuries and trouble count in recruiting (PR #1404): Other schools now react when a recruit tears his knee or gets arrested, so a star they back away from can be yours. Every staff takes its own amount of risk.
- After a big injury or an arrest some schools pull their offer, and most stand by a player who has committed. (PR #1404)
- A second torn knee scares off far more schools than the first, and a five-star keeps most of his offers. (PR #1404)
- Strict coaches mind trouble more; coaches fighting for their job, smaller schools and junior colleges give more second chances. (PR #1404)
- Schools offer less money to hurt recruits and transfers, least to one who will miss the coming season. (PR #1404)
- Your own offers and commitments are never pulled for you. (PR #1404)
- Watch your practices, period by period (PR #1387): You can now watch any team period of your practices, or open its summary to see who won it. A new table shows how far this week's installs have come.
- Every period of a finished practice opens to its own summary: who stood out, who had a hard time, the one-on-ones and missed assignments. (PR #1387)
- Watch plays that period's reps in 2D or 3D, with cut-ups and your staff's grades. (PR #1387)
- Your position coaches say what they saw in each period. (PR #1387)
- Install progress shows each concept's reps this week, how often it won and how well your two-deep knows it. (PR #1387)
- A period in your weekly plan shows what it gave back once practice is over. (PR #1387)
- Give small-college league champions their playoff places (PR #1424): Winning your league below the FBS now earns a playoff place, and every small-college bracket has its real size for its year.
- Division II, Division III and NAIA league champions take automatic playoff places, as they do in real life. (PR #1424)
- Fields grow by the real calendar: Division II to 32, Division III to 40 with a January Stagg Bowl, the NAIA to 20. (PR #1424)
- The Ivy League champion joins the FCS playoff from 2025. (PR #1424)
- California's junior colleges play their own state playoff and title, apart from the NJCAA's national one. (PR #1424)
- Big leagues invite the right schools; dead leagues draw nobody (PR #1429): Conference realignment now works like the real thing: leagues choose the schools that win, draw viewers and fit their map, and leagues that no longer play football stop pulling schools in.
- A big league now invites schools that have been winning and bring a real TV audience, not any school from a big state. (PR #1429)
- Distance matters: leagues prefer schools near their members, smaller leagues most of all. (PR #1429)
- A school weighs the money, the exit fee and the step up before saying yes. (PR #1429)
- Leagues that dropped football long ago no longer draw schools into empty conferences. (PR #1429)
- The brand page names the league that would really look at your school. (PR #1429)
- Keep players who can't play off the depth chart (PR #1428): Your depth chart now only starts players who are allowed to play, and you hear the day one of your players is ruled out.
- A player who is academically ineligible, suspended or sitting a transfer year no longer starts on your staff's depth chart. (PR #1428)
- Squad, Home, the depth chart and game day's injury report all agree on who can't play, and say why. (PR #1428)
- A memo tells you the day a player is ruled out for something other than an injury, and a new job's first memo names everyone you inherit who can't play. (PR #1428)
- Satellite camps: your staff works June camps away from campus (NR10) (PR #1422): Your staff now works satellite camps in June, in talent-rich areas far from campus, and brings back the kids they found there.
- Each May your staff plans up to three one-day camps at other colleges' campuses, in the areas your coordinator's map rates best. (PR #1422)
- The rules follow each era, from the old conference limits to today's 10 camp days on a college campus. (PR #1422)
- Every kid there is measured and timed, and your coaches flag the few worth a look as new leads. (PR #1422)
- Add or call off a camp yourself on the camp page. (PR #1422)
- Tied teams stop kneeling the ball away (PR #1389): Late in a tied game, and before halftime, a team now kneels only when that really runs out the clock. Close games are decided by plays, and more tied games reach overtime.
- Your staff counts the downs left and the other team's timeouts before it calls a kneel. (PR #1389)
- When a kneel would give the ball back, the offense keeps playing and punts on fourth down. (PR #1389)
- With a few seconds left on fourth down, it throws deep and lets the clock run out. (PR #1389)
- Defenses save their timeouts when stopping a kneel wouldn't get them the ball. (PR #1389)
- Mark planned cuts beside his name in your player lists (PR #1380): A player you plan to cut is now marked beside his name in your own lists, so you don't lose track of him while you set your roster.
- "Planned cut" shows on the Squad, depth chart, Training, portal and NIL lists. (PR #1380)
- Hover over it to see the day. (PR #1380)
- A plan you turned off shows as "Cut plan off". (PR #1380)
- Make the test league play like worlds (PR #1396): no summary in the PR
- The league office is watching (PR #1391): The NFL now has a real league office. Clubs that tamper, cheat on game day, hide an injury or play with the cap get investigated, fined and stripped of draft picks, and so can you.
- Someone has to tell: the agent, a rival, a man you let go, the players' union or the league's own checks. No flat odds. (PR #1391)
- The league asks you first. Tell the truth, or deny it and risk a longer suspension if it proves the lie. (PR #1391)
- Lose a pick or your own games and you have five days to appeal to the commissioner. Your owner takes note either way. (PR #1391)
- A suspended head coach really misses his games, and a coordinator runs the team. (PR #1391)
- Players who bet on football are out for a year, by the policy of the day. (PR #1391)
- Make draft boards value positions by the places clubs have to fill (PR #1376): NFL clubs now draft for the jobs they have to fill. Linebackers, edge rushers and corners go as often as they do in real drafts.
- Clubs weigh a position by how many roster places open there each year. (PR #1376)
- Linebackers, edge rushers and corners come off the board more often. (PR #1376)
- Guards, centers and tackles go less often, close to real drafts. (PR #1376)
- An aging room around the league makes that position worth more on draft day. (PR #1376)
- Your own draft board reads the same scale. (PR #1376)
- Price young NFL backups on what they've shown in trades (gap 3) (PR #1418): NFL clubs now value young players on what they have shown, so other clubs no longer hand over first-round picks for rookies sitting on a bench.
- A player the league hasn't seen play is valued by where he was drafted, until he plays. (PR #1418)
- A club rarely sells a player it drafted that spring: it believes in its own picks. (PR #1418)
- Future picks are worth about a round less a year, so trades are paid mostly with next year's picks. (PR #1418)
- The same rules price your own trade calls and the offers you get. (PR #1418)
- Transfers and recruits keep their doubts and reasons (room read lane RR3) (PR #1381): Recruits and transfers now hold on to what they really think of your offer, right up to the day they decide.
- A transfer who doubts how you say you'll use him keeps that doubt when he picks a school, so promise what your offense has shown. (PR #1381)
- A signing counts as his family's choice only when he truly wanted another of his real offers. (PR #1381)
- A player who left over a coaching change still cares most about your people on decision day, so what you saw that morning is what he decides on. (PR #1381)
- More unhappy NFL players get their trade or their release (PR #1432): NFL players who ask out now mostly get somewhere: a trade when a club wants them, or their release when nobody will take the contract.
- A player who just signed a new deal no longer asks for a trade the same year. (PR #1432)
- A franchise-tagged player can ask out and be traded. (PR #1432)
- A club that can't find a taker after four weeks lets the player go before the season, if that saves it cap room. (PR #1432)
- Your own players are never released for you. (PR #1432)
- Limit assistants to their own job's powers (PR #1394): An assistant's career plays like an assistant's now: your side, your men, and a head coach you answer to. Start as a coordinator and call only your side of the ball.
- Hiring, pay, letting coaches go, team rules, the press and the goals from above belong to the head coach. (PR #1394)
- You answer to him, see where you stand with him, and can ask him for a word when you see something differently. (PR #1394)
- On game day a coordinator calls his own side's snaps and plans his own side of the matchup. (PR #1394)
- A position coach gets the word on the sideline with his own men, and the head coach runs the rest. (PR #1394)
- Careers already running as an assistant are put right when you load them. (PR #1394)
- Let more Power 4 starters transfer (PR #1409): Starters at the biggest college programs are no longer locked in. When a coach leaves, expect his players to listen to other schools, and expect his calls.
- A head coach or position coach who leaves no longer holds the men he coached. Close players may follow him to his new school. (PR #1409)
- Schools now pay to keep the players their own staff believes in, and offer less to a starter they plan to replace. (PR #1409)
- A starter offered less than last year reads it as what his school thinks of him. (PR #1409)
- Your staff's roster calls now look at next fall's room, without the seniors who are leaving. (PR #1409)
- Loyal players still stay, and ambitious or money-minded ones are the first to look around. (PR #1409)
- Show who asks for you and why (PR #1433): Asking for you now tells you who each person is and why it matters, so you can spend your time on the ones that count.
- Every ask shows his position, year and role, your staff's read and the reason he gave (PR #1433)
- "Now" only shows when Continue really waits for it (PR #1433)
- The most important people come first, and the small asks go to your position coaches in one press (PR #1433)
- Families of recruits who don't know you call their recruiter, who tells you in a weekly memo (PR #1433)
- Set the box for each opponent before kickoff (PR #1423): Defenses now come into each game with their own plan for the box. A run-heavy opponent sees more men up front, a passing team lighter boxes, and every coordinator mixes his plan up from week to week.
- AI defensive coordinators set how many men they want in the box before kickoff, from the opponent's tape and its players. (PR #1423)
- Their personnel and coverage shells follow the plan, and a nickel plan can still bring a safety down. (PR #1423)
- Creative coordinators change their plans more from one week to the next. (PR #1423)
- Your own staff plans your defense the same way. (PR #1423)
- Broken plans cost a player's trust (PR #1393): Players now remember the plans you tell them. Follow through and he gets what he expected; drop a plan you could have kept and he trusts you a little less.
- Tell a player "my plan is to get you around 15 carries a game" and he counts on it. (PR #1393)
- A dropped plan costs about a third of what a broken promise does, and less if you tell him yourself that it changed. (PR #1393)
- Nothing is held against you when he gets hurt, falls short of what you asked, or leaves. (PR #1393)
- Saying you hope for something is still just hope. (PR #1393)
- You can see every plan a player counts on, and how it stands, on his page and beside your talk. (PR #1393)
- Tell you what is big for you in one place: your games, record and losses in the holiday recap (PR #1425): Come back from a holiday and the recap now tells you what happened to your own team: every game with your record, who got hurt, who left and joined, and changes to your staff and your job.
- The recap opens with your games and your record after each one. (PR #1425)
- Long injuries, portal entries, departures (with where each man went) and new arrivals each get their own section. Starters and captains are named first. (PR #1425)
- New coordinators, a new head trainer, your contract, the interim tag and a new athletic director show under your job and staff. (PR #1425)
- Old letters with nothing due no longer fill the recap as "lapsed". (PR #1425)
- Quarterbacks take the deep shot (PR #1410): Quarterbacks now throw deep when a receiver is alone against a corner, about twice as often as before and as often as real ones do. A fast or skilled receiver gets more chances to beat his man over the top.
- Before the snap, your quarterback looks for a receiver running deep with one corner on him and no safety on that side. (PR #1410)
- The better your receiver is against that corner, the more often he gets the ball. (PR #1410)
- Corners who run step for step with a receiver now turn, find the ball and knock more of it away. (PR #1410)
- Defenses that play one deep safety pay for a weak corner. Two deep safeties still take the shot away. (PR #1410)
- Coaches have learned which plays now work best against man coverage. (PR #1410)
- Head coaches who call their own plays (PR #1416): Other teams' head coaches now call plays themselves, the way about 20 of the NFL's 32 really do, and they can take over or give up the calls in the middle of a bad season.
- Offensive minds often call their own offense and some defensive head coaches run the defense, with their own system on that side. (PR #1416)
- When a side struggles, a head coach may take the play calling from his coordinator, or hand it to him. You read about it in the news. (PR #1416)
- Fourth downs, two-point tries, fakes and onside kicks now follow the head coach's own nerve, whoever calls the plays. (PR #1416)
- A new line on every coach's page and a column on staff lists show who calls the plays. (PR #1416)
- Make the yearly revenue cap count (PR #1437): College revenue sharing now grows the way the House settlement says: it is reset every three years from what the big schools really earn, and a ruling on the cap now changes what schools can pay.
- The yearly cap follows the settlement: $20.5M, $21.58M, then a reset every three years with 4% rises between. (PR #1437)
- Each reset reads the power schools' media, ticket and sponsor money, so a richer era lifts what every school can share. (PR #1437)
- A ruling that raises or lowers the cap now reaches every school's budget from the next year. (PR #1437)
- The new college sports law's retention fund grows and shrinks with the same cap. (PR #1437)
- Pass more on second and long (PR #1400): NFL offenses now throw on second and long like real ones. When they fall behind the sticks, expect the pass.
- Offenses throw on about four in five snaps on second and 11 or more, up from just over half. (PR #1400)
- Quarterbacks only check out of a throw to a run when a run keeps them on schedule. (PR #1400)
- The opening script waits for the downs it was written for, and second and long gets a call that fits it. (PR #1400)
- Teams' run and pass balance no longer swings from week to week for no reason. (PR #1400)
- Rotate league opponents and home sites like the real leagues (PR #1443): Your college league now rotates its opponents like the real one, so you meet everyone on time, home and away.
- In the SEC you keep three yearly opponents and see every other school every two years, at both stadiums within four. (PR #1443)
- Every college league at every level follows its own real pattern, year by year since 1984, divisions included. (PR #1443)
- Rivalries are played where they really are that year, and the big yearly ones never miss a season. (PR #1443)
- When a school joins your league, it meets everyone early and nobody else loses their turn. (PR #1443)
- The case page (infractions lane IS2) (PR #1413): Every NCAA or state association case at your program now has its own page, so you can follow it from the first report to the last penalty.
- See where a case stands, what comes next and a timeline of every step. (PR #1413)
- Read the allegations, how each came out and how firm each one is before you agree or contest. (PR #1413)
- See who is in it, who told the investigators the truth, and what you chose at each meeting. (PR #1413)
- Every penalty says where it lands and whether it is running, ahead or done. (PR #1413)
- Give every wanted five-star a Division I place (PR #1385): Five-star recruits now nearly always land at a Division I school, as they do in real life. When a wanted recruit is short on grades, the schools after him help him get there.
- Schools that want a recruit work with him on his grades through his whole senior year: summer school, retaken courses and another try at the test. (PR #1385)
- The more big schools want him, the more likely he makes it. A kid with one or two offers can still miss. (PR #1385)
- A school with a full class still makes room for a five-star nobody has signed. (PR #1385)
- "He's close" on a recruit who can't sign yet now reads his test score too. (PR #1385)
- Satellite camps are the head coach's call too (PR #1448): As an assistant coach you see where your staff works June camps, and your head coach decides it.
- Adding a satellite camp or calling one off is the head coach's call. (PR #1448)
- An assistant still sees the plan, who goes and what they found. (PR #1448)
- As head coach nothing changes. (PR #1448)
- Bring NFL games missed to real (PR #1435): Injuries in the NFL now last as long as they really do, so injured reserve fills up through the season and depth matters more.
- Some NFL injuries are now serious ones that cost a month or the season, as in real life. (PR #1435)
- Clubs put a man on injured reserve when he will miss more than four games, and the cutdown follows the league's real injured rules. (PR #1435)
- A player's games missed now count the weeks he spent on injured reserve. (PR #1435)
- Award voters read every season in the same points (PR #1382): The Heisman and the MVP now go to the players real voters would choose, so a great quarterback on a winning team is the favorite again.
- Voters compare every season by what it gave the team over a typical starter's, the same at every position. (PR #1382)
- Winning counts as much as it does for real voters: the MVP comes from the best teams, and the Heisman from the top of the rankings. (PR #1382)
- Tight ends and corners no longer win Player of the Year just because their position had a thin year. (PR #1382)
- A huge season by a back or a receiver can still win it all. (PR #1382)
- All-Pro teams and the Pro Bowl weigh a corner's stats and his film evenly. (PR #1382)
- One menu for a player on every page (PR #1449): A player's menu is now the same wherever you open it, so every move you have on him is one click away on every page.
- Right-click his name, the three dots on his row, and More on his page all open the same list in the same order. (PR #1449)
- The transfer portal page has the full menu on every player, also on Entrants and Your targets. (PR #1449)
- A move you can't make today stays on the list, greyed out, with the reason under it. (PR #1449)
- Hover cards and the squad page's side card have a More button, and coaches have one full menu with More on their page. (PR #1449)
- NFL clubs plan next year's cap, so none is stuck over it on opening day (PR #1395): NFL clubs now plan their cap a year ahead, so front offices no longer bury themselves in dead money.
- General managers leave next spring some room when they restructure a deal. (PR #1395)
- Before pushing money into later years, a club first cuts veterans who no longer earn their pay, so more of them reach the market in the years clubs are tight. (PR #1395)
- A club won't borrow against a player it will want to move on from a year later. (PR #1395)
- Bold general managers still push money forward, and careful ones hardly do. (PR #1395)
- Recruits switch schools all year (PR #1419): Recruiting stays alive from spring to signing day: committed kids can be won, and yours have to be kept.
- A committed recruit can flip to another school in any week, and his card says what drew him there. (PR #1419)
- One who likes a school he has never seen opens his recruitment again and goes to look. (PR #1419)
- Other schools tell a commitment in time when their class has no place left, so more good players come free before December. (PR #1419)
- When another school wins one of your commits, you hear it first and get one call to hold him. (PR #1419)
- Classes fill steadily from spring instead of jumping when fall camp opens. (PR #1419)
- Make an assistant's trust in his head coach count when a job comes up (PR #1445): The trust you build with your assistants now helps you keep them. Treat your staff right and they turn down jobs they would have taken.
- An assistant who believes in you turns down more jobs like his own. One who doesn't trust you starts listening. A head coaching job still wins him about as often as ever. (PR #1445)
- When his deal runs out, a man who doesn't trust you signs for one year only, and your inbox tells you. Offer him more years and he may ask for more money. (PR #1445)
- Take a new job and call your old assistants: the ones who believed in you are far easier to bring along, and the ones you let down remember. (PR #1445)
- Coaches on other staffs follow the same rules, in college, the NFL and high school. (PR #1445)
- Run 7-on-7 and one-on-ones as the drills they are (PR #1439): Practice drills now run like real ones: 7-on-7 is skill players only with nobody rushing, and one-on-ones put one man against one man.
- 7-on-7 has no linemen: no sacks or scrambles, and a ball held past four seconds is a coverage sack. (PR #1439)
- One-on-ones run two stations side by side: a blocker against a rusher working to a bag, and a receiver against the man covering him. (PR #1439)
- A one-on-one period's summary counts the rush reps your line held up on and the receivers' reps caught. (PR #1439)
- Watching either period shows only the men in the drill. (PR #1439)
- Trouble comes when it comes (PR #1399): Off-field trouble now happens all year round in college and high school, and your ruling is what counts. Sit a man for one game and he misses one game.
- Arrests, failed tests, broken team rules and grades each come at their own time of year, not all on the first day of camp. (PR #1399)
- A suspension counts down as your team plays, whether you give it in October or in February. (PR #1399)
- Your team rules now matter: firm, fair rules mean less trouble, a loose book means more. Other coaches' rules work the same way. (PR #1399)
- The NCAA or your school rules on failed tests, gambling and academic cases, and those games follow a player who transfers. (PR #1399)
- Other schools suspend and dismiss by what a player did, and a dismissed player enters the portal that day. (PR #1399)
- Make morale affect how teams play (PR #1434): How your players feel now shows on the field: a happy, believing team plays a little sharper, and a room that has quit on its coach plays a step slower and folds when it falls behind.
- Unhappy players give less effort and lose focus, but proud professionals and fierce competitors keep playing hard for themselves. (PR #1434)
- Players who have stopped believing in their head coach stop playing for him; a strong belief lifts them a little. (PR #1434)
- At other teams too: an AI coach his players love gets more out of them than one they can't stand. (PR #1434)
- The effect is small, a point a game at the very worst, so talent still wins games. (PR #1434)
- Pro scouts grade the street, and the club's film passes to the new coach (PR #1427): At an NFL club your pro scouts now know the free agent market. Street free agents, the coming free agent class and the men who played for your club all come with a read.
- Your pro department walks in with the club's last year of film, so day one isn't blank. (PR #1427)
- Pro scouts grade the street every Tuesday and the coming free agents in February. (PR #1427)
- Men who played for your club keep your coaches' read after they leave. (PR #1427)
- Taking a new NFL job brings that club's own pro scouts. (PR #1427)
- Look at: your quarterback's deep throws against Cover 2 and Tampa 2 in the play log. (PR #1360) your inbox after your camps on the second and third Saturdays of June. (PR #1369) Your team, Planned moves, then right-click a player and pick Plan his cut. (PR #1367)
- Docs and tooling merged too, no game change: Say how the ties were checked in the order check's README (PR #1375); Trace: why the best Group of 5 teams aren't as good as real ones (PR #1470).

## 0.2.1176 (23 Dec, shipped): read a player's unit the same on every thread (PR #1361), make AI defenses answer a run that keeps gashing them (PR #1357), ground's calls go to your coordinator until your first winter (PR #1364)
**TLDR:** 3 changes ship together. Read a player's unit the same on every thread Defenses now adjust when you keep running on them. Pound the ball and a safety walks down into the box, which leaves grass behind him to throw into. Plus 1 more below.
- Read a player's unit the same on every thread (PR #1361): no summary in the PR
- Make AI defenses answer a run that keeps gashing them (PR #1357): Defenses now adjust when you keep running on them. Pound the ball and a safety walks down into the box, which leaves grass behind him to throw into.
- AI coordinators read how often you run, how well your last eight runs went and how well you throw. (PR #1357)
- A coordinator who adapts fast answers more. One who reads the game poorly overreacts to a single long run. (PR #1357)
- Hurt them through the air and they take men back out of the box. (PR #1357)
- Two receivers no longer always meet seven men in the box. (PR #1357)
- On your own one-high calls, your staff walks the safety down when the run calls for it. The play's why line tells you when he was there. (PR #1357)
- Ground's calls go to your coordinator until your first winter (PR #1364): Start a career in July and your recruiting coordinator now handles the phone for you until Ground opens on 16 January, so your first season is about coaching your team.
- One memo every Monday tells you who called, which players they named and what your staff did about it. (PR #1364)
- The players they named wait on your map for you. None of them go stale before you can work them. (PR #1364)
- Your coordinator's tour of your ground now comes the day it opens, not in July when it was still locked. (PR #1364)
- The Staff line in the sidebar shows a count when other schools are after your coaches. (PR #1364)
- Look at: any live game where one team runs well early, and the why line on its later runs. (PR #1357) start as a head coach in July and read Monday's memo, "What came in for you". (PR #1364)
- Docs and tooling merged too, no game change: GAPS.md: take out what's built and what waits on the new coach design (PR #1362); GAPS.md: take out three more measures of the old coach system (PR #1365).

## 0.2.1173 (22 Dec, shipped): size the colleges below the FBS's firing read on real firings (PR #1341), keep money off a family's call about a staff change (PR #1349), give the contested deep ball's room only to a race, not into help over the top (PR #1348), and 10 more
**TLDR:** 13 changes ship together. Coaches at FCS and smaller colleges now keep their jobs about as long as real ones do, so the lower levels have steadier staffs and fewer firings each winter. A family's call about a staff change now stays on the change instead of drifting to money. Plus 11 more below.
- Size the colleges below the FBS's firing read on real firings (PR #1341): Coaches at FCS and smaller colleges now keep their jobs about as long as real ones do, so the lower levels have steadier staffs and fewer firings each winter.
- FCS, Division II, NAIA, Division III and junior college coaches are fired and let go at their real rates. (PR #1341)
- A coach at a small school is no longer let go every time his short deal runs out after an average year. (PR #1341)
- Division III coaches, who are often on the faculty, are fired rarely. (PR #1341)
- Keep money off a family's call about a staff change (PR #1349): A family's call about a staff change now stays on the change instead of drifting to money.
- A call about a coach leaving or a commitment at his spot doesn't open with money unless money is on the table. (PR #1349)
- Give the contested deep ball's room only to a race, not into help over the top (PR #1348): Quarterbacks now respect a safety sitting over the top: they still take the deep shot when their man is racing a corner, but they no longer lob it in front of a half safety watching them.
- Deep balls into two-deep safeties are a little rarer. (PR #1348)
- Passers throw a touch shorter against every zone look, closer to the real NFL. (PR #1348)
- A one-on-one deep shot against a corner in trail is unchanged. (PR #1348)
- Draw a heavier man slower for his size inside his position (PR #1287): Heavier players at a position now run the forty the way real heavier players do. A 260 lb linebacker or a 320 lb tackle is slower for his size than a light one, as at the real combine.
- Heavier linebackers, defensive tackles, tight ends and linemen run slower forties than light ones at their spot, by the real amount. (PR #1287)
- Heavier safeties and receivers keep about their speed, as real ones do. (PR #1287)
- Forty times at a position now spread as widely as the real combine's. (PR #1287)
- Fill the academies' classes: every applicant on the admissions list (PR #1350): Army, Navy and Air Force now bring in full classes of cadets, so their squads grow toward the real size of about 190.
- The academies see every boy who applied and plays football, not only the rated ones. (PR #1350)
- Each academy plans its class around the cadets who resign after plebe year and after the second year. (PR #1350)
- Their freshman classes now run about 60 to 75, as at the real academies. (PR #1350)
- Judge each position coach on his own room, not a flat roll (lane PB5) (PR #1351): Head coaches now keep or replace their position coaches by how each room actually develops and plays, so staffs around the country change for reasons you can see.
- A position coach whose players grow faster than their age group usually keeps his job, even after a losing season. (PR #1351)
- A room that stalls puts its coach on thin ice, more so when the head coach's own seat is warm. (PR #1351)
- Far fewer position coaches are let go each winter, closer to real college football. (PR #1351)
- Graduate academy cadets after their fourth year (PR #1352): Army, Navy and Air Force players now graduate after four years, as real cadets and midshipmen do.
- An academy senior's last season is his fourth year: no fifth year from the new five-in-five rule or a redshirt. (PR #1352)
- Roster screens, class planning and seasons left now show academy seniors as leaving. (PR #1352)
- A cadet who left for another school before his service plays on that school's rules. (PR #1352)
- Keep small-college head coaches as long as real (PR #1354): Coaches at Division II, NAIA and Division III schools now stay about as long as real ones, so small-college staffs no longer turn over every couple of years.
- NAIA and Division III are now side by side in the coaching world, as they are in real life, instead of one being a step up from the other. (PR #1354)
- A sitting head coach rarely gives up his own program to be a coordinator somewhere bigger. (PR #1354)
- A school's own coordinator gets a fairer look when its head job opens. (PR #1354)
- Make a deep man in zone keep his area, so Cover 2's half safety closes on the deep ball (PR #1353): Safeties in two-deep coverage now get over the top of deep balls like real ones, so the sideline shot against Cover 2 is no longer a free completion.
- A deep safety keeps track of every deep route in his half, even one that gets behind his eyes. (PR #1353)
- He runs with a route that drifts toward the sideline instead of trailing it across the field. (PR #1353)
- He breaks on a deep ball wherever it is thrown in his half. (PR #1353)
- Make a seed build the same world on every run (PR #1356): no summary in the PR
- Bring a third edge inside on passing downs, tackles on early downs (PR #1358): Defenses now change their line for passing downs like real ones do. Watch a third edge rusher line up inside on third and long.
- Tackles hold the middle on first and second down. (PR #1358)
- On passing downs a spare edge comes inside, more often when he rushes better than the tackle he replaces. (PR #1358)
- Your best pass-rushing tackles play more on passing downs, your run stoppers more on early downs. (PR #1358)
- Quarterbacks go down a little more often on third and long. (PR #1358)
- Your own nickel and dime packages and line rotation still come first. (PR #1358)
- Weigh the room in every position look, so the draft takes each position closer to its real share (PR #1355): Players stay at the position their coaches placed them at more often, so rosters and the NFL draft carry each position closer to real life.
- Coaches no longer quietly move most of their big men to tackle or edge each spring: a man moves when the new spot fits him and his room has a place. (PR #1355)
- Pro scouts list draft prospects against what an NFL roster carries, so fewer guards are projected at tackle. (PR #1355)
- Each draft takes more defensive tackles and tight ends and fewer tackles, closer to real drafts. (PR #1355)
- Run-pass options play like real ones (PR #1359): The quarterback now reads one defender on a run-pass option, like in real football, and that defender's discipline decides whether the ball is handed off or thrown.
- Your quarterback reads the linebacker or slot defender caught between the run and the throw. (PR #1359)
- A disciplined defender stays under the throw and takes it away. One who flies downhill gets beaten behind his back. (PR #1359)
- A quarterback who handles the ball well at the mesh fools that defender more often. (PR #1359)
- Most run-pass option throws are now quick ones near the line, and long free touchdowns on them are much rarer. (PR #1359)
- Handoffs off a run-pass option gain more, and staffs rarely call one on third and long. (PR #1359)
- Value tables measured again: FBS, FCS, NFL, HS on engine 66c7821 [skip ci]
- Look at: the coaching changes around the FCS and the smaller colleges after the season. (PR #1341) the family calls in your inbox on your first day in a new job. (PR #1349) your passer's deep throws against Cover 2 and Cover 4 in the play log. (PR #1348)
- Docs and tooling merged too, no game change: Infractions docs: NIL-years fix on the full-size world (PR #1347).

## 0.2.1160 (22 Dec, shipped): size the coverage families' mixes on real NFL calls (PR #1338), count a young cadet's leaving once (PR #1340), read a last-chance season through the real firing fit (PR #1342), and 4 more
**TLDR:** 7 changes ship together. Defenses now mix their coverages the way real coordinators do, with fewer two-deep looks and more Cover 3. The service academies now lose their young cadets the way they really do, mostly to the academy life and only a few to the transfer portal. Plus 5 more below.
- Size the coverage families' mixes on real NFL calls (PR #1338): Defenses now mix their coverages the way real coordinators do, with fewer two-deep looks and more Cover 3.
- Two-deep safety shells come up about as often as in the real NFL, and less often on short yardage. (PR #1338)
- Cover 2 and Tampa 2 are called less, Cover 3 more, and every coordinator keeps his own style. (PR #1338)
- Defenses play a little less man coverage, closer to real. (PR #1338)
- Count a young cadet's leaving once (PR #1340): The service academies now lose their young cadets the way they really do, mostly to the academy life and only a few to the transfer portal.
- A coaching change at Army, Navy or Air Force no longer sends dozens of plebes and sophomores into the portal. (PR #1340)
- Each class still thins out after plebe year and after the second year, as on real academy rosters. (PR #1340)
- Cadets with a weaker call to serve are the ones most likely to go. (PR #1340)
- Read a last-chance season through the real firing fit (PR #1342): A vote of confidence from your athletic director is a real second chance now: another season under the bar puts you at serious risk, but it no longer ends your job for sure.
- A coach backed after a down year is judged on his next season the way real schools judged theirs. (PR #1342)
- A second season under the bar weighs more than the first, so the risk is real. (PR #1342)
- Clear the bar in that season and the pressure is gone. (PR #1342)
- Other coaches around the country get the same second chance. (PR #1342)
- NIL years' infraction cases: go-betweens leave no record (PR #1336): Rival programs' NCAA troubles in the NIL years now look like real life: tampering and NIL deals run through middlemen are hard to prove, so cases and postseason bans are rare again.
- Tampering in the portal era mostly goes through agents, trainers and collectives, and leaves no paper trail at the school. (PR #1336)
- A transfer's say-so that an agent called is no longer enough to sink a school. (PR #1336)
- Postseason bans after 2023 are rare, as they really were. (PR #1336)
- Read an expiring head coach's deal through the real firing fit (PR #1344): A head coach at the end of his deal after a down year is no longer let go for sure. His school now weighs it the way real schools weigh a firing.
- A coach whose contract runs out after a season under the program's bar can be kept and renewed. (PR #1344)
- Schools that let a deal run out do it on the same read as a firing. (PR #1344)
- This applies to you as a college head coach too. (PR #1344)
- Judge each coordinator on his own side, not a flat roll (lane PB5) (PR #1343): Coordinators around the country now keep or lose their jobs on how their own side of the ball played against the talent they had. A good unit is safe, and a head coach under pressure looks at his weaker side first.
- An 8-4 team no longer loses a coordinator one season in three. (PR #1343)
- A defense that played over its talent keeps its coordinator, even in a losing year. (PR #1343)
- A head coach on the hot seat makes changes on the side that let him down. (PR #1343)
- About as many coordinator jobs change each winter as in real college football. (PR #1343)
- Extend a kept head coach by his standing, not a full new deal (PR #1346): A head coach his school keeps through a down year now gets a short extension, not a whole new contract. Schools reward standing, the way real ones do.
- After a season under the program's bar, a deal that runs out is extended by a year or two at the same pay. (PR #1346)
- The usual early extension and raise wait for a season that meets the bar. (PR #1346)
- This applies to you as a college head coach too. (PR #1346)
- Look at: a game's play-by-play, where the coverages called now look like a real Sunday. (PR #1338) an academy's roster by class after a season, and its portal entrants. (PR #1340) the news after the regular season, where backed coaches now sometimes survive a second hard year. (PR #1342)
- Docs and tooling merged too, no game change: Read each coverage against real in match_check; Cover 2 deep ball traced (PR #1345).

## 0.2.1153 (22 Dec, shipped): say his one number on the hiring talks' summary (PR #1332), close up receivers against short zone (PR #1323), judge a prove-it year on the program's bar (PR #1334), and 4 more
**TLDR:** 7 changes ship together. A coach's page now shows the same asking number he names in the talk, including what moving his family costs him. Zone defenses now cover the short game the way real ones do, so quick hitches and outs against Cover 3 and quarters are no longer free yards. Plus 5 more below.
- Say his one number on the hiring talks' summary (PR #1332): A coach's page now shows the same asking number he names in the talk, including what moving his family costs him.
- The hiring summary no longer shows a lower number than he says across the table. (PR #1332)
- Once he has named a salary, the summary says he'd come for that. (PR #1332)
- Close up receivers against short zone (PR #1323): Zone defenses now cover the short game the way real ones do, so quick hitches and outs against Cover 3 and quarters are no longer free yards.
- The curl-flat defender lines up off the outside receiver instead of a fixed spot from the ball. (PR #1323)
- Corners in deep zones read a quick drop and sit on the short throws in front of them. (PR #1323)
- Short completions against zone come with a defender closer to the catch, as on real tape. (PR #1323)
- Judge a prove-it year on the program's bar (PR #1334): A head coach on a prove-it year is now judged by what his program expects, not by his record alone.
- A 7-5 can end a prove-it year at a program that expects the playoff, and clear one at a program used to losing. (PR #1334)
- The same read decides whether an expiring deal is renewed. (PR #1334)
- Game plan: show an empty coordinator seat as open, not as a call you made (PR #1329): The game plan page now shows an empty coordinator seat as an open seat, and says you call that side until you hire one, instead of claiming you chose to call both sides.
- An empty offensive or defensive coordinator seat shows as its own entry on the game plan's identity page. (PR #1329)
- The page no longer says "You call both sides" when you set your calls to none. (PR #1329)
- Let a meeting set for a later day be moved up to today (PR #1301): When a player asks for a word later in the week, you can now call him in today instead of waiting for his morning.
- A meeting set for a later day shows a "Call him in today" button. (PR #1301)
- It is the same meeting: same man, same subject, same reason he or you asked. (PR #1301)
- Each skill against your world's own typical starter (PR #1335): A player's worth screens now compare each skill to the real starters in your world, so his strengths and weaknesses read true.
- "What sets him apart" on the Worth tab compares each skill with the typical starter at his job in your own world. (PR #1335)
- The note at the top of the player page lists his weakest skills against those same starters. (PR #1335)
- Skills your staff hasn't seen count as a typical starter's in your world. (PR #1335)
- The Attributes tab's worth word now counts his body too. (PR #1335)
- Count a coach's titles and goodwill here once in the vote of confidence (PR #1339): Long-time head coaches who built something at their school are judged fairly: their titles and goodwill protect them once, not twice.
- A legend who has a bad year is still far safer than a newcomer, by what he built at that school. (PR #1339)
- A vote of confidence now goes to coaches kept by their record at that school, and their next season is the one that decides. (PR #1339)
- A record won somewhere else no longer shields a coach at his new school. (PR #1339)
- Look at: a coach's page while you're in talks with him for an out-of-state job. (PR #1332) your quick game against a Cover 3 team, and the separation numbers in the Data section. (PR #1323) the coaching carousel after a season where a big program's coach was on a prove-it year. (PR #1334)
- Docs and tooling merged too, no game change: GAPS: remove the value tables' anchor entry (PR #1333); GAPS.md: a head coach is judged on his program now (PR #1337).

## 0.2.1146 (22 Dec, shipped): read worth over the world's own men on both player tabs (PR #1328)
**TLDR:** A player's worth now reads the same on the Attributes and Worth tabs, measured against the real starters and backups in your world.
- The Attributes tab's worth is now over your level's own next man up, as the Worth tab is. (PR #1328)
- "A typical starter" in the worth words means a typical starter in your world, not a test team. (PR #1328)
- Each system in the Attributes tab's worth menu reads over that system's own next man up. (PR #1328)
- Look at: a starter's Attributes and Worth tabs side by side with the truth switch on. (PR #1328)
- Docs and tooling merged too, no game change: GAPS.md: a coach you're hiring has one number now (PR #1331); GAPS: a plan and a promise on the same words, built (PR #1330).

## 0.2.1145 (22 Dec, shipped): fix main's red full tests: the truth switch's flag and the game day test (PR #1325), tell a plan apart from a promise in talks (PR #1326), give a coach you're hiring one asking number (PR #1327), and 3 more
**TLDR:** 6 changes ship together. Fix main's red full tests: the truth switch's flag and the game day test When you tell a player how you see his future, he now hears it as your plan, not a promise you'll be held to. Plus 4 more below.
- Fix main's red full tests: the truth switch's flag and the game day test (PR #1325): no summary in the PR
- Tell a plan apart from a promise in talks (PR #1326): When you tell a player how you see his future, he now hears it as your plan, not a promise you'll be held to.
- "I see you as a starter next year if you progress" is a plan he expects, not a promise on his file. (PR #1326)
- Words like "considering", "the plan is" or "hopefully" keep a line a plan. (PR #1326)
- Say it as settled ("you'll start") or give your word, and it's still a promise. (PR #1326)
- The whole plan stays with him for the rest of the talk. (PR #1326)
- Give a coach you're hiring one asking number (PR #1327): A coach you're hiring now sticks to one number through the whole talk.
- Ask him for a ballpark after he counters and he gives you the number he just named, not a higher one. (PR #1327)
- Saying yes to his counter shows the deal in its own terms on the confirm card. (PR #1327)
- His first number already counts what moving his family costs him. (PR #1327)
- Keep cadets who owe their service out of the portal (PR #1324): Cadets at Army, Navy and Air Force now stay once their service obligation starts, so academy squads keep their juniors and seniors.
- From his third year a cadet owes his service, so he no longer enters the transfer portal. (PR #1324)
- First- and second-year cadets can still leave or transfer, as real ones do. (PR #1324)
- Academy staffs plan their classes knowing their upperclassmen are staying. (PR #1324)
- Size the college stand-in's game luck on real FBS records (PR #1299): Pregame reads of college games now judge the favourite as the games really play out.
- Pregame stories give a big college favourite odds closer to how he really wins. (PR #1299)
- A team weighing whether to skip its conference title game now reads its chances the same way. (PR #1299)
- Read a defender's closing speed as a typical starter's in the passer's window (PR #1321): Quarterbacks now challenge fast corners the way real ones do, so a corner's speed shows where it should: in the race for the ball.
- Passers read the coverage they see, not a corner's forty time, so a fast corner gets tested as often as anyone. (PR #1321)
- A fast corner wins his races at the catch: fewer yards after the catch and more tackles. (PR #1321)
- A corner's speed is no longer overvalued against his coverage skills. (PR #1321)
- Look at: a one-on-one where you tell a player where you see him next season. (PR #1326) an interview where you offer low, then ask for his ballpark. (PR #1327) an academy's roster by class. (PR #1324)
- Docs and tooling merged too, no game change: CLAUDE.md: lane IF9 built (PR #1322).

## 0.2.1139 (21 Dec, shipped): let thin college programs play their games in small worlds (PR #1312)
**TLDR:** Let thin college programs play their games in small worlds

## 0.2.1138 (21 Dec, shipped): bring receiver separation from speed to real (PR #1315), stop a player's build tilting his skills inside his position (PR #1284), tape: a cover man's block after the catch shows his shed and body (PR #1319), and 4 more
**TLDR:** 7 changes ship together. Fast receivers no longer get free room on every short route, so speed wins where it really does: deep, and against a defense that has to respect it. A player's size no longer quietly decides his technique. Heavy and light players at the same position now come out with the same kind of skills. Plus 5 more below.
- Bring receiver separation from speed to real (PR #1315): Fast receivers no longer get free room on every short route, so speed wins where it really does: deep, and against a defense that has to respect it.
- Corners no longer back off a known burner on every snap; defenses answer him with safeties, the shell and the travelling corner. (PR #1315)
- A fast receiver's short routes against man come open about as often as anyone's. (PR #1315)
- Separation on the stat pages now counts the yards to the defender nearest the receiver, as the NFL's tracking does. (PR #1315)
- Completion and yards-after-catch expectations are fitted again to match. (PR #1315)
- Stop a player's build tilting his skills inside his position (PR #1284): A player's size no longer quietly decides his technique. Heavy and light players at the same position now come out with the same kind of skills.
- Heavier edge rushers are no longer drawn as worse anchors and better zone droppers than lighter ones. (PR #1284)
- Heavier tight ends are no longer drawn as better receivers and worse blockers just for their weight. (PR #1284)
- Taller and heavier players at every position get their skills from their own gifts, not from their build. (PR #1284)
- Tape: a cover man's block after the catch shows his shed and body (PR #1319): Film now shows how a cover man takes on a block after the catch.
- A corner or safety blocked after the catch shows his shed, his hands and his lower body on the tape. (PR #1319)
- IF9: bring the world's NCAA football cases to real (PR #1307): College football's rule breaking now gets caught and punished about as often as it really does, so far fewer programs sit out bowl season under NCAA bans.
- Far fewer NCAA investigations and major cases across college football each year. (PR #1307)
- A player's own extra benefit is handled by sitting him and having him repay, not by a case against his school. (PR #1307)
- Investigations ask about the people involved, not the whole athletic department. (PR #1307)
- Old NIL recruiting cases end with the 2024 court ruling, as they really did. (PR #1307)
- Put a heavier man's overall where his body plays (PR #1306): A heavier player now earns his rating where heavier players really win: power, the shed, the anchor and the tackle.
- A heavy defensive end is a run stopper with a power rush, not a better cover man. (PR #1306)
- A heavy tight end is a better blocker, not a better route runner. (PR #1306)
- A lighter man at the same rating carries more of his game in quickness and range. (PR #1306)
- Read years in school, not seasons played, for the captain vote and class labels (PR #1310): A redshirt sophomore can now be voted a team captain, and stories, tips and legacy lines call him a sophomore, not a freshman.
- Captain votes bar only men in their first year in school. (PR #1310)
- A man's standing in the room counts the years he has been there. (PR #1310)
- Freshman and sophomore wording reads his year in school. (PR #1310)
- Bring the academies' recruiting classes to real (PR #1273): Army, Navy and Air Force now recruit like real service academies: big classes of boys who chose to serve.
- The academies carry squads of their own size, with no scholarship limits, since nobody there is on athletic aid. (PR #1273)
- An academy can only offer a boy who has applied, with a nomination and a medical exam. (PR #1273)
- Recruits weigh the academy years themselves (plebe summer, the regimen, the academic load), not just the service after. (PR #1273)
- Some cadets leave after plebe year, as real ones do. (PR #1273)
- Value tables measured again: FBS, FCS, NFL, HS on engine a0dfa62 [skip ci]
- Look at: a burner's targets and separation by depth on his player page against a man-heavy defense. (PR #1315) a recruiting class's heavy and light edge rushers and tight ends, and their skills side by side. (PR #1284) the film of a corner on a screen or a catch in front of him. (PR #1319)

## 0.2.1131 (21 Dec, shipped): size the two-high lean against a burner on real charting (PR #1304), send safeties and corners on blitzes as real coordinators do (PR #1311), make high school passes reach real depth (PR #1318)
**TLDR:** 3 changes ship together. Defenses respect a speedy receiver the way real ones do: a little more two-deep help, not a whole new game plan. Defensive coordinators now send safeties and nickel corners on blitzes as often as real NFL staffs, not only linebackers. Plus 1 more below.
- Size the two-high lean against a burner on real charting (PR #1304): Defenses respect a speedy receiver the way real ones do: a little more two-deep help, not a whole new game plan.
- A team with a burner no longer pushes every defense into two deep safeties snap after snap. (PR #1304)
- Your own slow corners draw a small, real-sized lean to two-high, not a big one. (PR #1304)
- Coverage mixes against fast receivers now match real charting. (PR #1304)
- Send safeties and corners on blitzes as real coordinators do (PR #1311): Defensive coordinators now send safeties and nickel corners on blitzes as often as real NFL staffs, not only linebackers.
- Safeties blitz about three times as often as before, at the real NFL rate. (PR #1311)
- Simulated pressures sometimes send a back off the nickel or a safety instead of a linebacker. (PR #1311)
- Linebackers blitz a little less, so the total number of blitzers stays the same. (PR #1311)
- Safeties' and corners' sack and pressure lines look more like real ones. (PR #1311)
- Make high school passes reach real depth (PR #1318): High school quarterbacks now take real shots down the field, and defenders read throws at their own level's speed.
- High school defenders no longer break on the ball like NFL defenders, so passers see the windows that are really there. (PR #1318)
- A deep throw always gets enough on it to reach the receiver. (PR #1318)
- High school passing gains a little more a throw and completes a little less, closer to real varsity games. (PR #1318)
- College and pro passing barely change. (PR #1318)
- Look at: the coverage calls against your fastest receiver in a game's play log. (PR #1304) a strong safety's pressures and sacks over a season. (PR #1311) a high school game's deep shots and its passing line. (PR #1318)

## 0.2.1128 (21 Dec, shipped): fast slow screens: read the people through a small scan table (PR #1317)
**TLDR:** Home, the recruiting desks, the cap board, Find and squad needs open much faster, most of all on Macs with 8 GB of memory.
- These screens no longer read every person in the world to answer one question. (PR #1317)
- The legacy strip, cap board and squad needs read about a tenth of what they did. (PR #1317)
- Home, the recruiting board, the portal desk and Find read about half. (PR #1317)
- Every number on every screen is the same as before. (PR #1317)
- Look at: Home and the recruiting board after a Continue. (PR #1317)

## 0.2.1127 (21 Dec, shipped): give the losing-room lift only to a new coach (PR #1303), count late-arriving freshmen on campus the day they arrive (PR #1309), stop heavy edges losing pressures (PR #1274)
**TLDR:** 3 changes ship together. A room that just lost wants change. A new coach's fire about hating losing lifts it; the coach who went 2-10 gets less patience for the same speech. Seniors from states where school runs late now show up on your Calendar and tryout room on the day they really arrive. Plus 1 more below.
- Give the losing-room lift only to a new coach (PR #1303): A room that just lost wants change. A new coach's fire about hating losing lifts it; the coach who went 2-10 gets less patience for the same speech.
- After a losing season, fire aimed at losing and rivals from a coach new to the room fires up more of it. (PR #1303)
- The head coach who coached that losing season finds his fire wears thin: fewer men are lifted, even the ones who like a hard coach. (PR #1303)
- Other teams' coaches follow the same rule with their own rooms. (PR #1303)
- Count late-arriving freshmen on campus the day they arrive (PR #1309): Seniors from states where school runs late now show up on your Calendar and tryout room on the day they really arrive.
- The "Freshmen arrive" bar runs to your last late arrival. (PR #1309)
- Your open tryout counts signed seniors still in school, so your roster doesn't overfill. (PR #1309)
- A signee's "joins" date uses his own state's last day of school. (PR #1309)
- Stop heavy edges losing pressures (PR #1274): Big, powerful edge rushers now get after the quarterback as often as lighter ones with the same skills, like real heavy edges do.
- A heavier edge no longer loses his bend around the corner just for carrying more weight; bend reads his speed for his size. (PR #1274)
- The race around the edge runs at the rep's pace, so a heavy rusher's speed rush isn't slowed twice. (PR #1274)
- Light speed rushers still win their share of the big seasons. (PR #1274)
- Look at: your first team meeting after a losing season, then the same speech a year on if your own season went badly. (PR #1303) Calendar, Walk-ons, a New York signee's joining line. (PR #1309) your heaviest edge rusher's pressures and sacks over a season. (PR #1274)
- Docs and tooling merged too, no game change: ab_check: size NFL body leans on drafted men at the same slot (PR #1316).

## 0.2.1124 (21 Dec, shipped): ball speed follows Arm Strength on the real throw speed map (PR #1296), program's bar PB2: goodwill, heat and the firing read (PR #1295), offers hold no places in the class, only commitments do (PR #1297), and 6 more
**TLDR:** 9 changes ship together. A quarterback's arm now sets how fast his ball travels the way real radar guns read it, so a big arm stands out more and a young passer's throws hang in the air like a teenager's. Bosses now judge head coaches against what their program expects, and the goodwill you bank in good years buys you time in a bad one. Plus 7 more below.
- Ball speed follows Arm Strength on the real throw speed map (PR #1296): A quarterback's arm now sets how fast his ball travels the way real radar guns read it, so a big arm stands out more and a young passer's throws hang in the air like a teenager's.
- Ball speed follows arm strength on real throw-speed data from high school to the NFL. (PR #1296)
- High school and small college passers throw slower balls, so defenders close more windows on them. (PR #1296)
- A strong arm is worth more than before at every level. (PR #1296)
- NFL passing plays as before. (PR #1296)
- Program's bar PB2: goodwill, heat and the firing read (PR #1295): Bosses now judge head coaches against what their program expects, and the goodwill you bank in good years buys you time in a bad one.
- A season is read against the program's own bar, not just wins and losses. (PR #1295)
- Good seasons build goodwill that pays for a bad year before the heat starts. (PR #1295)
- Titles, a big win over a ranked team and beating your rival make a firing less likely. (PR #1295)
- Coaches in their first two seasons, and coaches who are clearly improving, get real patience. (PR #1295)
- Firings after the season now happen about as often as in real college football. (PR #1295)
- Offers hold no places in the class, only commitments do (PR #1297): Your class's places now fill with commitments, not offers, so a recruit who wants to commit can when your class has room.
- A recruit holding your offer who is ready to say yes commits when your class and his position still have places, however many offers sit above him on your board. (PR #1297)
- "Past the class" shows only when your commitments fill the class. (PR #1297)
- A new "Full at" pill says when the class has room but his position is full in your staff's plan. (PR #1297)
- When two recruits say yes on the same morning for the last place, your board's order still decides. (PR #1297)
- Let passers escape the pocket like real (PR #1294): Quarterbacks now get out of a collapsing pocket like real ones, and bootlegs show up as often as they do on Sundays.
- A passer who feels the rush now looks for a way out as soon as he looks to step up, not after. (PR #1294)
- Once out, he looks to throw first and runs only when the play is dead or the grass is open. (PR #1294)
- Play-action bootlegs are called about a fifth of the time, like real offenses. (PR #1294)
- More balls are thrown away on the run instead of taking a sack. (PR #1294)
- Stop heavier men being drawn quicker and bendier inside a position (PR #1302): Bigger men now move like bigger men: a heavier tackle or defensive tackle runs slower agility drills and bends less than a lighter one at his spot, as at the real combine.
- Heavier linemen and tight ends are a little less agile and less bendy than lighter men at their spot. (PR #1302)
- Their 3-cone and shuttle times slow with weight as much as real prospects' do. (PR #1302)
- A light, quick tackle or a twitchy undersized defensive tackle is a real type you'll find on the board. (PR #1302)
- Family calls that know he's in high school, and answers that settle (PR #1281): Recruits' families now talk like families of a high school kid, and a straight answer settles the question.
- Parents know their son is still in high school and when he'd get to college, and talk about his high school team as his, not yours. (PR #1281)
- Telling them your scheme or that the best player plays is heard as your plan or an honest no-promise, not as a promise of a role. (PR #1281)
- Once you've answered something, they stop asking it again on every line. (PR #1281)
- A call from a single father now says his father called, and the call's first line reads right ("His parents call you"). (PR #1281)
- Season history rows: a Division I redshirt row from 2026 reads Backup (PR #1298): A man's season history no longer calls his Division I years since 2026 "Redshirt" when he was just held off the travel squad.
- Season rows on the player page follow the same no-redshirt rule as the rest of the game. (PR #1298)
- Real sits and old-rule redshirts keep their word. (PR #1298)
- Knowledge follows the playbook, not the program (PR #1313): Players now learn the playbook itself. A new staff's playbook is new to your veterans, and a transfer, at any level, starts again at his new school.
- A new coordinator who brings a new system leaves your veterans knowing only what the two systems share, and they win the rest back over the next seasons. (PR #1313)
- A new coordinator who keeps the system still brings his own calls and words; a coach promoted from your staff keeps them. (PR #1313)
- A high school transfer has to learn his new school's playbook, and a high school's new head coach brings his own. (PR #1313)
- Freshmen no longer pay for a change of playbook: everyone learns the new one from the same start. (PR #1313)
- Academic sits as rare as real: suspension and a second ruling end his time (PR #1282): Players who fail out of class now face what real players do: a suspension or a second year out ends their time at your school.
- A player on academic probation who has another bad spring is suspended by the university. (PR #1282)
- A player ruled out a second time for grades leaves the program. (PR #1282)
- Most who leave go to a junior college near home to rebuild their grades; some quit football. (PR #1282)
- A first-time ruling still means he stays and sits the fall. (PR #1282)
- Look at: a high school quarterback's deep throws next to a college starter's. (PR #1296) the coaching changes after a season, and which coaches survive a bad year. (PR #1295) your recruiting board's offers column and the "A yes waits for a place" letter. (PR #1297)
- Docs and tooling merged too, no game change: Trace the catch's read of a linebacker's change of direction (PR #1314).

## 0.2.1115 (21 Dec, shipped): only a family tied to the coach who left calls about it (PR #1277), keep a family's call on what it's about (PR #1280), move high school grades up at each state's school year's end (PR #1283), and 12 more
**TLDR:** 15 changes ship together. When a coach leaves, only the families whose boy was tied to him call you now, so a new job's first morning isn't a wall of calls. When a family calls about a change at your school, they now stay on what it means for their son and don't jump to money. Plus 13 more below.
- Only a family tied to the coach who left calls about it (PR #1277): When a coach leaves, only the families whose boy was tied to him call you now, so a new job's first morning isn't a wall of calls.
- A family calls about a departed coach only if he coached their son's room, the boy committed to the old staff, or the old head coach hosted his visit or came to their home. (PR #1277)
- Families of kids your new staff recruited no longer call about a man they never knew. (PR #1277)
- Families who trusted the man who left still call. (PR #1277)
- Keep a family's call on what it's about (PR #1280): When a family calls about a change at your school, they now stay on what it means for their son and don't jump to money.
- A call about a coach leaving is about who coaches him now, whether his offer and his place still stand, and the people around him. (PR #1280)
- Money comes up only when your offer includes NIL money or the call is about another school's offer. (PR #1280)
- Anything else waits until you bring it up or ask what else is on their mind. (PR #1280)
- Move high school grades up at each state's school year's end (PR #1283): High school grades now move up when school lets out for the summer, so a summer career sees next year's seniors as seniors from its first day.
- Every screen and conversation agrees on a high schooler's grade. (PR #1283)
- Grades move up the day after each state's last day of school, from late May in the South to late June in New York. (PR #1283)
- The Calendar shows your state's last day of school. (PR #1283)
- Incoming freshmen no longer show up as a far-off class. (PR #1283)
- Keep the recruiting board's move arrows in view (PR #1289): You can now reorder your recruiting board with any mouse: drag a recruit to his new place or type a rank, and the move arrows sit beside his number.
- Drag a recruit by the grip beside his number to any place on the Full board, or type the rank you want (PR #1289)
- Up and down arrows next to each recruit's place on the Full board (PR #1289)
- Right-click a recruit's row to move him to the top, bottom or one place (PR #1289)
- Up and down arrow keys move the recruit you have focused (PR #1289)
- Wide tables show left and right scroll arrows and a scrollbar you can always see (PR #1289)
- The travelling corner lines up on the man he takes (PR #1265): When a coordinator sends his best corner to shadow a speedster, that corner now lines up across from him before the snap instead of sprinting over from the other side.
- Shadowing a fast receiver in man coverage now helps the defense, as it should, instead of leaving receivers open on short throws. (PR #1265)
- Fast corners are no longer overvalued for that reason. (PR #1265)
- Man coverage gives up a little less across the league. (PR #1265)
- Redshirt labels: no Division I redshirt from 2026, 2020 flag, arrivals (PR #1275): Players who don't play at Division I are no longer called redshirts from 2026, and arrivals who transferred are no longer called freshmen.
- A Division I backup who is off the travel squad reads "Backup", not "Redshirt", from 2026. (PR #1275)
- Real sits (grades, transfer year) still read as sits. (PR #1275)
- A 2020 redshirt can still take his redshirt year. (PR #1275)
- New arrivals list transfers as "Transfer". (PR #1275)
- Let an AI coach's fire lift a losing room, as yours does (PR #1286): Other coaches' fire now works on a losing team the way yours does: a fiery coach taking over a bad team lifts his players more.
- After a losing season, an AI head coach whose fire is aimed at losing and rivals lands better with his players over the year. (PR #1286)
- His players' trust in him and their bond with him grow a little faster than after a winning season. (PR #1286)
- The same rule your own team meeting lines use. (PR #1286)
- Name the man and his subject on a meeting set for a later day (PR #1266): A meeting set for a later day now shows who it's with and what it's about, so you can prepare or hand it off before the day.
- A player's "wants a word" shows the player, his mood and your staff's read on him. (PR #1266)
- A one-on-one says what he wants to talk about, as your staff hears it. (PR #1266)
- Any meeting about one player or coach names him before it opens. (PR #1266)
- Rank the rising class when the country lets out (PR #1291): The recruiting services now rank the rising class in early summer, when real services do, so rising juniors show their full list by July and the youngest class gets a first look sooner.
- The services' classes move up when school lets out, not on 1 August (PR #1291)
- July's update ranks rising juniors on the full list (PR #1291)
- Rising sophomores get a first short list in July (PR #1291)
- Sacks through a block: a man still on his block reaches only as far as he has won the rep (PR #1276): Pass rushers' sack totals now look like real seasons: the league's best rushers have big years without running away with 30 or more sacks.
- A rusher still fighting his blocker can only drag the quarterback down once he has truly beaten him. (PR #1276)
- Elite edges still lead the league, but 20-sack seasons are rare again. (PR #1276)
- A team's sacks spread across its rushers more like real defenses. (PR #1276)
- Keep seniors on high school rosters until their school year ends (PR #1292): Seniors in states whose school year ends late stay on their high school's roster until their last day of school.
- A signed senior now joins his college the day after his state's last day of school (PR #1292)
- New York's seniors no longer vanish from their high school team in early June (PR #1292)
- A meeting he asked for opens as his (PR #1290): When a player asks you for a word, the talk now opens as his: he thanks you for the time and tells you what he came about.
- A player who asked to see you no longer says you called him in. (PR #1290)
- He opens with his own ask, in his own words, and leads the talk. (PR #1290)
- The same holds for a man who held back at a team meeting, one who wants to talk about your promise and one thinking about the portal. (PR #1290)
- Read years in school and years on the team, not seasons played (PR #1288): Players who sat a year are read as the upperclassmen they are: they expect real roles, meet the right grades line, know your playbook, and sit with the veterans in team meetings.
- A redshirt or a transfer who sat no longer settles for a freshman's role, so a man buried behind the chart feels it. (PR #1288)
- Study hall flags men by their year in school, and only true first-semester students as first semester. (PR #1288)
- A redshirt learns your playbook while he sits; a transfer has to learn it fresh. (PR #1288)
- In team meetings, the seniors and the newcomers are the men the roster says they are. (PR #1288)
- Drop the heavy linebacker's extra hip delay in coverage (PR #1268): Heavier linebackers now cover like their bodies say, so a big thumper in the middle no longer gets torched just for his weight.
- A linebacker's weight slows his turn and run in coverage through his body only, like every other defender. (PR #1268)
- Heavier middle linebackers give up about as many extra yards in coverage as real ones do. (PR #1268)
- Big linebackers keep their edge against the run. (PR #1268)
- Give a new head coach build years in the boss's wins goal (PR #1305): Your boss now gives a new head coach time to build. Take over a losing team and his first-year win goal fits the team you inherited, not the program's better years before it.
- A new coach's win goal follows how real teams climb back from a bad year, over three seasons. (PR #1305)
- After those three seasons, or when you take over a team at its usual level, his usual goals return. (PR #1305)
- His reason for the goal names the team you took over. (PR #1305)
- Look at: your first morning in a new college job. (PR #1277) the family calls on your first days in a new job. (PR #1280) your Squad's year column in July. (PR #1283)
- Docs and tooling merged too, no game change: Research: real throw speed by age and level (PR #1285); Heavy linebackers in coverage: traced to the measuring lens, no fix owed (PR #1293); Heavy men's speed gap: traced to talent setting pounds (note) (PR #1300); Trace the long loading screens on the 8 GB Mac (PR #1308).

## 0.2.1100 (21 Dec, shipped): the depth chart reads a sat year as a year in school (PR #1279)
**TLDR:** Players who sat out years are no longer held back on the depth chart like true freshmen.
- A player who redshirted, sat as a transfer or sat for grades is ranked by his real year in school. (PR #1279)
- True freshmen and redshirt freshmen are still eased in as before. (PR #1279)
- Players whose 2020 freshman season didn't count are treated as sophomores the next year. (PR #1279)
- Look at: an older player with a redshirt and a sit year on your depth chart before fall camp. (PR #1279)
- Docs and tooling merged too, no game change: ab_check: set heights, arms and drills read at each level's own men (PR #1278).

## 0.2.1099 (21 Dec, shipped): charge a throw to the man responsible in the coverage (heavy Mike lane) (PR #1254), show a player's lowest worths and your hand edits at the top of his page (PR #1253), give in-season interims their own keep chance (PR #1260), and 12 more
**TLDR:** 15 changes ship together. Coverage stats now charge the defender who was responsible, so a beaten linebacker or corner shows up in his own numbers. Every player page now shows his weakest skills at his job at a glance, and tells you when you've changed him in the editor. Plus 13 more below.
- Charge a throw to the man responsible in the coverage (heavy Mike lane) (PR #1254): Coverage stats now charge the defender who was responsible, so a beaten linebacker or corner shows up in his own numbers.
- A throw goes to the man covering that receiver, even when he trails far behind. (PR #1254)
- In zone, the throw goes to the defender whose area it landed in. (PR #1254)
- Heavier linebackers no longer look like they're avoided in coverage. (PR #1254)
- Linebackers' targets now match real NFL rates. (PR #1254)
- Show a player's lowest worths and your hand edits at the top of his page (PR #1253): Every player page now shows his weakest skills at his job at a glance, and tells you when you've changed him in the editor.
- A small card at the top of the player page lists the three skills worth least at his job, in points a game against a typical starter. (PR #1253)
- Worths below zero show in red. (PR #1253)
- With the truth switch on, it lists his true weakest skills. (PR #1253)
- A gold note appears when you've edited his development by hand, with the latest changes and a link to the Editor tab. (PR #1253)
- Give in-season interims their own keep chance (PR #1260): An interim coach who takes over after a firing during the season can now earn the job with a strong finish, just like real schools do now and then.
- After a firing during the season, the athletic director weighs the interim's own games before the search goes outside. (PR #1260)
- A run well past what the team was doing can win him the job. Most interims are still passed over, as in real football. (PR #1260)
- When a school passes on its interim, the news gives his record in his own games. (PR #1260)
- Add Change NIL to the player page's More menu (PR #1247): You can change a player's NIL deal right from his page, without going to the NIL desk and finding him.
- Change NIL is in the More menu on a player's page, and on the right-click menu and the ⋯ at the end of his row. (PR #1247)
- It shows his market price, the roster split, what he was paid last year and how much money you have left. (PR #1247)
- It works the same as the NIL desk: same checks, same confirm, and he answers the same way. (PR #1247)
- Ear purpose EP1: the ear hears what a line is for (PR #1262): Your players now hear what you mean, not only what you say. A fired-up speech about last season fires the room up, and honest words, dares and banter each land their own way.
- A rally about a bad season lifts the room instead of stinging it, and a rhetorical "do you want to feel that again?" gets a loud "No sir!". (PR #1262)
- Dares, the bar you set, honest gloom, owning the blame, comfort and teasing each land their own way, man by man. (PR #1262)
- Praise in players' slang counts as real praise, and "keep this up and you'll start" is encouragement, not a promise, unless you give your word. (PR #1262)
- Players know how you talk, first by reputation and then from what they've seen. (PR #1262)
- Heard as, the badges, body language and the room's sounds show each kind of line. (PR #1262)
- Stop play action getting the passer sacked (PR #1256): Play action now works like it does on Sundays. The line shows the run and picks up the ends who bite on the fake, so your quarterback gets time to hit the shot behind it.
- Passers are sacked far less often on play action, close to real football. (PR #1256)
- Linemen meet a defender who bites on the run fake at the line instead of drifting back away from him. (PR #1256)
- The slide protection behind a fake now gives every lineman the right man. (PR #1256)
- Play action is once again one of the best plays you can call. (PR #1256)
- Make drafted academy graduates serve before they play, by each era's rule (PR #1258): Army, Navy and Air Force stars now follow the real service rules of their era on the way to the NFL. Draft one and you may hold his rights for two years while he serves.
- In most years an academy graduate serves two years of active duty before he can play, and clubs draft him later for it. (PR #1258)
- From 2025 a few graduates an academy each year can go straight to the reserve and play at once. (PR #1258)
- The club that drafted him holds his rights and signs him when his service is done. (PR #1258)
- Academy players never leave school early for the draft. (PR #1258)
- Program's bar PB1: the bar store and the ladder by level and season (PR #1261): no summary in the PR
- Class years from his year in school; a prep year off the clock (PR #1250): A player's class now matches how long he has been on campus, so a fifth-year man who sat a couple of seasons reads as a redshirt senior, not a redshirt freshman.
- Class labels count years in school, with RS once a season didn't count. (PR #1250)
- Talks and scouting files use the same class. (PR #1250)
- A prep school year no longer costs a player a year of his eligibility clock. (PR #1250)
- A high schooler's transfer year sat out says so on his career rows. (PR #1250)
- Give high school in-season interims the principal's keep call (PR #1267): A high school coach who takes over after a fall firing now has to earn the job: after the season the school decides on him from the games he coached.
- An interim who wins past what the team should have won is often kept; one who loses out is usually let go and the job opens. (PR #1267)
- Small schools keep their interim more often; powerhouses look outside more. (PR #1267)
- A fired coach's record now keeps his own games, and the interim's shows only his. (PR #1267)
- Make passers throw the ball away when the sack is coming (PR #1271): Quarterbacks now see the sack coming and throw the ball away, so a smart passer under pressure saves a down instead of losing yards.
- A passer who feels the rush closing in, with nobody open, gets rid of the ball before he goes down. (PR #1271)
- Pocket Presence decides how early he sees it coming. (PR #1271)
- Decisions still decides whether he throws it away or hangs on too long. (PR #1271)
- Fewer drive-killing sacks, a few more incompletions, and grounding called a little more often. (PR #1271)
- Stop postseason bans emptying the college postseason (PR #1269): College football's postseason is back: bowls, conference title games and the playoff no longer empty out from 2023.
- NCAA postseason bans are now kept for the worst cases, as in real life. (PR #1269)
- NIL deals in 2021-24 bring a case only when a coach set the deal up, and those cases are Level II. (PR #1269)
- Conference title games and playoff fields fill with the teams that earned them again. (PR #1269)
- Let recruits read the academy draft rule at its source (PR #1270): no summary in the PR
- Stop heavier men being drawn too strong inside a position (PR #1263): Bigger players are no longer automatically much stronger. Strength for size now follows what real players show at the combine.
- A heavier edge, tackle or tight end is about as strong for his size as real ones: his extra weight helps, but it doesn't also bring a stronger man. (PR #1263)
- Heavier receivers, corners and safeties still come out a little stronger, as real ones do. (PR #1263)
- Bench press numbers by weight at each position now match the real combine. (PR #1263)
- Ear purpose EP2: delivery, the room's true point, game day by purpose (PR #1272): Your locker room speeches now land the way you mean them. A fired-up rally after a bad season fires the room up, harsh words about effort aren't taken as abuse, and pregame and halftime talks read what you were going for.
- Being hard on effort or cursing about the work no longer hurts players the way going at them personally does. (PR #1272)
- After a losing season, more of the room wants a coach who brings the fire. (PR #1272)
- Players know your reputation from the first meeting, so a known firebrand's heat is expected and a calm coach's outburst hits harder. (PR #1272)
- The player who answers you in a meeting now talks the way his reaction shows, and a true point still counts even when the line stung. (PR #1272)
- Typed pregame and halftime speeches read a rally or a dare as a challenge, not as criticism. (PR #1272)
- Look at: a linebacker's targets and completions allowed on his season page. (PR #1254) any of your starters' pages. (PR #1253) the news after a firing during the season, and who gets the head job in December. (PR #1260)
- Docs and tooling merged too, no game change: ab_check: as-recruited groups read the level's own men (PR #1259); Read A/B test weights at each level's own men (PR #1264).

## 0.2.1084 (21 Dec, shipped): let family and recruit asks be answered from Asking for you (PR #1245), make editor changes reach the game at once (PR #1252), one number helper for the game's own text (PR #1244)
**TLDR:** 3 changes ship together. Families and recruits who ask for you can now be answered right from Asking for you, and they notice if you leave them hanging. Edits in the player editor now show everywhere the moment you save them. Plus 1 more below.
- Let family and recruit asks be answered from Asking for you (PR #1245): Families and recruits who ask for you can now be answered right from Asking for you, and they notice if you leave them hanging.
- A family asking about their son's playing time gets a "Call his family back" button. (PR #1245)
- A recruit who calls about a rival's offer gets "Call him back" or "Write to him". (PR #1245)
- If you let either wait a week without a call, their trust in you drops a little, just like your own players. (PR #1245)
- A call that already rang can be taken straight from the card. (PR #1245)
- Make editor changes reach the game at once (PR #1252): Edits in the player editor now show everywhere the moment you save them.
- His overall and every skill read move as soon as you save an edit, a padlock or an Undo. (PR #1252)
- The Worth tab, the squad boards and the five-season forecast read the edited player straight away. (PR #1252)
- No need to play a day for the game to notice. (PR #1252)
- One number helper for the game's own text (PR #1244): Money and counts read the same everywhere: a contract in your mail now looks exactly like it does on the cap sheet.
- Mail, news and notes write money the way the screens do: "$8,500", "$450K", "$12.5M". (PR #1244)
- No more "$1.25M" next to "$1.3M" for the same deal, and no more "$5K" where the screens show "$5,000". (PR #1244)
- People in talks still say money in words, at the same sizes: "$450,000", "$12.5 million". (PR #1244)
- Offers and fines in a talk are said to the dollar. (PR #1244)
- Look at: Inbox, Asking for you. (PR #1245) edit a player's skills, then open his Overview and Worth tabs. (PR #1252) a free-agent signing in your news and the same player's cap row. (PR #1244)
- Docs and tooling merged too, no game change: Ear purpose spec: the ear hears what a line is for (PR #1255); Research: what PFF data could do for AFM, and what its terms allow (PR #1257); Program's bar PB0: the bar_check measure (PR #1248).

## 0.2.1081 (21 Dec, shipped): give AI summer interims the athletic director's keep call (PR #1237), stop weight punishing the pass rush (PR #1238), urgent asks stop Continue, and leaving someone waiting costs his trust (PR #1240), and 6 more
**TLDR:** 9 changes ship together. Other schools' interim head coaches now get a real shot at the job, just like yours: the athletic director weighs their season before looking outside. Big, strong pass rushers now get home like real ones do. A heavy bull-rushing end walks the tackle back into the quarterback instead of stalling outside. Plus 7 more below.
- Give AI summer interims the athletic director's keep call (PR #1237): Other schools' interim head coaches now get a real shot at the job, just like yours: the athletic director weighs their season before looking outside.
- When a coach leaves a school over the summer, the interim who coaches that season can now win the job on his results. (PR #1237)
- A season well past what the roster should have won makes keeping him likely. A big program still reaches for a bigger name. (PR #1237)
- The news says when a school removes the interim tag, and when it passes on its interim. (PR #1237)
- Stop weight punishing the pass rush (PR #1238): Big, strong pass rushers now get home like real ones do. A heavy bull-rushing end walks the tackle back into the quarterback instead of stalling outside.
- Heavier defensive ends no longer lose most of their sacks just for their weight. (PR #1238)
- A won bull rush off the edge now drives the tackle into the pocket. (PR #1238)
- Heavier defensive tackles lose pressures at about the real rate, not twice it. (PR #1238)
- Urgent asks stop Continue, and leaving someone waiting costs his trust (PR #1240): When someone needs you now, the game stops and waits for you. Leave a player who asked for you to your staff and he notices.
- A player who wants a trade, asks about his future or has trouble at home now stops Continue with a meeting in your office. (PR #1240)
- A recruit close to deciding with a rival pushing hard calls you, and an agent with another club's offer on the clock calls too. (PR #1240)
- Sending someone else, or letting the day end, costs a little of his trust, and his row says so before you choose. (PR #1240)
- A player who wants to talk about his snaps or his contract notices if a week goes by with no talk. (PR #1240)
- Teams go by their real letters on every screen (PR #1242): Teams now wear their real letters everywhere, so Ohio State, Oklahoma State and Oregon State no longer all read "OSU".
- Every college in the four NCAA divisions shows the letters ESPN uses, and no two share them. (PR #1242)
- NFL clubs show the league's own letters, old homes too, like St. Louis and Oakland. (PR #1242)
- CFL and UFL clubs show their real letters, like Winnipeg and Birmingham. (PR #1242)
- One number helper for the screens (PR #1241): Numbers and money now read the same on every screen, whatever your Mac's number format.
- Counts always read "1,250", never "1.250" on one screen and "1,250" on the next. (PR #1241)
- Money has one short form everywhere: "$8,500", "$450K", "$12.5M", "$1.25B". (PR #1241)
- Budgets and accounts to the dollar read "$1,250,000". (PR #1241)
- Followers read "45K" and "1.2M" on every page. (PR #1241)
- Compare heavy corners with real like for like (PR #1243): no summary in the PR
- Free a last-season senior's NIL room from July 1 (PR #1246): From July 1, a player going into his last college season no longer ties up next year's NIL money, so it's free for recruits and transfers right away.
- A senior in his final season shows "Off the payroll" from July 2, not from fall camp. (PR #1246)
- His deal no longer counts against next year's budget in those summer weeks. (PR #1246)
- You can't promise next year's school pay to a man who won't be there for it. (PR #1246)
- Make recruits weigh the service years after an academy (PR #1230): Recruits now weigh the five years of service that Army, Navy and Air Force ask after graduation, so the academies land the boys who want that life, not the blue chips with NFL dreams.
- A kid who is drawn to serve leans toward the academies; most kids see the service as a cost. (PR #1230)
- The better a recruit's pro chances, the more the service years weigh on him, and less in years when the rules let academy graduates go pro right away. (PR #1230)
- The service years show up in a recruit's reasons under coaching and development. (PR #1230)
- Cut a player's NIL quietly, told when the season is over (PR #1249): You can now cut a player's NIL deal quietly: the money is yours to spend on recruits today, and he hears about it when your season is over, before the portal opens.
- A new "Cut quietly" button on the NIL desk sets his deal for next July, $0 unless you type a number. (PR #1249)
- His position coach tells him the day after your last game, never later than a week before the winter window, or you can tell him yourself in a meeting. (PR #1249)
- Until then he still thinks he makes his old deal, so his mood and his portal thinking don't move early. (PR #1249)
- Your staff who know might let it slip. If they do, he hears early and trusts you a little less. (PR #1249)
- You can take the plan off until he's told, as long as the money is still on the books. (PR #1249)
- Move the QB arm strength study to Codex Researches/QB/Armstrength.md
- Look at: the coaching news in late November and early December. (PR #1237) your heaviest defensive end's pressures and sacks over a few games. (PR #1238) the Inbox's Asking for you, then press Continue with an urgent one waiting. (PR #1240)
- Docs and tooling merged too, no game change: Agreed list: Go to chips follow your seat built (PR #1239); Research QB arm strength, medium accuracy and raw prospects in AFM; Check heavier college edges' sack finish (PR #1251).

## 0.2.1072 (20 Dec, shipped): go to chips follow your seat (PR #1234)
**TLDR:** The "Go to" links under each screen's title now only offer screens your job actually has.
- An NFL club, a college, a high school and a club in another league each see only their own screens in the Go to line. (PR #1234)
- An assistant no longer gets links to the head coach's desks. (PR #1234)
- At a club in another league, Standings opens your league's table instead of an empty page. (PR #1234)
- Out of work, the links skip team screens you don't have, and Job market opens your Home. (PR #1234)
- Look at: the Go to line on Schedule or Game pages at a club in another league. (PR #1234)

## 0.2.1071 (20 Dec, shipped): park the Depth Chart Rive scene so coming back is instant (PR #1232), show Ground's sidebar counts on time (PR #1235)
**TLDR:** 2 changes ship together. Coming back to the Depth Chart from another screen now shows the animated field at once instead of after a few seconds. Ground's sidebar now shows how many leads you have and which of your coaches are being courted from the moment they change, without opening those pages first.
- Park the Depth Chart Rive scene so coming back is instant (PR #1232): Coming back to the Depth Chart from another screen now shows the animated field at once instead of after a few seconds.
- The animated Depth Chart stays ready for ten minutes after you leave it. (PR #1232)
- Switching between Depth Chart and other screens no longer shows the plain stadium first. (PR #1232)
- Show Ground's sidebar counts on time (PR #1235): Ground's sidebar now shows how many leads you have and which of your coaches are being courted from the moment they change, without opening those pages first.
- The Leads count in the sidebar is right every day. (PR #1235)
- The Your men count shows as soon as another school goes after one of your coaches. (PR #1235)
- Both counts update straight away when you drop a lead, make an offer or counter for a coach. (PR #1235)
- Look at: open the Depth Chart, go to another screen and come back. (PR #1232) the Ground section of the sidebar after a few days of Continue. (PR #1235)
- Docs and tooling merged too, no game change: Let the Build a world finish job pause and hand off (PR #1231); Program's bar: record Cain's yes to the four questions (PR #1236).

## 0.2.1068 (20 Dec, shipped): show every row past the 400 cap (PR #1227), show who is asking for you in the Inbox (PR #1228), summer start SS2, part 2: your interim job, the AD's call, the summer welcome, the setup line (PR #1229)
**TLDR:** 3 changes ship together. The transfer portal now lists every entrant, and a search finds anyone, not just the first 400. The Inbox now shows who is waiting on you: a buried player, a trade ask, a family crisis, an agent's deadline, a recruit with a rival's offer. Plus 1 more below.
- Show every row past the 400 cap (PR #1227): The transfer portal now lists every entrant, and a search finds anyone, not just the first 400.
- Every portal entrant is on the list, however many there are. (PR #1227)
- Search checks the whole list and the count shows how many matched. (PR #1227)
- The list loads more rows as you scroll, so it stays light on your Mac. (PR #1227)
- The job market's open jobs have a Show more button. (PR #1227)
- Show who is asking for you in the Inbox (PR #1228): The Inbox now shows who is waiting on you: a buried player, a trade ask, a family crisis, an agent's deadline, a recruit with a rival's offer.
- A new "Asking for you" button appears in the Inbox when someone wants a word. (PR #1228)
- Each person shows why, with urgent ones marked Now. (PR #1228)
- Open the card to start the talk or jump to his page. (PR #1228)
- Summer start SS2, part 2: your interim job, the AD's call, the summer welcome, the setup line (PR #1229): A summer start now makes you the interim head coach, coaching for the job. Win over the room, the donors and your athletic director, and after the regular season he decides whether the job is yours.
- Taking a college job in the summer makes you the interim head coach for the season, and the job's file says why the old coach left. (PR #1229)
- Recruits and players know you're the interim and ask whether you'll be there next year. (PR #1229)
- After the regular season the athletic director decides from your season, the room and the donors: keep you on a full contract, or move on. (PR #1229)
- The summer welcome meetings are spread out, and your first team meeting is on report day as the players arrive for fall camp. (PR #1229)
- Look at: Front office, the portal, Entrants; type a name in the search. (PR #1227) the Inbox's top bar once a player's mood drops or an agent has a deadline. (PR #1228) the job file on the setup page in a summer 2025 world, then your first day's note. (PR #1229)
- Docs and tooling merged too, no game change: Weight lane traced: the run side pays weight at real, the cost is the pass rush (PR #1233).

## 0.2.1065 (20 Dec, shipped): sort any table by a click on a column's name (PR #1226)
**TLDR:** Click any column's name in a table to sort by it, and click again to turn it round.
- Numbers sort high to low first and names A to Z. (PR #1226)
- A third click puts the rows back in the order they came in. (PR #1226)
- Empty cells stay at the bottom, and groups sort inside themselves. (PR #1226)
- The sort stays while you move around and the table redraws. (PR #1226)
- Look at: your roster, a depth list or a schedule, and click a column's name. (PR #1226)

## 0.2.1064 (20 Dec, shipped): recruit negotiation gaps: a lone transfer reads your money, his brother's offer, your budget (PR #1224), stop transfers into the service academies (PR #1225)
**TLDR:** 2 changes ship together. Recruiting talks are more honest about what it takes. A transfer with no other offers now cares about your money, a kid can ask for his brother's offer, and nobody asks for money you don't have. Army, Navy and Air Force now work like the real academies: they take no transfers, so their rosters come from high school and the prep school.
- Recruit negotiation gaps: a lone transfer reads your money, his brother's offer, your budget (PR #1224): Recruiting talks are more honest about what it takes. A transfer with no other offers now cares about your money, a kid can ask for his brother's offer, and nobody asks for money you don't have.
- A transfer nobody else wants weighs your money against waiting for another offer, so a strong offer can get him to commit on the spot. (PR #1224)
- A recruit can name an offer for his brother as part of what would get him to commit, and saying yes offers his brother. (PR #1224)
- When his number is more than what's left in your NIL budget, he still says it, your staff tells you it's past your budget, and it doesn't go on the table. (PR #1224)
- Once your offer gets him to commit, he no longer talks as if he's waiting for a visit. (PR #1224)
- Stop transfers into the service academies (PR #1225): Army, Navy and Air Force now work like the real academies: they take no transfers, so their rosters come from high school and the prep school.
- No transfer or junior college player lands at a service academy. (PR #1225)
- Coaching an academy, the transfer portal says why it has nobody for you, and your staff won't tell you to bring in a man over a player. (PR #1225)
- Players still transfer out of the academies, as they really do. (PR #1225)
- Look at: a transfer in the portal with no other suitors, and ask him what it would take. (PR #1224) the Transfer portal desk at Navy. (PR #1225)

## 0.2.1062 (20 Dec, shipped): stop treating the service academies as scholarship schools (PR #1221)
**TLDR:** Army, Navy and Air Force now work like the real academies: the academy pays every cadet's way, so there are no football scholarships, no NIL deals and no revenue sharing there.
- At a service academy you can't put a walk-on on scholarship: every player's way is already paid. (PR #1221)
- Academy players take no NIL money, and the academies share no revenue, as service members can't be paid. Talks there never put NIL money on the table. (PR #1221)
- The academies keep the old roster rules, outside the 105-man limit. (PR #1221)
- The scholarship screens give your school's real reason when it gives no athletic aid. (PR #1221)
- Look at: take a job at Navy and open the Walk-ons and NIL screens. (PR #1221)

## 0.2.1061 (20 Dec, shipped): player talks on the mind: he knows his season and your record, so he weighs what you argue (PR #1223)
**TLDR:** Your players now know their own numbers and your record when you talk to them, so a true argument lands and a padded one gets called out.
- Tell a player what he did this season and he knows whether you're right. (PR #1223)
- Inflate his numbers and he'll correct you, and trust you a little less. (PR #1223)
- He knows your team's record, its titles and its draft picks, and how young players have been used at his spot. (PR #1223)
- He can now quote his own stats back to you. (PR #1223)
- Look at: a one-on-one with one of your players, citing his season. (PR #1223)
- Docs and tooling merged too, no game change: Talk arguments spec: only WA5 is left (PR #1222).

## 0.2.1060 (20 Dec, shipped): player talks on the mind: what you say you're doing about him runs after one confirm (PR #1219)
**TLDR:** Tell a player in a one-on-one that you're putting him on scholarship, or starting him on a project, and the game now offers to do it right there.
- Saying you're doing something for a player (a scholarship for a walk-on, a project, a focus, a position move, a redshirt) brings one confirm card in the talk. (PR #1219)
- Confirm it and it's done, and he hears that you followed through. (PR #1219)
- Turn it down and your word to him still stands. (PR #1219)
- If it can't be done today, you're told why, and so is he. (PR #1219)
- Look at: a one-on-one with a walk-on. Tell him he's earned a scholarship. (PR #1219)

## 0.2.1059 (20 Dec, shipped): player talks: no negotiation brief when nothing is on the line (PR #1217), walk-ons know they're walk-ons in every talk (PR #1216), let recruits negotiate a commit live (PR #1218), and 1 more
**TLDR:** 4 changes ship together. Your players talk to you like people in an ordinary one-on-one: a hello gets a hello, not a question about where they stand. Your walk-ons know they pay their own way, so putting one on scholarship lands the way it should. Plus 2 more below.
- Player talks: no negotiation brief when nothing is on the line (PR #1217): Your players talk to you like people in an ordinary one-on-one: a hello gets a hello, not a question about where they stand.
- Small talk stays small talk until you bring up football. (PR #1217)
- A player only presses about his role when it is really in play, like a transfer window or being told he's out of the plans. (PR #1217)
- Ask about his life and he tells you about it. (PR #1217)
- Walk-ons know they're walk-ons in every talk (PR #1216): Your walk-ons know they pay their own way, so putting one on scholarship lands the way it should.
- A walk-on talks like a walk-on: he knows he has no scholarship, and an offer of one means something to him. (PR #1216)
- Players on scholarship, service academy cadets and players at schools without athletic aid each know their own situation. (PR #1216)
- Parents know it too when they talk about their son. (PR #1216)
- Let recruits negotiate a commit live (PR #1218): Recruits now tell you where your offer stands and what it would take to get their commitment, and a strong enough offer gets a yes the same day.
- Beside every offer in a talk, and on the confirm card, your staff reads where it stands: well short, in the mix, close, clearly ahead, or there. (PR #1218)
- Offer enough and he commits the day you confirm it, even if his family has the final say. (PR #1218)
- Short of that, he tells you honestly he wasn't planning to commit yet and what would get him there, like an official visit, a real role or a bit more money. (PR #1218)
- Raising your offer while his family thinks it over replaces your first one, and they call you if another school comes back stronger. (PR #1218)
- Stopping short costs you nothing: you keep the credit for being ahead, and a lone offer is never an insult. (PR #1218)
- Walk-ons want a scholarship and rarely ask for one (PR #1220): Walk-ons now want a scholarship, and act like real walk-ons about it: most keep it to themselves and wait to be told.
- A walk-on paying his own way lists a scholarship among what he's after, more so when money is tight at home. (PR #1220)
- He rarely asks for one himself; a bold one, or one who has played his way into the two-deep, asks more often, never every talk. (PR #1220)
- Promising him a scholarship lands on what he really wants. (PR #1220)
- Look at: a first one-on-one with one of your players in the offseason. (PR #1217) a one-on-one with one of your walk-ons where you bring up a scholarship. (PR #1216) offer a recruit money in a talk, then ask him what it would take to commit. (PR #1218)

## 0.2.1055 (20 Dec, shipped): open Ground on 16 January for July college head coaches with an animated staff map (PR #1213), add the animated Depth Chart to AFM’s squad boards and private plans (PR #1212), summer start SS2, first part: the staff you inherit, the window by the rule of its day, AI summer exits (PR #1208)
**TLDR:** 3 changes ship together. College head coaches starting in July can follow their staff's school visits through the fall and take over The Ground on 16 January. See your starting lineup on the field and compare all three strings at a glance. Turn on Animated scenes under Settings → Look to try it. Plus 1 more below.
- Open Ground on 16 January for July college head coaches with an animated staff map (PR #1213): College head coaches starting in July can follow their staff's school visits through the fall and take over The Ground on 16 January.
- See which coaches your staff have met and the areas they have covered. (PR #1213)
- Explore the map and replay contacts in order. (PR #1213)
- Turn on Animated scenes in Settings under Look to see the stadium open on your first visit from 16 January. (PR #1213)
- Skip the opening or use reduced motion to go straight to your requested page. (PR #1213)
- Add the animated Depth Chart to AFM’s squad boards and private plans (PR #1212): See your starting lineup on the field and compare all three strings at a glance. Turn on Animated scenes under Settings → Look to try it.
- Switch between Broadcast and Overhead while keeping the same lineup in view. (PR #1212)
- Select a position to see your staff’s assessment, the competition and who’s available. (PR #1212)
- Follow players as they move between formations, or highlight a class to see where you’re young. (PR #1212)
- Look ahead to see returning starters, promotions, recruits and openings in your private plan. (PR #1212)
- Summer start SS2, first part: the staff you inherit, the window by the rule of its day, AI summer exits (PR #1208): Coaching changes now follow the real rules of their day. Some head coaches leave in the summer, and their players and staffs react the way real ones do.
- Taking over after spring ball keeps the whole staff the old coach hired, ready for your keep-or-let-go meetings. (PR #1208)
- From 2026, a new head coach's hire opens his players' transfer window only if he's hired between 2 January and 30 June. Other changes wait for the January window. (PR #1208)
- A few head coaches leave every summer, mostly after a scandal. A coordinator coaches the season as interim, and the school hires after the regular season. (PR #1208)
- Look at: Open The Ground during the fall, then return on 16 January. (PR #1213) Open Squad → Depth Chart, select a starter, then switch to next fall to see who could fill that spot. (PR #1212) the college news between April and August, and your players' transfer windows after a coaching change. (PR #1208)
- Docs and tooling merged too, no game change: Docs: the planned NIL cut joins lane SS4 (PR #1214); Design: the room at his spot, read against him (RR1-RR4) (PR #1215).

## 0.2.1052 (19 Dec, shipped): rive scenes: runtime, slot and call-back bridge, Home test scene behind a Settings switch (PR #1199)
**TLDR:** There is a new switch in Settings for animated scenes. Turn it on and Home shows a small test scene that follows your date, the hour and the weather over your town.
- Settings, Look, has an "Animated scenes" switch, off by default. (PR #1199)
- The test scene on Home shows a Jeep that runs its wipers when it is raining where you coach. (PR #1199)
- The sky behind it changes with the hour of your day. (PR #1199)
- A scene only draws while you can see it, so it costs nothing when you scroll away or switch windows. (PR #1199)
- Look at: turn on Animated scenes in Settings, then open Home. (PR #1199)

## 0.2.1051 (19 Dec, shipped): player talks on the mind: the least guidance that keeps them alive (PR #1211)
**TLDR:** Player talks on the mind: the least guidance that keeps them alive

## 0.2.1050 (19 Dec, shipped): bring player talks on the mind back to life (PR #1210)
**TLDR:** Your players talk like people again in one-on-ones: they answer what you say, react to praise and news, and ask you things back.
- A greeting gets a greeting, not a question about his role. (PR #1210)
- Praise for his family, news about starting or a hard word now lands, and you hear it in his answer. (PR #1210)
- Ask about his life and he stays on his life. (PR #1210)
- Quiet players still say little, but they answer you properly. (PR #1210)
- Look at: a one-on-one with one of your players, starting with small talk. (PR #1210)
- Docs and tooling merged too, no game change: Add the style handoff file for the outside design team (PR #1209).

## 0.2.1049 (19 Dec, shipped): summer start SS1: the 2025 world and the mid-July start day (PR #1206)
**TLDR:** Summer start SS1: the 2025 world and the mid-July start day

## 0.2.1048 (19 Dec, shipped): world step: Summer 2025 is the default start (PR #1207)
**TLDR:** New careers now start in the summer of 2025 by default, so your first winter comes with a season of your own behind you. The 1 January and 9 February starts are still there.
- The start panel opens on Summer 2025, three weeks before fall camp. (PR #1207)
- Picking a start your world can't give switches to a world in your library that gives it. (PR #1207)
- Summer 2025 worlds count as full worlds and are recommended first. (PR #1207)
- Summer worlds carry a SUMMER 2025 tag in the world list. (PR #1207)
- Look at: the World step of a new career. (PR #1207)

## 0.2.1047 (19 Dec, shipped): recruit weights RW6: all of home under Close to home on the race page (PR #1204)
**TLDR:** A recruit's "Close to home" reason now shows all of home in one short line: the miles, whether the school is in his state and whether he grew up a fan of it.
- "Close to home" names the miles, his state and the team he grew up cheering for (PR #1204)
- The score counts all three, so a hometown school reads as close as it really is to him (PR #1204)
- "His ties and feel" no longer repeats his state or his team (PR #1204)
- Look at: a recruit's race page, "What he weighs", the Close to home reason. (PR #1204)

## 0.2.1046 (19 Dec, shipped): recruit weights RW5: the file grades coaches on recent picks a season (PR #1205)
**TLDR:** A recruit's file now grades your position coach and coordinator on what they have done lately, so a coach who just sent a first-rounder to the league reads as the selling point he is.
- Your position coach is graded on his draft picks in the last ten drafts for each season he has coached the spot, with first-rounders counting most. (PR #1205)
- The coordinator of the recruit's side of the ball gets a line of his own, graded the same way. (PR #1205)
- Each line shows how many of his players were drafted, over how many seasons, and the best of them. (PR #1205)
- A coach in his first season reads as new to the job instead of as weak. (PR #1205)
- Look at: a recruit's file, The people. (PR #1205)

## 0.2.1045 (19 Dec, shipped): recruit weights RW3: home ties follow each recruit's home want (PR #1203)
**TLDR:** Recruits who don't care much about home no longer feel a strong hidden pull to their home state or the team they grew up cheering for.
- A recruit's pull to stay in his state now follows how much he and his family care about home. (PR #1203)
- The same goes for the school he grew up rooting for. (PR #1203)
- Families who want him close lean home more than before; kids who put home last lean far less. (PR #1203)
- Look at: a recruit who lists home last on his file, and where he ends up. (PR #1203)

## 0.2.1044 (19 Dec, shipped): portal talks: three a day after the opening day (PR #1202)
**TLDR:** The players who want to talk about the portal no longer all line up at once: after the opening day they come three a day.
- The opening day keeps its six talks at their hours. (PR #1202)
- After it, three men a day ask to see you instead of six. (PR #1202)
- Each man decides the day after his talk, so the window still runs its course. (PR #1202)
- Look at: your calendar on the days after the portal opens. (PR #1202)
- Docs and tooling merged too, no game change: Summer start: Cain's answers and the SS1-SS5 queue (PR #1201).

## 0.2.1043 (19 Dec, shipped): spread the first days' talks over the first week (PR #1200)
**TLDR:** Your first days at a new college job are no longer one wall of meetings: the captains, boosters, press, tour and plan come across the first week.
- The captains come by over three mornings, a couple at a time. (PR #1200)
- Boosters come one a day instead of three in one evening. (PR #1200)
- The beat reporters, the tour and the first weeks' plan wait until the roster's days are done. (PR #1200)
- Signees who ask to be let out call two a night. (PR #1200)
- Add Codex review for claw covering high school and portal recruiting
- Look at: your second morning after taking a job on 1 January. (PR #1200)
- Docs and tooling merged too, no game change: Design: the summer start, Ground's lock and planned moves (PR #1198).

## 0.2.1042 (18 Dec, shipped): no game change
**TLDR:** Nothing new in the game in this version, so there is no need to update for the game's sake.
- Docs and tooling merged too, no game change: Finish a world in segments (PR #1197).

## 0.2.1041 (18 Dec, shipped): live talk mind: the core (MT0), nothing a player sees (PR #1194), live talk mind MT2: your players talk with their own mind (PR #1195), live talk mind MT1: donors talk with their own mind (PR #1196)
**TLDR:** 3 changes ship together. Live talk mind: the core (MT0), nothing a player sees Your college players now think for themselves when you talk with them. They decide to stay, leave or wait from what you actually said, and the decision holds. Plus 1 more below.
- Live talk mind: the core (MT0), nothing a player sees (PR #1194): no summary in the PR
- Live talk mind MT2: your players talk with their own mind (PR #1195): Your college players now think for themselves when you talk with them. They decide to stay, leave or wait from what you actually said, and the decision holds.
- A player weighs your words as himself, not as a checklist, and answers in his own voice. (PR #1195)
- What he decides carries into the transfer portal: a stay holds for the window, a wait comes back at a real moment like the spring game. (PR #1195)
- A promise is only made from your own words, shown right away, and you can take it back. (PR #1195)
- A promised chance in practice is judged on the reps he actually got. (PR #1195)
- Live talk mind MT1: donors talk with their own mind (PR #1196): When you sit down with one of your boosters, he now thinks for himself: he weighs what you ask, names his own terms and his money lands exactly as he said it.
- A booster holds his money until you make a real case, and can tie it to a recruit signing with you. (PR #1196)
- Money that waits on a recruit only reaches your collective if the kid signs; if he goes elsewhere, it stays the booster's. (PR #1196)
- What he gives in a talk and what you ask for on the Capital screens come from the same pocket, so nobody gives twice. (PR #1196)
- Give a booster your word that a recruit will sign, and he remembers whether it held. (PR #1196)
- Look at: a talk with one of your college players during spring practice, with a key set. (PR #1195) call a sit-down with a booster and ask him to help the collective for a recruit you're chasing. (PR #1196)

## 0.2.1038 (18 Dec, shipped): live talk mind: the stay cases, run (MT0 measure, no game change) (PR #1192), recruits read real gaps between schools' pipelines and head coaches (RW2) (PR #1193)
**TLDR:** 2 changes ship together. Live talk mind: the stay cases, run (MT0 measure, no game change) Recruits now see how far apart schools really are at sending players to the pros and in their head coaches, so a true NFL factory stands out.
- Live talk mind: the stay cases, run (MT0 measure, no game change) (PR #1192): no summary in the PR
- Recruits read real gaps between schools' pipelines and head coaches (RW2) (PR #1193): Recruits now see how far apart schools really are at sending players to the pros and in their head coaches, so a true NFL factory stands out.
- A school sending a dozen players a year to the draft reads far ahead of one sending three; one sending four reads only a little ahead. (PR #1193)
- A great head coach's résumé counts for more against a weak one's. (PR #1193)
- The very top schools read alike, so no single program pulls every star. (PR #1193)
- A new head coach is read on his résumé the day he is hired. (PR #1193)
- Look at: a recruit's reasons on his file when a top program and a mid-level school both offer. (PR #1193)

## 0.2.1036 (18 Dec, shipped): editor: a padlock on one skill holds it at its number (PR #1191)
**TLDR:** The in-game editor can now lock a skill, so an edited number stays put through growth, decline and injuries.
- A Lock button sits on every skill row of the Editor tab. (PR #1191)
- A locked skill is put back to its number after every step of the clock. (PR #1191)
- Its ceiling and limit never sit under it. (PR #1191)
- Lock and unlock show in the edit log, each with an Undo. (PR #1191)
- The lock is saved with your career. (PR #1191)
- Look at: A player's Editor tab, the Padlock column. (PR #1191)

## 0.2.1035 (18 Dec, shipped): in-game editor (PR #1184), live talk mind: first measure on Haiku and Sonnet (MT0, measure only) (PR #1187), big NIL offers win recruits: money read against his lifetime money, no limit on the top offer (PR #1186), and 2 more
**TLDR:** 5 changes ship together. You can now type over any number on any player, for your own tests: a 99 speed receiver, a raised ceiling, a new contract. Turn it on in Settings. Live talk mind: first measure on Haiku and Sonnet (MT0, measure only) Plus 3 more below.
- In-game editor (PR #1184): You can now type over any number on any player, for your own tests: a 99 speed receiver, a raised ceiling, a new contract. Turn it on in Settings.
- A new In-game editor switch in Settings gives every player an Editor tab. (PR #1184)
- Change skills, ceilings and limits, hidden traits, personality, tendencies, body, position, age, contract and NIL. (PR #1184)
- A skill you raise lifts its ceiling and limit too, so he isn't pulled back down. (PR #1184)
- Every edit is logged and can be undone; a career that used the editor is marked "Edited". (PR #1184)
- Live talk mind: first measure on Haiku and Sonnet (MT0, measure only) (PR #1187): no summary in the PR
- Big NIL offers win recruits: money read against his lifetime money, no limit on the top offer (PR #1186): Money talks now. Offer a recruit a clear multiple of what other schools offer and he'll usually pick you on the spot. There's no ceiling on how much more money helps.
- Every dollar you add keeps raising a recruit's interest. Nothing caps it. (PR #1186)
- Twice the best other offer usually makes you his first choice. Five times nearly always does. (PR #1186)
- A sum counts against what he and his family have and what his rating says he'll earn, so $250K means a lot to a low-rated kid from a poor family. (PR #1186)
- Even a kid who ranks money low feels a clear multiple of the field. (PR #1186)
- Smaller programs still get some pushback from kids who like other schools more. (PR #1186)
- Recruits read the room they join: position coach and coordinator (RW1) (PR #1190): Recruits now weigh the coaches they would actually play for. A great position coach or coordinator helps you land players at his spot, and a weak one costs you there.
- Each recruit and transfer reads his position coach and his side's coordinator on their own records: draft picks and how their players grew. (PR #1190)
- A strong coach covers for a weaker one beside him, so the better of the two counts most. (PR #1190)
- Hiring a coach with a strong record helps at his position from the day he arrives. (PR #1190)
- Live talk mind: reacting-coach test (MT0, measure only) (PR #1188): no summary in the PR
- Look at: Settings, In-game editor, then open any player's Editor tab. (PR #1184) offer a 2-star you believe in several times his usual NIL and watch his list. (PR #1186) a recruit's reasons on his file, before and after you hire a new position coach. (PR #1190)
- Docs and tooling merged too, no game change: Docs: the new NIL money rules over one cycle (PR #1189).

## 0.2.1030 (18 Dec, shipped): ended talks leave no dead "still your call" line; dismiss any row of what needs you (PR #1169), find recruits: a database sweep, a staff job that finds the kids nobody ranked (PR #1177), show what each practice gave back on its day (PR #1173), and 1 more
**TLDR:** 4 changes ship together. Ending a talk properly no longer leaves a red "still your call" reminder you can't get rid of, and you can now clear anything from the list of what needs you. Your scouting staff can now search the profile databases for kids nobody has ranked, so a raw, unranked prospect with the right size no longer slips past you. Plus 2 more below.
- Ended talks leave no dead "still your call" line; dismiss any row of what needs you (PR #1169): Ending a talk properly no longer leaves a red "still your call" reminder you can't get rid of, and you can now clear anything from the list of what needs you.
- A signee asking out, a star's ask, a second opinion or a booster's test now ends with the talk: what you said is your answer. (PR #1169)
- Every item under Continue and in the inbox's Needs you has a × to dismiss it. (PR #1169)
- Dismissing a meeting hands it to your staff, after asking you first. (PR #1169)
- Old reminders from before this can be cleared the same way. (PR #1169)
- Find recruits: a database sweep, a staff job that finds the kids nobody ranked (PR #1177): Your scouting staff can now search the profile databases for kids nobody has ranked, so a raw, unranked prospect with the right size no longer slips past you.
- In Find recruits, set a position, a state and a listed height or weight, then ask your staff to sweep the database for it. (PR #1177)
- It takes one of your personnel staffers his whole film Monday, so you give up some tapes for the names. (PR #1177)
- You get a short list of names and profiles, with no read on how they play, and a note in your inbox. (PR #1177)
- A sharper staffer and a state with an area recruiter get through more names; a very broad search only gets through some, so narrow it. (PR #1177)
- Send the ones you like to film study to find out what they are. (PR #1177)
- Show what each practice gave back on its day (PR #1173): Every practice now reports back the evening it ends: who won the day, the scrimmage, who stood out and the one-on-ones.
- After each practice, the stop card shows how it went, with a link to the full report. (PR #1173)
- Training's This week has a report for each practice once it's over: the periods, offense against defense, who stood out and who had a hard day, the one-on-ones, the coaches' word and who got hurt. (PR #1173)
- The scrimmage gets its own line: touchdowns, takeaways and sacks. (PR #1173)
- The week's best graders and battles no longer show before the practices happen. (PR #1173)
- Dated worlds: start past January (PR #1183): _Generated by Claude Code_
- Look at: the × at the right of each red row under Continue. (PR #1169) Find recruits, High school, with "OT", a state and a height filter. (PR #1177) Training, This week, after the first day of spring practice. (PR #1173)
- Docs and tooling merged too, no game change: Live talks design, version 2: people who think (PR #1176); GAPS: NIL money's pull and NIL Go on your promise (PR #1178); Live Talk · final Codex proposal for Cain and the building team (PR #1179); GAPS: what recruits weigh besides money (PR #1180); Live talks: the final proposal (version 3) (PR #1181); Recruit weights: Cain's answers and lanes RW1-RW6 (PR #1182); and 1 more.

## 0.2.1026 (17 Dec, shipped): show busy sign on menu changes and right-click items (PR #1171)
**TLDR:** Menus and right-click items now show a busy sign while the game works on your pick, so you know it took.
- Changing a menu (game plan limits, NIL term) dims it with the moving line until done. (PR #1171)
- Right-click menu items show the same sign. (PR #1171)
- Look at: any menu on a slow screen. (PR #1171)
- Docs and tooling merged too, no game change: Live Talk · Codex second opinion on player reactions and persuasion (PR #1174); Answer to Codex's second opinion on live talks (PR #1175).

## 0.2.1025 (17 Dec, shipped): live talks: a man's past suspension on his card and in the claim check (PR #1170)
**TLDR:** Players now own up to their past. Bring up a suspension or arrest from an earlier season and he'll answer to it, and the talk credits you for telling the truth.
- A player knows his own record: past suspensions, arrests, dismissals and eligibility rulings, with the year. (PR #1170)
- Asked about it, he never denies what's on it, though he may not want to dwell on it. (PR #1170)
- A true claim about a man's past trouble reads as true; a wrong year or "you've never been in trouble" to a man with a record reads as false. (PR #1170)
- Look at: a talk with a player who sat a season, and raise it. (PR #1170)
- Docs and tooling merged too, no game change: Clarify when the former player’s Recruiting benefits apply in Chapters 1–5; Document Talent Evaluation at school selection for Former Player + Recruiting; Design handoff: live talks that understand meaning (PR #1172).

## 0.2.1024 (17 Dec, shipped): one row for what needs you under Continue (PR #1168)
**TLDR:** What needs you now sits on one calm line under Continue, so the screen stays yours even when several decisions wait.
- The most urgent decision keeps its line and still opens with one click. (PR #1168)
- The rest are counted beside it instead of stacking row on row. (PR #1168)
- Hover the count to see what else waits; click it to open them in the inbox. (PR #1168)
- Look at: a day with several meetings waiting, and the line under Continue. (PR #1168)

## 0.2.1023 (17 Dec, shipped): live talks: the voice on Sonnet answers without a think (PR #1167)
**TLDR:** Live talks: the voice on Sonnet answers without a think

## 0.2.1022 (17 Dec, shipped): a booster names the coach he pushes and never speaks of his card (PR #1165), live talks: cache the voice card line to line (PR #1166)
**TLDR:** 2 changes ship together. Boosters now talk about real people. The coach a booster wants you to interview is a real coach with a real tie to your program, and he knows his own giving. Live talks on the stronger voice now cost about 40% less a line, with the same words and the same memory of what you offered and promised.
- A booster names the coach he pushes and never speaks of his card (PR #1165): Boosters now talk about real people. The coach a booster wants you to interview is a real coach with a real tie to your program, and he knows his own giving.
- A booster who wants a say in hires names the coach he's followed for years, and says why he knows him. (PR #1165)
- Ask a booster what he gives and he tells you. (PR #1165)
- People in talks no longer mention "the card" or anything behind the scenes. (PR #1165)
- Live talks: cache the voice card line to line (PR #1166): Live talks on the stronger voice now cost about 40% less a line, with the same words and the same memory of what you offered and promised.
- The person you talk to reads the same card as before, in a new order. (PR #1166)
- Offers and promises you make in a talk still shape every reply after them. (PR #1166)
- Most of each line's card is now read from a cache instead of sent fresh. (PR #1166)
- Look at: your first booster meeting, and ask him who he has in mind. (PR #1165) Your spend book after a long recruiting call or player talk. (PR #1166)
- Docs and tooling merged too, no game change: Docs: Cain's coach system guidelines; old coach rating docs marked replaced (PR #1164); Document coach background, school fit and recruiting decisions for AFM; Record Chapter 3 specialist coaching decisions, defensive end example and baseline test…; Record Chapter 4 risk tolerance side note and leave roster retention open for discussion; Document Chapter 4 recruiting decisions for years one to three and the open retention…; Record Chapter 5 recruiting milestones and early access to interested coaching specialists; and 1 more.

## 0.2.1020 (15 Dec, shipped): live talks: switch who speaks for them between Haiku and Sonnet (PR #1163)
**TLDR:** You can now pick which Claude model speaks for the people in your live talks, so you can hear the difference between Haiku and Sonnet in the same save.
- Settings has a new "Who speaks for them" switch on the live talks card. (PR #1163)
- Haiku 5.5 stays the default; Sonnet 5.5 sounds more like a real person but costs about twenty times as much a line. (PR #1163)
- The switch takes effect from your next line and holds in every save. (PR #1163)
- Your own words are still read the same way, and the game still decides every result. (PR #1163)
- Look at: Settings, live talks, then talk to a player once on each. (PR #1163)

## 0.2.1019 (15 Dec, shipped): fix white player names in inbox letters (PR #1162)
**TLDR:** Player names in inbox letters are readable again.
- Names in a letter's tables now print in the letter's dark ink instead of white. (PR #1162)
- Works in both the dark and light themes. (PR #1162)
- Value tables measured again: FBS, FCS, NFL, HS on engine 9da027b [skip ci]
- Look at: the inbox, any letter with a table of players. (PR #1162)

## 0.2.1018 (14 Dec, shipped): attributes tab: skill names back; the truth's ceiling in plain words (PR #1160), player page: a Worth tab, what each man is worth at his job (PR #1161)
**TLDR:** 2 changes ship together. The Attributes tab shows every skill's name again, and the sandbox's truth now says in plain words what a ceiling and a limit are. Every player page has a Worth tab that shows what a man is really worth to your team in points a game, and what makes him stand out. Open a starter's page and see where he sits among the level's best.
- Attributes tab: skill names back; the truth's ceiling in plain words (PR #1160): The Attributes tab shows every skill's name again, and the sandbox's truth now says in plain words what a ceiling and a limit are.
- Every skill row on the Attributes tab has its name back. (PR #1160)
- With the truth on, a key above the skills shows what now, ceiling and limit mean. (PR #1160)
- Hover any true number for what each part means. (PR #1160)
- An overall's true top now reads Potential, so ceiling always means a skill's. (PR #1160)
- Worth words stay where no exact number replaces them. (PR #1160)
- Player page: a Worth tab, what each man is worth at his job (PR #1161): Every player page has a Worth tab that shows what a man is really worth to your team in points a game, and what makes him stand out. Open a starter's page and see where he sits among the level's best.
- His worth at his job as a range from your staff's reads, with a word and how sure they are. (PR #1161)
- A ladder that places him among the level's starters, up to all-conference and elite. (PR #1161)
- Each skill that sets him apart, with elite skills marked and the pairs of skills that pay together. (PR #1161)
- The same man in other schemes, what he adds over your own backup, and your whole room side by side. (PR #1161)
- Look at: a player's Attributes tab with the truth on. (PR #1160) your best defender's Worth tab, then flip the job menu. (PR #1161)

## 0.2.1016 (14 Dec, shipped): attributes tab: what each skill is worth at his job (PR #1156)
**TLDR:** The Attributes tab now tells you what each skill is worth at a player's job, so you can see whether a technician with a weak body fits your scheme.
- Every skill shows how much it matters at his job in your system: A lot, Some or Little. (PR #1156)
- Hover a skill's word to see what the game uses it for at his position and how often it changes his snaps. (PR #1156)
- A new card shows his worth at the job, with menus for his other jobs and other systems. (PR #1156)
- Compare says which of two players gives you more at the job. (PR #1156)
- In Sandbox with the truth switch on, all of it shows in exact points a game. (PR #1156)
- Look at: a guard's Attributes tab with your offense picked, then Power Gap. (PR #1156)

## 0.2.1015 (14 Dec, shipped): sandbox truth switch: every read flips to the truth (PR #1154), let tape teach you the whole field: your eye catches the men around him (PR #1155), staff film study lands the same day (PR #1157), and 3 more
**TLDR:** 6 changes ship together. A new sandbox switch shows every player as he really is, so you can judge development against the truth and flip back to your staff's reads in an instant. Watching a man's tape now teaches you about everyone around him too. His teammates and the men across from him narrow a little, less than him, since your eye is on him. Plus 4 more below.
- Sandbox truth switch: every read flips to the truth (PR #1154): A new sandbox switch shows every player as he really is, so you can judge development against the truth and flip back to your staff's reads in an instant.
- Flip Truth on any player page: every rating on every screen turns into his true number, his ceiling and his limit. (PR #1154)
- Potential words become his true ceiling, and his size becomes his grown height and weight. (PR #1154)
- His Overview shows everything hidden: knacks, learning aptitude, when he blooms, skill limits, makeup and flaws. (PR #1154)
- Flipping is instant, and the world and the AI never see it. Turning it on marks the career as a sandbox career. (PR #1154)
- Let tape teach you the whole field: your eye catches the men around him (PR #1155): Watching a man's tape now teaches you about everyone around him too. His teammates and the men across from him narrow a little, less than him, since your eye is on him.
- On every snap you watch, your eye can pick up the man he faced, the men at the ball and the rest of the field, each on what his own job showed. (PR #1155)
- The man he faced is caught most, then the men at the ball, then everyone else. (PR #1155)
- Each man your eye caught gets a look from that tape in his file. (PR #1155)
- Your own players no longer pop off a teammate's tape as a "find". (PR #1155)
- Staff film study lands the same day (PR #1157): When you ask your staff to study a player's film, the read is in his file the same day.
- One of your assistants, the coach of his position, spends the afternoon on his tape and files a full film read today. (PR #1157)
- It works on any day of the week, Sundays too. (PR #1157)
- At an NFL club, a pro scout's film on a player also comes back the same day. (PR #1157)
- One rule for when a man is in the portal (PR #1159): A player who has said he'll transfer but whose team is still in the playoff no longer shows as in the portal before he really is.
- His status reads "Enters the portal after his season" or the day he enters. (PR #1159)
- The portal desk lists him with his day and doesn't count him yet. (PR #1159)
- His portal file says nobody may call him until he enters. (PR #1159)
- An offer before he enters is refused as tampering; a quiet word still works. (PR #1159)
- Forecast your players' next five seasons (truth switch) (PR #1158): With the sandbox's truth switch on, every one of your players now has a five-season forecast: where his overall and key skills are likely to land, and his chances of reaching backup and starter level each season.
- The Overview tab shows the forecast season by season: the middle outcome and the likely range. (PR #1158)
- The squad's Development view gets an "In 5 seasons" column to compare your whole roster at a glance. (PR #1158)
- Forecasts are worked out quietly in the background once a day, so pages open instantly. (PR #1158)
- They grow each player under your staff, his role and your plan for him today. (PR #1158)
- Compare shows only the skills in play at the players' positions (PR #1151): Comparing players now shows only the skills that matter for their positions, so an edge rusher's column no longer fills up with catching and route running.
- The Compare page shows the skills in play at the players' positions, the same list as the player page. (PR #1151)
- Comparing players at different positions shows every skill either job uses. (PR #1151)
- A switch still shows every skill when you want them. (PR #1151)
- Comparing on a player's Attributes tab with a man at another spot adds a card for his job's skills. (PR #1151)
- Look at: a high school recruit's page with Truth on, then off. (PR #1154) watch one of your receivers' tapes, then open his quarterback's or the opposing corner's page. (PR #1155) a recruit's scouting file, then "Film study". (PR #1157)
- Docs and tooling merged too, no game change: Scouting reference: whose ranges a watch narrows (PR #1152).

## 0.2.1009 (14 Dec, shipped): ticks set in place: tables stay put and answer at once (PR #1148), price a coach new to a level from his own pay, not a proven man's (PR #1150), your own star rating on every player page (PR #1149)
**TLDR:** 3 changes ship together. Ticking players in a table is instant now, and the table stays exactly where it is, so picking many players in a row is smooth. Coaches you bring up from high school or a smaller college now ask for pay that fits their record and how much the step means to them, not what a proven big-time coordinator makes. Plus 1 more below.
- Ticks set in place: tables stay put and answer at once (PR #1148): Ticking players in a table is instant now, and the table stays exactly where it is, so picking many players in a row is smooth.
- A tick no longer reloads the page. It lands at once, with no wait. (PR #1148)
- A table you have scrolled down stays scrolled when you tick, sort or page it. (PR #1148)
- Find recruits' bar for ticked players keeps its place, so the first tick no longer moves the table. (PR #1148)
- Price a coach new to a level from his own pay, not a proven man's (PR #1150): Coaches you bring up from high school or a smaller college now ask for pay that fits their record and how much the step means to them, not what a proven big-time coordinator makes.
- A high school coach hired as a coordinator asks a solid raise on his pay, not a seven-figure salary. (PR #1150)
- Younger, hungrier men take less for the chance; men who have done the job at your level before still ask full price. (PR #1150)
- Other programs pay their own newcomers the same way, so the market reads alike for everyone. (PR #1150)
- High school assistants are paid like teachers with a coaching stipend, below their head coach. (PR #1150)
- Your own star rating on every player page (PR #1149): Rate any player yourself on ten stars, in half stars, right on his page, and come back to it whenever you like.
- A row of ten stars sits under each player's name: click one to rate him, the left half of a star for a half. (PR #1149)
- Click the same rating again, or the small ×, to clear it. (PR #1149)
- Your rating is saved with your career and only you see it. (PR #1149)
- My players shows it in a "Mine" column you can sort; the squad and roster tables can show it too from the column picker. (PR #1149)
- Look at: Find recruits: scroll down the list and tick a handful of players. (PR #1148) the Hiring search's "asks" column for a high school or FCS coordinator. (PR #1150) open any player's page and click the stars under his name. (PR #1149)
- Docs and tooling merged too, no game change: GAPS: what a coach can't see of his players' development (PR #1153).

## 0.2.1006 (13 Dec, shipped): a new head coach's plan for young players is no lie about the staff before him (PR #1145)
**TLDR:** A new head coach can tell a recruit how he plans to use freshmen without being called a liar over the old staff's habits.
- When you're new to a job, a recruit no longer judges your word on young players by what the coach before you did. (PR #1145)
- Saying "you won't redshirt, you'll get a real chance to play" is heard as your promise, with its condition, not a false claim. (PR #1145)
- "Heard as" no longer says a line is both a promise and "a plan, not a promise". (PR #1145)
- Telling a recruit he'll have to earn it no longer reads as doubting him. (PR #1145)
- Look at: a recruit call in your first months at a new school. (PR #1145)
- Docs and tooling merged too, no game change: GAPS: what the career's own save leaves open (PR #1147).

## 0.2.1005 (13 Dec, shipped): a recruit you call answers the call and lets you lead (PR #1143), NIL screen: no years left for a man out of eligibility (PR #1146), save writes the career's own save; the autosave never takes it over (PR #1144)
**TLDR:** 3 changes ship together. When you call a recruit or a transfer, he answers the phone and lets you lead the talk. The NIL screen no longer shows a year left for a player who is out of eligibility. Plus 1 more below.
- A recruit you call answers the call and lets you lead (PR #1143): When you call a recruit or a transfer, he answers the phone and lets you lead the talk.
- He says hello and waits for you instead of opening with his own agenda. (PR #1143)
- The news he heard and what he wants from you come up when you give him room, or as the talk winds down. (PR #1143)
- His answers follow what you actually said, not what he was going to bring up. (PR #1143)
- NIL screen: no years left for a man out of eligibility (PR #1146): The NIL screen no longer shows a year left for a player who is out of eligibility.
- "Yrs left" on the NIL screen now counts the July paydays he has left, so a last-season senior reads 0 beside "Off the payroll". (PR #1146)
- The same count is used on the cap screen's roster. (PR #1146)
- Save writes the career's own save; the autosave never takes it over (PR #1144): Your career now has its own save from day one, and Save always writes it. The autosave keeps a file of its own and is never written over by hand.
- A new career is saved right away under your name, team and season. (PR #1144)
- Save and ⌘S write your career's own save, even after you loaded the autosave. (PR #1144)
- Save as a new save with ⇧⌘S or Shift-click on Save. (PR #1144)
- Each career has its own autosave, and "Autosave" names stay the autosave's. (PR #1144)
- Look at: call a recruit and type your first line. (PR #1143) NIL screen, Yrs left column, in the fall of a player's last season. (PR #1146) start a career, play a few days, save, then load the autosave and save again: your own save is updated and the autosave is left alone. (PR #1144)

## 0.2.1002 (13 Dec, shipped): head searches weigh each man's record as a head coach (PR #1142)
**TLDR:** Head coaching searches now value men who have run a program and won. A winning head coach gets the call before a hot coordinator.
- College and NFL head searches weigh each man's record as a head coach. (PR #1142)
- More new college head coaches come from head jobs, as in real football. (PR #1142)
- A record at a smaller level counts for less with a bigger school. (PR #1142)
- A winning head coach at a smaller school is first in line for a bigger job. (PR #1142)
- Look at: the coaching carousel news after the regular season. (PR #1142)
- Docs and tooling merged too, no game change: GAPS: a room's doubt in a promise shows only in its spokesman's words (PR #1141).

## 0.2.1001 (13 Dec, shipped): a room takes a promise man by man and says its real take (PR #1140)
**TLDR:** When you make a promise to the whole team, the room now answers with how it really takes your word.
- The player who speaks for the room says whether the team believes you, is split, or doubts you. (PR #1140)
- It comes from each player's own belief in your word, the same as in a one-on-one. (PR #1140)
- When some hold back, he says the reason heard most in the room. (PR #1140)
- "Heard as" names the promise you made to the room. (PR #1140)
- Look at: promise the team something in a team meeting, with a good and a bad record for keeping your word. (PR #1140)
- Docs and tooling merged too, no game change: Record Cain's yes: head searches weigh head coaching experience (PR #1139).

## 0.2.1000 (13 Dec, shipped): players out of eligibility in red, seasons left from the next season (PR #1133), promises believed in good faith (PR #1135), a promise said again is the one he holds, and Heard as says so (PR #1136), and 3 more
**TLDR:** 6 changes ship together. Players who have used up their college eligibility now show their class in red, so on day one of a new save you can tell a redshirt senior with a year left from a man who is done. Your word means something again. Players, recruits and staff take a new coach's promise in good faith, and they doubt it when you've earned it. Plus 4 more below.
- Players out of eligibility in red, seasons left from the next season (PR #1133): Players who have used up their college eligibility now show their class in red, so on day one of a new save you can tell a redshirt senior with a year left from a man who is done.
- A player with no eligibility left has his class in red on the Squad, depth charts, Training, Eligibility, his player page and the team page. (PR #1133)
- Seasons left are right from the first morning of a new save, 31 December or 1 January. (PR #1133)
- The Squad says "No eligibility left" under such a player's years. (PR #1133)
- Promises believed in good faith (PR #1135): Your word means something again. Players, recruits and staff take a new coach's promise in good faith, and they doubt it when you've earned it.
- A coach with no record is taken at his word. (PR #1135)
- A broken-promise record and a player's low trust in you bring doubt back. (PR #1135)
- A promise that doesn't fit what he sees, like a start when he's clearly behind, is still doubted. (PR #1135)
- Promises to your staff and your boss follow the same rules. (PR #1135)
- A promise said again is the one he holds, and Heard as says so (PR #1136): Saying a promise twice now reads as a promise you've already made, and the player answers like someone who has heard it before.
- "Heard as" names a repeated promise instead of dropping it. (PR #1136)
- A promise the game can't hold you to says why: no offer out yet, a different promise already made, or said by message. (PR #1136)
- Repeating a promise to your own player no longer restarts it as a new promise. (PR #1136)
- Free NIL money from players out of eligibility at once (PR #1134): A player with no eligibility left now comes off your NIL books at once, so his money is free for recruits and transfers from the first day of a new save.
- A player out of eligibility holds no room in your revenue share or collective budget. (PR #1134)
- His row on the NIL desk says "Off the payroll" instead of a money box. (PR #1134)
- Leaving him at $0 no longer reads as a lowball, and he no longer counts as underpaid. (PR #1134)
- Doubt carries its real reason to the voice (PR #1138): When a player, recruit or transfer doubts your promise, he now tells you the real reason.
- A transfer who doubts a starting job points to how he played last season against your starters, or your staff's name on the trail. (PR #1138)
- Your own players name what holds them back: trust, a promise you broke to a teammate, the man ahead of them, a hot seat or a promise with nothing specific in it. (PR #1138)
- Nobody asks to see a depth chart any more. (PR #1138)
- Read a man who hasn't played by what shows, never his ratings (PR #1137): Transfers now size up your roster the way they really could, from game film and recruiting stars, not from ratings nobody outside your building can see.
- A teammate who hasn't played yet is judged by what players of his stars showed in their first season. (PR #1137)
- A teammate who sat last season is judged by the last season he played. (PR #1137)
- Starting promises to transfers are weighed against the starter they can actually see. (PR #1137)
- Look at: the Squad on the first morning of a new college save. (PR #1133) promise a backup real snaps in your first week, and watch how he takes it. (PR #1135) tell a transfer "you'll start" twice in one call. (PR #1136)

## 0.2.994 (13 Dec, shipped): promises keep their season and condition; "stay and you get X" is a deal (PR #1131)
**TLDR:** Promises in a talk now keep the season you meant and the condition you set. "Stay and you'll start next year" is heard as a deal he weighs, not a threat.
- "Next season" said in January means the season after the one coming, not the one ahead. (PR #1131)
- A promise keeps its condition, like "if he keeps progressing". (PR #1131)
- Ask a player to give his word he's staying. He answers from who he is and what you've put on the table. (PR #1131)
- Heard as names the promise's season and condition. (PR #1131)
- Look at: a one-on-one in January with a backup, offering him the starting job next season if he stays. (PR #1131)
- Docs and tooling merged too, no game change: GAPS: plan and promise on one line; picked dodges (PR #1132).

## 0.2.993 (13 Dec, shipped): players hold back and push back with a head coach's respect (PR #1130)
**TLDR:** Your players now hold back and push back the way a college player does with his head coach: respectfully.
- A player who isn't ready to answer you says so with respect instead of refusing the question. (PR #1130)
- Pushback on what you say comes with deference, never a retort or your own words thrown back at you. (PR #1130)
- Asked about himself, one of your own always gives you at least part of the answer, and asking again doesn't shut him down. (PR #1130)
- A player weighing the portal or the draft tells you he's keeping his options open, instead of acting like he owes you nothing. (PR #1130)
- Once a relationship turns nasty, the edge comes back. (PR #1130)
- Look at: ask a player of yours about the portal in a one-on-one. (PR #1130)

## 0.2.992 (12 Dec, shipped): your staff knows your players' NIL (PR #1129)
**TLDR:** Your coaches now know what your own players are paid. Ask a coordinator or your personnel director about a man's NIL and they answer from the books.
- Your head coach, coordinators and director of player personnel know every player's deal: the money, the years, the buyout and the split between revenue share and collective. (PR #1129)
- Position coaches know their own room's pay. (PR #1129)
- Name a player in a talk with your staff and his deal is on their mind when it matters. (PR #1129)
- Look at: ask your offensive coordinator what your starting quarterback makes. (PR #1129)

## 0.2.991 (12 Dec, shipped): a deal that asks something back, and bring his recruits (talk direction TD8) (PR #1124)
**TLDR:** When you hire a coach away from another school, you can now ask him to bring his recruits, or make it the condition of the job, and he answers like the man he is.
- "The coordinator job is yours if the kid comes with you" is heard as one deal: a driven coach takes it, a loyal one takes the job and turns down the condition. (PR #1124)
- A coach who agrees pushes his commits to follow him once he's on your staff. (PR #1124)
- Some coaches start working their kids before they leave, and their school can find out and fire them. (PR #1124)
- Whether he delivered shows up the next time you talk to him. (PR #1124)
- Value tables measured again: FBS, FCS, NFL, HS on engine 6995e65 [skip ci]
- Look at: an interview with an assistant from a school whose recruits you want. (PR #1124)

## 0.2.990 (12 Dec, shipped): talk direction TD10: football's voice (yes sir, owning the ask, his fire) (PR #1128)
**TLDR:** Your players and young coaches now talk to you like football people talk to their head coach: a "yes sir" when you tell them something, owning what you ask, and their fire coming through.
- Players and young assistants answer your asks and orders with "yes sir" about as often as real ones do, more from Southern men, never every line. (PR #1128)
- A man who answers to you takes your ask and owns it, says his piece once if he disagrees, then does it your way. (PR #1128)
- Proud, hot-headed, driven and hard-working men sound like it: the chip on the shoulder, the edge, going after a chance. (PR #1128)
- Respect stays natural, and nobody curses at you unless the relationship has turned nasty. (PR #1128)
- Look at: ask a player in a one-on-one to lead his position group's extra work. (PR #1128)

## 0.2.989 (12 Dec, shipped): plans and short answers: a plan isn't a promise, a few words answer his line (talk direction TD12) (PR #1117)
**TLDR:** Telling a player your plans no longer locks you into promises, and a quick one-word answer is heard as your answer.
- What you plan for the team or his work is something he expects, not a promise you'll be held to. (PR #1117)
- A plan built on him falling short stings, instead of sounding like good news. (PR #1117)
- A reply of a few words right after his line is read as your answer to it, never as flattery. (PR #1117)
- "Heard as" now says "a plan, not a promise" and "your yes to her ask". (PR #1117)
- Look at: tell a player how you'll use the defense this year, then answer an ask of his with one word. (PR #1117)

## 0.2.988 (12 Dec, shipped): group meetings GM3: body language that tells the truth, and the spokesman's own story (PR #1084), the passer under pressure plays like real (QB under pressure lane) (PR #1094), the long dropback: out of the pocket as charted, the scramble drill and throwaways (audit item 11, lane D2) (PR #1095), and 15 more
**TLDR:** 18 changes ship together. Your team meetings now show how each player really takes what you say: who leans in, who folds his arms, who has his phone out, and who gives you nothing. A quarterback's poise under pressure now matters: a calm passer who feels the rush and throws on the move keeps drives alive, and a rattled one under a hit floats it to the defense. Plus 16 more below.
- Group meetings GM3: body language that tells the truth, and the spokesman's own story (PR #1084): Your team meetings now show how each player really takes what you say: who leans in, who folds his arms, who has his phone out, and who gives you nothing.
- Every man in the room has his own body language, from how the meeting is going for him, his history with you and the coach you replaced, and his temperament. A calm pro hides more, a hothead shows it. (PR #1084)
- After each line the scene names the one or two men who stand out, without repeating a sign he's still holding. (PR #1084)
- A player with something on his mind, the portal or trouble at home, has his phone out, and puts it away when you speak to him by name. (PR #1084)
- The man who answers for the room speaks from his own story: his years here, the coaches he has played for and the coach you replaced. (PR #1084)
- A hard word to the whole room no longer sends players storming out. (PR #1084)
- The passer under pressure plays like real (QB under pressure lane) (PR #1094): A quarterback's poise under pressure now matters: a calm passer who feels the rush and throws on the move keeps drives alive, and a rattled one under a hit floats it to the defense.
- A throw made as the passer is hit dies short and hangs, so it is intercepted about as often as real ones. (PR #1094)
- Composure keeps a passer's eyes downfield as he moves under the rush, with no ceiling on how much it helps. (PR #1094)
- Pocket Presence lets a passer feel the blind-side rusher far more often when it is high, and far less when it is low. (PR #1094)
- Throw on the Move now separates good and poor passers on the run. (PR #1094)
- The long dropback: out of the pocket as charted, the scramble drill and throwaways (audit item 11, lane D2) (PR #1095): Quarterbacks now extend plays like real ones: they get clear of the rush before they throw, their receivers work the scramble drill once they see him go, and they throw it away when nothing is there.
- A passer who escapes the pocket gets clear of the rusher before he throws, instead of throwing with him on his back. (PR #1095)
- Receivers break off their routes for open grass once they see the quarterback leave the pocket. (PR #1095)
- Quarterbacks take off when there is open grass in front of them and give their receivers time when there isn't. (PR #1095)
- Smart passers under pressure throw the ball away more often instead of forcing it to a covered man. (PR #1095)
- Who leads a talk: power sets how he speaks and what he calls you (talk direction TD1) (PR #1091): The people you talk with now know whose meeting it is. Call a player into your office and he waits for you to speak; your boss runs his own meeting; and people call you what they'd really call you.
- A player you call in about a rule break, or a holdover coordinator you call in about his job, waits for you to open the talk and says his piece when he answers you. (PR #1091)
- An interview candidate no longer opens with a speech before you've said a word. (PR #1091)
- Players, recruits and candidates follow your lead and ask rather than tell, while still showing their ambition and edge; your boss leads his own meetings, and pushing your own business past him before he's done costs a little goodwill. (PR #1091)
- Your players and recruits call you "Coach", your boss and agents use your first name, and nobody says your title on every line. (PR #1091)
- People feel what you say (PR #1100): The people you talk to now feel what you say. Big news, a slight, praise that hits home or a kind word about their family comes through in their answer, sized by what it means to them and how much it surprised them.
- Tell a candidate you see him as your next coordinator and he's caught off guard and glad, and you hear it in his first words. (PR #1100)
- A feeling lasts a few lines and fades. Good news after a blow softens it, and a slight after good news takes the shine off. (PR #1100)
- An open man lets it show, and a guarded one keeps most of it to himself. (PR #1100)
- While he's glad he opens up a little more about his life. While he's hurt or angry he opens up a little less. (PR #1100)
- Trust and deals still move only by what you say, never by his mood. (PR #1100)
- Coaches know their own coaching (PR #1101): Ask a coach what he needs to get better at and you get a real answer now. In an interview he owns up to what the job would be his first at, and your staff's read of what he told you shows under his answer.
- A coach knows his strengths and weak spots against the other coaches in his job at his level. (PR #1101)
- A proud coach names a smaller flaw and keeps the real one to himself unless you bring it up. (PR #1101)
- A candidate tells you what the job would be his first at, like never having called plays in a game. (PR #1101)
- Your staff's read of what he named shows under his answer, once. (PR #1101)
- Group meetings GM4: what a room carries out of the room (PR #1103): What you say in a team meeting now leaves the room with your players: it moves who might transfer, reaches their families, recruits and the press, and the men who held back come find you.
- Players who kept quiet come by your office over the next few days, or tell their position coach, who lets you know. (PR #1103)
- A meeting that goes over well or badly gets out: families, recruits from the same school and the beat writers hear about it. (PR #1103)
- Players who weren't there, like a man in the portal or one in rehab, hear about it from a teammate. (PR #1103)
- A promise to win now raises your boss's expectations only once it gets out. (PR #1103)
- A promise to win the title this season, said to the room, now counts, and in the off-season it means the coming season. (PR #1103)
- Talk arguments WA3: honesty that costs you builds a recruit's trust (PR #1105): Being honest with a recruit now counts. Tell a kid a hard truth that costs you, or refuse a promise you can't keep, and he trusts you a little more for it.
- A hard truth about his playing time or your program, when it's true and it costs you, raises his trust a little instead of only stinging. (PR #1105)
- Refusing a promise you couldn't back ("I won't promise you a starting job") earns a little trust too. (PR #1105)
- Each kind counts once a year, for him and his family in the room, and the "be straight" choice shares the same lift. (PR #1105)
- A "hard truth" that isn't true is caught as a lie, and talk about who comes back at his position is checked against your roster. (PR #1105)
- Record Cain's yes: the fastest 1 in 1,000 owed 3 stars (PR #1109): no summary in the PR
- Your lead: the talk keeps your direction, his business waits for its moment (talk direction TD3) (PR #1107): The people you talk with now follow your lead. Tell someone "tell me about you before we get to football" and he stays on himself, keeps his own business for when you move on, and brings it up when you give him the floor.
- Say where you want a talk to go, what can wait and what's off the table, and it holds for the rest of the talk. (PR #1107)
- The man across answers your question before he raises his own concerns, and saves them for a pause, the end of the talk or when you ask what's on his mind. (PR #1107)
- A player you called in no longer opens on his own business before you've said a word, unless it really can't wait. (PR #1107)
- "Heard as" shows the direction you set, and the suggested lines skip what you put off. (PR #1107)
- What he'll do comes from the man, and your own people say yes (talk direction TD7) (PR #1113): The people you ask now answer like themselves: your own players and staff say yes to their head coach, and how hard they work at it shows who they are.
- Your players and staff say yes to you unless they're on their way out, the bond is broken, or it goes against their own interest. (PR #1113)
- A leader who trusts you makes it happen and brings the room with him; a wary man says yes and goes through the motions. (PR #1113)
- Coaches at other schools weigh what you ask by who they are and what you put on the table: an ambitious one may take the deal, a loyal one won't work his own school's kid. (PR #1113)
- An offer made in the same breath as your ask now counts toward it. (PR #1113)
- Recruits follow their recruiter (talk direction TD9) (PR #1115): Recruits now follow the coach who recruited them. Hire another school's assistant and some of his commits may come with him; lose one and some of yours may go.
- When any college coach changes schools, the kids he recruited weigh following him. (PR #1115)
- A head coach who leaves takes some of his class with him when his new school is at their level. (PR #1115)
- A coach you hire tells you which of his commits followed him into your class. (PR #1115)
- Kids who have already signed stay where they signed. (PR #1115)
- Threats and reach: a support head's job on her card, your sway past the org chart (talk direction TD11) (PR #1114): Your support staff now know where they stand: threaten the academic director's job after a bad term and she hears a threat to her job, not an insult, and takes it seriously when the grades back you.
- Support staff keep their job on their mind when you talk about their work, and a warning about it is heard as one. (PR #1114)
- How exposed they feel depends on your standing with your boss: win and the athletic director backs you; on the hot seat, less so. (PR #1114)
- A hard line the record backs hits home without costing trust; cursing at them still costs trust. (PR #1114)
- The trainer's medical calls and eligibility rulings stay out of your reach, as the rules have it. (PR #1114)
- Grades can cost practice (talk direction TD13) (PR #1118): Grades can now cost practice. Set a grades rule, or give your academic support director the say, and players behind in class sit practice until they catch up.
- A new team rule, Grades and practice: off, practice, or practice and games. (PR #1118)
- Academic support checks grades every Monday and pulls whoever is behind, or flags them for you to decide. (PR #1118)
- Time out of practice goes to class and tutoring, so grades come up sooner. (PR #1118)
- In the academic report your academic director asks for that say, and answering her sets it. (PR #1118)
- Talk direction TD14: the time of year comes from the team's own season (PR #1116): People in your building now know what time of year it is even when you've just taken the job. Take over after the season and your players talk about spring practice, not fall camp.
- The time of year in every talk now follows your team's own schedule, not only the games you coached. (PR #1116)
- After your team's last game, talks look ahead to next spring's practice (or the NFL's OTAs). (PR #1116)
- A high school's people name next season's first game once the season is over. (PR #1116)
- Third down as a passing down (realism audit item 11, lane D3) (PR #1119): Third down now feels like third down: defenses bring more heat and tighter man coverage, and quarterbacks hunt for the sticks instead of dumping it short.
- Defensive coordinators blitz and play man on third down as often as real NFL staffs do, most on third and 7 to 9. (PR #1119)
- Pass rushers who don't have to worry about the run come off the ball faster on obvious passing downs. (PR #1119)
- Quarterbacks look for routes past the line to gain on third down and check down short of it only late. (PR #1119)
- Third-and-long sacks and hits are near real, and fewer third downs are converted. (PR #1119)
- Talk direction TD15: captains one at a time (PR #1112): When you take over a team, its captains now come by your office one at a time, so each one hears only what you say to him.
- Each captain has his own meeting on your first days, with his own talk and his own read. (PR #1112)
- A line to one captain no longer lands on all of them. (PR #1112)
- At a pro club you call each captain on his own. (PR #1112)
- The high school seniors who lead still meet you together in the weight room. (PR #1112)
- Talk direction TD5: he chooses what to say and asks you back (PR #1108): People in your talks now choose what to tell you about their lives, the way real people do, and they can ask you back.
- Ask a coach or player about himself and he picks a few things that fit the moment instead of reciting his whole family. (PR #1108)
- What he didn't mention stays his to tell you another day. (PR #1108)
- Tell someone about your own family and he may ask about yours; your answer is heard as one. (PR #1108)
- Brushing off his question costs a little. (PR #1108)
- Look at: a team meeting after a loss: say something to the whole room, something to the defense and something to one player by name. (PR #1084) your quarterback's interceptions and sacks after a game against a strong pass rush. (PR #1094) your quarterback's scrambles and throwaways in a game's box score and play-by-play. (PR #1095)
- Docs and tooling merged too, no game change: Docs: GM3 built (read-first 49, the queue, decisions 46, its gaps) (PR #1099); Talks: the fifteen night picks agreed, lanes TD7-TD15 on the queue (PR #1098); Docs: IF6 built (read-first 47, the queue, its gaps) (PR #1097); Docs: lane D2 built (its gaps, the queue, the combined numbers) (PR #1102); Docs: TD4 built (read-first 50, decisions 48, the queue, its gaps) (PR #1104); Docs: TD6 built (read-first 50, decisions 48, the queue, its gaps) (PR #1106); and 9 more.

## 0.2.970 (11 Dec, shipped): stop the voice filter cutting people's questions (PR #1059), talks that weigh what you say, your players (talk arguments lane WA4) (PR #1049), a call runs about half a sit-down and ends on his goodbye (PR #1058), and 11 more
**TLDR:** 14 changes ship together. People in your talks keep their whole say now: a family's question about the money "on paper" reaches you, and a coordinator who says "eight hundred thousand" keeps his answer. Your players now check what you tell them. A true fact about their season or the team's record, said for something they care about, lands harder than warm words alone, and a lie they know costs you. Plus 12 more below.
- Stop the voice filter cutting people's questions (PR #1059): People in your talks keep their whole say now: a family's question about the money "on paper" reaches you, and a coordinator who says "eight hundred thousand" keeps his answer.
- Questions and remarks that mention paper or writing are shown in full. (PR #1059)
- Figures said aloud, like "eight hundred thousand", "two point eight million" or "one-fifteen", read as the numbers they are. (PR #1059)
- Once someone lets a question go, only words that press that same question are held back, not every line with "still" in it. (PR #1059)
- Talks that weigh what you say, your players (talk arguments lane WA4) (PR #1049): Your players now check what you tell them. A true fact about their season or the team's record, said for something they care about, lands harder than warm words alone, and a lie they know costs you.
- In a one-on-one, a player knows his own starts, stats and grades, and the team's record, and weighs what you say against them. (PR #1049)
- A true fact said for what he wants (his role, winning, the next level) counts more than the same encouragement with nothing behind it. (PR #1049)
- A lie he knows reassures nothing and costs some of his trust; in a team meeting it costs every man in the room. (PR #1049)
- In team talks, the men who care about what you argued for feel it most. (PR #1049)
- New to a job, you're held to last season's real numbers, even the ones you didn't coach. (PR #1049)
- A call runs about half a sit-down and ends on his goodbye (PR #1058): Phone calls no longer hang up after your third line. A call now runs about half as long as a sit-down, and it ends with a real goodbye.
- A recruit call keeps going after he agrees to a visit, so you can keep talking. (PR #1058)
- Your pitch still gets three points a call; asking him questions is free. (PR #1058)
- When a call runs its course, he answers your last line and says goodbye. (PR #1058)
- The same goes for every call: families, agents, other clubs, parents and college staffs. (PR #1058)
- The fastest 1 in 1,000 owed 3 stars, not 4 (S5's top speed floor, night proxy pick) (PR #1072): Four-star recruits are now the prospects the recruiting services rate highest, not simply the fastest kids in a class. A blazing time still makes a kid at least a three-star, and it still counts toward a fourth.
- The fastest timed kids at each position are guaranteed three stars, not four. (PR #1072)
- A fourth star now comes from the services' whole read of a kid: film, projection, offers and tested speed together. (PR #1072)
- About half of a class's four-stars used to be picked by the stopwatch alone. Now the four-star list is led by the best-rated prospects. (PR #1072)
- Give every screen's styles one owner, so no screen restyles another (PR #1075): Several screens look the way they were designed again, and football terms with a hover explanation now read as part of their sentence.
- Ground's map panel lists its areas cleanly again. (PR #1075)
- A player's Development tab shows its five readings in even columns, one line each. (PR #1075)
- The line under a game's score reads on one line. (PR #1075)
- In a game's play-by-play, the calls and why read as sentences, with no term on a line of its own. (PR #1075)
- The new career's road guide no longer draws lines through its rows. (PR #1075)
- Custom promises PW5: promises spoken with no key (PR #1070): Players now answer your promises in their own words: they react to your word by how much they believe it, come to you when it slips, thank you when you keep it, and push back when you break it.
- Each promise is said back the way you made it ("You told me I'd start this season, Coach"). (PR #1070)
- His family answers too when they hear your word or your reason. (PR #1070)
- Kept and broken promises land with his own words in the note. (PR #1070)
- Telling him the real reason gets an answer, and a promise in your own words stays open instead of closing for nothing. (PR #1070)
- Players asking for your word (their position coach staying, nobody else at their spot) ask in many voices. (PR #1070)
- Parents, guardians, callers and agents speak as themselves, with real standing on every card (talk arguments lane WA2) (PR #1046): A recruit's parents, guardian or agent now talk as themselves, with their own story, their own wants for him and their own trust in you, and every card knows exactly where a kid stands.
- When his mother does the talking, she answers from her own life, her say and what she wants for her son, which can differ from what he wants. (PR #1046)
- A family's call is run by whoever called: their patience, their temper. (PR #1046)
- Recruits and their families know every offer by school and level, his stars and ranking, and whether your offer is his best. (PR #1046)
- Transfers know who is after them in the portal, and players near the draft know where the public boards have them. (PR #1046)
- One conversation at a time (PR #1033): A conversation now ends when you start another with the same person, so you and he are always in one place. Check in on a player at the practice field and the talk you left going in your office wraps up, with everything you said kept.
- Starting a check-in, a sit-down, a call or a message with someone wraps up the talk you already had going with him, the way saying goodbye would. (PR #1033)
- What you said in the first talk still counts: his mood, the points you made and the time together. (PR #1033)
- A talk where you never said a word ends with nothing gained or lost. (PR #1033)
- A meeting that holds a decision keeps it for you on its own screen, with a note in your inbox. (PR #1033)
- The four-man rush wins late (audit item 11, lane D1) (PR #1050): Pass rushers now win late in the down the way real ones do, so a quarterback who holds the ball pays for it.
- Edge rushers race up the arc to the quarterback's depth, turning the corner when they beat the tackle and getting pushed past him when they don't. (PR #1050)
- A rusher still fighting his blocker can now hit the quarterback as he throws. (PR #1050)
- A hit as he throws spoils the pass; calm, poised passers handle it better. (PR #1050)
- Sacks, hits and completions under pressure now sit close to real football, so drives stall more like they do on Sundays. (PR #1050)
- Infractions IF5: the college case and its penalties (PR #1026): NCAA cases now play out like real ones. When a rule break comes out, the NCAA investigates for months, most cases close with nothing proven, and the rest end in a decision with real penalties.
- A small slip gets a letter in a few weeks; a serious break brings an investigation, a notice of allegations and a decision. (PR #1026)
- Penalties follow the real guidelines by level: probation, fines, scholarship and visit cuts, recruiting call bans, show-cause orders, suspensions and vacated wins. (PR #1026)
- From July 2025 scholarship cuts and bowl bans become fines, as in the House era. (PR #1026)
- The College Sports Commission rules on NIL deals that were never cleared. (PR #1026)
- Your position coach speaks in his room, your staff in the room (group meetings GM5) (PR #1078): Your coaches are part of your meetings now. In his room the position coach backs you up in his own words, and at a full team meeting your staff stand along the wall.
- In a position room meeting, the coach at the board speaks up after a line to the room, with a detail of his own, and the players closest to him take your words further. (PR #1078)
- A coach who came up under the man you replaced stays quiet in front of his players until he comes round to you, and his face shows it. (PR #1078)
- Ask him something in front of his players ("Coach, what did you see from this group?") and he answers. (PR #1078)
- At a full team meeting your coordinators and position coaches stand along the wall, and their faces react when you talk about one of them or the coach before you. (PR #1078)
- The interview knows its job, and ideas follow the meeting (talk direction TD2) (PR #1090): Job interviews now know the job. The coach across the table knows which job he's up for and that you're the head coach who'd hire him, and the ideas under the box follow what the meeting is for.
- The interview's scene names the job he's up for and where he works now. (PR #1090)
- He treats you as the head coach who would be his boss, not as a peer. (PR #1090)
- What he's after reads the job: calling plays, a raise to take it, a move for his family, bringing his own assistant. (PR #1090)
- Ideas follow the meeting: an interview asks about him, the job and his side of the ball. A discipline meeting asks about what he did. Every idea is in your own voice. (PR #1090)
- Group meetings GM2: the room asks from what's at stake, and your answer reaches every man who shares the question (PR #1088): Open the floor in a team meeting and your players now ask what is really on the room's mind, and your answer reaches every man who wanted to know.
- "Any questions?" gets real questions: whether a coach you took over is staying, how you'll run things, the NIL money, last week's loss, a teammate in trouble. (PR #1088)
- A captain or a senior stands up and asks for the men who share the question, never about his own money or job in front of the team. (PR #1088)
- Your answer counts for every man who shares the question; dodge it and each of them notices. (PR #1088)
- A question you leave open weighs on those men week by week until you answer it, in another meeting or one on one. (PR #1088)
- A line that starts with one player's name is said to him, not to his whole group. (PR #1088)
- Your part in an NCAA case (PR #1092): When a rule gets broken at your college, it's your call now. Your compliance director brings you what the office found, and when the NCAA comes you decide how your staff meets the investigators, what you tell them yourself and whether to fight the charges.
- Every choice that breaks a rule now says which rule, how serious it is and who would know. (PR #1092)
- Your compliance director brings you what the office found: report it, deal with it quietly, or sit on it. A cover-up that comes out is its own serious violation. (PR #1092)
- In an NCAA investigation you sit down with the investigator yourself, and your staff and players answer by who they are and what you told them. (PR #1092)
- Agree to the facts or contest them at a hearing. After a finding your athletic director decides your future, and you name who coaches your games while you're suspended. (PR #1092)
- A show-cause order ends your college job and keeps colleges away while it runs; high school and NFL jobs stay open. (PR #1092)
- Value tables measured again: FBS, FCS, NFL, HS on engine 76a0408 [skip ci]
- Look at: a home visit where the parents ask about the money, or a coordinator interview where you talk salary. (PR #1059) a one-on-one with a starter: tell him how many games he started and how he graded, then try the same line with the wrong number. (PR #1049) a call to a recruit you've offered. (PR #1058)
- Docs and tooling merged too, no game change: GAPS: the linebacker's flat slip of a climber (PR #1079); Docs: the voice filter fix's gaps and spec line (PR #1080); Docs: WA4 built (read-first 42, the queue, its gaps) (PR #1081); GAPS: a caller who doesn't hang up, a text of one line (PR #1082); Docs: WA4's speaks_to measured together with 11.2's rule (PR #1083); Docs: the return battle on the new contact, traced (PR #1085); and 5 more.

## 0.2.956 (11 Dec, shipped): kickers judged on their kicks (realism audit item 18) (PR #1045), custom promises PW4: world measure, and no burn before signing (PR #1037), a player's history on your first day: one line a meeting, and no old arrest as new (PR #1051), and 14 more
**TLDR:** 17 changes ship together. Kickers now live and die by their kicks: a bad season can cost a kicker his job, and a great one gets him paid. Rival coaches no longer get branded liars when a position coach leaves before a recruit has even signed. Plus 15 more below.
- Kickers judged on their kicks (realism audit item 18) (PR #1045): Kickers now live and die by their kicks: a bad season can cost a kicker his job, and a great one gets him paid.
- Clubs judge a kicker on his field goals and extra points against the league's make rate at each distance, not on his ratings alone. (PR #1045)
- Last season counts most, the season before a little, and a long season says more than a short one. (PR #1045)
- A kicker who misses too often can lose his job in the spring, and free agent kickers with good years get the calls. (PR #1045)
- Kicker careers end at more realistic ages, so new kickers break in more often. (PR #1045)
- Custom promises PW4: world measure, and no burn before signing (PR #1037): Rival coaches no longer get branded liars when a position coach leaves before a recruit has even signed.
- If a recruiter's position coach leaves before signing day, that pitch simply ends and the school loses its pull with the kid. (PR #1037)
- Only kids who signed feel burned when the coach they were promised leaves. (PR #1037)
- Head coaches' names on the recruiting trail now reflect promises they truly broke. (PR #1037)
- A player's history on your first day: one line a meeting, and no old arrest as new (PR #1051): A player's history now says what really happened in your first days in a new job. Your first team meeting shows once, by name, and trouble from before you arrived no longer lands on you as last night's arrest.
- Your first team meeting, team talks, position group meetings and leadership meetings each show once in a player's history, named for what they were. (PR #1051)
- A meeting you type no longer leaves a "talk with you" line for every sentence you said. (PR #1051)
- Trouble from before you took the job, or from a transfer's old school, no longer opens a new arrest and a discipline meeting on your first night. (PR #1051)
- Letting a coach go and asking a position coach to stay on a player show as what they were. (PR #1051)
- Looking into a coach shows what you learned (PR #1053): Looking into a coach now pays off: your read of him shows on his Ratings tab, and the people who know him tell you what they actually saw.
- Every read on a coach's Ratings tab shows its range and number again, so your film hours, calls and interviews show what you learned. (PR #1053)
- An honest read sounds like the person giving it: how he rates the coach, his best and worst side, and whether he wants to move up. (PR #1053)
- Each person gives you one honest read a year, and it counts once. (PR #1053)
- Home's crowd bar fills to the right share of seats. (PR #1053)
- A decision made in a talk is the meeting's own; no false "Still your call" lines (PR #1048): What you decide in a talk now counts as the decision itself. Fire a coach in the talk and he's gone, with no reminder left behind.
- Letting a coach go in his talk closes it. No "Still your call" line follows him into your inbox. (PR #1048)
- Interviewing a candidate no longer reads as a promise to hire him. He waits among your staff candidates until you make an offer. (PR #1048)
- A suspension, benching or dismissal said in a discipline talk is the ruling. (PR #1048)
- End a discipline talk without a ruling and the player is back at your door the next day, so no case gets lost. (PR #1048)
- The confirm card now sits above the button that ends the talk. (PR #1048)
- Group meetings GM1: one read, the meeting so far, the room's sounds and a summary (PR #1040): Team meetings now feel like a room. Each player shows where he stands after everything you've said so far, the room answers you out loud, and you get a summary of how it went when it ends.
- What the room shows and what "Heard as" says now always agree, and they say which way a line hit: fired up or stung. (PR #1040)
- Players sit by their position rooms with your leaders up front, and each one's badge follows the whole meeting, not just your last line. (PR #1040)
- Ask the room how they're feeling or if they're with you and they answer together, loud or scattered; a joke gets a laugh or groans. (PR #1040)
- When a second player speaks up, he heard what the first one said and backs him up or pushes back. (PR #1040)
- When the meeting ends you see who warmed to you, who cooled, your promises and the questions still open. (PR #1040)
- Late-game play calling: the score against the clock (realism audit item 11) (PR #1032): Coaches now manage the end of games like real ones: leaders grind the clock on the ground, and sides behind open up at the right time instead of panicking early.
- Teams protecting a two-score lead late run the ball far more, as real teams do. (PR #1032)
- Teams down big early in the fourth quarter start throwing sooner. (PR #1032)
- Teams down one score with a few minutes left no longer go pass-only; they stay balanced until the clock forces it. (PR #1032)
- Blowouts and comebacks read the quarter and the score together, so a deficit in the first quarter is played differently from one with ten minutes left. (PR #1032)
- The 24-team playoff measured on a world; no league games, no league title (PR #1036): Conference titles now go only to teams that played league games.
- A school left alone in a league by realignment no longer wins its title or an automatic bid. (PR #1036)
- Speed floors lift only kids the services rate (FBS classes lean on 2-stars, traced) (PR #1064): Recruiting stars follow the services' own rankings again: a fast kid's times lift his stars once the services rate him, not before.
- Three- and four-star lists hold the prospects schools chase, not track-fast kids few schools want. (PR #1064)
- Big-school classes now sign mostly three-stars and better, closer to real classes. (PR #1064)
- A burner nobody rates is still found through his offers and camps. (PR #1064)
- Design the program's bar and the hot seat (PR #1022): no summary in the PR
- Recruits catch a lie put inside a promise (talk arguments, the replays' fix) (PR #1061): Recruits now catch a lie even when you tuck it inside a promise, and a true point said that way counts for you.
- "I'm the only FBS school promising you a spot" is checked against his real offers, however you word it. (PR #1061)
- A fact you slip into a promise or a jab counts as a point on what he wants when it's true. (PR #1061)
- "Heard as" now says when he knows your claim is false. (PR #1061)
- Line up the fastest receiver on the deep route (fast receivers' deep targets) (PR #1057): Your fastest receiver now lines up where the play's deep route runs, so real speed earns real deep shots.
- On a deep shot, the staff moves its fastest wide receiver to the route that goes long. (PR #1057)
- A creative play caller does it more often, and more often the bigger the speed gap. (PR #1057)
- A receiver you promised shots always runs the deep route. (PR #1057)
- Your speed package burner now runs the deep route when he comes in on a shot. (PR #1057)
- Use the right pronouns for women: one he/she read everywhere (PR #1060): Women in the game now read as women. Mothers, athletic directors, presidents, support staff, reporters, donors, owners and agents get she and her on talk cards, in meetings, letters and pages.
- A talk with a woman reads "What she's after", and every Heard as line says her pride or her question. (PR #1060)
- Some athletic directors and agents are now women, about as many as in real life for the year. (PR #1060)
- Meetings with boosters, donors, owners and reporters describe a woman as a woman. (PR #1060)
- When a player's mother calls, she speaks as his mother, and the call names the same parent throughout. (PR #1060)
- The talk choices read "Tell it straight" and "Give something" for everyone. (PR #1060)
- Make coach searches read interest (PR #1047): Coaching searches now chase the coaches a job would truly appeal to, so winning head coaches at smaller schools get their shot at bigger jobs, as in real life.
- Athletic directors and NFL owners read whether a job is a step up for a coach before they call him. (PR #1047)
- A head coach at a bigger program isn't chased for a smaller job unless his seat is hot. (PR #1047)
- Head coaches winning at smaller schools and a level down, and top coordinators, fill the short lists for head jobs. (PR #1047)
- A school's own coordinators are always considered when its head job opens. (PR #1047)
- Your boss's talk of hotter names who'd take your job counts only coaches who'd see it as a step up. (PR #1047)
- The jam at the line: Press against Release, rep by rep (PR #1068): The fight at the line is real now. A press corner who wins knocks his man off his timing, and a receiver who beats press runs free, so a great release gets a receiver open and gets him the ball.
- Every pressed route starts with a hand fight at the snap: the corner's press, strength and feet against the receiver's release, feet and strength. (PR #1068)
- A corner who wins holds the receiver up and rides him through his break. (PR #1068)
- A receiver who wins leaves the corner off balance and a step behind. (PR #1068)
- Release is worth real targets and yards for an outside receiver now. (PR #1068)
- Film shows a pressed corner's strength, and a cover man's chase on every kick he chased. (PR #1068)
- Real grades in the academic report (PR #1065): Your academic support director now reports real grades: every college term is graded class by class, and the NCAA's progress rules decide who sits.
- The academic report lists a player only for his own record: a bad term, a failed class, a GPA under the line he needs, or the hours that sat him. (PR #1065)
- Players who pass under 6 hours in the fall miss the bowl and spring practice; the spring term decides the fall. (PR #1065)
- Summer school can rescue a player short on his GPA or his hours toward a degree, but not one who failed his spring term. (PR #1065)
- A player's GPA on his file and the study hall list now show his college transcript. (PR #1065)
- Blocks in space land by the man's path past the blocker (PR #1071): Blockers in the open field now get their hands on the man coming at them the way real blockers do, so screens, stalks and return walls hold up better.
- A receiver stalking a corner, a lineman climbing to a linebacker and a return team's wall land their blocks when the defender's path runs into them, even while they slide to stay in front. (PR #1071)
- A blocker who charges in out of control, or chases a man from behind, still whiffs more often. (PR #1071)
- Runs, screens and returns gain a little more after the first wave of blocks, at every level. (PR #1071)
- Look at: the kickers on the free agent list each spring, and who your rivals bring in after a bad year. (PR #1045) Recruiting (PR #1037) a player's "Your read" after your first team meeting in a new job. (PR #1051)
- Docs and tooling merged too, no game change: NR6 shared docs: CLAUDE.md, queue row, gaps (PR #1041); Leverage LV3/LV4 docs: read-first entry, queue rows, decisions and gaps (PR #1039); Talk arguments: the real-model replays and ear audit (docs) (PR #1052); PW2 shared docs: the project guide, the gaps and the queue (PR #1044); Kick return blocks as a battle: trace notes (audit item 11, stopped) (PR #1056); January room measured on a full-size world (PR #1054); and 13 more.

## 0.2.939 (11 Dec, shipped): rank coach standing words by place (PR #1034)
**TLDR:** Coaches' standing now reads like the real trade: only a handful of men are called one of the best in the game, and everyone else is placed by where he ranks among the men at his job.
- Only the top 5 head coaches and 10 coordinators a side across FBS and the NFL, and the top 5 coaches of each position room, are called "One of the best in the game". (PR #1034)
- Everyone else reads by where he ranks: highly regarded, well regarded, respected, little known or unproven. (PR #1034)
- At a high school, your state's best coaches read "One of the best in Texas high school football" (in your state's name), and men from above are read as the trade reads them. (PR #1034)
- A coach's page and your profile say whose view it is, such as "among FBS and NFL head coaches". (PR #1034)
- Every screen and talk uses the same words, from your staff to hiring and "How the world reads you" at setup. (PR #1034)
- Look at: your staff page, then a rival head coach's page. (PR #1034)

## 0.2.938 (11 Dec, shipped): give your boss the leverage read (leverage lane LV5) (PR #974), the offer bar as a smooth fall: a coach near the bar leans (PR #1017), custom promises PW4: AI staffs and people asking, on the catalogue (PR #1021), and 8 more
**TLDR:** 11 changes ship together. Your athletic director, owner or principal now talks to you from where he really stands: after two poor seasons on a hot seat he holds the cards, and after a title with other schools calling, you do. Coaches weigh a job offer the way real ones do: a move that is close to even is now a lean, not a hard no. Plus 9 more below.
- Give your boss the leverage read (leverage lane LV5) (PR #974): Your athletic director, owner or principal now talks to you from where he really stands: after two poor seasons on a hot seat he holds the cards, and after a title with other schools calling, you do.
- Your boss weighs your record against what your roster should win, your hot seat, the names he could hire instead and what firing you would cost. (PR #974)
- Offers from other schools and your name on the market strengthen your hand with him. (PR #974)
- He respects you as the head coach he hired, or found here, and stays direct without talking down to you. (PR #974)
- Your hand moves his answer when you ask for money, and he won't extend you while your job is on the line. (PR #974)
- The offer bar as a smooth fall: a coach near the bar leans (PR #1017): Coaches weigh a job offer the way real ones do: a move that is close to even is now a lean, not a hard no.
- A coach near the line between staying and going can still take the job, and one just over it can still stay. (PR #1017)
- A small thing, like his family or his roots, now tips his answer a little instead of deciding it outright. (PR #1017)
- A few more coaches change jobs on their own each winter. (PR #1017)
- Custom promises PW4: AI staffs and people asking, on the catalogue (PR #1021): Rival coaches now sell recruits on more than playing time, and your own players ask you straight out when they're worried about their coach or a new man at their spot.
- A recruit who cares most about his development can hear from a rival that his position coach is staying. (PR #1021)
- If that coach leaves, the rival's word is broken: the kid turns on that school, or heads for the portal once he's there. (PR #1021)
- Your players may ask in a one-on-one if their position coach is staying, or if you're bringing in another man at their spot. (PR #1021)
- Give your word and it becomes a promise he holds you to, checked on what really happens. (PR #1021)
- The 24-team College Football Playoff from 2027 (PR #1028): The College Football Playoff grows to 24 teams from the 2027 season, as the real one does. Power 4 champions are crowned without title games, and a Group of 6 contender can skip its title game to protect its place.
- From 2027 the four Power 4 champions, the best Group of 6 champion and 19 at-large teams make the field, seeded straight by the committee. (PR #1028)
- Seeds 1 to 8 get a bye; seeds 9 to 16 host the first round on campus, and the first two rounds have their own Thursday-to-Saturday dates. (PR #1028)
- The SEC, Big Ten, Big 12 and ACC no longer play title games: champions come from each league's tiebreaks, and teams level at the top share the title. (PR #1028)
- Group of 6 leagues keep their title games on the last Saturday. If your team is in one and ranked, your chief of staff asks whether to play or sit it out. (PR #1028)
- Army-Navy and the Heisman move to the first Saturday of December, and Selection Day to the day after the regular season. (PR #1028)
- Leverage on negotiation calls: agents and GMs read where they stand (lane LV6) (PR #977): Agents and other teams' GMs now negotiate from where they really stand: an agent whose number the market backs holds firm, one whose client has no other suitors comes down, and a GM who needs to move a player says so.
- An agent knows his client's real market: the clubs that would bid, an offer on the table, your franchise tag and its deadline, your depth and your cap room. (PR #977)
- A GM knows why he'd move a player, what his club needs, his cap, your clubs' past trades and how close the trade deadline is. (PR #977)
- Telling an agent "nobody pays him that" lands when the market agrees and costs you nothing; when the market backs him, it's only a doubt. (PR #977)
- Players who handle their own deals talk the same way, in their own words. (PR #977)
- Recruits, transfers and their parents talk from their real hand (leverage lanes LV3 and LV4) (PR #1013): Recruits, transfers and their parents now talk from where they really stand: an unranked kid with no offers wants yours, and a five-star with bigger offers takes his time.
- A recruit's stars, rank, offers, visits and top schools shape how he talks with you. (PR #1013)
- Your commits at his spot and signing day coming up change what he holds. (PR #1013)
- Parents speak for their son in their own words, and say who has the last word at home. (PR #1013)
- An honest read of an unproven kid's game lands as fair, not as a slight. (PR #1013)
- Punt return men hold up and run with their man (audit item 11, field position) (PR #1031): Punt returns now play out like real ones: your return team holds up the coverage and runs down with it, so a good return unit springs its returner.
- Punt returners gain about two more yards a return, with more big returns. (PR #1031)
- A fast, well-matched return unit beats a slower coverage team more often. (PR #1031)
- Field position after a punt is closer to real football. (PR #1031)
- Let 7v7 directors and trainers send their sheets from anywhere (national recruiting NR6) (PR #1004): 7v7 directors and private trainers from anywhere in the country now send you their kids' names and tape, and your recruiting staff digs through it for the ones worth a look.
- A director or trainer who knows your staff sends his roster twice a year, wherever he is. (PR #1004)
- He pushes his best kids now; one who really trusts you tells you about the raw one he believes in, and why. (PR #1004)
- Your recruiting staff watches the rest of the tape and flags the best of what he didn't push. (PR #1004)
- Every name worth it lands on your leads with who told you. (PR #1004)
- National recruiting NR2: the national power schools (PR #1006): The national powerhouses like IMG Academy and Mater Dei now play their real part in recruiting: your staff stops there in the spring, and a good word from there spreads to the states their kids came from.
- Your coordinator can plan a spring day at a far national powerhouse, where one of your coaches sees a dozen of its prospects. (PR #1006)
- Their head coaches know dozens of programs, so getting close to them takes far longer than at a normal school. (PR #1006)
- A coach's card says how many programs he knows and since when you're one of them. (PR #1006)
- Good news from a national powerhouse now reaches the home areas of its players. (PR #1006)
- Promises in your own words read from a typed line (custom promises PW2) (PR #1014): Promises you type in a talk now hold you to what you actually said, and the game tells you plainly when it can't.
- Promise that a coach stays, that you won't sign another player at his spot, or that he'll run with the first team: the game now holds you to exactly that. (PR #1014)
- "We'll take care of him" counts as your word, and going plainly against it later costs you. (PR #1014)
- If you promise something the game can't track, like a jersey number, "Heard as" tells you, and it stays just talk. (PR #1014)
- These promises go on your promises ledger with your own words beside them. (PR #1014)
- Push a commitment by the staff's grade, not his stars (PR #1018): Rival staffs that make room for a January transfer now let go of the recruit they truly rate lowest, not simply the one with the fewest stars.
- A staff weighs its own read of each commitment, so an unrated kid is no longer the first to go. (PR #1018)
- A commitment is let go only when the staff rates him well below the rest of his class. (PR #1018)
- Small-college classes keep far more of their unrated signees through the winter. (PR #1018)
- Look at: ask your athletic director for an extension after a losing season, then after a winning one. (PR #974) the coaching moves in the news after the season. (PR #1017) a one-on-one with a player whose position coach is drawing interest from other schools. (PR #1021)
- Docs and tooling merged too, no game change: Leverage LV7 docs: queue row, read-first entry, decisions and gaps (PR #1023); Trace how the two sides share possessions and the field (audit item 11) (PR #1025); Docs: your boss's leverage (lane LV5) in the queue, CLAUDE.md, decisions and gaps (PR #1029); Docs: the offer bar lane leaves the agreed list and GAPS (PR #1030); Trace why too many NFL drives score (audit item 11) (PR #1027); NR4 shared docs: the project guide, the queue and the gaps (PR #1015); and 1 more.

## 0.2.927 (11 Dec, shipped): leverage for everyone else in talks (lane LV9) (PR #973), junior college and prep school coaches call about their movers (national recruiting NR4) (PR #1007), NFL kickoff field position at real 2025 (audit item 11) (PR #993), and 5 more
**TLDR:** 8 changes ship together. Everyone you talk to now knows where they stand, not just your coordinators. A graduate assistant keeps his head down, a coach out of work owns his record to land the job, and an official won't be argued off his call. Junior college and prep school coaches now call you about their kids moving up, from anywhere in the country. Take their kids and play them, and they call you first. Plus 6 more below.
- Leverage for everyone else in talks (lane LV9) (PR #973): Everyone you talk to now knows where they stand, not just your coordinators. A graduate assistant keeps his head down, a coach out of work owns his record to land the job, and an official won't be argued off his call.
- Graduate assistants, analysts and your support staff weigh their own position before they ask you for anything. (PR #973)
- Coaches you interview know whether they need the job or the job needs them, and talk that way. (PR #973)
- High school coaches, a recruit's trainer and feeder coaches know what their players are worth to you. (PR #973)
- Draft prospects read where the boards have them: press a late pick on his flaws at the combine and it hits home. (PR #973)
- Officials and compliance speak for the rules, and everyone keeps the respect a head coach gets. (PR #973)
- Junior college and prep school coaches call about their movers (national recruiting NR4) (PR #1007): Junior college and prep school coaches now call you about their kids moving up, from anywhere in the country. Take their kids and play them, and they call you first.
- A junior college or prep coach who knows your staff calls in the fall and winter with the kids he has ready to move up. (PR #1007)
- The staffs he trusts with his kids hear first, and hear about the raw ones who still need developing. (PR #1007)
- Having one of his kids on your roster, playing, makes him know you. (PR #1007)
- Watching a junior college kid's game brings his coach's list, as a high school visit does. (PR #1007)
- NFL kickoff field position at real 2025 (audit item 11) (PR #993): NFL kickoffs now play like the real 2025 dynamic kickoff, so a score no longer hands the other side a short field and upsets come about as often as they really do.
- Kickers drop the ball near the goal line the way real ones do, and some carry into the end zone for a touchback. (PR #993)
- Coverage players work off blocks to make the tackle, so returns end around the 28 to 31 instead of near midfield. (PR #993)
- Teams kick away only from a truly dangerous returner. (PR #993)
- A returner pushed out of bounds no longer shows as a kick out of bounds. (PR #993)
- National recruiting NR8: the national convention and clinics (PR #1005): Coaches' gatherings now reach past your state: a big name's clinic draws coaches from states away, and the national convention and out-of-state clinics put you in front of high school coaches from where the talent is.
- Your spring clinic fills by your program's name and yours, not a 400-mile ring. (PR #1005)
- At the national coaches' convention you spend an hour in the hallway with high school coaches from every state, your old players and assistants first, and come away with their lists. (PR #1005)
- The March clinic trip lets you pick where to speak among the three states your map reads best, and meet that state's coaches. (PR #1005)
- The national convention moves to mid-February from 2027, as it really does. (PR #1005)
- Boosters talk from their real hand (leverage lane LV7) (PR #970): Boosters now talk from where they really stand. The program's biggest giver, with the athletic director's ear while your seat is hot, presses you; a small giver whose coach is winning asks politely.
- A booster weighs what he has given, your record since you took over and whether you've kept your word to him. (PR #970)
- His share of the collective's money, a pledge still to come and the building drive count, and so do other donors who give on his level. (PR #970)
- A hot seat makes his ear with the people above you count; a winning record takes it away. (PR #970)
- Pushing back on a booster with little standing now hits home instead of costing you his trust. (PR #970)
- Boosters respect you as head coach and never tell you how to coach. (PR #970)
- Give each Group of 5 and FCS university its own support for athletics (logic lane L2) (PR #991): Group of 5 and FCS athletic departments now spend like real ones: each university backs its program by its own choice, so some run lean while others spend two or three times as much.
- Each Group of 5 and FCS university gives its athletic department its own yearly sum, generous at some schools and tight at others. (PR #991)
- A department spends what it earns plus what its university gives, so budgets spread out instead of bunching at one figure. (PR #991)
- The bigger budgets reach a school's support staff pay, its analysts and how its boss reads his money. (PR #991)
- A ghost transfer fine is a fifth of football's own spending, no longer counting the university's money. (PR #991)
- Route running beats zone: the zone read reads the route runner (PR #1010): Sharp route runners now get open against zone coverage too, not just against man. A receiver who sells his stem and snaps his break leaves zone defenders a step late.
- Zone defenders now react to how well a receiver runs his route, underneath and deep. (PR #1010)
- Good route runners find more room against zone and gain more yards a route. (PR #1010)
- Deep defenders can be fooled by a stem that sells the deep ball. (PR #1010)
- A typical receiver against a typical defender plays as before. (PR #1010)
- Keep class places open for the January window (PR #986): Other schools now plan their classes around the transfer portal, the way real staffs do. They keep a few places for January transfers, but never pass on a recruit who is better than the transfer they'd get.
- AI schools keep places at a position for the transfers that will replace the players they expect to lose in the January window. (PR #986)
- A recruit still gets one of those places when his staff rates him at least as good as the transfer it would take there. (PR #986)
- Places no transfer fills open again for the class on February's signing day. (PR #986)
- Expect smaller high school classes at many schools and more transfers moving in January. (PR #986)
- Look at: interview a coach who's out of work for a coordinator job and ask him about his last stop. (PR #973) your desk from September, and the leads marked "a call from his junior college or prep coach". (PR #1007) drive starts after kickoffs in an NFL game's play log. (PR #993)
- Docs and tooling merged too, no game change: WA1's shared docs: the project guide, the gaps and the queue (PR #1009); Leverage lane LV9 merged: project guide, queue, decisions and gaps (PR #1012); PW3 shared docs: the project guide, the gaps and the queue (PR #1008); Record Cain's yeses on the January portal proposals (PR #1011); Trial world checks start only by hand (PR #1002); Infractions IF4's shared docs: gaps, read-first entry, queue (PR #1003); and 4 more.

## 0.2.918 (11 Dec, shipped): infractions lane IF3: who knows, and who tells (PR #961), show the unlock: who sprang the long runs and who drew the doubles (DL12) (PR #956), coach life CL7 measured: AI coaches' families and moves to another state (PR #942), and 18 more
**TLDR:** 21 changes ship together. Rule-breaking in the world now comes out the way it really does: through the people who know. A booster who feels cheated, a former assistant with a grudge or a reporter can bring a program down. Your locker room now shows what each unit opens up for the others: who springs your back's long runs and whose double teams free up your pass rush. Plus 19 more below.
- Infractions lane IF3: who knows, and who tells (PR #961): Rule-breaking in the world now comes out the way it really does: through the people who know. A booster who feels cheated, a former assistant with a grudge or a reporter can bring a program down.
- Everyone who knows about a broken rule keeps it or tells, by their character and where they stand now. (PR #961)
- Former staff with a grudge, players who transferred out and boosters who were cut off talk the most. (PR #961)
- Reporters break stories about serious violations at big programs and NFL clubs in the news. (PR #961)
- NCAA penalty stories now say how the case came out. (PR #961)
- A ghost transfer from 2026 on is always found, because it's on the portal's record. (PR #961)
- Show the unlock: who sprang the long runs and who drew the doubles (DL12) (PR #956): Your locker room now shows what each unit opens up for the others: who springs your back's long runs and whose double teams free up your pass rush.
- Each position room on the locker room's Groups tab has a line on this season: the long runs its blockers sprang, or the man doubled most and the teammate who won one-on-one while he was. (PR #956)
- Linemen, tight ends, receivers and backs show on their Data cards the runs of 10 and 20 yards or more they sprang. (PR #956)
- Pass rushers show how often they drew a double team or a chip, and how they rushed when a teammate drew the double. (PR #956)
- Every new number explains itself in the glossary. (PR #956)
- Coach life CL7 measured: AI coaches' families and moves to another state (PR #942): no summary in the PR
- National recruiting NR7: the kids who reach out to you (PR #969): Kids from all over now send your college staff their film every week, and your recruiting staff sorts it for you, so an unknown kid three states away can land on your desk.
- High school kids who hope to play in college send you their tape by email, message or mail, more the bigger your name, most of all in the winter. (PR #969)
- Every Monday your recruiting staff skims the pile, watches the best tapes in full and flags the few worth your time at your level. (PR #969)
- Flagged kids go on your leads and come to you in one letter: how the film came, his size, his forty and why your staff likes him. (PR #969)
- Tell your staff to sort for the best player now or for what a kid will become. (PR #969)
- NFL champions repeat too often: traced to a game's luck and the kickoff (L1) (PR #967): no summary in the PR
- Give the press the leverage read (lane LV8) (PR #965): Reporters now know where they stand with you. At the podium you can see who needs your door and who has the story with or without you.
- When a reporter holds the cards or needs you, the read under the question says so, with the reasons. (PR #965)
- A hot story, a national outlet, sources inside your building, your hot seat and a losing record all strengthen a reporter's hand. (PR #965)
- Winning, an open door he could lose and a beat that lives on your access weaken it. (PR #965)
- A no-comment no longer cools a story when the reporter asking has it with or without you: "declined to comment" runs in it. (PR #965)
- Pass interference reads whether the defender found the ball (realism audit item 16) (PR #927): Defensive pass interference is called at a realistic rate again, so drives have to be earned rather than handed over by flags.
- A defender who has turned and found the ball now plays through the receiver's hands, and is flagged far less than one who never looked back. (PR #927)
- Pass interference flags in the pros fall from more than one a team game to about one every two games, close to real. (PR #927)
- College scoring comes down to its real level. (PR #927)
- Your players from away bring names from home (national recruiting NR5) (PR #968): Your players from out of state now bring you names from back home. A kid from his old school, his 7v7 team or his own little brother can land on your leads with his reasons.
- When your players come back from the holiday break and from the May break, the ones who trust your staff tell you about kids back home. (PR #968)
- How much they tell you depends on how close they are with your coaches and how happy they are with you. (PR #968)
- Each name comes with who said it, how sure he is and why he thinks the kid will be more than his film shows. (PR #968)
- A player who named a kid early gets to say "told you so" when the kid breaks out. (PR #968)
- Plans that land later ask when you file them (UI lane L6) (PR #959): The plans you file now ask first and tell you exactly when they land, from the cut to 53 and waiver claims to fifth-year options, offer sheets and your NIL numbers. Try ticking players for the cut and see the day and hour it happens.
- Every plan's question says what happens when it lands, the day and hour, any promise it would break, and that you can change it until then. (PR #959)
- Keeping a player, handing a call back to your staff or protecting a squad player still happens on the click, and the note says when it takes hold. (PR #959)
- An offer sheet's match deadline shows the real day the league settles it. (PR #959)
- Signing a college player to a multi-year NIL deal asks first, since it can't be taken back. (PR #959)
- Ticking several players for the cut asks once for all of them. (PR #959)
- Bonds: let go of Just met bonds once a player and coach part (PR #938): Saves keep less in memory: a player forgets a coach he barely knew once they go separate ways.
- A bond that never got past "Just met" is let go the summer after a player and coach part. (PR #938)
- If they work together again later, they start fresh. (PR #938)
- Bonds that grew to "Knows you" or closer are kept for life, fading slowly as before. (PR #938)
- Your coaching tree calls you from anywhere (national recruiting NR3) (PR #966): Your old players and the coaches you trained now call you about kids from wherever they coach in the country, and your coaching tree grows by itself.
- A former player or assistant who coaches high school anywhere calls you first about the kids at his school who fit your level, and tells you why a raw one will be more. (PR #966)
- Each call lands in your inbox with who he is to you and where he coaches now. (PR #966)
- Players you coached who go into coaching join your coaching tree, with a note in your weekly recruiting digest. (PR #966)
- Your coaching tree stays in touch: those ties no longer fade to strangers over time. (PR #966)
- Your staff's map reads where the talent is (national recruiting NR1) (PR #971): Your recruiting coordinator now plans your staff's map by where the talent is and how much it wants your program, not only where you already recruit. Big far metros full of players get a coach on a plane in the spring.
- The staff map weighs each area's talent at the positions your class needs against your pull there: your name, the distance and your ties. (PR #971)
- A far area can make the map where you have no history, as long as the week's travel money can fly a coach there. (PR #971)
- In the spring a coach flies to a big far metro for a three-day trip, and the Monday letter says why. (PR #971)
- News about good prospects now reaches you from any area your coaches worked this year, and from places where you found a kid. (PR #971)
- Coach standing reads the résumé: a state champion is the best in his state, not in the game (PR #953): A coach's standing now says where he earned it: a state champion high school coach is the best in his state, not in the game, and big programs hire the men their own game knows.
- Standing is one scale for the whole profession: winning at a high school or a small college counts, but for less than the same winning at FBS or in the NFL. (PR #953)
- High school legends no longer walk into SEC coordinator jobs as "one of the best in the game"; the rare one who moves up is read as what he is. (PR #953)
- High schools and small colleges still see their own best coaches as the best when they hire, pay and keep them, and so does your staff page when you coach there. (PR #953)
- Saved careers move onto the new scale when they load. (PR #953)
- Quarterbacks check down in rhythm (PR #987): Quarterbacks now check the ball down to the back underneath in rhythm, the way real passers do, so a covered first read no longer means a long hold and backs who catch get their touches.
- When his first read is covered, the quarterback sees the outlet underneath from his second look on. (PR #987)
- Checkdowns come at about the real time, just under three seconds, and land mostly with the backs. (PR #987)
- A gunslinger still hunts for the bigger play first; a careful passer takes the easy throw sooner. (PR #987)
- Yards an attempt and scoring come down a little toward real. (PR #987)
- Your players get the leverage read in talks (leverage LV2) (PR #976): Your players now know where they stand when you talk to them. A backup with poor film talks like one, and a fair word about his film lands without costing his trust.
- In live talks a player weighs what he holds: his place on the depth chart, his film against a typical starter's, the portal and the draft. (PR #976)
- A player with a weak hand doesn't make demands or threaten to leave; a starter with strong film keeps his ground. (PR #976)
- Calling a player out on his own poor numbers hits home and costs no trust. (PR #976)
- A player told he isn't in your plans cares less about money and more about his place. (PR #976)
- National reach (NR15, DL6): the before read on a full-size world against real (PR #964): no summary in the PR
- Let the draft read the coaches' calls (logic lane L4, the draft) (PR #979): NFL front offices now draft for the jobs their coaches want filled. A club whose coaches want a man brought in over a fading starter goes after that position, and the pick's reason says so.
- Before the draft every club's coaches say who they would bring a man in over and who they would release. (PR #979)
- The further short of their standard a starter falls, the bigger the need. A backup counts half, and a head coach with the final say counts for more. (PR #979)
- Each man a club drafts at a position fills one of those jobs, so clubs don't stack picks on one spot. (PR #979)
- Pick reasons name the man: "their coaches wanted a man over …". (PR #979)
- Infractions IF4: the compliance office teaches, watches and reports (PR #985): Every college and NFL club now has a real compliance office, and your director of compliance is its head.
- Each school's office has a director and staff sized by its level and budget, and they change over the years. (PR #985)
- A stronger office means fewer slips by the staff and catches more of them. (PR #985)
- Small slips are reported right away; bigger ones go to the head coach, who may report them or hide them, and hiding one is its own violation. (PR #985)
- Built promises on the catalogue, the college money promise kept (custom promises PW3) (PR #975): Promising a college player more money now means something: if the school pays him more next season, he sees you kept your word.
- A money promise to a college player is judged on what the school pays him in the next money year, not on a pro contract he can't sign. (PR #975)
- Keep it and his trust in you grows, as with any kept promise. Before, it always counted as broken. (PR #975)
- Your promises ledger shows the pay you promised and the day it's judged. (PR #975)
- Talks that weigh what you say: the weighing for a recruit's talks (lane WA1) (PR #952): Recruits now weigh what you actually tell them. A true argument about his offers, his ranking or how you play young players counts toward what he wants, and a stretch he can see through costs you.
- What you tell a recruit about his offers, his ranking, his stats and your young players is checked against what he knows. (PR #952)
- A true point counts in full when he can check it, and by how much he trusts you when he can't. (PR #952)
- A dig at his family costs you trust beside your point, never in place of it. (PR #952)
- His reply says why: whether he believes you, how far it moved him and what he still needs to hear. (PR #952)
- A family call now says what changed, and a recruit who calls you himself does all the talking. (PR #952)
- In-state searches: college searches call and weigh coaches who know their state (PR #994): Coaching searches now look close to home: schools call the coaches their own state knows, and men with recruiting ties in the state get a real edge.
- Head and coordinator searches put the best-known coaches in the state on their list. (PR #994)
- A coach who works in the state or recruits its high schools rates higher with its schools. (PR #994)
- In-state moves, like a Baylor assistant taking the Texas Tech job, now happen about as often as in real life. (PR #994)
- Look at: the news feed for "Reports:" stories, and how each NCAA penalty came out. (PR #961) the locker room's Groups tab after a few games, then your best edge rusher's Data tab, "Double teams". (PR #956) Scouting, the department's Kids who reach out tab. (PR #969)
- Docs and tooling merged too, no game change: Measure the January portal fixes (PRs 848 and 852) on a full-size world (PR #963); Infractions IF3's shared docs: gaps, read-first entry, queue (PR #978); Trace why sitting head coaches rarely move (PR #980); NR7 shared docs: the project guide, the gaps and the queue (PR #982); Receiver separation leftovers: three causes traced, height tried twice and stopped (PR #984); LV8 leaves the agreed-not-built queue; the press's leverage gaps (PR #983); and 13 more.

## 0.2.896 (10 Dec, shipped): leverage and respect in talks: a coach on your staff reads where he stands (lane LV1) (PR #957), zone defenders draw holds and illegal contact too (engine gaps item 23) (PR #910), hold new staff hires for the new head coach (PR #950), and 2 more
**TLDR:** 5 changes ship together. The coaches on your staff now know where they stand when you sit down with them. A coordinator coming off a bad season owns his numbers instead of arguing, and everyone talks to you with the respect a head coach gets. Zone defenders now grab, shove and get flagged like real ones, so the flags you see on pass plays come from every coverage, not just man. Plus 3 more below.
- Leverage and respect in talks: a coach on your staff reads where he stands (lane LV1) (PR #957): The coaches on your staff now know where they stand when you sit down with them. A coordinator coming off a bad season owns his numbers instead of arguing, and everyone talks to you with the respect a head coach gets.
- A coach on your staff weighs his own hand before a talk: his record against what this level expects, whether his deal is ending, whether anyone else wants him and who decides his future. (PR #957)
- Press him on his numbers when they're bad and it hits home: he owns it, and asking costs you no trust. (PR #957)
- A coach with a weak hand asks for nothing and will take a smaller deal to keep his job. One with a strong record still pushes back. (PR #957)
- Respect for you as head coach runs through every talk, in each person's own way, and wears thin only when the relationship has turned nasty. (PR #957)
- Zone defenders draw holds and illegal contact too (engine gaps item 23) (PR #910): Zone defenders now grab, shove and get flagged like real ones, so the flags you see on pass plays come from every coverage, not just man.
- A hook or flat defender can be flagged for holding a crosser or for illegal contact past 5 yards. (PR #910)
- Man coverage draws about half as many flags as before, at the real rate. (PR #910)
- Defensive holding on passes now sits near the NFL's real count whatever coverages a team likes. (PR #910)
- Hold new staff hires for the new head coach (PR #950): Take over a program and its staff jobs wait for you: the school no longer hires coordinators for you in the weeks before you arrive.
- A school that changes head coach leaves its open staff jobs to the new head coach, as real schools do. (PR #950)
- When you start, anyone the school brought in after its last game is gone, and those jobs are yours to fill. (PR #950)
- The coaches who worked last season stay until you decide on them in your first meetings. (PR #950)
- Your first day's note lists the open jobs on your staff. (PR #950)
- Credit that lands: the developer record and the finder's first call (developer's loop DL9) (PR #958): Finding kids nobody else wanted now builds your name. Coaches call you first about their raw kids, and recruits who were overlooked see who turns players like them into draft picks.
- When one of your finds blooms, his high school coach tells the coaches around him that you believed first. (PR #958)
- Coaches who know you call you first about their overlooked kids once you have a name for finding them. (PR #958)
- Your pitch on your draft picks at a recruit's position now says how many came in with three stars or fewer, and how many had no other offer. (PR #958)
- Schools with a record of drafting low-rated kids at a position pull harder on recruits like them. (PR #958)
- The press writes up the program that keeps finding overlooked kids the day after the draft. (PR #958)
- Promises in your own words (custom promises PW1) (PR #954): You can now give your word in your own terms: pick what you promise from what the game really tracks, see how it will be judged, and live with what happens when it breaks.
- In any meeting with a player or one of your coaches, "Give your word" builds a promise on his place, his snaps, his scholarship, your staff, your system, your signings and more, with your own words beside it. (PR #954)
- A card shows how each promise is judged, whether he can see it, how your staff thinks he takes it and what breaking it would cost. (PR #954)
- Vague words count now: "we'll take care of him" breaks if you cut him, trade him, cut his pay or take his scholarship. (PR #954)
- A broken promise is weighed by the reasons each person sees: his family can accept a cut after his trouble even when he doesn't, and you can tell them why first. (PR #954)
- Cuts, trades, signings, firings and new jobs now warn you on their confirm when they would break your word. (PR #954)
- Look at: meet a holdover coordinator after a losing season and ask him to justify his numbers. (PR #957) the penalties on a zone-heavy defense's pass plays in a box score. (PR #910) a new career's first morning, then the staff screen. (PR #950)
- Docs and tooling merged too, no game change: L4 spring releases leave the agreed-not-built queue (PR #962).

## 0.2.891 (10 Dec, shipped): NFL front offices hear their coaches before free agency (logic lane L4) (PR #949)
**TLDR:** NFL clubs now listen to their coaches before free agency. Veterans the staff won't keep are released in the spring, so more real names reach the market when the league year opens.
- Clubs release the men their coaches have moved on from before free agency, when letting him go frees real cap room. (PR #949)
- Cheap depth players stay through camp and face the August cut, as on real clubs. (PR #949)
- Clubs no longer restructure a deal to find room for a man they plan to release. (PR #949)
- Cap cuts count room the way the offseason books do, so clubs clear what they need. (PR #949)
- Every club makes its spring and cutdown calls on the same morning, against the same league. (PR #949)
- Look at: the free agents on the day the league year opens. (PR #949)

## 0.2.890 (10 Dec, shipped): backs' yards after contact: the back's own skill counts in the tackle fight (PR #944), people name the projection (developer's loop lane DL1) (PR #955)
**TLDR:** 2 changes ship together. Running backs now win their fights after contact on their own legs, balance and power. A tough back breaks tackles week after week, whoever blocks for him. The people on your ground now tell you about the kid who will be good, not only the kid who is good today, and they tell you why.
- Backs' yards after contact: the back's own skill counts in the tackle fight (PR #944): Running backs now win their fights after contact on their own legs, balance and power. A tough back breaks tackles week after week, whoever blocks for him.
- A back's yards after first contact now depend on his own leg drive, balance, strength and elusiveness as much as on the tackler's skill. (PR #944)
- Backs who break tackles keep breaking them from game to game, as real ones do. (PR #944)
- Receivers and returners fight the same way after the catch, so a strong, balanced receiver gains more after it. (PR #944)
- People name the projection (developer's loop lane DL1) (PR #955): The people on your ground now tell you about the kid who will be good, not only the kid who is good today, and they tell you why.
- A high school coach, trainer or 7v7 man can put a raw kid on his list for what he'll become, and says why: he grew two inches, his frame will carry more, he barely played, he's new to the spot, he runs track. (PR #955)
- Their word on these kids settles years later, and your staff tells you who was right. (PR #955)
- The kids you notice in a weight room or at your camp's stations now include the ones still growing into themselves. (PR #955)
- NFL area scouts now flag the senior who'll be a better player at 24 than he is today. (PR #955)
- Look at: your backs' yards after contact and broken tackles in the season stats, against a back of the same overall without his leg drive. (PR #944) a coach's list on a school visit, and the "A projection" tag on a lead card. (PR #955)
- Docs and tooling merged too, no game change: Backs' yards after contact leaves the agreed-not-built queue (PR #960).

## 0.2.888 (10 Dec, shipped): mentoring day lane CD2: the check-in (PR #934), NFL front offices read their coaches' calls at the cutdown (logic lane L4) (PR #930), prestige drift: past facilities read at 2025's level (logic lane L2) (PR #935), and 10 more
**TLDR:** 13 changes ship together. The people in your building are now people you can stop for: a quick word with a player where you are costs none of your week's talk hours and slowly builds the bond. NFL front offices now listen to their coaches at the cutdown, so who makes the 53 reflects what the position coaches see, not only the GM's desk. Plus 11 more below.
- Mentoring day lane CD2: the check-in (PR #934): The people in your building are now people you can stop for: a quick word with a player where you are costs none of your week's talk hours and slowly builds the bond.
- Stopping for a moment at a stop opens a short talk on the spot, up to four lines, at no talk hour. (PR #934)
- A check-in counts toward his bond, and showing up when something hard happened to him counts as being there. (PR #934)
- A word about class can lift a struggling student's grades a little each term. (PR #934)
- Players close to you drop by your office just to talk, and a player you keep walking past while you stop for his teammates slowly loses trust. (PR #934)
- NFL front offices read their coaches' calls at the cutdown (logic lane L4) (PR #930): NFL front offices now listen to their coaches at the cutdown, so who makes the 53 reflects what the position coaches see, not only the GM's desk.
- Every club's coaches give their calls before the cutdown, and a man they'd release is more likely to go. (PR #930)
- Where the head coach has the final say, his staff's word counts for more. (PR #930)
- Your staff's suggested cut now matches the calls your coaches gave you in the cutdown meeting. (PR #930)
- Prestige drift: past facilities read at 2025's level (logic lane L2) (PR #935): College programs' standing now holds steady through the world's history instead of creeping up, so the names you inherit in 2026 grew the way real ones did.
- A school's facilities in past seasons are judged against the buildings of their own day. (PR #935)
- Program prestige no longer rises across the whole country over the history. (PR #935)
- The present day's facilities and prestige are unchanged. (PR #935)
- One stored hot seat for every head coach at every level (PR #921): A coach's hot seat is now one thing the whole world agrees on, at every level. When your boss puts you on it you hear it first, and the press, your players and recruits all ask about the same seat.
- College athletic directors and high school principals now put a head coach on the hot seat in public before they can fire him during the season, as NFL owners do. (PR #921)
- A coach kept after a close call starts the next season on the hot seat; one his boss backs is safe. (PR #921)
- The press, players, recruits, the news and the stories only talk about a seat that is really hot. (PR #921)
- An owner's patience is one trait: the same owner judges his coach and his general manager the same way. (PR #921)
- Feed the best receiver at the real share (realism audit item 8) (PR #936): Star receivers now get the ball like real ones. A team's best target draws his real share of the throws, so true number one receivers put up the seasons they should.
- The quarterback looks to his best receiver first as often as real offenses do. (PR #936)
- Each receiver, tight end and back is judged against the men in his own league, so a tight end is no longer the go-to target more often than in real football. (PR #936)
- Top receivers' yards and catches now lead their team by real margins. (PR #936)
- Record C15's paid exits as infractions (IF1 follow-up) (PR #939): A smaller school's offer of its star now tells you when the deal crosses the NIL rules.
- When a friend at a smaller school offers you his star for a premium on the kid's NIL deal, the deal now says it breaks the rules and who knows about it. (PR #939)
- The game now records those deals, yours and other schools', so later investigations can find them. (PR #939)
- A buyout, a first call or a release from his school stays a clean deal, as it is in real life. (PR #939)
- The coach's day on screen: where you are, check-ins, and Next for you for a close man's hard moment (mentoring day lane CD3) (PR #945): Every stop of your day now shows where you are and who is around you, with what people noticed about your players and a Check in on each. Next for you now stops when a player close to you is going through something hard.
- The stop card names the place you are, who is around and up to three things people noticed about your players, each with who told you. (PR #945)
- Check in on any of them right there: a short talk that costs no talk hour. (PR #945)
- Next for you stops for a death in the family, a sick parent or a long injury of a man who trusts you, until you have been there for him. (PR #945)
- Closed the card too soon? Click the date in the top bar to open it again. (PR #945)
- A program's name weighs who it played: each season read against its schedule (PR #943): A college program's name now grows from who it beat, not only how often it won. An unbeaten season in a weak conference still builds a name, just less than a great season in the SEC or Big Ten.
- Each season is judged against the schedule a team played, the way real rankings weigh it. (PR #943)
- Group of 5 programs no longer build a Power 4 name from winning records alone. (PR #943)
- Power 4 programs that win against strong schedules keep their standing with recruits and fans. (PR #943)
- The gap between the conferences now looks like real college football's. (PR #943)
- Updates bring only what changed: a 4 MB patch, not the whole 122 MB app (lane L7) (PR #940): From the next update on, AFM downloads only what changed, about 4 MB instead of the whole 122 MB app, so a new version is in place in seconds.
- An update brings only the changes since your version, made for your Mac's chip. (PR #940)
- The update bar says "only the changes" while it comes down. (PR #940)
- If your version is more than about a day and a half old, or anything goes wrong, the whole app comes down as before. (PR #940)
- Every update is still checked against the game's own signature before anything is installed. (PR #940)
- Air yards are where the target stood, not where the ball came down (engine gaps item 26) (PR #922): no summary in the PR
- Infractions lane IF2: acts come from people (PR #941): The football world now bends the rules the way real people do: boosters, coaches, players, families, agents and front offices cross the line by their own character, the pressure on them and what their era allows.
- A school's own donors can start paying recruits under the table, and they come and go with their honesty, a hot seat and rivals who pay. (PR #941)
- NIL-era deals, tampering with transfers, agents' early money and early free agent talks now happen across the world too, hidden for now. (PR #941)
- Staffs also make honest mistakes, more often under a careless head coach. (PR #941)
- Players can take extra benefits or bet on games, more once sports betting went legal. (PR #941)
- From 2027 the NCAA may vote in an engagement period and a tougher tampering standard. (PR #941)
- Judge the develop goal on the young men who grew (logic lane L3) (PR #948): When your boss asks you to develop the young players, he now really checks: the young men you start the season with must grow faster than young players like them elsewhere.
- He counts the young men on your roster on the eve of the first game. (PR #948)
- Each one is compared with players his age at your level who started the year near him. (PR #948)
- Half of them or more growing faster meets the goal; young men you let go count against you. (PR #948)
- The scoreboard shows how many are growing and keeps the count he judged after the review. (PR #948)
- Minor bugs 425 and 426: a new career's first morning (PR #947): A new career starts clean: your first inbox holds only what is new, and your squad already shows next season's class years on your first morning.
- Your first inbox no longer fills with old letters from high school coaches and families dated back to the fall. (PR #947)
- Your Ground leads start with what you find yourself, not the old staff's fall trips. (PR #947)
- No "slipping" warnings about high schools on your very first morning. (PR #947)
- Class years, seasons left and who is out of eligibility are right from your first morning instead of 2 January. (PR #947)
- Value tables measured again: FBS, FCS, NFL, HS on engine ab2c1eb [skip ci]
- Look at: the moments on your stop card once the check-in button arrives with the next update. (PR #934) the roster meeting before the cutdown, then your staff's suggested cut. (PR #930) a program's prestige history on its page. (PR #935)
- Docs and tooling merged too, no game change: Handoff: every agreed item that hasn't started (audit) (PR #946); Mentoring day CD3 leaves the agreed-not-built queue (PR #951).

## 0.2.875 (10 Dec, shipped): talks: every press, boss and parents' question gets its own answers (logic lane L5) (PR #925), NIL medians on true roles: a non-starter's revenue share reads the starters' curve (PR #924), NFL owners as people: deaths, heirs, estates and sales (logic lane L1) (PR #933), and 2 more
**TLDR:** 5 changes ship together. Press conferences, the boss's meetings and the parents' night now answer the question you were actually asked, across thousands more questions. College backups and rotation players are now paid like real Power 4 programs pay them, so your revenue share spreads across the roster the way it does in real life. Plus 3 more below.
- Talks: every press, boss and parents' question gets its own answers (logic lane L5) (PR #925): Press conferences, the boss's meetings and the parents' night now answer the question you were actually asked, across thousands more questions.
- Reporters ask about the whole range again: the play calling, the depth behind a hurt player, the staff, the young players, the officials and more. (PR #925)
- Each answer on offer speaks to that question, and still keeps its usual effect. (PR #925)
- Injury, trouble and midseason answers still state the real facts first, then answer the question. (PR #925)
- The boss's season review and goals meeting answer his actual question too. (PR #925)
- NIL medians on true roles: a non-starter's revenue share reads the starters' curve (PR #924): College backups and rotation players are now paid like real Power 4 programs pay them, so your revenue share spreads across the roster the way it does in real life.
- A player who didn't start is paid by how well he played, how much he played and the year he is growing into. (PR #924)
- Rotation players earn half of what a starter playing at their level would, backups two fifths. (PR #924)
- Power 4 medians by position now sit near the real College Sports Commission figures. (PR #924)
- NFL owners as people: deaths, heirs, estates and sales (logic lane L1) (PR #933): NFL clubs now change hands like real ones. Owners grow old and die, families take over, estates sell, and a new owner often brings in his own general manager and head coach.
- Every owner has an age and a family, and the boss you talk to is the owner on the club's books. (PR #933)
- When an owner dies, his son, daughter or wife takes over, or his estate sells the club. (PR #933)
- Owners sell their clubs, and the Packers' board elects a new president when the old one retires. (PR #933)
- A new owner gives the coach and general manager he inherited less time. (PR #933)
- Realism audit item 19: the FBS home edge and finals by 3 and 7 (PR #937): College seasons look more like real ones: big programs buy home games from smaller schools instead of filling up on power matchups, and close games land on 3 and 7 more often.
- Power conference teams now play a real non-conference slate: about one FCS visitor, one or two power opponents and a bought home game against a smaller school. (PR #937)
- Home teams win non-conference games about as often as real. (PR #937)
- Field goals and extra points are blocked about as rarely as in real football. (PR #937)
- College coaches go for two about as often as real college coaches. (PR #937)
- Refit the race odds for FBS quarterbacks and defensive backs (engine gaps item 28) (PR #928): New worlds' college quarterback rooms and defensive backfields now look more like real rosters.
- Defensive back rooms at the top level have the mix real rosters have. (PR #928)
- Quarterback rooms no longer lean the wrong way. (PR #928)
- Only new worlds change; your saves stay as they are. (PR #928)
- Look at: your next weekly press conference after a game. (PR #925) your NIL desk's roster split on July 1. (PR #924) the news for owner deaths and club sales, and your owner on the money page. (PR #933)

## 0.2.870 (10 Dec, shipped): every high school boy can transfer for real reasons (high school differences lane HS3) (PR #903), kickoff legs and short returns: the leg by level, the hang, the NFHS touchback, the NFL's standing start, the wall and the returner on the move (PR #904), the passer's eyes stay on the man he decided on (engine gaps item 15) (PR #906), and 15 more
**TLDR:** 18 changes ship together. High school players now change schools the way real ones do, so rosters shift every year and you can win or lose a kid in the summer. Kickoffs now play out like real ones at every level. High school kickers can't boom it like college kickers, and a short kick gets a real return instead of being smothered. Plus 16 more below.
- Every high school boy can transfer for real reasons (high school differences lane HS3) (PR #903): High school players now change schools the way real ones do, so rosters shift every year and you can win or lose a kid in the summer.
- A family that moves takes its son to the high school at its new home, sometimes in another state. (PR #903)
- A player stuck behind a starter may leave for a nearby school where he would start, most often as a senior. (PR #903)
- Strong programs pull good players by how good they are, not only the very best. (PR #903)
- A starter may follow his old coach to a new school, and a suspended player may start over somewhere new. (PR #903)
- Each state's transfer rule still decides who sits out. (PR #903)
- Kickoff legs and short returns: the leg by level, the hang, the NFHS touchback, the NFL's standing start, the wall and the returner on the move (PR #904): Kickoffs now play out like real ones at every level. High school kickers can't boom it like college kickers, and a short kick gets a real return instead of being smothered.
- High school kickoffs come down where real ones do, and fewer go into the end zone. (PR #904)
- A high school kick into the end zone is a touchback, as in the real rule book. (PR #904)
- Returners field short kicks on the run, and their blockers meet the coverage in front of them. (PR #904)
- Older NFL seasons' kick coverage starts from a standing start, as their rules required. (PR #904)
- College returns from the end zone count from the goal line, as official stats do. (PR #904)
- The passer's eyes stay on the man he decided on (engine gaps item 15) (PR #906): Defenders now read a quarterback's eyes on the man he is actually throwing to, so passing plays come out more honest.
- Once a quarterback decides on a throw, his eyes stay on that receiver until the ball is out. (PR #906)
- Zone defenders who read his eyes now drift toward the real target, not the next man in his progression. (PR #906)
- Slightly fewer yards a pass and a few more interceptions, closer to real football. (PR #906)
- Fouls on kick plays: drawn from the blocks, with real enforcement (engine gaps item 21) (PR #896): Punts, field goals and extra points now draw the flags real kicks do, straight from the battles on the play, and the officials enforce them the way each level's rule book says.
- A punt protector who gets beaten can hold, and a rusher who comes late can run into or rough the punter or kicker. (PR #896)
- The man over the long snapper can be flagged for roughing him. (PR #896)
- Gunners get held at the line on every punt, not only on returns, and the flag comes off where the kick ended. (PR #896)
- Offside at a kick's snap is a live-ball foul: the kicking team can take the play or the yards. (PR #896)
- Blocked punts are back down to a real rate. (PR #896)
- Receiver separation: defenders drive to the catch point, the receiver fights for the ball (engine gaps item 14) (PR #911): Defenders now close on the ball the way real ones do, so tight windows stay tight and receivers have to win at the catch point.
- Defenders break on a thrown ball at full speed and arrive with it instead of pulling up short. (PR #911)
- More throws are contested, close to what real NFL charting shows. (PR #911)
- A receiver fights for a ball when a defender jumps in front of him, so clean picks on tight coverage are rarer. (PR #911)
- Short throws get broken up more often. (PR #911)
- Good route runners get open more often than before. (PR #911)
- Infractions lane IF0: the rule book by level and era, the real targets and infractions_check (PR #909): no summary in the PR
- Ineligible downfield on play action: a line that shows the run (engine gaps item 24) (PR #908): Play action now looks like a run up front, so the boot's linemen climb to the second level and sometimes drift too far downfield for a flag.
- On a play fake, a lineman with nobody to block steps up as if it were the run. (PR #908)
- On a bootleg the line shows the run away from the roll before it helps. (PR #908)
- Ineligible man downfield now comes on boots and play action, not just RPOs and screens. (PR #908)
- A smart lineman stays behind the limit more often. (PR #908)
- Goal-line passing: receivers stop at the end line, no catches out of bounds (engine gaps item 13) (PR #912): Throws into the end zone now play like real ones. Fades and corners near the goal line are fair contests at the back pylon.
- Receivers stop at the back line of the end zone instead of running out of it. (PR #912)
- A catch made out of bounds no longer counts, and defenders can still break it up or pick it off. (PR #912)
- Corner routes near the goal line break toward the pylon at the right depth. (PR #912)
- End zone throws are contested about as often as in the NFL. (PR #912)
- High school staffs and strength programs differ (high school differences lane HS4) (PR #907): High schools now differ in who coaches the boys: big programs have a coach in every room and often a strength coach, while small schools stretch three or four teachers across the field.
- A school's staff grows with its size, money and standing. (PR #907)
- Many schools now have a strength and conditioning coach, and their boys get stronger and faster a little sooner. (PR #907)
- Your staff page shows your school's strength coach beside the athletic trainer. (PR #907)
- School weight rooms, film rooms and locker rooms now have a history before your career starts, and the district renovates them when they fall behind. (PR #907)
- Program fortunes: read strength 10 years on like for like (PR #918): no summary in the PR
- An assistant's career start runs no head coach's arrival (PR #917): Starting your career as a coordinator or position coach now feels like joining a staff, not taking over the program.
- Your head coach's players no longer get a transfer window because you were hired. (PR #917)
- They keep their trust in their head coach, and their portal thoughts don't move because of you. (PR #917)
- You no longer get the head coach's welcome meetings, press conference or signee calls. (PR #917)
- NFL GMs judged on their drafts (logic lane L1) (PR #920): NFL owners now judge their general managers on their drafts. A GM whose picks flop loses his owner's trust, and some lose their jobs over it.
- Three years after each draft, owners read how their GM's class turned out. (PR #920)
- A great class buys a GM time; a bust class puts him on the hot seat. (PR #920)
- Black Monday news says when a GM was fired over his drafts. (PR #920)
- A new GM no longer treats the last regime's final draft as his own picks. (PR #920)
- Show a failed load as an error, never as an empty place (UI lane L6) (PR #916): When part of a screen can't load, it now says so plainly and gives you a Try again button, instead of looking like there is simply nothing there.
- A panel, tab or card that fails to load shows "This didn't load", the reason, and Try again. The rest of the page stays as it is. (PR #916)
- Screens that aren't for your job (Campus, Donors, Your desk and others) say why calmly, as before, and are never mistaken for an error. (PR #916)
- The locker room on a day without a game says the room opens on game day, with a link to Game day. (PR #916)
- Hover tips that fail to load try again the next time you hover. (PR #916)
- Mentoring day lane CD1: your day as a building (PR #919): no summary in the PR
- Infractions lane IF1: one store for every rule broken and every case (PR #923): no summary in the PR
- Bonds store packed: same results, 28-44% smaller (lane L7) (PR #932): no summary in the PR
- One helper for capitals: names never lose theirs (sanity fix O5) (PR #929): Names keep their capitals everywhere. Teams, conferences, bowls and people read right in the middle of a line.
- A rival's claim, a portal reason or a story's question that starts with a school or a person keeps its capital. (PR #929)
- Words like QB, FBS, ACL, AP and Super Bowl stay as they should inside sentences. (PR #929)
- Building names, scene titles and staff lines keep their proper names. (PR #929)
- A pressed button shows the game is working on it (UI lane L6) (PR #931): A button you press now shows that the game is working on it, so a slow action never looks dead and can't be sent twice.
- After a quarter second, a pressed button dims a little and a soft line moves along its foot until the game answers. (PR #931)
- Pressing it again while it works does nothing, so an offer, a cut or a signing goes in once. (PR #931)
- A question the action asks you first takes the sign down while it waits for your answer. (PR #931)
- Quick actions never blink. (PR #931)
- Look at: your high school roster after June 15, and the notes on a transfer's player page. (PR #903) a high school game's kickoffs and where the drives after them start. (PR #904) a game's passing line and interceptions. (PR #906)
- Docs and tooling merged too, no game change: Infractions: record Cain's yes (three pending changes join the fixed list) (PR #905); Gaps: the stay read's kept context is shared across parallel tests (PR #913); Gaps: three rush entries go to game planning lane GP5 (PR #914); Value model: carry safeties' hands to step 2 (PR #915); Engine gaps item 25: where the teams' spread comes from; one round robin for every check… (PR #926).

## 0.2.852 (9 Dec, shipped): strip sacks: the passer buried under the rusher, blockers' eyes on their man (engine gaps item 22) (PR #890), high school points a play: team lines, kicks and drives against MaxPreps' (engine gaps topic F) (PR #901), the passer's movement under pressure: the step up, the slide and the break-out (the pocket lane) (PR #897)
**TLDR:** 3 changes ship together. Strip sacks now play out like real ones: the quarterback ends up buried under the man who sacked him, and the defense comes up with the ball about half the time. High school points a play: team lines, kicks and drives against MaxPreps' (engine gaps topic F) Plus 1 more below.
- Strip sacks: the passer buried under the rusher, blockers' eyes on their man (engine gaps item 22) (PR #890): Strip sacks now play out like real ones: the quarterback ends up buried under the man who sacked him, and the defense comes up with the ball about half the time.
- A quarterback stripped on a sack grabs for the ball as he lands, but can't chase it with a rusher on top of him. (PR #890)
- Linemen in pass protection no longer fall on a ball behind their backs they never saw come out. (PR #890)
- Defenders scoop and run back more strip sacks, and a few more go the distance. (PR #890)
- Fumbled snaps go to the defense a little more often, as in real games. (PR #890)
- High school points a play: team lines, kicks and drives against MaxPreps' (engine gaps topic F) (PR #901): no summary in the PR
- The passer's movement under pressure: the step up, the slide and the break-out (the pocket lane) (PR #897): Quarterbacks now move in the pocket the way real ones do: they step up, slide away from the rush and break out when it closes, so pressure ends in more scrambles, throwaways and escapes, and a poised passer with good pocket feel shows it.
- A passer steps up under an edge rusher and slides away from pressure up the middle. (PR #897)
- When the pocket caves he breaks out to the open side, if he's quick enough to get there first. (PR #897)
- A passer who slips a sack can spin out and keep the play alive. (PR #897)
- Pocket feel decides how early he moves; poise decides whether his eyes stay downfield while he does. (PR #897)
- More scrambles and throwaways, and the slower passers take more sacks. (PR #897)
- Look at: the play-by-play of a game with a strip sack, and the fumbles lost in your season stats. (PR #890) a game's play-by-play for scrambles and throwaways, and how your quarterback's pocket presence and composure change his sacks. (PR #897)

## 0.2.849 (9 Dec, shipped): a better passer or back never costs points: the free man's wait, the feed and the zone read's throw (value model gaps) (PR #898), muffed punts are live balls at the real rate (PR #886), families choose a high school for football at 14 (HS2) (PR #902)
**TLDR:** 3 changes ship together. Quarterbacks who can run and backs who can catch now help their team the way they should. A fast or calm passer no longer gives away sacks for nothing, and college zone reads keep their quick throw. A muffed punt is now a real scramble for the ball, and it happens about as often as in the NFL. Watch for the punting team pouncing on a dropped punt deep in your end. Plus 1 more below.
- A better passer or back never costs points: the free man's wait, the feed and the zone read's throw (value model gaps) (PR #898): Quarterbacks who can run and backs who can catch now help their team the way they should. A fast or calm passer no longer gives away sacks for nothing, and college zone reads keep their quick throw.
- A fast quarterback no longer waits on a free rusher just because he's quick, so his legs win games instead of costing them. (PR #898)
- A calm quarterback no longer takes extra sacks for staying calm. (PR #898)
- A back who stays in to block or sells a play fake is no longer the passer's first look, so a good receiving back stops pulling throws away from open receivers. (PR #898)
- College zone reads can carry a quick throw, the three-way option of real spread offenses. (PR #898)
- Muffed punts are live balls at the real rate (PR #886): A muffed punt is now a real scramble for the ball, and it happens about as often as in the NFL. Watch for the punting team pouncing on a dropped punt deep in your end.
- A returner who drops a punt starts a live loose ball: both teams chase it, and whoever gets there first comes up with it. (PR #886)
- The punting team can only fall on it, but the return team can scoop it up and run, unless the returner had waved for a fair catch. (PR #886)
- A muff that rolls out of bounds stays with the return team, and one that goes into the end zone is a touchback. (PR #886)
- Muffs come at the NFL's rate, more often in the wind and less under a roof, and sure-handed returners muff fewer. (PR #886)
- The play-by-play says what came of each muff. (PR #886)
- Families choose a high school for football at 14 (HS2) (PR #902): The best young players now bunch at the strong programs, as real ones do: families pick a high school for football at 14.
- A good 14-year-old's family weighs the football programs it can reach, not just the zone school. (PR #902)
- Private powers, a city's choice of schools and a family move into a stronger school's zone are all real routes. (PR #902)
- Money, distance, a settled home and a strong local coach keep most boys at home. (PR #902)
- The best boys go first, and a crowded program sends the next family elsewhere. (PR #902)
- Look at: a mobile quarterback's scrambles and sacks, and how often your back is targeted. (PR #898) punts fielded deep in your own end on a windy day. (PR #886) the top recruits' high schools in your state, and how many share a school. (PR #902)

## 0.2.846 (9 Dec, shipped): let the sideline's call read the medical staff, the stakes and the score (PR #882)
**TLDR:** Sideline calls on hurt players now read the trainers, the game and the stakes, so a star with a sore ankle is likelier to come back in a playoff game and stays on the bench in a blowout.
- Every staff's trainers and team doctors read an injury as well as they can: a sharp medical staff sends back the right men, a thin one misreads more. (PR #882)
- A playoff game or a close game late makes a staff and its players more willing to go back in. (PR #882)
- With the game decided, a man cleared to return is held out, and the halftime report says so. (PR #882)
- A high school without an athletic trainer catches fewer concussions than one with a full-time trainer. (PR #882)
- Look at: the halftime report of a blowout, and who comes back in a close playoff game. (PR #882)

## 0.2.845 (9 Dec, shipped): double-team tally and the star edge's A/B arm (measures only) (PR #883), real high school game counts and the high school differences design (engine gaps F, items 9-10) (PR #889), kickoff fair catch: the returner's own call (engine gaps item 19) (PR #888), and 6 more
**TLDR:** 9 changes ship together. Double-team tally and the star edge's A/B arm (measures only) Real high school game counts and the high school differences design (engine gaps F, items 9-10) Plus 7 more below.
- Double-team tally and the star edge's A/B arm (measures only) (PR #883): no summary in the PR
- Real high school game counts and the high school differences design (engine gaps F, items 9-10) (PR #889): no summary in the PR
- Kickoff fair catch: the returner's own call (engine gaps item 19) (PR #888): Kick returners now make their own fair catch call on kickoffs. A smart returner takes the free 25 when the coverage is on top of him and brings it out when he has room.
- A kickoff returner signals for a fair catch by reading how long the kick hangs and how close the coverage is, not by a coin flip. (PR #888)
- His decision making, his appetite for risk, the score, your kick return rule and your kneel orders all shape the call. (PR #888)
- Where a fair catch only keeps the ball at the catch, as in high school, he signals only when a high, short kick brings the coverage right onto him. (PR #888)
- Mis-hit kickoffs now come off low like real line drives, so they are returned for real yardage instead of being smothered. (PR #888)
- match_check: each level's own real run-length curve (engine gaps item 29) (PR #894): no summary in the PR
- Kneels and the two-minute warning as real teams have them (engine gaps item 27) (PR #892): The end of close games now plays out like real football: teams ahead take a knee only when it really ends the game, and the two-minute warning stops the clock the way it does on Sundays.
- A team ahead no longer kneels on fourth down and hands the ball back with time left. (PR #892)
- Teams wait for the two-minute warning before they start kneeling, and run real plays until then. (PR #892)
- A play that runs through the two-minute warning keeps the time it used, and the clock stays stopped until the next snap. (PR #892)
- Goal-line runs: the goal line is every run fit's last line (PR #887): Goal-line runs now play like the real thing: backs push for the last yard instead of being dropped behind the line by defensive backs flying in.
- Corners and safeties near the goal line play their run fits instead of crashing into the backfield. (PR #887)
- Linebackers meet the runner at the goal line on every down, not in the end zone. (PR #887)
- Runs from inside the 5 lose yards about as often as in the NFL, and third-and-goal runs from the 1 score at about the real rate. (PR #887)
- Runs from 6 to 10 yards out no longer score too easily. (PR #887)
- High school rosters follow enrollment (high school differences lane HS1) (PR #893): High schools now carry the number of players their size gives them. A small-town school dresses a lean roster, and a big suburban school fields a deep program with JV and freshman teams.
- A school's football players follow its enrollment: about 30 at a 200-student school, about 135 at a 2,700-student school. (PR #893)
- Small schools field a bigger share of their boys, as real ones do when they need nearly every boy who comes out. (PR #893)
- Every school in the world is big enough to play 11-player football (at least 105 students). (PR #893)
- In older saves, the change arrives with each new freshman class. (PR #893)
- The throw's miss: deep balls at the real rate, and defenders play the ball off target (PR #891): Deep balls now land like real ones. A 40-yard shot is caught about as often as in the NFL, and when it sails, the safety over the top or the corner trailing can make a play on it.
- Long throws are completed at real rates for their depth, so an accurate deep passer's long game shows. (PR #891)
- A ball thrown off target is no longer nobody's: the nearest defenders can break it up or pick it. (PR #891)
- A defender in front of a throw picks it when it comes right to him, not at the end of his reach. (PR #891)
- College and high school arms still miss deep more than the pros', as weaker arms really do. (PR #891)
- Completion over expected stays centred on each level's passers. (PR #891)
- Let AI staffs choose kickoffs: deep, a hang kick or a squib (engine gaps item 19's follow-on) (PR #900): Kickoffs now look like real college and NFL kickoffs: staffs drop many short of the goal line with hang and make the returner decide, instead of booming everything through the end zone.
- AI staffs choose each kickoff: deep for a touchback, a high kick short of the goal line, or a squib before halftime. (PR #900)
- They kick away from a dangerous returner and trust a fast cover team more. (PR #900)
- Every head coach has his own kickoff habit that stays with him. (PR #900)
- More fair catches and more returns from inside the 10. (PR #900)
- Look at: your returner's fair catches in a college game's play-by-play, and how your kick return rule changes them. (PR #888) the last two minutes of a game you lead. (PR #892) your runs inside the 5 and the rushing touchdowns in the box scores. (PR #887)
- Docs and tooling merged too, no game change: High school differences: record the overnight go on HS1-HS5 (PR #895); Infractions design: rules broken, found out and punished (logic gap lane L9) (PR #899).

## 0.2.836 (9 Dec, shipped): timeouts at the right moments (PR #884)
**TLDR:** The end of each half now plays out like real football: teams use their timeouts when real coaches do, so the clock and the drama feel right.
- A defense that trails late waits for the two-minute warning before it stops the clock, and how far behind it is matters. (PR #884)
- Offenses in the two-minute drill save their timeouts for the last minute instead of spending them right away. (PR #884)
- Before halftime, defenses stop the clock to get the ball back at the real moments. (PR #884)
- Sharp game managers still stop the clock a little more readily. (PR #884)
- Look at: the last minutes of a close game's halves in the play-by-play. (PR #884)

## 0.2.835 (9 Dec, shipped): re-injury: a hurt or healing part goes again more easily and for longer (engine gaps item 17) (PR #885)
**TLDR:** Playing through an injury is now a real gamble. A hurt or healing body part can go again, and the second time keeps a player out longer than the first.
- A player who plays on hurt, or goes back in after the trainers look at him, risks making the same injury worse. (PR #885)
- For a few weeks after a player returns from an injury, that spot is likelier to go again, in games and in practice, at every level. (PR #885)
- Rushing a player back early now carries the real risk: the less it has healed, the likelier it goes again. (PR #885)
- A concussion a player keeps playing on takes longer to heal. (PR #885)
- The trainers' notes, the game page and the team doctor tell you when it is the same injury again. (PR #885)
- Value tables measured again: FBS, FCS, NFL, HS on engine 0813060 [skip ci]
- Look at: Ask the team doctor about a hurt player before you rush him back. (PR #885)

## 0.2.834 (9 Dec, shipped): coach life CL7: AI coaches' stress, health and families on a move (PR #880), coach life CS1: the You page and Home's strip (PR #881)
**TLDR:** 2 changes ship together. Other coaches now live under the same pressure you do. Losing and a hot seat wear on them, some end up on medical leave or step away, and their families weigh on whether they'll move across the country, even for you. Meet yourself: a new Your life page shows how you are, your week's evenings, your people and your story, and Home now shows your energy and your next night at home.
- Coach life CL7: AI coaches' stress, health and families on a move (PR #880): Other coaches now live under the same pressure you do. Losing and a hot seat wear on them, some end up on medical leave or step away, and their families weigh on whether they'll move across the country, even for you.
- Rival head coaches and coordinators carry stress through the season, and a bad stretch can end in a health scare. (PR #880)
- A coach on medical leave misses games while his staff's best man runs the team or calls his plays. (PR #880)
- After a doctor's warning a coach may rest the season, coach on, or step down and open his job. (PR #880)
- A coach with a teenager in high school, a wife settled in town or a family still settling in is harder to hire away, and he'll tell you why when he says no. (PR #880)
- Coach life CS1: the You page and Home's strip (PR #881): Meet yourself: a new Your life page shows how you are, your week's evenings, your people and your story, and Home now shows your energy and your next night at home.
- Your life sits beside Profile under Your career: stress, energy and home in words, which way each is heading and why. (PR #881)
- See this week's evenings at a glance, and send yourself home tonight when your staff can take the night's work. (PR #881)
- Your partner, children, parents and old friends in words, with what your partner remembers of you lately. (PR #881)
- Coming up shows dates, the wedding, anniversaries and birthdays; your life keeps every move, wedding, birth and loss by year. (PR #881)
- A strip on Home shows your energy, tonight and your next night at home. (PR #881)
- Look at: your inbox and the news for coaches on leave, and the reasons a coach gives when he turns down your offer. (PR #880) Your career, then Your life. (PR #881)
- Docs and tooling merged too, no game change: GAPS.md: coach life CL6's gaps (PR #879).

## 0.2.832 (8 Dec, shipped): fix main's four failing Full tests at their causes (PR #873), coach life CL6: your family in the program (PR #878)
**TLDR:** 2 changes ship together. When you call a game yourself, your defense now calls the other team's last-second Hail Mary too. Your family is now part of your program: your partner hosts recruits' families on official visits, your players eat at your table on Thanksgiving, and your son can grow up to play for you.
- Fix main's four failing Full tests at their causes (PR #873): When you call a game yourself, your defense now calls the other team's last-second Hail Mary too.
- The other side's Hail Mary, end zone shot or lateral play at the end of a half now stops for your defense's call. (PR #873)
- Your staff's call is shown first, as on any other snap. (PR #873)
- The snap counts as yours on the game page and the morning after. (PR #873)
- Coach life CL6: your family in the program (PR #878): Your family is now part of your program: your partner hosts recruits' families on official visits, your players eat at your table on Thanksgiving, and your son can grow up to play for you.
- Official visit weekends end with dinner at your house, and how your partner gets on with a recruit's family can help or hurt his decision. (PR #878)
- On Thanksgiving week you choose where the players who can't get home eat: your house, your staff's homes or the team meal. (PR #878)
- Your staff's families take your partner in after a move, and sometimes she hears about a player's trouble before he tells you. (PR #878)
- A son who lives with you starts high school in your town, moves with you, and wants to play for you. Start him over a better player and people notice. (PR #878)
- Look at: a live game with every snap stopping, at the end of the first half. (PR #873) your inbox after an official visit weekend, and the Thanksgiving question in late November. (PR #878)

## 0.2.830 (8 Dec, shipped): coach life CL4: life events (PR #872), realism audit item 7: measure high school scoring on the world (traced, not built) (PR #876), coach life CL5: home reaches work (PR #877)
**TLDR:** 3 changes ship together. Your coach's life now moves on: get engaged, marry in the offseason, raise children you name, and see your parents grow older. Home matters too, because a marriage strained by the job can end. Realism audit item 7: measure high school scoring on the world (traced, not built) Plus 1 more below.
- Coach life CL4: life events (PR #872): Your coach's life now moves on: get engaged, marry in the offseason, raise children you name, and see your parents grow older. Home matters too, because a marriage strained by the job can end.
- Once you're together with someone, the moment to propose comes, and a long wait has a cost. (PR #872)
- Weddings fall in the offseason with a honeymoon week, and babies arrive with names you choose. (PR #872)
- Anniversaries become a night out when the calendar allows, and she notices when it doesn't. (PR #872)
- Your parents' health can fail: fly home or call, and the funeral takes its nights. (PR #872)
- Hard stretches at home come more often when you're never there; counseling or keeping a promise can save it. (PR #872)
- Realism audit item 7: measure high school scoring on the world (traced, not built) (PR #876): no summary in the PR
- Coach life CL5: home reaches work (PR #877): Your life at home now reaches your work: a good home helps you shake off a bad week, and a run-down, stressed coach sees less on film and on the road.
- A happy home takes stress off faster and gives you more rest from your nights at home; a strained one does the opposite. (PR #877)
- When you're run down, your eye tires sooner in the film room and on the road, and the screen tells you why. (PR #877)
- Stress you carry for a whole season builds toward a health scare; one bad week doesn't. (PR #877)
- Weeks of long nights can send you home worn out for a few days. (PR #877)
- Look at: the At home panel on your page, and your inbox's family lines. (PR #872) the film room's "Your week" card, then try a locked-in month with few nights at home. (PR #877)
- Docs and tooling merged too, no game change: College long runs go into GP1 (Cain's yes, notes only) (PR #874); Value model: Cain's yes to the charting for lineman worth (PR #875).

## 0.2.827 (8 Dec, shipped): lower divisions: a recruit reads a school's name inside its own division (realism audit item 6) (PR #871)
**TLDR:** Small-college recruits now pick between their division's winners and losers the way big-time recruits do, so the strong small programs start to pull ahead of the weak ones.
- A recruit choosing among FCS, Division II, NAIA, Division III or junior college schools now weighs how big a name each is inside its own division. (PR #871)
- The biggest small-college names keep growing past the middle of their division instead of all reading the same. (PR #871)
- Big-time college recruiting is unchanged. (PR #871)
- Look at: a Division III or Division II school's recruiting class over a few seasons. (PR #871)

## 0.2.826 (8 Dec, shipped): coach life CL3: meeting someone and dating as live talks (PR #870)
**TLDR:** Your coach can meet someone now. Single coaches meet people around town, ask them out and date, and every date is a conversation you can type.
- Meet people through your staff's wives, friends from home, church, work or an app, more often on evenings you aren't at the office. (PR #870)
- A date takes a night from your week. Cancelling for work, or letting the road take it, is something she remembers. (PR #870)
- Talk to her in your own words on a date. She is a person with her own job, hometown and wants, not someone from football. (PR #870)
- Relationships grow or fade at real-life rates. She'll ask where it's going, and a job move can end it or bring her with you. (PR #870)
- The At home panel shows who you're seeing and how it's going. (PR #870)
- Look at: start a single coach, keep a few evenings free, and answer "Someone you met" in your meetings. (PR #870)
- Docs and tooling merged too, no game change: Gaps: wide runs with play-side flow and the linebacker fit (stopped, notes only) (PR #869); Full tests: more swap and the engine's builds alone, like the quick check (PR #862).

## 0.2.825 (8 Dec, shipped): VM3: the value tables measured again each night the engine changes (PR #867)
**TLDR:** VM3: the value tables measured again each night the engine changes
- Docs and tooling merged too, no game change: Gaps: wide runs traced with a leverage side on run blocks (notes only) (PR #868).

## 0.2.824 (8 Dec, shipped): VM2: the engine against real (PR #865), men in their own places in the secondary (realism audit item 3, men out of position) (PR #861), your people (PR #864)
**TLDR:** 3 changes ship together. VM2: the engine against real Defensive backs and receivers now stay in their own rooms. Staffs no longer start a receiver at cornerback, and the nickel goes to the right man for the offense in front of him. Plus 1 more below.
- VM2: the engine against real (PR #865): no summary in the PR
- Men in their own places in the secondary (realism audit item 3, men out of position) (PR #861): Defensive backs and receivers now stay in their own rooms. Staffs no longer start a receiver at cornerback, and the nickel goes to the right man for the offense in front of him.
- College and pro staffs only play a man both ways when he is a true star at both, about one a decade, as in real football. (PR #861)
- A safety who learned the nickel no longer slides into an outside corner job for free. (PR #861)
- The nickel corner stays at corner instead of being moved to safety. (PR #861)
- Defenses bring on a third safety against heavy sets more often and against spread sets less, like real defenses. (PR #861)
- High school teams still play their best athletes both ways. (PR #861)
- Your people (PR #864): Your coach has a life of his own now: a spouse who is a real person, children who live where life put them, parents, an old teammate and a friend from home. Set them up when you start a career and meet them on your page.
- Your spouse has a name, an age, a hometown, the story of how you met, a wedding day and a job, and remembers what you do. (PR #864)
- The setup asks wife or husband, and son or daughter for each child. (PR #864)
- Divorced or single with children? They live with you, half the time, or with their other parent, the way real custody goes. (PR #864)
- Your parents and your spouse's, an old teammate (from the world's own history when it has him) and a friend from home are on your page. (PR #864)
- Job offers say when a move would make your spouse start over, and your anniversary falls on its real day. (PR #864)
- Look at: your depth chart and an opponent's secondary on game day. (PR #861) the At home panel on your page, and the Family part of a new career's setup. (PR #864)
- Docs and tooling merged too, no game change: Run read-out: real first tacklers by role; linebacker fill and edges traced (PR #863); GAPS: the Attributes tab calls skills strengths that win nothing (PR #866).

## 0.2.821 (8 Dec, shipped): VM1: the value tables at four levels (PR #856)
**TLDR:** VM1: the value tables at four levels

## 0.2.820 (8 Dec, shipped): coach life CL1: you as a person (readings, evening pool, your health) (PR #858)
**TLDR:** Your coach is now a person with a life outside the office: the hours you work decide how many nights you're home, and your health can take you away from the team for a while.
- The hours you put in fill your evenings: a heavy film week means late nights at the office, and game nights, the hotel before road and home games, camp and recruiting trips all keep you away. (PR #858)
- Your family notices when you haven't been home for dinner in weeks. (PR #858)
- Like every coach in the world, you can fall ill: a few days in the hospital, weeks of medical leave, or a scare that has your doctor asking you to step down. (PR #858)
- While you're out, your staff's best man coaches your games, and you're back when your doctor clears you. (PR #858)
- Your health never ends your career: only you can choose to step away. (PR #858)
- Look at: your inbox through a long season at the top work level. (PR #858)
- Docs and tooling merged too, no game change: Value model: Cain's VM1 answers (PR #855); College long runs: traced again, not built (notes only) (PR #859); CI: more swap and the engine's builds alone, so runners stop running out of memory (PR #857); GAPS: the quick check's test job now takes 72.6 of its 90 minutes (PR #860).

## 0.2.819 (7 Dec, shipped): J22: the morning after a game is one page (PR #854)
**TLDR:** The morning after a game now has its own page: everything the game left behind, in one place, with a door to each full screen.
- "Finish the day" after your game stops at 8 AM the next morning, once the trainers' list is in. (PR #854)
- One page shows the keys checked, your calls against your staff's, the calls that decided it, your plan changes and your fourth downs as the analysts read them. (PR #854)
- The team talk, the trainers' list and anything still open from the game (the press conference, the staff meeting, the postgame notes) sit beside them. (PR #854)
- It is the first tab on Game day until your next kickoff, and Home's last game opens it. (PR #854)
- Look at: finish a game day and read the morning after. (PR #854)

## 0.2.818 (7 Dec, shipped): AI staffs can push a commitment off for a better transfer (PR #852)
**TLDR:** Other schools now behave like real staffs in the portal: once in a while, one tells a low commitment there's no room after landing a better transfer at his spot, and it costs them. Your roster's places for next fall now count your unsigned commitments too.
- A rival with a full class can still land a transfer who would start, by pulling its weakest commitment at his spot. (PR #852)
- Whether they do depends on the head coach (temper, ambition, a hot seat, loyalty) and on how close the kid is to them. (PR #852)
- The pushed kid reopens his recruitment, his high school remembers, and the news tells everyone. (PR #852)
- Next fall's places on the portal desk and the cap board now include your unsigned commitments and say how many. (PR #852)
- Look at: the cap board's places for next fall during the January window. (PR #852)

## 0.2.817 (7 Dec, shipped): no game change
**TLDR:** Nothing new in the game in this version, so there is no need to update for the game's sake.
- Docs and tooling merged too, no game change: Value model VM0: the value measure's pilot (PR #847).

## 0.2.816 (7 Dec, shipped): portal room holds a school's unsigned commitments (PR #848), J23: this week's unused levers on Home (PR #843), lane J21: your plan changes come back after the game (PR #849), and 2 more
**TLDR:** 5 changes ship together. Schools now save room for the recruits who committed to them, so a January transfer no longer takes a committed recruit's place. Home now has a "Yours this week" row with what you could still do before the game: the team talk, film, the plan, game rules and the wet sheet. Each has its door, and none of it stops Continue. Plus 3 more below.
- Portal room holds a school's unsigned commitments (PR #848): Schools now save room for the recruits who committed to them, so a January transfer no longer takes a committed recruit's place.
- In the January portal, every school counts its committed recruits when it decides how many transfers it has room for. (PR #848)
- Committed recruits keep their places through signing day far more often instead of signing somewhere else. (PR #848)
- Your own commitments count against your transfer room too. To take a transfer over a commitment, pull that recruit's offer first. (PR #848)
- J23: this week's unused levers on Home (PR #843): Home now has a "Yours this week" row with what you could still do before the game: the team talk, film, the plan, game rules and the wet sheet. Each has its door, and none of it stops Continue.
- Each lever says where it stands, like "15 of 15 hours left" or "5 of 5 on Staff", and why it matters. (PR #843)
- Use a lever or hand it to your staff and it moves to the end of the row, dimmed. (PR #843)
- The ⋯ menu leaves a lever to your staff for the whole season, and you can put it back any time. (PR #843)
- In a week without a game the row shows the team talk and says when the next game's week opens. (PR #843)
- Lane J21: your plan changes come back after the game (PR #849): After every game you now see how each change you made to the game plan worked out, with your coordinator's honest take where you overruled him.
- Every play you added, kept, cut or moved up on the call sheet gets a line: how often it came up and how it did. (PR #849)
- Your "if they do this" lines say when they fired and what changed after, and a line you took off says whether it would have fired. (PR #849)
- Player instructions and game rules changed for one game say what they met in the game. (PR #849)
- Your coordinator speaks up where you went against him. (PR #849)
- J16: a class over its places is mine to settle (PR #850): When your class has more commitments than places, the game now tells you who is left without one, and the choice of how to handle it is yours.
- The day your class goes over its places, the men without a place are named on your list of what needs you. (PR #850)
- Tell a man yourself while he still has time to find another school, or make room by pulling another offer. (PR #850)
- Left to signing day, your recruiting coordinator tells them that morning, and their families and high school coaches remember it. (PR #850)
- A recruit a school had no room for no longer reads as a flip in the news or on signing day. (PR #850)
- Make the engine read lineman footwork, leg drive, protection eyes and snapper nerve (PR #851): Linemen now win and lose with their feet and their drive. A tackle with quick feet holds up better against speed, a guard with real leg drive moves people on power runs, and a long snapper's nerve shows when the kick matters.
- A lineman's footwork now counts in every pass set, most against speed rushers, and on zone runs. (PR #851)
- Leg drive now moves a lineman's run blocks on gap runs, double teams and short yardage. (PR #851)
- Linemen who read the game pass off stunts better, and backs who see the blitz pick it up more often. (PR #851)
- A nervy long snapper sends more bad snaps when the kick decides the game; a cool one fewer. (PR #851)
- The film room and the help pages now point at these ratings again. (PR #851)
- Look at: the Transfer portal in January with a full committed class. (PR #848) Home on the Monday of a game week. (PR #843) the game page after your next game, under "Your calls and your staff's". (PR #849)
- Docs and tooling merged too, no game change: GAPS: what lane J21 left (PR #853).

## 0.2.811 (7 Dec, shipped): the spring install comes to you first (J18) (PR #845)
**TLDR:** The season's systems no longer go in behind your back: a week before spring practice your coordinators bring you what they would install, and you decide.
- A staff meeting comes a week before each install: spring practice in college, the new league year in the NFL, summer camp in high school. (PR #845)
- Each coordinator makes his case, with your staff's read of how every system fits your players, how well he knows it and how much of the playbook carries over. (PR #845)
- What you pick goes in, and the meeting's date is on your list of what needs you three weeks ahead and brings a holiday back. (PR #845)
- Leave it to your staff and the next morning's report says what went in and why. (PR #845)
- Look at: the staff meeting before your first spring practice. (PR #845)

## 0.2.810 (7 Dec, shipped): find recruits: signs of growth with no file (NR13) (PR #826), sideline words never stack (lane J24) (PR #839), developer's loop DL2: you notice what's there (PR #830), and 4 more
**TLDR:** 7 changes ship together. Find recruits now shows the signs of a late bloomer on any kid's profile, even ones your staff has never looked at. Filter for kids who shot up over the last year and save the search to hear about new ones. The sideline is calmer now: after a bad stretch, only the costliest mistake comes to you for a word, and your position coaches handle the rest. Plus 5 more below.
- Find recruits: signs of growth with no file (NR13) (PR #826): Find recruits now shows the signs of a late bloomer on any kid's profile, even ones your staff has never looked at. Filter for kids who shot up over the last year and save the search to hear about new ones.
- A new "Signs of growth" view: his roster listing a year ago next to today's, and how much he grew against a typical boy his age. (PR #826)
- See whether a parent played college or NFL football. (PR #826)
- A signs score adds up growth past his age, a frame long for his spot, a father who played, being young for his class and playing another sport, the same order your staff's projection assignments work in. (PR #826)
- Every sign is a filter and a sort, and a saved search keeps watching for it. (PR #826)
- Sideline words never stack (lane J24) (PR #839): The sideline is calmer now: after a bad stretch, only the costliest mistake comes to you for a word, and your position coaches handle the rest.
- At most one sideline word a stoppage comes to you: the player whose mistake hurt the most. (PR #839)
- Your position coaches talk to the others before the next snap, and the game's feed shows what they said and how it sat. (PR #839)
- The word card now says what it's for: the play and its down and time, or the three small mistakes that added up. (PR #839)
- The card also names who else is waiting, so you know your staff has them. (PR #839)
- Developer's loop DL2: you notice what's there (PR #830): Your eye on the road now catches the thing that makes a kid special, not just how strong or quick he is. Coach a group at your camp and you'll see who learns fast and who has a feel for the technique.
- The weight room shows work ethic and who the others follow, as well as strength. (PR #830)
- Practice shows motor, blocking, hands, toughness and who takes coaching. (PR #830)
- A new stop at your camp: the one-on-one pit, for hands, press, releases and routes. (PR #830)
- Coaching a group yourself reads how fast each kid fixes a coaching point and his feel for the technique. (PR #830)
- What you saw yourself shows on the kid's lead card. (PR #830)
- DL11: the tape shows what the engine reads (PR #846): Film now shows you the skills that really decided each snap, so watching a player's tape teaches you what wins at his position.
- A receiver's run blocks now show his run blocking, the skill his block actually uses. (PR #846)
- Every position's snaps show the ratings that changed the play: pass rushers' both rush moves, blitzers' timing, a corner's press only when he pressed, gunners and jammers on punts. (PR #846)
- Chasing a play from behind now shows a player's motor. (PR #846)
- Film questions about linemen and blitz pickup now ask about the skills that decide those snaps. (PR #846)
- Lane J20: call sheet changes hold in any weather (PR #844): What you change on the call sheet now holds in any weather. Rain, snow or a strong wind no longer throws out your week's work.
- Plays you add, cut or move go on both the dry and the wet sheet. (PR #844)
- A switch keeps a change to the sheet on screen when you want it on one only. (PR #844)
- The wet sheet now opens with your opening script, with your coordinator's cut mark on any play he wouldn't call in the weather. (PR #844)
- A play you put on the sheet is no longer treated as barely practised when you call it live. (PR #844)
- J17: mark recruits who can't sign yet (PR #836): A recruit who can't sign with you as things stand now says so wherever you work him, so your time and offers go where they can land.
- A "Can't sign yet" mark sits on his row on your board, his file, Find and the signing day board, with your staff's word on what he needs. (PR #836)
- Offering him, setting a visit, promising NIL money or giving him your own time first tells you he is under the academic line. (PR #836)
- The mark goes the day his grades clear the line. (PR #836)
- If he commits to you anyway, his big moment says so. (PR #836)
- One count for signing day (J15) (PR #840): Signing day now fills exactly the places your recruiting board shows, and the signing-day letter counts them the same way.
- Every school's signing day uses the same count of open places as your board. (PR #840)
- The signing-day letter counts scholarship places only, so it matches the board. (PR #840)
- Walk-on commitments no longer make a class look over its places. (PR #840)
- Look at: Find recruits, Columns, Signs of growth, sorted by Signs. (PR #826) a live game where several of your players make mistakes in one series. (PR #839) your camp in June. Coach a group and stand at the one-on-one pit. (PR #830)
- Docs and tooling merged too, no game change: Docs: aptitude's logic and instinct split agreed (PR #841).

## 0.2.803 (7 Dec, shipped): national recruiting NR14: send recruits to film from search, projection assignments (PR #828), draft grades and looking back (DL10) (PR #829), developer's loop DL5: the clock on the choice (PR #831), and 2 more
**TLDR:** 5 changes ship together. Your staff can now hunt for the raw kids anywhere in the country: send a whole search to film study in one click, or tell a coach to look for projection instead of stars. The day after every draft the analysts grade each club's class, and three years later they grade it again by what the players became. College recruiting classes get the same look back four years on. Plus 3 more below.
- National recruiting NR14: send recruits to film from search, projection assignments (PR #828): Your staff can now hunt for the raw kids anywhere in the country: send a whole search to film study in one click, or tell a coach to look for projection instead of stars.
- Tick players in Find recruits and send them to your personnel staff's film study, or take a quick look at each yourself. (PR #828)
- Your staff works the film list first every Monday, and each player's projection, frame and room to grow fill in. (PR #828)
- A coach or staffer sent to a state or a position group can look for the best now or for projection. (PR #828)
- On projection they go after the kids your staff reads as growing past your level, then the long, young, multi-sport kids nobody has seen, never by stars. (PR #828)
- Draft grades and looking back (DL10) (PR #829): The day after every draft the analysts grade each club's class, and three years later they grade it again by what the players became. College recruiting classes get the same look back four years on.
- Every draft desk gives each club's class a letter the day after the draft, and your club gets its own line. (PR #829)
- Three years on the draft is re-graded as a redraft, with the steals and the class that got a C and turned out the league's best. (PR #829)
- Each desk keeps a record of how often its draft-weekend grades held up. (PR #829)
- Four years after signing day the recruiting services re-rank every FBS class by what it became, with the find of the class. (PR #829)
- Developer's loop DL5: the clock on the choice (PR #831): Your lead cards and recruit files now show the clock on every under-the-radar kid: when he runs where everyone can see, the day every staff has his time, and who has his coach's ear.
- A new "The clock" section names his next showcase, camp, finals or opener, read from his real calendar (PR #831)
- It says which staffs are close to his coach and hear his news first, and where you stand (PR #831)
- Waiting and filling a blank now say what happens before you'd know more (PR #831)
- Your recruiting coordinator writes when a kid you value has ten days or fewer left (PR #831)
- Works for kids you found anywhere, not just through your Ground contacts (PR #831)
- Developer's loop DL7: your staff works your way (PR #827): Hand the week to your staff and it now recruits your way: it chases the kids your staff thinks will be good, not just the ones with stars.
- Your coaches' road trips go where your staff's read of what a kid will become says, with stars only as a sign of who else wants him. (PR #827)
- A night call from the road now stops your evening when your man sees a low-rated kid your staff thinks can start for you. (PR #827)
- High school coaches calling back now matter when they have a kid your staff likes, whatever his stars. (PR #827)
- Your staff watches transfer portal tape in the order of its own reads where it has them. (PR #827)
- J19: a discipline ruling made while you are away is interim (PR #837): An arrest while you're away no longer gets ruled for you. Your staff holds the player out and the call waits for you when you're back.
- While you're on holiday, an arrested player is held out of games with no ruling, and your staff says so in the morning report. (PR #837)
- The ruling is the first thing on your open decisions when you return, with your staff's recommendation and the usual measure for the charge. (PR #837)
- Games he missed while held count toward the ruling you make. (PR #837)
- A starter's arrest brings your holiday back early. (PR #837)
- Handing the meeting to your staff yourself still lets them rule. (PR #837)
- Look at: Find recruits, tick a page and press "Send to film study"; then the Scouting screen's Staff tab, set a coach to a state and pick Projection. (PR #828) Data, Draft and recruiting, the Grades tab and the Four years on tab. (PR #829) a two-star on your board in March, then open his file. (PR #831)
- Docs and tooling merged too, no game change: Value model: topics 1 and 6 agreed (PR #832); Value model: topic 4 agreed (every pair), topic 7 asked (PR #833); Hands-on play, part 2: Cain's yes to proposals 15 to 24, and the build plan (lanes J15 to… (PR #834); Value model: topic 7 agreed (once a night), the build plan (PR #835); Docs: J22 and J23 mock-up in the plan, overtime possession gap (PR #838); Docs: Cain's yes to the J22 and J23 mock-up (PR #842).

## 0.2.798 (6 Dec, shipped): rise stories for every position (developer loop DL8) (PR #825)
**TLDR:** Every position can have a breakout season now. A guard grading as the best in the league gets his story, and the story tells you where he came from.
- Breakout, freshman star, walk-on star and late-round gem stories open for any starter, linemen, tight ends, linebackers and corners included, by how they grade at their own position. (PR #825)
- A rising player's story says how many stars he had, how many offers, and which program believed in him first. (PR #825)
- A late-round gem's story says the round he went in and how many times every club passed on him. (PR #825)
- When the player is one of your own finds, the story names you as the coach who offered him first. (PR #825)
- Look at: the Stories page during the season, on a lineman or a late-round pick who is playing well. (PR #825)

## 0.2.797 (6 Dec, shipped): learning aptitude: logic apart from instinct, GPA at about 0.5 (PR #820)
**TLDR:** Book smarts and football instincts are now separate: a player with poor grades but a feel for the game reads the field just as fast as a straight-A student.
- A quick learner picks up the scheme, the calls and communication faster; his decisions get a smaller boost. (PR #820)
- Reading plays and anticipating them comes from instinct and reps, never from grades. (PR #820)
- A hard worker with poor grades still out-develops a bright player who coasts. (PR #820)
- Grades track how fast a kid learns a bit more closely, but home and school still matter. (PR #820)
- Look at: a low-GPA recruit with good football instincts on his Development tab. (PR #820)
- Docs and tooling merged too, no game change: GAPS: family calls after PR 815 (PR #816); Design: the coach's day as a building (PR #817); Developer's loop: the proposal (lanes DL1-DL12) (PR #818); Design: talks that weigh what you say (agreed) (PR #819); Design: promises in your own words (agreed) (PR #821); Developer's loop: the raw kid out of state (DL13, DL14) (PR #822); and 2 more.

## 0.2.796 (6 Dec, shipped): family calls: class limit, news since you arrived, urgency (PR #815)
**TLDR:** Recruits' families now call when it matters. Your first morning in a new job is no longer a pile of calls about old news, and only a call that can't wait stops the clock.
- Only juniors' and seniors' families call until June 15 after his sophomore year. (PR #815)
- What happened before you took the job is what you were briefed on, so families don't call about it. (PR #815)
- A call stops the clock only when the recruit decides within three weeks and another school is close to you. The memo says why. (PR #815)
- Any other call waits in your inbox as a memo to call back this week. Leave it a week and your staff calls them back. (PR #815)
- Look at: start a new college save and press Continue through the first weeks. (PR #815)
- Docs and tooling merged too, no game change: Gap test: the scouting eye and unit identity (PR #808); Gap test round 2: the gem's whole path and unit identity (PR #809); Gap test: the root cause under the findings (PR #810); Value model step 1: design draft (PR #811); Gap test round 3: the developer's loop as you live it (PR #812); Design: your coach's life (PR #813); and 1 more.

## 0.2.795 (4 Dec, shipped): hidden learning aptitude: in grades, speeds the learned reads (PR #807)
**TLDR:** Some players simply learn the game faster. A bright kid picks up reads and recognition quicker than his teammates, and his report card often gives a hint.
- Every player now has a hidden knack for learning, set when he is young. (PR #807)
- It speeds or slows how fast his football smarts grow, by up to about a tenth, but never changes how high he can go. (PR #807)
- Grades and test scores now partly reflect it, so a strong student is a little more likely to be a quick learner, though a bright kid at a struggling school can still carry modest grades. (PR #807)
- Look at: a recruit's grades beside how fast his reads grow over his first college years. (PR #807)
- Docs and tooling merged too, no game change: Development reference: GPA and each rating's growth speed (PR #806).

## 0.2.794 (4 Dec, shipped): morning report test: the only act on the list is its own (PR #803), "Leave it to..." does the work (hands-on J13) (PR #805)
**TLDR:** 2 changes ship together. Morning report test: the only act on the list is its own Leaving a word to your staff from a letter now really happens: your position coaches sit down with, call or check on each man, and how it lands depends on the coach and how close he is to the player.
- Morning report test: the only act on the list is its own (PR #803): no summary in the PR
- "Leave it to..." does the work (hands-on J13) (PR #805): Leaving a word to your staff from a letter now really happens: your position coaches sit down with, call or check on each man, and how it lands depends on the coach and how close he is to the player.
- "Leave it to the position coaches" on the morale memo sends each man's coach to sit down with him. (PR #805)
- "Leave it to the staff" on draft day has each man's coach call him; "Leave it to the trainers" has his coach check on him with the head trainer. (PR #805)
- A coach with a good way with people, or one close to the player, lands it better; a player closer to you wanted to hear it from you. (PR #805)
- Each hand-off shows the next morning in your staff's report, with the reason. (PR #805)
- Look at: the Monday morale memo, then the next morning's report from your chief of staff. (PR #805)
- Docs and tooling merged too, no game change: Speed plan: Rivals' kept talent rows built (PR #804).

## 0.2.792 (4 Dec, shipped): keep each program's signees for the cap board (speed lane SP4 leftover) (PR #797), keep each program's college players for the NIL desk (speed lane SP4 leftover) (PR #796), FCS portal landing odds and the steered lean (audit item 20) (PR #799), and 2 more
**TLDR:** 5 changes ship together. The cap board and the Squad's needs page open faster and use less memory. The NIL desk opens three times faster and reads a quarter of the memory it did. Plus 3 more below.
- Keep each program's signees for the cap board (speed lane SP4 leftover) (PR #797): The cap board and the Squad's needs page open faster and use less memory.
- Counting next fall's signees no longer reads through the whole world. (PR #797)
- On a Mac short of memory, these pages push less of the game out to disk. (PR #797)
- Keep each program's college players for the NIL desk (speed lane SP4 leftover) (PR #796): The NIL desk opens three times faster and reads a quarter of the memory it did.
- The desk's market prices and the NIL bars now read only the college players, not the whole world. (PR #796)
- On a Mac short of memory, opening the NIL desk no longer pushes the rest of the game out to disk. (PR #796)
- Every number on the desk stays exactly as it was. (PR #796)
- FCS portal landing odds and the steered lean (audit item 20) (PR #799): FCS players now weigh how hard it is to find a Division I school before they enter the transfer portal, so FCS rosters lose players at a realistic pace.
- An FCS player leans toward the portal less, by how few FCS players who left last year found a Division I school. (PR #799)
- A player whose family chose his school decides after his first year on his whole situation, not a coin flip. (PR #799)
- The reasons behind a player's lean show the new "few who leave his level land in Division I" and "at a school his family chose for him" lines. (PR #799)
- Portal sizes by level follow the real counts more closely. (PR #799)
- What might have kept each leaver (hands-on J2) (PR #798): When your players enter the portal, your staff now tells you what might have kept each one, as they read him the day he decided.
- The "of ours enter" memo has a line for every player, not just the first three. (PR #798)
- Each line says how set your staff read him and what might have kept him, in words. (PR #798)
- Graduates, moves up a level and players the program sent on say nothing of yours would have changed it. (PR #798)
- The same line stays on the player's page under "When he left you". (PR #798)
- Rivals reads a kept talent row a person, not every person (speed lane SP4) (PR #801): Rivals on your ground opens faster and uses far less memory.
- Rivals and a rival recruiter's page no longer read through every person in the world. (PR #801)
- The Ground map and your staff's ground pages share the same faster read. (PR #801)
- On a Mac short of memory, Rivals no longer pushes the rest of the game out to disk. (PR #801)
- Look at: the cap board and Squad needs at a college job. (PR #797) the NIL desk at a college job. (PR #796) an FCS program's portal entrants after its first winter window. (PR #799)
- Docs and tooling merged too, no game change: Speed plan: the cap board's kept signees built (PR #800); Speed plan and GAPS: the NIL desk's college players (SP4) (PR #802).

## 0.2.787 (4 Dec, shipped): house-year walk-on designation: only a program's excess over the limit (audit item 20) (PR #795)
**TLDR:** College rosters in the first House years now look like the real ones: schools keep only the walk-ons they would otherwise have had to cut outside the 105 limit.
- In 2025 each school under the House limit names its designated walk-ons, as many as its roster ran over 105, the best first. (PR #795)
- Every other walk-on counts against the 105, so FCS squads sit near real size and FBS squads no longer swell past 130. (PR #795)
- A designated walk-on stays outside the limit at any school while he pays his own way. (PR #795)
- Saves from before keep their rosters as they were. (PR #795)
- Look at: your roster's places line on the Squad page in a new career. (PR #795)

## 0.2.786 (4 Dec, shipped): routine reports as one weekly digest; the Inbox badge counts what needs you (sanity check T6) (PR #790)
**TLDR:** Your inbox is calmer: routine scouting reports and staff changes on your recruiting ground now arrive as one weekly summary, and the Inbox count shows only what needs you.
- Each scout's trip report is now a line in one weekly "From the road" summary; a scout who thinks he found someone still writes you right away. (PR #790)
- Coaches and counselors who change jobs on your recruiting ground come as one weekly summary. (PR #790)
- A high school coach who calls about several kids in a day now makes one call, not one per kid. (PR #790)
- The Inbox badge counts what needs your answer; other unread mail shows as a quiet number beside it. (PR #790)
- Look at: the Inbox badge and Monday's "From the road this week". (PR #790)

## 0.2.785 (4 Dec, shipped): the postgame podium is set at the game day's dawn, before any kickoff (PR #792), the app update comes in pieces over eight connections (PR #794), four world checks that sat on their draw after the leaver's file closed (J4) (PR #789)
**TLDR:** 3 changes ship together. After a noon game, the postgame press conference now waits for you at the final whistle, like it does after a later kickoff. AFM's updates now download several times faster on a fast connection. Plus 1 more below.
- The postgame podium is set at the game day's dawn, before any kickoff (PR #792): After a noon game, the postgame press conference now waits for you at the final whistle, like it does after a later kickoff.
- The final whistle's screen lists the postgame press conference for early kickoffs too. (PR #792)
- "Finish the day" names the press conference before it skips it, whatever time the game kicked off. (PR #792)
- The press conference is on the day's list from game morning. (PR #792)
- The app update comes in pieces over eight connections (PR #794): AFM's updates now download several times faster on a fast connection.
- A new version comes down over eight connections at once instead of one. (PR #794)
- Installing an older version from Settings is faster too. (PR #794)
- Updates are still checked against AFM's signature before they install. (PR #794)
- Four world checks that sat on their draw after the leaver's file closed (J4) (PR #789): no summary in the PR
- Look at: the final whistle of a noon game. (PR #792) the next update after this one. (PR #794)
- Docs and tooling merged too, no game change: GAPS: Power 4 signees leave their school too often (PR #793).

## 0.2.782 (4 Dec, shipped): screens core test: no People to know first after the first week (PR #791)
**TLDR:** _Generated by Claude Code_

## 0.2.781 (4 Dec, shipped): a handed stay-or-go talk carries what you want from it (sanity check J12) (PR #788)
**TLDR:** When you hand a player's stay-or-go meeting to your staff, you now choose what you want from it: keep him, let him go, or find out what he wants.
- Keeping him has his coach ask him to stay, as before. (PR #788)
- Letting him go has the coach tell him the staff won't stand in his way, and nothing is said to change his mind. (PR #788)
- Finding out brings back the reason he gave and your staff's read of how set he is and what would keep him. (PR #788)
- Each choice shows what it will do before you pick it, and what came of it shows in your People agenda. (PR #788)
- Your pick can become your standing order for meetings handed on without the sheet, such as on holiday. (PR #788)
- Look at: People, the hand-off sheet on a "wants to talk about his future" meeting. (PR #788)

## 0.2.780 (3 Dec, shipped): hand today's routine meetings to your staff from Continue (PR #786)
**TLDR:** A morning full of calls no longer means opening each one: Continue can hand today's routine meetings to your staff in one press, and leaves what's yours waiting.
- When meetings wait, the routine ones (recruits' and parents' calls, the takeover's briefings) are listed first, each with what the coach who takes it will do. (PR #786)
- One button, "Hand today's routine meetings to my staff", hands them all on, the ones later today too. (PR #786)
- Meetings that are yours, like your boss or a player's own talk, still wait for you. (PR #786)
- Handing everything on stays one press away. (PR #786)
- Look at: press Continue on a morning of recruits' family calls. (PR #786)

## 0.2.779 (3 Dec, shipped): a morning report from your staff (hands-on lane J10) (PR #778), portal opening day: a live board for a window's first day (J8) (PR #784), J10 picks agreed by Cain (docs only) (PR #785)
**TLDR:** 3 changes ship together. Your staff now tells you every morning what it did in your name, with its reason and where you can change it. The first day of the transfer window now plays like signing day: a board shows the men who want to leave, ranked by what they mean to your team, and you decide whom to sit down with in your six hours. Plus 1 more below.
- A morning report from your staff (hands-on lane J10) (PR #778): Your staff now tells you every morning what it did in your name, with its reason and where you can change it.
- A morning letter from your chief of staff lists what your staff did yesterday, grouped by duty. (PR #778)
- Each line says what was done, how your staff read the man, and links to the screen where you can still act. (PR #778)
- Who runs what shows the same list. (PR #778)
- Portal opening day: a live board for a window's first day (J8) (PR #784): The first day of the transfer window now plays like signing day: a board shows the men who want to leave, ranked by what they mean to your team, and you decide whom to sit down with in your six hours.
- Your men who asked to see you are ranked by role and stars, with your staff's read of each. (PR #784)
- Six hours hold the talks: see him today, hand it to his position coach, or let him go. (PR #784)
- Entrants at your positions of need and your targets are on the same board, and your staff's tape fills in through the afternoon. (PR #784)
- An evening card says what the day came to. (PR #784)
- J10 picks agreed by Cain (docs only) (PR #785): _Generated by Claude Code_
- Look at: Inbox, Who runs what. (PR #778) the portal's first day, the Portal day screen. (PR #784)
- Docs and tooling merged too, no game change: Gaps noticed in the J10 lane (docs only) (PR #783); Gaps noticed in the J8 lane (docs only) (PR #787).

## 0.2.776 (3 Dec, shipped): the week names the goal it serves (J14 follow-up) (PR #779)
**TLDR:** Your coordinator's Monday letter now tells you which of your goals the week is for, with where that goal stands today.
- The letter ends with a "Serves" line for each goal the week is for, worst first. (PR #779)
- Each line shows the goal's light and its number, the same as your scoreboard. (PR #779)
- A week no goal rides on says so. (PR #779)
- Look at: Monday's letter in the Ground week. (PR #779)

## 0.2.775 (3 Dec, shipped): one scoreboard for the job (hands-on lane J14) (PR #763), a private move opens the talk (sanity check J9) (PR #770), lean screens: Trends and Coaches stop reading every person (speed lane SP4) (PR #745), and 6 more
**TLDR:** 9 changes ship together. Your legacy now opens on one scoreboard of everything you're judged by, and each light is the verdict your boss will give on the day he judges it. When a story calls for a private word with someone, you now sit down with him: the talk opens, he answers as himself, and the story reflects how it went. Plus 7 more below.
- One scoreboard for the job (hands-on lane J14) (PR #763): Your legacy now opens on one scoreboard of everything you're judged by, and each light is the verdict your boss will give on the day he judges it.
- Your boss's goals, your class goals, your ambitions, your five chases, and your family's and the fans' hopes sit on one board, each with a light, where it stands, when it's judged and a link to act on it. (PR #763)
- Home shows only what's off course, at risk or still to be set, with the next verdict. (PR #763)
- Each screen where you act on a goal shows that goal on top. (PR #763)
- "Go to a bowl" now means a bowl, "beat the rival" means this season's game, and "fill the stadium" reads your home crowds. (PR #763)
- A review you skip is still judged, and the NFL review judges the season you just played. (PR #763)
- A private move opens the talk (sanity check J9) (PR #770): When a story calls for a private word with someone, you now sit down with him: the talk opens, he answers as himself, and the story reflects how it went.
- A private answer on a story about one of your players or coaches opens a one-on-one or sit-down (PR #770)
- Calling a recruit from a story follows the era's contact rules (PR #770)
- How the talk went decides what it does to your record on the story (PR #770)
- Lean screens: Trends and Coaches stop reading every person (speed lane SP4) (PR #745): The Data section's Trends and Coaches pages open faster and use far less memory, and the recruiting and NIL desks find players quicker.
- Trends and the coaches' rankings read only the level you are looking at. (PR #745)
- Looking up players on the recruiting, portal and NIL desks no longer reads through the whole world. (PR #745)
- On a Mac short of memory, these pages no longer push the rest of the game out to disk. (PR #745)
- Next for you: Continue's second gear (sanity check T2) (PR #769): Continue has a second gear. Next for you plays the quiet parts of the day through and stops at the next thing that is yours, and it tells you why it stopped.
- Next for you sits beside Continue (Shift+Space). It stops for your games, meetings and calls at their hour, new decisions and the ones coming due, answers you were waiting for, and the draft. (PR #769)
- Its card says what stopped it and how many quiet stops it played through. (PR #769)
- A stop with nothing for you says so, and names the next thing that is yours and when. (PR #769)
- Continue still stops at every part of the day, as before. (PR #769)
- Handing all waiting meetings to your staff from the game day screen now plays on as it should. (PR #769)
- A holiday that knows what is yours (PR #774): Holiday now brings you back only for your own big moments, tells you why every time, and the recap lists what your staff handled and what other teams did.
- Other teams' and leagues' big days no longer cut your holiday short (PR #774)
- The holiday window lists every huge date with a switch to stop for it (PR #774)
- The holiday window shows which open decisions your staff takes, which lapse and which bring you back (PR #774)
- Every return names its reason (PR #774)
- One empty-state part: every empty place is Showtime's stEmpty (sanity check K4) (PR #768): Every empty list and panel now looks and reads the same, and many say what comes next and take you to the place that fills them.
- An empty list shows a short bold line for what is missing and a quieter line for when it fills. (PR #768)
- Some now carry a button to the place that fills them, such as the player finder, your board or the schedule. (PR #768)
- Cleared quick filters now offer a "Clear the quick filter" button. (PR #768)
- The postgame press memo comes at the final whistle (sanity check small bugs) (PR #776): The postgame press conference's note from your communications director now reaches you when the game ends, not at breakfast.
- The memo for the postgame press conference arrives at the final whistle. (PR #776)
- Fresh load: the game in its own process (speed lane SP8) (PR #780): Loading a save while a career is open is much quicker on a busy Mac, and if the game ever stops on an error the window stays up and takes you back to the start page with your saves.
- A load no longer makes the Mac read your old world back from memory just to throw it away. (PR #780)
- The first clicks after a load are quicker. (PR #780)
- If the game stops on an error, AFM says so and goes to the start page instead of asking you to restart. (PR #780)
- Nothing plays differently. (PR #780)
- What moved the class's places (sanity check J7) (PR #781): Your recruiting board now says what moved your class's places each day and who it was, and tells you the day a recruit is ready to commit but your class has no place for him.
- The board lists dated lines under the class count: the transfer who signed, the recruit who committed, the men your staff now expects to stay. (PR #781)
- A class with more commitments than places says how many it is over, instead of reading 0. (PR #781)
- A recruit whose yes is waiting for a place appears on your needs list by name. (PR #781)
- Your recruiting office writes one letter the day it starts, and again only if more yeses wait. (PR #781)
- Look at: Your legacy, Home, the Recruiting board. (PR #763) a story page, a private answer. (PR #770) Data, Trends and Coaches, at college and NFL. (PR #745)
- Docs and tooling merged too, no game change: GAPS: what the one table part (sanity check K3) closes and leaves (PR #772); GAPS: what the scoreboard (sanity check J14) closes and leaves (PR #773); GAPS and plan: what J9 closes and leaves (PR #775); GAPS: what Next for you (sanity check T2) closes and leaves (PR #777).

## 0.2.766 (3 Dec, shipped): recruiting: read each school's paid line once while the world stands still (speed lane SP5) (PR #747), your staff watches the portal's tape (PR #741), what happened while you were away comes as one grouped recap (sanity check T4) (PR #755), and 4 more
**TLDR:** 7 changes ship together. Holidays in the offseason run faster: every school's recruiting money is now worked out once for each pass instead of again for every recruit and rival offer. Your staff now watches the transfer portal's tape. On window days your scouts and position coaches watch the entrants at your thin spots, so the portal memo names real fits with real reads, and a staff running the portal for you only chases men it has watched. Plus 5 more below.
- Recruiting: read each school's paid line once while the world stands still (speed lane SP5) (PR #747): Holidays in the offseason run faster: every school's recruiting money is now worked out once for each pass instead of again for every recruit and rival offer.
- The recruiting race's daily and weekly reads take a fraction of the time they did. (PR #747)
- February and late March holiday weeks on the full-size world finish up to twice as fast. (PR #747)
- Nothing about who signs where or for how much changes. (PR #747)
- Your staff watches the portal's tape (PR #741): Your staff now watches the transfer portal's tape. On window days your scouts and position coaches watch the entrants at your thin spots, so the portal memo names real fits with real reads, and a staff running the portal for you only chases men it has watched.
- On each portal window day your personnel staff and position coaches watch the entrants at the positions your Needs map calls thin or a hole, best first. (PR #741)
- Their reads are in the player's file that same day, so the portal memo, the portal desk and your staff's portal work read one board. (PR #741)
- The portal memo says how many of the day's entrants at your needs your staff watched, by position. (PR #741)
- More scouts, or harder workers, get through more tape; a small staff gets to the best men first. (PR #741)
- With the portal handed to your staff, it chases only the transfers its own tape calls fits. (PR #741)
- What happened while you were away comes as one grouped recap (sanity check T4) (PR #755): Coming back from a holiday or a long run of the clock now gives you one tidy recap of everything big that happened, grouped by kind, instead of a long line of full-screen shows. The full-screen moments are kept for what happens at the stop you are on.
- After a holiday or Finish the day, one sheet lists what happened while you were away: commitments, recruits who chose elsewhere, titles, records and more, each group with its count. (PR #755)
- Every row opens that player's, coach's or team's page, and a play button shows that one moment in full. (PR #755)
- Moments that happen in the part of the day you stop at still play full-screen, as before. (PR #755)
- Your career's Big moments keeps the last recap until the next one. (PR #755)
- My decisions as story beats (sanity check J3) (PR #749): Your decisions now show up in the stories around your team the same day. Suspend a man, cut him, sign a quarterback or make a promise, and his story says so and moves on to what comes next.
- A suspension, a dismissal or a reinstatement is written into his story the day you rule, and the story then waits on his return or his next court date instead of on you. (PR #749)
- Cutting, releasing or trading a man closes the story he leads that day, and a position battle hears about every arrival and departure at the spot. (PR #749)
- A promise you make to a player is kept as a private note in his story. (PR #749)
- Firing a coordinator ends the talk about his job the same day. (PR #749)
- Other head coaches' rulings reach their own teams' stories the same way. (PR #749)
- One table part: every table is Showtime's (sanity check K3) (PR #761): Every table in the game now works the same way: the name stays in view when you scroll sideways, long lists have a search and a count, and you can hide the columns you don't need.
- The name column (and the rank on ranked lists) stays put when a wide table scrolls sideways, and the heads stay at the top of a long one. (PR #761)
- Lists of more than 15 rows have a search box and say how many rows they hold, or how many of the whole list they show. (PR #761)
- Tables with 8 or more columns have a Columns button to hide the ones you don't need; a right click on a column's name opens it too, and the table remembers your choice. (PR #761)
- Every table has the same look and spacing, and a table drawn again keeps its place. (PR #761)
- World step: table fits its box, plain world names, Recommended first (sanity check H1) (PR #767): Choosing a world is easier: the list now fits the window, every world has a plain name, and the best one to start with is marked Recommended.
- The Download button is always on screen, at every window size. (PR #767)
- Worlds read "World 2026, 30 years of history" instead of seed and build numbers. (PR #767)
- The newest full world is listed first and marked Recommended. (PR #767)
- Seed, build, size and date moved to a small line under each name. (PR #767)
- Tables: pin the name, not only the rank or date beside it (K3 follow-up) (PR #766): On wide lists the name now stays in view as you scroll sideways, not only the rank or the date beside it.
- Schedules and game logs keep the date and the opponent in view. (PR #766)
- Play-by-play lists keep the quarter and the clock in view. (PR #766)
- Ranked lists, such as Prospects, the recruiting board and your scouting lists, keep the rank and the name in view. (PR #766)
- The stat finder keeps the year and the player in view. (PR #766)
- Look at: a holiday week in February. (PR #747) the "Portal day" message in your inbox during a window, and a transfer's scouting file. (PR #741) take a week's holiday during recruiting, then read the recap when you come back. (PR #755)
- Docs and tooling merged too, no game change: GAPS: what J6 (my place in a race) closes and leaves (PR #758); GAPS: what the small-bug lane leaves (PR #759); GAPS: what loading and errors (sanity check K5) leaves (PR #760); Reference pages: three facts from the hands-on play, part 2 (PR #754); GAPS: what the portal tape (sanity check J11) leaves (PR #762); GAPS: what the grouped recap (sanity check T4) leaves (PR #764); and 1 more.

## 0.2.759 (3 Dec, shipped): home shows your first week as a path (sanity check H2) (PR #750), your staff's read of where a man stands on staying, in the talk and on the desk (sanity check J1) (PR #735), sanity check J6: my place in a race on the daily lists (PR #733), and 2 more
**TLDR:** 5 changes ship together. Your first week at a new job is now a clear path on Home: every meeting at its hour and everything that waits on you, in the order it comes, whatever your Help setting. When a player asks to see you about leaving, your staff now tells you why he's looking, how set he is and what would keep him, before, during and after the talk. Plus 3 more below.
- Home shows your first week as a path (sanity check H2) (PR #750): Your first week at a new job is now a clear path on Home: every meeting at its hour and everything that waits on you, in the order it comes, whatever your Help setting.
- Home opens on your first seven days as a path, a day at a time, with each meeting's hour, place and a button to hold it. (PR #750)
- Anything that needs your call sits under today, so nothing waits unseen. (PR #750)
- With Help on Full, your No. 2's task for each day sits in the same path. (PR #750)
- "People to know first" now leaves Home after your first week. (PR #750)
- Setup no longer shows notes meant for the developers. (PR #750)
- Your staff's read of where a man stands on staying, in the talk and on the desk (sanity check J1) (PR #735): When a player asks to see you about leaving, your staff now tells you why he's looking, how set he is and what would keep him, before, during and after the talk.
- The talk card shows "On staying": how set he is, how sure your staff is, the reason he gave you and what would keep him. (PR #735)
- Every move's forecast says what it would do to his staying. (PR #735)
- The talk ends with your staff's read of where he stands now. (PR #735)
- The transfer portal's roster tab uses the same read, and a weaker staff can misread a man. (PR #735)
- Sanity check J6: my place in a race on the daily lists (PR #733): Your recruiting board and portal targets now show where you really stand in each race, which way it moved and who just passed you.
- Each recruit and transfer you have offered shows your place among the schools after him, like "16th of 232", right on the list. (PR #733)
- The place says which way it moved and when: "up 4 today", "down 2 yesterday". (PR #733)
- A school that jumps past you into his top schools is named the day it happens. (PR #733)
- The words for how he leans are the same on every list. (PR #733)
- Click the place to open his file at the part that explains it. (PR #733)
- Small text bugs: kickoff fair catch, short injuries, team short names, the ground report's wait (PR #739): Small text fixes on game day, recruiting reveals and the ground report: every line now says what really happened.
- A kickoff fair catch names the man who caught it, and no longer reads as a return of 0 yards. (PR #739)
- A short injury reads in days ("about 3 days"), never "about 0 weeks". (PR #739)
- Hats, crests and charts use one short name per team ("HOW" for Howard, "SF" for San Francisco). (PR #739)
- The ground report's page before your first report says whether your spring has started, is running or began before you took the job. (PR #739)
- Pages that show they are loading (PR #738): Every page now shows that it is loading, and a page that can't open tells you why with a Try again button. A failed autosave says what went wrong and what to do.
- A slow page shows its name and a moving bar straight away, with the time once it runs long, instead of the old page sitting still. (PR #738)
- A page that fails says why in its own place, with Try again, Back and Report the bug, instead of a note over the page you left. (PR #738)
- A failed autosave says why (a full disk, no permission, the system stopping it) and what to do, with Save now right beside it. (PR #738)
- The same message no longer piles up when you press a button again, and at most four messages show at once. (PR #738)
- The save message names your save as the Load page lists it, not the file's full location. (PR #738)
- Look at: start a new career and open Home on your first day. (PR #750) the Transfer portal's "Your roster" tab when a window opens, then the talk with a player who asked to see you. (PR #735) the board's Full board and the portal's Your targets after a few days of recruiting. (PR #733)
- Docs and tooling merged too, no game change: GAPS: what J5 (where a promise stands) closes and leaves (PR #752); Sanity check, seed 402: the big stretches played by hand (part 2) (PR #744); GAPS: what lane K2 (tabs and switches) leaves (PR #751); GAPS: a career that starts at night shows two dates (sanity check H2) (PR #756); GAPS: what sanity check J1 (the staff's read in the talk) leaves (PR #757).

## 0.2.754 (3 Dec, shipped): speed: the NIL medians worked out once per read (SP7) (PR #723), a leaver's file closes (sanity check J4) (PR #737), home finds linked people by id (speed lane SP2) (PR #727), and 6 more
**TLDR:** 9 changes ship together. The Holiday dialog opens almost at once now, and talks and the NIL desk no longer stall while the game sums up every starter's pay bar. When a player leaves your team, his file there closes the same night. No old promises, suspensions, stories or meetings about him linger on your screens. Plus 7 more below.
- Speed: the NIL medians worked out once per read (SP7) (PR #723): The Holiday dialog opens almost at once now, and talks and the NIL desk no longer stall while the game sums up every starter's pay bar.
- The holiday preview reads each player's money bar once instead of once per meeting. (PR #723)
- Talks, the NIL desk and the cap board do the same. (PR #723)
- Nothing in your world plays differently: the same seed gives the same results. (PR #723)
- A leaver's file closes (sanity check J4) (PR #737): When a player leaves your team, his file there closes the same night. No old promises, suspensions, stories or meetings about him linger on your screens.
- A transfer who lands at another school drops off your Rules tab, your needs list and your stories the night he lands. (PR #737)
- A promise about his place closes when he leaves: quietly if he left on his own, broken if you cut or dismissed him. (PR #737)
- A story he led at your team ends with a line that says how he left. (PR #737)
- A man in the portal is still yours until he lands, and your screens tag him "In the portal". (PR #737)
- A player you dismiss sits until his next school takes him, then plays for them. (PR #737)
- Home finds linked people by id (speed lane SP2) (PR #727): Home and the inbox open faster and use far less memory.
- Home no longer scans every person in the world to link names. (PR #727)
- The same names are linked as before. (PR #727)
- Screens: one date helper (sanity check O1, screens half) (PR #732): Every date and hour on every screen now reads the same way, day first, in the game's own form. The Load list also shows a save from a coach between jobs properly.
- Dates read the same everywhere: "Wed 4 Mar" on rows and cards, "4 March" in sentences, "7 PM" and "7:30 PM" for hours. (PR #732)
- The Ground report no longer shows "Invalid Date". (PR #732)
- The Data section shows "4 Oct 2026" where it showed "2026-10-04". (PR #732)
- A save made while you are out of work shows "Out of work", your last job and the day in the game. (PR #732)
- Signing day's board (PR #734): Signing day now has its own live board. Watch your class sign, see the letters land and make your last calls before compliance files them. Finishing a game day also tells you first when it would skip your postgame press conference.
- Signing day's first hour opens a studio in your colours, with your commits due, the letters as they land and the targets still holding your offer. (PR #734)
- Each target still out shows where your staff thinks he leans, with a call when the day's rules allow one. (PR #734)
- High school coaches see their seniors at the signing table and can call colleges about the ones still out. (PR #734)
- The final whistle's page lists what still waits for you tonight, such as the postgame press conference, and what skipping it costs. (PR #734)
- "Finish the day" asks first when it would skip something, and says what that costs. (PR #734)
- Ground news reads each person's standing once a pass (SP6) (PR #742): The spring weigh-in week plays much faster.
- Ground news works out who hears first once per person instead of once per story. (PR #742)
- Weeks with lots of recruiting news no longer stall. (PR #742)
- One look for tabs and switches (PR #740): Every row of tabs and every switch in the game now looks and works the same way. Tabs are clean underlined words and choices sit in one tidy segmented control, so every page reads alike.
- Every page's tabs are one row of words with the picked one underlined, and a section's own tabs sit as pills right under them. (PR #740)
- Choices such as a view, a range, a unit or a speed are one segmented control everywhere, with the pick filled in. (PR #740)
- Things you turn on or off, such as hover cards or a setting in Sandbox, are one on/off switch. (PR #740)
- The arrow keys move along any row of tabs or choices. (PR #740)
- Where a promise stands: the ledger shows each promise's state, reason and test (sanity check J5) (PR #731): Your promises ledger now tells you where every promise stands and why, before it is judged.
- Each open promise shows On track, Behind, Owed, Missed, Paused or Waiting, with the game or event behind it. (PR #731)
- Each says the test it is judged by, when it is read next and when it is judged. (PR #731)
- Behind and owed promises come first, every open promise is listed, and the closed ones fold below. (PR #731)
- A booster's clean-program promise turns Behind the day one of your players is arrested, naming the case. (PR #731)
- A promise on how you'll use a player, or a captaincy, has its plan switch right on the ledger. (PR #731)
- Lean Continue: the inbox and the plan leak read kept lists (speed lane SP3) (PR #743): Continue is a little quicker: your inbox's recruiting and portal news and your game plan no longer look through every person in the world each time.
- The recruiting and portal memos find the day's movers straight away. (PR #743)
- Your game week finds the former players who know your call words straight away. (PR #743)
- Monday's note on your former players does the same. (PR #743)
- Look at: the Holiday dialog in the off-season with a few meetings set. (PR #723) the promise ledger and the Rules tab's "Sitting now" after the portal window. (PR #737) Home and Inbox links. (PR #727)
- Docs and tooling merged too, no game change: J14: the mock-up's six picks decided under Cain's proxy (PR #736); GAPS and the UX pass's build after the screens' date helper (PR #746); GAPS: what signing day's board (sanity check T5) leaves (PR #748).

## 0.2.745 (3 Dec, shipped): portal real target: the 2025 and 2026 cycles' counts read from the pages (PR #725)
**TLDR:** Portal real target: the 2025 and 2026 cycles' counts read from the pages

## 0.2.744 (3 Dec, shipped): hand freed memory back after a holiday week and a save (SP1) (PR #721)
**TLDR:** The game now gives memory back right after a holiday week or a save, so it stays lighter on smaller Macs.
- After a holiday week the game releases the memory the week used straight away. (PR #721)
- Saving does the same once the file is written. (PR #721)
- Look at: the app's memory use after a holiday week in season. (PR #721)
- Docs and tooling merged too, no game change: Speed fixes: the lane plan (SP1 to SP11) (PR #720); Fresh load (SP8): the design spec (PR #722); Sanity check, seed 402, hands-on: the build plan for the 14 agreed improvements (J1 to… (PR #724); Fresh load (SP8): Cain's yes recorded (PR #726); Hands-on build plan: Cain's two answers recorded (PR #728); Sanity check plan: status and start order (PR #729); and 1 more.

## 0.2.743 (2 Dec, shipped): needs board test: a man in the portal stays on the roster count (sanity check O4 follow-up) (PR #719)
**TLDR:** Needs board test: a man in the portal stays on the roster count (sanity check O4 follow-up)
- Docs and tooling merged too, no game change: GAPS: the race-mix world test is red on every nightly, a known FBS DB gap (PR #718).

## 0.2.742 (2 Dec, shipped): every big action asks first and says what it costs (sanity check lane A1) (PR #708)
**TLDR:** Every big move now asks first and tells you exactly what it costs, and taking someone off your own lists can be undone from the toast.
- Cuts, releases, tags, tenders, trades, signings, hires, raises, offers made or pulled and visits called off all ask before they happen. (PR #708)
- The question names who it hits, what it costs and whether it can be taken back. (PR #708)
- A move in the world can't be undone, as in real life, so the question always comes first. (PR #708)
- Taking a player off your list or a recruit off your board, or moving a man on your board, comes back with one click on the toast. (PR #708)
- Letting a coach go asks at the answer that lets him go, not when you call him in. (PR #708)
- Look at: release a veteran on the NFL desk and read the dead money in the question. (PR #708)
- Docs and tooling merged too, no game change: GAPS: the level rating's two scales are labelled (sanity check O3) (PR #717).

## 0.2.741 (2 Dec, shipped): a fresh start at every job (PR #714), screens: one answer to which season this is (sanity check O2) (PR #707), out of work gets its own sidebar (PR #711), and 3 more
**TLDR:** 6 changes ship together. When you take a new job, you start it clean. Your old school's meetings, goals and cases stay behind, while your reputation and the people who trust you come with you. Every screen now agrees on which season it shows. Pages of what's been played switch to the new season as soon as its first game is played. Plus 4 more below.
- A fresh start at every job (PR #714): When you take a new job, you start it clean. Your old school's meetings, goals and cases stay behind, while your reputation and the people who trust you come with you.
- Taking a new job closes the old job's open meetings, the boss's goals, your asks and the open discipline cases. (PR #714)
- Your time at a job now counts from its own first day, so your new boss and players judge you on your time with them. (PR #714)
- Your names travel with you: a new locker room starts from what it heard of you on the trail. (PR #714)
- A new discipline case only weighs the rulings that room saw you make. (PR #714)
- Players at a school you join late in the winter now get their coaching-change transfer window. (PR #714)
- Screens: one answer to which season this is (sanity check O2) (PR #707): Every screen now agrees on which season it shows. Pages of what's been played switch to the new season as soon as its first game is played.
- Leaderboards, a team's leaders and your captains on Home show this season's numbers as the games come in, not last year's until the season ends. (PR #707)
- Awards, drafts, the coaching carousel and other history pages open on their newest year. (PR #707)
- Your schedule shows the new season's games from the day after the Super Bowl, with last season a click away. (PR #707)
- Game day tells a newly hired coach when his first season opens and when its schedule comes out, in place of "Your season is over". (PR #707)
- Bowls, playoff games and the Super Bowl count in the season they belong to on every screen. (PR #707)
- Out of work gets its own sidebar (PR #711): Out of work, the sidebar is yours now: the job market on top, your inbox, calendar and career, and the league's pages, with nothing left over from a team you no longer have.
- After a firing, or when you start with no job, the first line reads Job market and opens it. (PR #711)
- Pages about a team you don't have (Squad, Ground, Capital, Scouting, Your numbers) no longer show, so no line opens an empty page or an error. (PR #711)
- Standings shows once, with the league's standings and the other leagues. (PR #711)
- The search finds only what you can open, and the Data pages open on the level you're looking for work at. (PR #711)
- Counts: every count agrees and says what it counts; the class's places in the engine (sanity check O4) (PR #704): Every count of your roster and your recruiting class now matches from screen to screen, and each one says what it counts. Your staff also stop taking commitments once your class is full, so recruits no longer fall through on signing day for want of a place.
- Home, the Squad, the portal desk, the cap board and the NIL desk show the same roster number, with the men whose college football is over and the men in the portal named beside it. (PR #704)
- Roster places name their season: places used this season, or places taken for next fall. (PR #704)
- Your class reads the same on Home, the board, the map, the team page and the depth view: committed, signed and on campus, with your offers out and your staff's estimate of the places left. (PR #704)
- On holiday your staff take a commitment only while the class has a place for him. A recruit past the class waits, and the board marks him "Past the class". (PR #704)
- One list of what needs you (PR #697): Everything that waits on you is now in one place, with its day and what happens if you leave it, and a holiday never runs past a deadline of yours.
- The row under Continue, Home and the inbox's "Needs you" show the same list: what holds the clock first, then by the day each runs out. (PR #697)
- Each item says what happens if you leave it, like who takes a meeting or what July's NIL payday does to a player with no deal. (PR #697)
- When several meetings wait, Continue shows them all at once with who would take each, and one button hands them all on. (PR #697)
- A holiday comes back on the day a decision of yours runs out and says why. (PR #697)
- A letter whose answer day has passed no longer sits in "Needs you". (PR #697)
- Label the level rating where it stands (sanity check O3) (PR #715): The big number on a player's page now says where it stands, like "89 among seniors", so it no longer looks like a second rating beside his range.
- The level rating always shows with its group: "89 among seniors" in high school, "73 among FBS players" in college. (PR #715)
- Hovering it says what it is first, and gives the same read as his rating range in the lists. (PR #715)
- The same wording on his page, the quick look, compare and the season card in Squad Boards. (PR #715)
- The count of players rated above him now uses his own class, as the rating does. (PR #715)
- Look at: take another job in your career and open your inbox and the people screen. (PR #714) Home's captains and the leaderboards in the first weeks of a season. (PR #707) start a career with no job and look down the sidebar. (PR #711)

## 0.2.735 (2 Dec, shipped): one date-to-text helper in the engine (sanity check O1, engine half) (PR #701), one row of tabs, and a path that survives a hand-over (sanity check N3, N4) (PR #710), one menu everywhere (PR #702)
**TLDR:** 3 changes ship together. Dates and times now read the same way everywhere: day first, like "Wed 4 Mar" and "4 March", and hours like "7 PM" or "7:30 PM". Pages with tabs are tidier: each screen shows one row of tabs, and a page's own views sit in a row of pills right under it. The path at the top now starts where you clicked. Plus 1 more below.
- One date-to-text helper in the engine (sanity check O1, engine half) (PR #701): Dates and times now read the same way everywhere: day first, like "Wed 4 Mar" and "4 March", and hours like "7 PM" or "7:30 PM".
- Talks no longer show raw dates like "2026-03-04": people say "by 4 March". (PR #701)
- Deadlines in messages and on the desks read day first, like "Your NIL deals pay on 1 July". (PR #701)
- Stop cards and schedules write every hour the same way, so a stop reads "5 AM to 7 AM". (PR #701)
- The Ground report shows its dates again instead of "Invalid Date". (PR #701)
- One row of tabs, and a path that survives a hand-over (sanity check N3, N4) (PR #710): Pages with tabs are tidier: each screen shows one row of tabs, and a page's own views sit in a row of pills right under it. The path at the top now starts where you clicked.
- Your career, Standings, History, People and News show one row of tabs, with their pages' own views in a row of pills just below. (PR #710)
- Capital's pages no longer repeat the sidebar's list as a row of their own. (PR #710)
- Opening Draft outlook from the sidebar starts the path at the top fresh, and no step names the same thing twice. (PR #710)
- History's champions and awards views keep the History and Team history tabs. (PR #710)
- One menu everywhere (PR #702): Every dropdown in the game now looks and works the same way, in the game's own style. Long lists open with a search box, so a school, a player or a stat is a few letters away.
- Every menu in the game and the World Reader is one new menu, in place of the plain system dropdown. (PR #702)
- Lists of more than 12 choices open with a search box: type a few letters to narrow them. (PR #702)
- Arrow keys, Enter, Escape and a choice's first letter work in every menu. (PR #702)
- Menus open over the page, so a table or a panel never cuts one off. (PR #702)
- Look at: the Ground report before your verdict, a recruit's talk that asks for time to think, and the day's stop card. (PR #701) Your career, then Standings and History. (PR #710) the squad's quick filter, whose field menu now has a search box. (PR #702)
- Docs and tooling merged too, no game change: Sanity check, seed 402: a month played by hand (system improvements, report only) (PR #713); Speed lane: why the game is slow on an 8 GB Mac (measure only) (PR #712); Research: the world's FBS portal landings, read from every origin (PR #716).

## 0.2.732 (2 Dec, shipped): portal trace corrected: the world is under real in both cycles, not at real (PR #703), a job's end closes its desk; leads end and go cold (sanity check Y1) (PR #706), player page: every tab in one table, in six groups (sanity check N2) (PR #700), and 2 more
**TLDR:** 5 changes ship together. Portal trace corrected: the world is under real in both cycles, not at real A new job now starts with a clean desk, and your leads close when the kid's story is over. Your recruiting desk stays about the kids you can still get. Plus 3 more below.
- Portal trace corrected: the world is under real in both cycles, not at real (PR #703): no summary in the PR
- A job's end closes its desk; leads end and go cold (sanity check Y1) (PR #706): A new job now starts with a clean desk, and your leads close when the kid's story is over. Your recruiting desk stays about the kids you can still get.
- When you change jobs, the old job's mail is filed under that job, marked read and kept to read until it is 30 days old, like all mail. (PR #706)
- The old program's leads, news and people go with the program. Your own ties and your name come with you. (PR #706)
- A lead closes when the kid commits, signs, leaves high school, gets a fourth star or gets your offer, and opens again if he decommits. (PR #706)
- A lead nobody has worked for two months goes cold, with your area recruiter's one-line reason, and comes back when there's news on him. (PR #706)
- Out of work, the recap starts with how your last job ended, your record and the jobs open to you. (PR #706)
- Player page: every tab in one table, in six groups (sanity check N2) (PR #700): The player page is tidier: its 18 tabs now sit in six groups, each with its own row of tabs, so what you want is two clicks away and always in the same place.
- The top row has Profile, Reports, Development, Stats, Career and Personal. (PR #700)
- The open group's tabs show as pills under the row, like the Development tab's own four. (PR #700)
- A group opens on the tab you last had open in it. (PR #700)
- Links from other screens still open the exact tab they name. (PR #700)
- Data section: one ranking with a fixed tie-break (sanity check V1) (PR #699): The Data section now reads the same every time you open it: teams and players that tie share a rank and stay in one order, even after you save and load.
- Teams and players that tie share a rank (1, 2, 2, 4) on every Data page, the way the stat sites count. (PR #699)
- Coaches' talent ranks, recruiting class rankings, the portal table and the Concepts page no longer reshuffle ties after a reload. (PR #699)
- The game page's rotation table and your coordinators' tips keep one order and name the same player each time. (PR #699)
- Opening another save no longer shows the last save's numbers for an old season on the team and trend pages. (PR #699)
- Real FBS classes, rosters and portal counts, 2025 and 2026 (research) (PR #705): no summary in the PR
- Look at: the Leads screen's "Closed in the last 30 days" list after a few weeks of a recruiting season. (PR #706) any of your players, then click through the groups. (PR #700) Data, Coaches, then save, load and open it again. (PR #699)
- Docs and tooling merged too, no game change: GAPS.md: the player page shows his game log and splits twice (PR #709).

## 0.2.727 (2 Dec, shipped): screens: every colour name exists, and CI checks it (sanity check K6) (PR #695), the sidebar from one table (sanity check lane N1) (PR #696)
**TLDR:** 2 changes ship together. Colours that went missing are back: the signs in the stands are readable again, and a few buttons and tabs that vanished in the light theme show up. The sidebar is short and calm now: your everyday screens sit on top, and every other section stays folded until you need it. Search finds any screen by its name.
- Screens: every colour name exists, and CI checks it (sanity check K6) (PR #695): Colours that went missing are back: the signs in the stands are readable again, and a few buttons and tabs that vanished in the light theme show up.
- The fans' signs in "The stands" are readable again (they were white on white). (PR #695)
- A pressed "Stop for it" on the handoff page shows its words. (PR #695)
- In the light theme, the scouting screen's main button, Ground's ticked blanks and the active Capital tab are readable. (PR #695)
- Scouting coverage rows with no looks are the same amber as the note says, and a sideline word that could rattle a player is marked again. (PR #695)
- The sidebar from one table (sanity check lane N1) (PR #696): The sidebar is short and calm now: your everyday screens sit on top, and every other section stays folded until you need it. Search finds any screen by its name.
- Home, Inbox, This week, Calendar, Squad, Depth chart, Game day and My players are always on top. (PR #696)
- The section you are working in opens by itself; the rest stay folded, and a folded section still shows its counts. (PR #696)
- Click a section's name to look inside without losing your place. (PR #696)
- Type a screen's name in search to jump straight there, tabs under other screens included. (PR #696)
- Look at: a home game's stands and the Capital tabs in the light theme. (PR #695) the sidebar on Home, then search for "depth" or "hall of fame". (PR #696)
- Docs and tooling merged too, no game change: Game sanity check on seed 402: the trial doc and two gaps entries (PR #689); Sanity check seed 402: Cain's answers from the discussion (PR #690); Sanity check seed 402: lane plan (PR #691); Sanity check seed 402: trace why lists only grow (T7 with Y1) (PR #692); Trace sanity check O4: why counts disagree (PR #693); Game sanity check: the full-size pass on the iMac (PR #694); and 1 more.

## 0.2.725 (29 Nov, shipped): press and boss questions your answers answer (PR #687)
**TLDR:** Press conferences and meetings with your boss now offer answers to the question that was actually asked. Pick the line that fits, and the room hears you answer them.
- Each reporter's question comes with answers written for that question, from closing the gap on your rival to a family that wants guarantees. (PR #687)
- Your boss's midseason check-in asks things your answers can speak to, and doesn't ask why a good start went wrong. (PR #687)
- The panel beside the conversation follows the reporter who is asking. (PR #687)
- The note under a reporter's question now says "she" for a woman. (PR #687)
- Look at: your introductory press conference. (PR #687)
- Docs and tooling merged too, no game change: Coach ratings design: a road sets what a start costs, never what you may pick (PR #688).

## 0.2.724 (28 Nov, shipped): a coach's recruiting bond wins at his school's level first (program fortunes lane P3) (PR #675)
**TLDR:** A great recruiter now wins the recruits at his own level first, so a rising program can build the best class among its rivals before it takes on the national names.
- A coach's recruiting skill counts for more against schools at his program's level and below. (PR #675)
- Against a much bigger name, a great recruiter's edge fades until the program has won enough to close the gap. (PR #675)
- Recruiting skill matters more overall, with an average coach unchanged against schools at his level. (PR #675)
- Look at: a Group of 5 head coach with a high recruiting rating and the classes he builds against his league. (PR #675)
- Docs and tooling merged too, no game change: NFL scoring creep: the January rosters play the same on one engine (PR #685); NFL scoring creep: gone on the rebuilt engine, the men were not the cause (PR #686).

## 0.2.723 (28 Nov, shipped): no game change
**TLDR:** Nothing new in the game in this version, so there is no need to update for the game's sake.
- Docs and tooling merged too, no game change: Scheme duel test (section 12, lane GP0): duel_check and its baseline (PR #683); Future run, resume: creep jobs on the kept worlds, second job again after an upload… (PR #684).

## 0.2.722 (27 Nov, shipped): talks: a player sees his own game, so a coach's word about his play is judged by it (PR #682)
**TLDR:** Players now know their own game. Tell a player something about his play and he answers from how he really plays, so a man who is weak at something doesn't act surprised to hear it.
- A player's reply to your comment about his play now reflects his real strengths and weak spots. (PR #682)
- A player who is weak at something knows it and may have heard it before. (PR #682)
- A proud player reads himself a little high, and a player with a low Football IQ reads himself less clearly. (PR #682)
- Look at: tell a player with a poor rating that it needs work, and see how he answers. (PR #682)

## 0.2.721 (27 Nov, shipped): future run keeps each date's world and plays its clubs on one engine (scoring creep, audit item 25) (PR #681)
**TLDR:** _Generated by Claude Code_
- Docs and tooling merged too, no game change: GAPS: college long runs split by level and roster, misread fit sized (PR #679); Section 12 design: coordinator-grade game planning (PR #680).

## 0.2.720 (27 Nov, shipped): college quarterback runs: his legs against his league, his runs in every college book, the zone read's read key (realism audit item 3) (PR #678)
**TLDR:** College quarterbacks now run like real ones: a quick passer gets his zone reads and his power calls in any offense, and the zone read itself works the way it does on Saturdays.
- College staffs of every system call their quarterback's runs, more of them the quicker he is against the men in his league. (PR #678)
- On the zone read the backside end is left unblocked for the quarterback to read, and he crashes or waits on him like a real end. (PR #678)
- A quarterback who keeps it now runs at full speed around the end instead of jogging behind his back. (PR #678)
- Dual-threat college quarterbacks now put up real rushing lines. (PR #678)
- Look at: a college team with a quick quarterback, his carries and yards in the box score and on his season page. (PR #678)

## 0.2.719 (27 Nov, shipped): the second level: the climber a linebacker beat, the shed that reads the block, the misread fit (realism audit item 3) (PR #677)
**TLDR:** Linebackers now make their share of the tackles on running plays, and a defender who guesses his gap wrong opens a lane for the back.
- A lineman a linebacker slips is out of the play until he gets his feet back, so quick linebackers who beat blocks show up on the stat sheet. (PR #677)
- A defensive lineman getting driven off the ball no longer peels off it to make the tackle as if he were winning. (PR #677)
- A linebacker who misreads the run fills the wrong gap and stays there, so a back with vision can find the hole he left. (PR #677)
- The running game keeps its real yards a carry in the NFL and college. (PR #677)
- Look at: your linebackers' tackle counts and the box score's run defense after a few games. (PR #677)

## 0.2.718 (27 Nov, shipped): FBS portal entrants traced: the pool shrinks, the rate holds (PR #672)
**TLDR:** FBS portal entrants traced: the pool shrinks, the rate holds
- Docs and tooling merged too, no game change: Program fortunes: Cain's yes to question 11 (lane P3) (PR #674); Two men at the catch traced, not built (realism audit item 3, the catch lane) (PR #676).

## 0.2.717 (27 Nov, shipped): names in live talks are links to the person's page (PR #671)
**TLDR:** Names in your talks are now links, so you can jump straight to a player's or coach's page without going through the squad page.
- A name a player, recruit or coach says in a live talk opens that person's page (PR #671)
- Names in your own typed lines link too (PR #671)
- People in a room (a home visit, a position room) link from the list (PR #671)
- A quiet dotted line shows which names are links (PR #671)
- Look at: a live talk where someone names a teammate or a coach. (PR #671)
- Docs and tooling merged too, no game change: The college side of the tackle fight traced, not built (realism audit item 3) (PR #670); NFL scoring creep measured on the future run: it is the running game (audit item 25) (PR #673).

## 0.2.715 (26 Nov, shipped): the NFL cap after 2026 follows league revenue (PR #669)
**TLDR:** NFL salary caps in the years ahead now grow with the league's money, so club finances stay realistic in long careers.
- From 2027 the salary cap is set from league revenue each year, one cap for every club. (PR #669)
- The cap no longer runs away from what clubs earn, so player pay stays about the real share of revenue. (PR #669)
- Contracts, rookie deals, tags and the minimum all move with the new cap. (PR #669)
- Look at: the cap board and club finances a few seasons into the future. (PR #669)

## 0.2.714 (26 Nov, shipped): yards before contact as the charting keeps it, and the linebackers' first tackles traced (realism audit item 3, the front's pursuit) (PR #668)
**TLDR:** Yards before and after contact now count the way real charting does, so a back's split reads like a real back's.
- A defender who dives at a runner's legs from the side or behind and misses has still made contact. (PR #668)
- Pro backs' yards before contact come down from 2.55 to 2.32 a carry and their yards after contact go up from 1.88 to 2.11, right where real backs are. (PR #668)
- The elusive rating, the film page and the game day page use the same count. (PR #668)
- Every game plays exactly as before. (PR #668)
- Look at: a back's yards after contact in the Data section. (PR #668)

## 0.2.713 (26 Nov, shipped): no game change
**TLDR:** Nothing new in the game in this version, so there is no need to update for the game's sake.
- Docs and tooling merged too, no game change: Future run read (realism audit item 25): the report, raw reads and new gaps (PR #667).

## 0.2.712 (26 Nov, shipped): the helper in the pile: the blocked man a runner falls into is in on the tackle in the NFL's book (realism audit item 3, the front seven's share) (PR #666)
**TLDR:** Pro box scores now credit the lineman or linebacker a runner falls into in his block, the way NFL scorers do, so the front seven's tackle totals look like real ones.
- A shared tackle in the pros can now be a tackle with an assist: the man who made it keeps his solo tackle and the man beside him gets the assist. (PR #666)
- Linemen and linebackers in on short runs get the credit real scorers give them. (PR #666)
- A shared tackle for loss goes whole to the man who made it. (PR #666)
- Film and scouting reports still praise only the man who made the tackle. (PR #666)
- Look at: an NFL box score's tackles for your defensive tackles and linebackers. (PR #666)

## 0.2.711 (26 Nov, shipped): who is on the field and who gets the tackle: the real table of backs, the third safety, the sideline credit (realism audit item 3) (PR #665)
**TLDR:** Defenses now put the right men on the field. They answer your receivers with nickel and dime packages as often as real staffs do, and a third safety can be the extra back when he fits the job better than a corner.
- Defenses match one, two, three and four receivers with four, five or six backs as real NFL defenses do on each down. (PR #665)
- Every defensive coordinator has his own nickel and dime habits, so some staffs live in dime on third and long and others almost never play it. (PR #665)
- A team's third safety now plays as the big nickel or the dime back when he is the better man for the job. (PR #665)
- A defender who forces a runner out of bounds gets the tackle in the box score. (PR #665)
- Kickers rarely make the tackle on a kickoff now, and punt teams line up like real ones. (PR #665)
- Look at: the tackles in a box score after a game, and which backs the other defense brings on against your three-receiver sets. (PR #665)

## 0.2.710 (26 Nov, shipped): program fortunes measuring pass: size the recruiting bond's curve on four seeds (PR #664)
**TLDR:** A great recruiter now changes a program. Your head coach's and position coaches' recruiting ratings decide far more of the close battles for a recruit.
- Each point of recruiting skill builds a recruit's bond with a coach faster than before. (PR #664)
- A typical head coach recruits as he did; strong recruiters pull clear and weak ones fall behind. (PR #664)
- Programs rise and fall more with who coaches them, so eras come and go over ten years. (PR #664)
- Transfers weigh a strong recruiter's calls more too. (PR #664)
- Look at: hire a coach with a high Recruiting rating and follow your next two classes. (PR #664)

## 0.2.709 (25 Nov, shipped): the four-man rush: the tackle's vertical set and the spare man's eyes (realism audit item 3) (PR #663)
**TLDR:** Edge rushers play like edge rushers now: tackles kick back to meet them behind the line, so an end who wins is on the quarterback. Watch the best ends' pressures and sacks climb, while the spare lineman helps where the trouble is.
- Tackles take a vertical set against a man rushing round the edge, and meet him two yards behind the line. (PR #663)
- An end who beats his man now does it close to the quarterback, so it shows up as pressure. (PR #663)
- The spare lineman in a four-man rush helps the block that is losing, not just the one nearest him. (PR #663)
- Inside tackles no longer get a free single block on every snap, so edges out-sack them as in the real game. (PR #663)
- Look at: your edge rushers' pressures and sacks on the Data page, and the league's sack leaders. (PR #663)

## 0.2.708 (25 Nov, shipped): read the calls' leans about each league's own typical men (realism audit, the run lean) (PR #660), give the class's best QB the one franchise chance on draft day (audit item 4) (PR #662)
**TLDR:** 2 changes ship together. Play callers now judge their players against the players in their own league, so college offenses stop running wide and throwing deep on every down. The top quarterback in a draft class now goes where real ones do, usually first overall when the team picking needs one.
- Read the calls' leans about each league's own typical men (realism audit, the run lean) (PR #660): Play callers now judge their players against the players in their own league, so college offenses stop running wide and throwing deep on every down.
- A coordinator compares his backs, receivers and passers with the rest of his own league, not with a fixed yardstick, before he leans his calls toward them. (PR #660)
- College offenses run outside about a sixth less often, and run games and deep throws land closer to real numbers. (PR #660)
- Defenses weigh their linebackers, corners and safeties against their own league when they pick blitzes and coverages. (PR #660)
- Saved games and replays keep the same reads. (PR #660)
- Give the class's best QB the one franchise chance on draft day (audit item 4) (PR #662): The top quarterback in a draft class now goes where real ones do, usually first overall when the team picking needs one.
- Teams without a franchise quarterback now see the class's best one as their one real chance, and take him early. (PR #662)
- A team that already has a young starter passes on him. (PR #662)
- Weak quarterback classes still let a great edge rusher or corner go first. (PR #662)
- Look at: a college offense with a fast running back, and how often it runs outside against its league. (PR #660) the first picks of the next draft and the reasons the teams give. (PR #662)

## 0.2.706 (25 Nov, shipped): get blitzes home: big-on-big protection, the blitzer's creep and the hot throw (realism audit item 3, the pass rush) (PR #659), NFL head coaches: a public hot seat before any in-season firing (PR #657)
**TLDR:** 2 changes ship together. Blitzes now get home like real ones, and pass protection blocks the way real lines are taught. Your NFL owner no longer fires you out of the blue. If your seat gets hot he tells you first, and you get at least a week to turn it around.
- Get blitzes home: big-on-big protection, the blitzer's creep and the hot throw (realism audit item 3, the pass rush) (PR #659): Blitzes now get home like real ones, and pass protection blocks the way real lines are taught.
- Linebackers, corners and safeties who blitz creep up before the snap and get to the passer as often as real blitzers do. (PR #659)
- Offensive lines pick up the rush man for man across the formation, so an edge rusher no longer runs free because a guard was sent out to him. (PR #659)
- Quarterbacks throw hot right away when a blitzer they know is free is coming, and backs check for the blitz at the snap. (PR #659)
- A pass rusher's pressures now count every hurry, hit and sack, and his rushes count once a play. (PR #659)
- NFL head coaches: a public hot seat before any in-season firing (PR #657): Your NFL owner no longer fires you out of the blue. If your seat gets hot he tells you first, and you get at least a week to turn it around.
- An owner now gives a new head coach real time: a bad first month in your first season is not a firing matter. (PR #657)
- When your job is in doubt you hear it from the owner, and the news carries it. He can only make a change from the Monday after. (PR #657)
- If the team steadies, the talk dies down and you are told so. (PR #657)
- An owner who nearly fired you after the season says so: you start the next one on the hot seat. (PR #657)
- Every other club's coach is on the same rules, so in-season firings around the league come at real times too. (PR #657)
- Look at: a defense that blitzes a lot, and its linebackers' sack and pressure lines. (PR #659) the inbox and the news after a bad start with an NFL club. (PR #657)
- Docs and tooling merged too, no game change: coach_check on the published seed 321 world: game day and the feats (PR #661).

## 0.2.704 (25 Nov, shipped): NIL deals in later years: the paid set by standing, a deal's school part by standing, keep-him offers only to men a school pays (PR #658)
**TLDR:** College pay stays realistic after the first year. Schools now pay players by where they stand on the team, not by who happened to hold a deal first.
- A returning redshirt or young backup who has earned a place is paid by his school, even with no deal. (PR #658)
- The lowest-paid players on a major roster get a real stipend again, not a token one. (PR #658)
- Schools stop making keep-him offers to walk-ons and deep backups they would not pay anyway. (PR #658)
- The very top quarterback checks come down into the real range. (PR #658)
- Look at: your NIL desk's roster split in a second season, and what your backups and redshirts are paid in July. (PR #658)

## 0.2.703 (25 Nov, shipped): coach_check: your coach's ratings measured (coach ratings lane RE0) (PR #652), read school budgets from the books and spread the Group of 5 by conference (realism audit item 10) (PR #653), bring defenders' season lines back to real (realism audit item 3: freak defenders) (PR #650), and 2 more
**TLDR:** 5 changes ship together. coach_check: your coach's ratings measured (coach ratings lane RE0) Group of 5 schools now differ by conference: American and Mountain West departments earn clearly more than MAC ones, and the money you read on the people screens matches the real books. Plus 3 more below.
- coach_check: your coach's ratings measured (coach ratings lane RE0) (PR #652): no summary in the PR
- Read school budgets from the books and spread the Group of 5 by conference (realism audit item 10) (PR #653): Group of 5 schools now differ by conference: American and Mountain West departments earn clearly more than MAC ones, and the money you read on the people screens matches the real books.
- A school's athletic budget on the people screens is read from its books, not guessed from its name. (PR #653)
- American and Mountain West programs bring in more sponsor and ticket money than MAC and Conference USA ones. (PR #653)
- The revenue share a Group of 5 school pays players follows what it earns, so richer conferences pay more. (PR #653)
- Group of 5 head coaches' pay follows the new money. (PR #653)
- Bring defenders' season lines back to real (realism audit item 3: freak defenders) (PR #650): Defensive stars now put up seasons you can believe. The best pass rushers finish with 14 to 20 sacks instead of 30 or 40, and a great one is still worth every snap.
- The best rushers beat ordinary blockers on about four rushes in ten, down from six. Every rating point still helps, a little less the further ahead a man already is. (PR #650)
- Tackles are counted the way real box scores count them: one tackler gets a solo, two share it as assists, nobody gets credit for landing on the pile, and a tackle for loss needs a real loss of half a yard or more. (PR #650)
- Your starters stay off kickoff coverage. Backups cover kicks, so your best edge no longer pads his tackles there. (PR #650)
- A player who came over from another sport can now be moved to the position his body fits, so no more 167-pound defensive tackles piling up sacks. (PR #650)
- Record books in a world you already play keep their old numbers; games from here on use the new counts. (PR #650)
- Refit the third party's NIL market: one market, the depth chart's roles, real starters' bars (PR #654): NIL money now follows the lineup. Schools pay the men their depth chart starts, each close to what real starters at his position make, and no quarterback runs away with the pot.
- Collectives now pay each player up to his market price on top of what the school shares with him, instead of splitting their money by a separate formula. (PR #654)
- Pay follows today's depth chart, so a player who wins a starting job is paid like a starter that summer. (PR #654)
- The best-paid quarterbacks come down to what real stars make, and starters at the other positions come up. (PR #654)
- The going rate on your NIL desk reads the same market, so it matches what rival schools pay. (PR #654)
- High school careers run again (PR #656): High school careers run again. At most schools the game stopped in your first practice week; that is fixed.
- A high school career no longer stops in its first week of practice. (PR #656)
- A high school team's body plans and summer conditioning no longer borrow a college's dietitians and strength staff. (PR #656)
- Look at: the Athletic budget line on a Group of 5 school's people screen. (PR #653) your sack and tackle leaders after a few games, and who lines up on your kickoff team. (PR #650) your NIL desk's roster split on July 1, and the top earners at the big programs. (PR #654)
- Docs and tooling merged too, no game change: Docs: the NIL split by value measured (item 4's numbers, gaps and the audit list) (PR #651); Add the future read workflow (reads the future run's book into the log) (PR #655).

## 0.2.697 (25 Nov, shipped): NIL pay by player value (PR #649)
**TLDR:** College players are now paid by what each one is worth to his team, not a flat rate for his role. Your stars earn far more than your depth, and a deep backup's going rate is a small one.
- A school's revenue share reads each player's own play against his level's starters, his class year and, for a newcomer, his stars. (PR #649)
- Deep backups and low-rated signees get a small share, as at real programs, and the money that frees up goes to the players who carry the team. (PR #649)
- Your starting quarterback's going rate sits well above every other player's. His backup's does not. (PR #649)
- A two-star or three-star recruit no longer expects a starter's money from a power school because the depth chart is thin at his spot. (PR #649)
- Look at: the roster split on your NIL desk before July 1, and what rival schools offer your three-star targets. (PR #649)

## 0.2.696 (25 Nov, shipped): coach pay reads what the department earns (realism audit item 9) (PR #642), one store for your coach's ratings (coach ratings lane RE-bug) (PR #648)
**TLDR:** 2 changes ship together. College coaching pay now follows each school's money, so a Group of 5 head coach earns about what his real counterpart does. Your coach's ratings now count everywhere the moment they change. Your read of people and your recruiting pitch follow the ratings on your profile.
- Coach pay reads what the department earns (realism audit item 9) (PR #642): College coaching pay now follows each school's money, so a Group of 5 head coach earns about what his real counterpart does.
- A MAC, Sun Belt or Conference USA head coach now makes around a million a year, not three or four. (PR #642)
- Power 4 head coaches stay in the five to ten million range. (PR #642)
- A small school can still give a hot coach a raise, but only so far before a bigger school's money wins. (PR #642)
- One store for your coach's ratings (coach ratings lane RE-bug) (PR #648): Your coach's ratings now count everywhere the moment they change. Your read of people and your recruiting pitch follow the ratings on your profile.
- Your one-on-ones, recruiting talks and hand-offs read your ratings as they are today, not as they were the day you started. (PR #648)
- The job preview and job offers read today's ratings too. (PR #648)
- A nickname you give a player can now fall flat. Before, nearly every one stuck. (PR #648)
- Old saves load as they are and pick up the fix at once. (PR #648)
- Look at: a Group of 5 head coach's contract on his staff page. (PR #642) your profile's Relationships and Recruiting, then a one-on-one or a recruit's call after a season or two. (PR #648)
- Docs and tooling merged too, no game change: Coach ratings design, version 5: the archetype ladder (decided by proxy) (PR #647).

## 0.2.694 (25 Nov, shipped): add the program check page to the World Reader (lane P0) (PR #638), count a defender's body off a run block as the blocker's (realism audit item 1: FBS rushing) (PR #641), fix NFL GM tenure (realism audit item 12) (PR #645)
**TLDR:** 3 changes ship together. Add the program check page to the World Reader (lane P0) College run games now play much closer to real football. Defenders hold up against run blocks the way their size and strength say they should, so backs no longer run wild. Plus 1 more below.
- Add the program check page to the World Reader (lane P0) (PR #638): no summary in the PR
- Count a defender's body off a run block as the blocker's (realism audit item 1: FBS rushing) (PR #641): College run games now play much closer to real football. Defenders hold up against run blocks the way their size and strength say they should, so backs no longer run wild.
- A defender's legs, strength, balance and first step now count when he fights off a run block, the same as they do for the man blocking him. (PR #641)
- FBS teams gain about a third of a yard less per carry, and 2,000-yard seasons become rare again. (PR #641)
- NFL rushing now sits at the real average. (PR #641)
- Strong, athletic defensive linemen are worth more against the run, and pure technicians a little less. (PR #641)
- Record books in a world you already play keep their old numbers; games from here on use the new run game. (PR #641)
- Fix NFL GM tenure (realism audit item 12) (PR #645): NFL front offices turn over the way real ones do. A general manager whose teams keep losing, or whose coach hire flops, is now shown the door, often with the coach on the same day.
- Owners judge their GM on the last few seasons, not his whole run. (PR #645)
- A GM whose head coach is fired loses the owner's trust for the hire. (PR #645)
- Clean sweeps: the coach and the GM can go together on Black Monday. (PR #645)
- GMs get two seasons before they can be fired. (PR #645)
- Look at: your run defense's yards allowed per carry over the next few games, and how your strongest linemen hold the point. (PR #641) the Black Monday news in your first NFL offseason. (PR #645)
- Docs and tooling merged too, no game change: Coach ratings overhaul, version 4: use it to level it (PR #644); Measure the July 2026 NIL paid spread against the CSC (audit item 14) (PR #640); Count every in-season NFL trade in the book (realism audit item 22) (PR #643); GAPS: what program fortunes lane P1 left open (PR #646).

## 0.2.691 (25 Nov, shipped): make staff hiring move programs (program fortunes lane P2) (PR #635), scheme sequencing research for section 12, and the ground rule in Cain's words (PR #633), let recent results and coaches drive what a recruit reads (program fortunes lane P1) (PR #634)
**TLDR:** 3 changes ship together. Coaching changes now reshape programs. New head coaches clean house unless your staff is good, and the hottest names are the coaches who win above their talent. Scheme sequencing research for section 12, and the ground rule in Cain's words Plus 1 more below.
- Make staff hiring move programs (program fortunes lane P2) (PR #635): Coaching changes now reshape programs. New head coaches clean house unless your staff is good, and the hottest names are the coaches who win above their talent.
- A new head coach keeps an assistant only if he judges him better than the man he could bring in. (PR #635)
- Coaches who beat what their rosters should win top the hot lists for big jobs, even at small schools. (PR #635)
- A title won with an underdog roster lifts a coach's standing far more than one won with the best roster. (PR #635)
- Coordinator searches now weigh play calling, judged through the head coach's eye. (PR #635)
- Scheme sequencing research for section 12, and the ground rule in Cain's words (PR #633): no summary in the PR
- Let recent results and coaches drive what a recruit reads (program fortunes lane P1) (PR #634): Programs now rise and fall with their coaches and results. A great recruiter wins close battles, a proven coach lifts his new school's classes, and old names fade when they stop winning.
- A school's tradition now reflects the last twenty seasons, not just its old titles. (PR #634)
- A new head coach brings his record with him: his old school's draft picks and his wins above his talent count in your pitch from day one. (PR #634)
- Your coaches' recruiting ratings decide how fast they build a bond with a recruit. (PR #634)
- Transfers remember the coaches who recruited them out of high school, and your staff's calls count in the portal. (PR #634)
- Look at: the coaching carousel news after your first season, and who gets the big jobs. (PR #635) a school that changed coaches, and its next recruiting class. (PR #634)
- Docs and tooling merged too, no game change: Propose earned coach ratings (your ratings overhaul) (PR #636); Coach ratings overhaul, version 2 from the code (PR #637); Coach ratings overhaul, version 3: the game loop (PR #639).

## 0.2.688 (24 Nov, shipped): add the future run tool and workflow (realism audit item 25) (PR #628)
**TLDR:** Add the future run tool and workflow (realism audit item 25)
- Docs and tooling merged too, no game change: Add the multi-season realism audit of the seed 321 world (PR #626); Record Cain's answer on the multi-season realism audit (PR #627); Research the real NIL and revenue-share split (audit item 14) (PR #629); Design proposal: the rise and fall of programs (audit item 2) (PR #630); Record Cain's yes to all 10 program-fortunes questions (PR #631); Correct the realism audit's NIL yardstick (item 14) (PR #632).

## 0.2.687 (24 Nov, shipped): meet the holdover graduate assistants, analysts and QC coaches when you take a job (PR #623), let a live talk raise or let go a graduate assistant, analyst or QC coach (PR #624)
**TLDR:** 2 changes ship together. When you take over a program or club, the old staff's graduate assistants, analysts and quality-control coaches now come up in the holdover meeting, so you can keep them or clear them out on day one. You can now sit down with a graduate assistant, analyst or quality-control coach and give him a raise or let him go in the talk itself.
- Meet the holdover graduate assistants, analysts and QC coaches when you take a job (PR #623): When you take over a program or club, the old staff's graduate assistants, analysts and quality-control coaches now come up in the holdover meeting, so you can keep them or clear them out on day one.
- The holdover meeting lists every junior coach left from the last staff (PR #623)
- "Clean house" lets them all go; "Keep the recruiters" keeps those whose room's coach stays (PR #623)
- NFL clubs get their own meeting for quality-control coaches (PR #623)
- Let a live talk raise or let go a graduate assistant, analyst or QC coach (PR #624): You can now sit down with a graduate assistant, analyst or quality-control coach and give him a raise or let him go in the talk itself.
- Your juniors are people you can talk to like the rest of your staff. (PR #624)
- A raise in the talk lands on his pay; letting him go ends his post at no cost. (PR #624)
- Years, a title or play-calling are for full-time coaches, so he turns those down. (PR #624)
- Look at: your first-day holdover meeting after taking a job. (PR #623) a sit-down with one of your graduate assistants. (PR #624)

## 0.2.685 (23 Nov, shipped): make a recruit sound like his standing, and read an honest call fairly (PR #622)
**TLDR:** Recruits now sound like where they really stand: a kid with no offers is thrilled when a big program calls, and an honest read of his game with a plan to fix it counts as the pitch it is.
- A recruit's opening on a call or visit now fits his leverage: a kid with no offers, or none near your program's level, is eager and respectful instead of playing hard to get. (PR #622)
- A recruit speaking for himself no longer says lines meant for his parents. (PR #622)
- Telling a recruit what he needs to fix, with how you'll fix it together, now counts as a development pitch, and an eager kid takes the honest part in stride. (PR #622)
- A follow-up question no longer reads "it didn't move him". (PR #622)
- His replies know whether you've offered and that he has no other offers, and don't mix his high school depth chart up with yours. (PR #622)
- Look at: call a recruit with no offers from a big program, and tell him straight what he needs to work on. (PR #622)

## 0.2.684 (23 Nov, shipped): fix a recruit call's contradictions at their causes (PR #621)
**TLDR:** Recruit calls now hold together: a senior knows he's a senior, his opening and his replies are one voice, and what he tells you shows up in your read of him.
- High school seniors no longer call themselves juniors in the fall. (PR #621)
- A recruit's opening lines and his replies come from the same person, so he remembers what he just said. (PR #621)
- When a recruit tells you what matters to him, "What pulls him" follows what he said. (PR #621)
- A pitch he's already heard from you now says so under your line instead of a bare "it didn't move him". (PR #621)
- Look at: a call to a committed senior recruit in the fall. (PR #621)

## 0.2.683 (22 Nov, shipped): close the "Still your call" staff banners when the coach is settled (PR #619)
**TLDR:** The red "Still your call" banners on your staff screen now clear once you've let the coach go or decided on him.
- A holdover, firing, interview or proposal you leave open no longer lingers after you settle it. (PR #619)
- The banner names the coach as a link. (PR #619)
- Look at: the banners at the top of the Your staff screen. (PR #619)
- Docs and tooling merged too, no game change: GAPS: the takeover and talks skip graduate assistants and analysts (PR #620).

## 0.2.682 (22 Nov, shipped): fix the places left on your recruiting board (minor bug 424) (PR #618), raise, let go and hire graduate assistants, analysts and QC coaches (PR #617)
**TLDR:** 2 changes ship together. Your recruiting board now counts the places that will really be open. Seniors finishing their eligibility, players about to declare for the draft and expected transfers free their spots, and so do the men you tell aren't in your plans. Your graduate assistants, analysts and quality-control coaches are now fully yours: give them a raise, let them go, and hire the next one yourself.
- Fix the places left on your recruiting board (minor bug 424) (PR #618): Your recruiting board now counts the places that will really be open. Seniors finishing their eligibility, players about to declare for the draft and expected transfers free their spots, and so do the men you tell aren't in your plans.
- A new save on January 1 shows the class room your staff would really plan for. (PR #618)
- Telling a player he isn't in the plans frees his place on the board right away. (PR #618)
- Fifth-year seniors read as leaving through December and January. (PR #618)
- Raise, let go and hire graduate assistants, analysts and QC coaches (PR #617): Your graduate assistants, analysts and quality-control coaches are now fully yours: give them a raise, let them go, and hire the next one yourself.
- Your staff page lists every graduate assistant, analyst and quality-control coach with his room, years and pay. (PR #617)
- Give him a raise or let him go from his row or his page. His post is year to year, so letting him go costs nothing. (PR #617)
- An open post shows who could take it: former players who want to coach (your own first) and young coaches on their way up. (PR #617)
- Or let a position coach bring in a young man he knows. (PR #617)
- Your own graduate assistants can be promoted when a full-time job opens. (PR #617)
- Look at: the board's class plan on a new save, before and after your roster meeting. (PR #618) Your staff, Contracts and Hiring tabs. (PR #617)

## 0.2.680 (22 Nov, shipped): fix Ground area standing reading past 100 (PR #614)
**TLDR:** _Generated by Claude Code_
- Docs and tooling merged too, no game change: GAPS: graduate assistants can't be listed or fired (PR #615); GAPS: correct the graduate assistants entry (PR #616).

## 0.2.679 (22 Nov, shipped): quarterbacks under pressure (PR #613)
**TLDR:** Blind-side rushers now get home, and quarterbacks read the blitzer their protection leaves free and get the ball out before he arrives. When a passer breaks out of the pocket, his receivers break off into the scramble drill with him.
- A rusher who beats his block behind the quarterback's back now brings him down more often, so sacks come closer to real. (PR #613)
- Quarterbacks with a sharp football mind know the free blitzer is coming from the snap; a disguise that fools them leaves them guessing. (PR #613)
- When a passer runs out of reads with nobody open, he makes one call: break out of the pocket or stay for the check-down. (PR #613)
- Out of the pocket his receivers work toward his side and defenders in zones pick up the nearest man. (PR #613)
- On the snaps you hand to your staff in a live game, it sends in your short-yardage back on third and short, as other staffs do. (PR #613)
- Look at: a blitz-heavy defense against your quarterback, and how often he finds his hot. (PR #613)

## 0.2.678 (22 Nov, shipped): staff urgency: coaches who know when to move on from a player (PR #611)
**TLDR:** Your coaches now know when it's time to move on from a player, and they tell you before the portal opens.
- A coach's advice judges a player against the level, not just your room. He looks at where the player will be when his time runs out. (PR #611)
- Coaches know the calendar: on New Year's Eve there is no waiting for winter workouts when the window opens on the 2nd. (PR #611)
- Each coach gives one of three calls with his reason: move on now, bring a man in over him, or keep and develop. A loyal coach bends the line and says so. (PR #611)
- Your staff brings its list to your first meetings and to a roster meeting before every window. (PR #611)
- Other programs move on from players the same way, and the portal stays its real size. (PR #611)
- Look at: the roster meeting before the window, and asking a coach "should we cut him?" (PR #611)

## 0.2.677 (22 Nov, shipped): EG6: the red zone (PR #612)
**TLDR:** Drives near the goal line now play like real football. Defenses tighten up in the red zone, touchdowns there are harder to come by and field goals matter more.
- Man defenders play underneath and inside near the goal line, where there's no deep ball left to guard. (PR #612)
- Defenses call more man coverage and Cover 0 near their own goal, and Cover 0 sends four to six rushers instead of seven. (PR #612)
- Quarterbacks throw into tighter windows near the goal, so more balls are broken up or picked. (PR #612)
- Offenses run more on first down inside the 20, and two-point tries are mostly passes, as in real games. (PR #612)
- Look at: red zone touchdown rates, field goals and two-point tries in box scores and team stats. (PR #612)
- Docs and tooling merged too, no game change: Design: staff urgency, when to move on from a player (PR #610).

## 0.2.676 (22 Nov, shipped): scheme fit lane SF11: fit scores from what wins in the engine, job by job (PR #609)
**TLDR:** Coaching staffs now judge which offense, front and coverage suit their players, and which recruits suit their systems, by what each skill really wins on the field. Safeties, linebackers and corners are judged for their own jobs.
- What each skill is worth in each system now comes from how games actually play out, system by system. (PR #609)
- Free and strong safeties, the three linebackers, and outside and slot corners are each judged for their own job. (PR #609)
- In spring a staff reads its best starters at the jobs they'd play before it picks its systems. (PR #609)
- A recruit's or prospect's scheme fit reads the same way, so the fit you see is the one staffs weigh. (PR #609)
- Look at: your Identity tab's roster fit, and a recruit's scheme fit on Find recruits. (PR #609)

## 0.2.675 (21 Nov, shipped): scheme fit lane SF9b: the open-field tackle for runs, the catch and returns (PR #608)
**TLDR:** Long runs now break like real ones: a back who gets to the second level can go the distance, and a fast back's speed finally shows on the big runs.
- Runs of 20 yards or more come as often as in real football, with fewer runaway 60-yard sprints. (PR #608)
- A fast back beats the pursuit angle; a slow one gets caught from the side. (PR #608)
- Safeties play the run by their coverage job: the deep middle man stays home as the last line, and the alley player comes up to fill. (PR #608)
- Ball carriers run at their true speed, so linebackers no longer run backs down from behind. (PR #608)
- Yards after the catch stay right where real receivers get them. (PR #608)
- Look at: a fast back's long runs, and who makes the tackle on them in the play-by-play. (PR #608)

## 0.2.674 (21 Nov, shipped): SF10: the roster shapes the call (PR #607)
**TLDR:** AI play callers now build their calls around their own players, so a defense with lockdown corners plays more man and a team with a big arm takes more shots.
- Every run, throw, personnel group, coverage and blitz leans toward what the caller's own men do best, and a sharper coordinator leans harder. (PR #607)
- Teams with man corners call more man and single-high coverage, so those corners earn their keep. (PR #607)
- A passer with a big arm or a strong deep ball gets more deep concepts called for him. (PR #607)
- AI staffs bring in a bigger back on short yardage when their starter is a light one. (PR #607)
- Look at: a team with standout corners or a big-armed passer, and how its coordinator calls the game. (PR #607)
- Docs and tooling merged too, no game change: Docs: Cain's call on SF9 item 9, the open-field tackle lane before SF10 (PR #606).

## 0.2.673 (21 Nov, shipped): third and short (PR #605)
**TLDR:** Third and short is a real fight now: linebackers attack the line to stop the back short of the sticks, so a run on third and 1 converts about as often as it does in the NFL.
- On third and fourth down with a yard or two to go, linebackers fill short of the line to gain instead of meeting the back past it. (PR #605)
- Backs convert those runs about two times in three, like real NFL backs, down from three in four. (PR #605)
- Going for it on fourth and short is a little harder, close to the real rate. (PR #605)
- Every other down plays as before. (PR #605)
- Look at: your short-yardage runs on third and fourth down, and how often your defense gets the stop. (PR #605)

## 0.2.672 (21 Nov, shipped): SF8: Blitzing decides the blitz, a quick 3-technique's wins become pressure (PR #604)
**TLDR:** Pass rushers now win the way real ones do: a quick defensive tackle who beats his man gets to the quarterback, and a linebacker with a nose for the blitz times the snap and gets home. Try a pass-rushing tackle or a blitzing linebacker and watch the sacks come.
- A tackle or edge who wins with quickness now gets round his blocker and into the backfield instead of coming off in front of him. (PR #604)
- Blitzing now decides how fast a blitzing linebacker gets home: good blitzers time the snap and beat their blocker more often. (PR #604)
- Blockers being worked over give up ground whatever move the rusher uses, so the pocket closes on every kind of rusher. (PR #604)
- More sacks and pressure at every level, closer to real football. (PR #604)
- Look at: your best blitzing linebacker's pressures and your quick tackle's sacks after a few games. (PR #604)

## 0.2.671 (21 Nov, shipped): SF7: coverage jobs (scheme-fit items 18, 19 and 20) (PR #603)
**TLDR:** Lockdown corners now play like lockdown corners, and a blown coverage really leaves a receiver open. A strong safety who can cover no longer gets worse against the run.
- The best man-to-man corners read their receiver's break before it comes, so they keep getting better at the very top. (PR #603)
- A defender who blows his coverage now leaves his man or his zone open, so missed assignments cost the defense. (PR #603)
- A strong safety lines up and fits the run where his coordinator's call puts him; his skills decide how well he plays it. (PR #603)
- Scoring, penalties and the league's other totals stay where they were. (PR #603)
- Look at: how often passers complete balls against your best man-to-man corner. (PR #603)

## 0.2.670 (21 Nov, shipped): capital lane CS6: the Your seat screen (PR #602)
**TLDR:** High school and NFL coaches get their own Capital page: bond night with the town's poll and your work in town, and the owner's report card with your leverage.
- Watch a stadium bond's poll move with your season, the crowds and the tax bill, and do a Rotary talk or a phone bank night to help it along. (PR #602)
- Ask the school board for a stadium bond once a year. (PR #602)
- See your booster club's builds and what it has set aside for the next room. (PR #602)
- As an NFL coach, read the players' report card room by room and how likely the owner is to say yes to each room. (PR #602)
- Look at: Capital, Your seat. (PR #602)

## 0.2.669 (20 Nov, shipped): SF5: where picks and breakups come from (scheme-fit items 15-17) (PR #600), ballhawk safeties (PR #601)
**TLDR:** 2 changes ship together. Interceptions and pass breakups now come from the right places. Defensive linemen stop picking off passes through the line, deep safeties can play a long ball, and defenders get credit for the passes they knock away. A free safety's instincts now show on the field. A safety who reads the quarterback breaks on throws before the ball is out and comes away with more interceptions, and a quarterback who looks him off opens the field.
- SF5: where picks and breakups come from (scheme-fit items 15-17) (PR #600): Interceptions and pass breakups now come from the right places. Defensive linemen stop picking off passes through the line, deep safeties can play a long ball, and defenders get credit for the passes they knock away.
- Linemen still rushing the passer no longer pick off or tip throws in flight; they still bat balls down at the line. (PR #600)
- A defender who saw the throw can find the ball over his shoulder on a long pass and catch it. (PR #600)
- A second defender at the ball, like a safety coming over the top, gets his own play on it. (PR #600)
- Defenders get a hand on more balls, and the breakups on contested and off-target throws are credited to them. (PR #600)
- On a fake field goal, your guards and tackles line up where your depth chart puts them. (PR #600)
- Ballhawk safeties (PR #601): A free safety's instincts now show on the field. A safety who reads the quarterback breaks on throws before the ball is out and comes away with more interceptions, and a quarterback who looks him off opens the field.
- Safeties with great anticipation jump throws sooner and make more interceptions and pass breakups. (PR #601)
- Safeties who track the ball well find it over their shoulder sooner on deep throws. (PR #601)
- A quarterback's eye manipulation now moves the deep safety away from the throw, so a passer who looks him off scores more. (PR #601)
- Safeties with sharp reads bite less on a look-off. (PR #601)
- Look at: your corners' and safeties' interceptions and passes defended over a season. (PR #600) your free safety's interceptions and breakups over a season, and how often a passer with great eye manipulation finds the open man downfield. (PR #601)

## 0.2.667 (20 Nov, shipped): let talks get personal: his life away from football, and first meetings that start with a hello (PR #560)
**TLDR:** Players now talk about their lives when you ask: their family, where they're from, what they do on a day off. A first meeting starts with a real hello instead of jumping straight to business.
- Ask about his family and he tells you about his people by name, and stays on it. (PR #560)
- How much he shares depends on his personality and how well he knows you. Push about his troubles too soon and he closes up. (PR #560)
- He remembers what he told you and what you told him about yourself. Ask the same thing again and he notices. (PR #560)
- Telling him about your own life counts, more when you share something real. (PR #560)
- Meeting a player for the first time, he says hello his own way, and your hello never reads as dodging him. (PR #560)
- Look at: a one-on-one with a player you've never met. Say hello, then ask about his family. (PR #560)

## 0.2.666 (20 Nov, shipped): engine gaps lane EG1: injuries on every collision, strains and the sideline (PR #569)
**TLDR:** Injuries now happen the way they do on a real field: linemen get hurt in the trenches, receivers pull hamstrings on deep routes, and a player who gets dinged can come back a few snaps later.
- Every collision can hurt both players: tackles, sacks, blocks, piles and big hits at the catch. (PR #569)
- Strains, pulled hamstrings and torn Achilles tendons happen with nobody touching him, more often on tired legs and on turf. (PR #569)
- A hurt player goes to the sideline and comes back after a few snaps or a series, or he is done for the day. (PR #569)
- Concussions follow the rules of their era, and a player checked for one can return once he is cleared. (PR #569)
- An injury a player finished the game on still keeps him out afterwards. (PR #569)
- Look at: the injury lines on your game page and the trainers' memo after a game. (PR #569)

## 0.2.665 (20 Nov, shipped): fix main's red tallies test: the 4th-down grid reads yards to go as a row keeps them (PR #599)
**TLDR:** _Generated by Claude Code_

## 0.2.664 (20 Nov, shipped): receivers who play like themselves (PR #591)
**TLDR:** Your receivers' hands, routes and contested-ball skills now decide their games, and a smart quarterback finds the open man instead of just playing it safe.
- Quarterbacks with good decision-making read the field as it is and throw to the right man, so they score more without giving up depth. (PR #591)
- Sure-handed receivers drop fewer balls, sharp route runners get open against zone as well as man, and receivers who win contested balls come down with more of them. (PR #591)
- Quarterbacks look first to the men who can really catch, not to whoever has the best overall at the spot, so a back's speed or a tight end's blocking no longer pulls throws his way. (PR #591)
- In two- and three-tight-end sets your best receiving tight end lines up where the play looks first. (PR #591)
- On a last-play lateral, a quarterback who gets the ball back keeps the play alive instead of sliding. (PR #591)
- Look at: a sure-handed slot receiver against a zone defense, and your passer's interceptions and yards a throw over a few games. (PR #591)

## 0.2.663 (20 Nov, shipped): memory diet lane M2: alumni players packed, leavers and retired coaches kept compact, idle tally rows packed (PR #596)
**TLDR:** The game holds less in memory, about a seventh less in season on a small test world, so long careers stay lighter.
- Old players, retired coaches and men who left football take less room. (PR #596)
- Finished teams' and players' season numbers are packed once their season ends. (PR #596)
- Nothing about results, pages or saves changes. (PR #596)
- Look at: a long career late in the season. (PR #596)
- Docs and tooling merged too, no game change: Full tests: thirteen shards so no job nears its 4-hour limit (PR #598).

## 0.2.662 (20 Nov, shipped): EG4: the end of halves and game management (engine gaps items 15-22, minor bug 407) (PR #597)
**TLDR:** Games now end the way real ones do: Hail Marys and lateral chains on the last play, smarter clocks before halftime, and teams that know how to protect a late lead.
- On a half's last snap, teams kick, kneel, heave a Hail Mary into a crowd or try a chain of laterals, by the score, the spot and the passer's arm. (PR #597)
- Defenses spend their timeouts before halftime to get the ball back, and offenses only hurry when they can reach their kicker. (PR #597)
- A team ahead late keeps the ball in bounds, and a runner goes down short of the goal line when a first down wins the game. (PR #597)
- Two-point tries come at the real rate, AI staffs fake a punt or a field goal now and then, and a foul as time runs out gives an untimed down where the rules say so. (PR #597)
- Your own timeout in a live game now gives back the seconds since the whistle. (PR #597)
- Look at: the last snap of a close game, and the last two minutes of the first half. (PR #597)

## 0.2.661 (20 Nov, shipped): EG3, the kicking game (long field goals at the real rate, blocked kicks from a tracked rush and live, return breakaways, the range in the weather, fouls on returns) (PR #595), talk replies lane B: talks as a shortcut, what he's after, real haggling (PR #594), continue stops when a call rings, so you can answer it (PR #590)
**TLDR:** 3 changes ship together. The kicking game now plays like real football: long field goals are as hard as they really are, kicks get blocked and run back, and returners break long ones more often. Talks now get things done. Say you're putting a player on a project or a focus and it happens after one confirm. Every talk shows what the other person seems to be after, and coaches and agents now haggle with you round by round. Plus 1 more below.
- EG3, the kicking game (long field goals at the real rate, blocked kicks from a tracked rush and live, return breakaways, the range in the weather, fouls on returns) (PR #595): The kicking game now plays like real football: long field goals are as hard as they really are, kicks get blocked and run back, and returners break long ones more often.
- Long field goals are made at the real rate, and coaches try fewer of them, especially into a strong wind or on a freezing day. (PR #595)
- Field goals, extra points and punts can be blocked by a real rush, and the loose ball is live: it can be scooped up and returned for a touchdown. (PR #595)
- Kick and punt returns break into the open more often. (PR #595)
- Flags on returns now count, with the yards, ejections and fines that come with them. (PR #595)
- Talk replies lane B: talks as a shortcut, what he's after, real haggling (PR #594): Talks now get things done. Say you're putting a player on a project or a focus and it happens after one confirm. Every talk shows what the other person seems to be after, and coaches and agents now haggle with you round by round.
- Tell a player you're starting a project, setting his focus, moving him or redshirting him, and one confirm does it, just like the button. (PR #594)
- If it can't be done today, he hears why. If you turn down the confirm, your word still counts as a promise. (PR #594)
- A "What he's after" read sits beside every talk. It starts vague and gets sharper as he opens up. (PR #594)
- Coaches you hire, agents and your own players open at their ask and come down a little each round, never past the least they'd take. (PR #594)
- Continue stops when a call rings, so you can answer it (PR #590): Calls now ring when they come in. Continue stops right then so you can take the call yourself or hand it to your staff.
- A call that comes in while the hours play stops the clock the moment it rings. (PR #590)
- Its room opens at once, and the stop card says who is calling. (PR #590)
- Your staff only takes a call if you hand it on, or while you're on holiday. (PR #590)
- A call made for later in the day stops the clock at its own hour. (PR #590)
- Look at: a cold, windy game's fourth downs near midfield, and the blocked kicks in the play-by-play. (PR #595) tell a receiver "I'm putting you on a release project this winter", then haggle a coordinator up from a low first offer. (PR #594) a recruit's family calling about a commitment at his spot, or an evening call from a recruit. (PR #590)
- Docs and tooling merged too, no game change: CI: move three slow capital screen tests to Full tests (PR #593).

## 0.2.658 (20 Nov, shipped): engine gaps lane EG5: each level's rule book and the flags (PR #578)
**TLDR:** Flags now follow each level's own rule book, so college and high school games mark penalties the way their officials do, and NFL flags come at their real rate and size.
- College defensive holding costs 10 yards, and high school pass interference and holding carry no automatic first down (Texas plays college rules). (PR #578)
- Fouls near the goal line are marked half the distance, and a hold in your own end zone is a safety. (PR #578)
- New calls: illegal contact, illegal hands, neutral zone infractions, twelve men on the field, kickoffs out of bounds or short, and free plays after a defender jumps. (PR #578)
- Linemen no longer drift downfield on pass plays, so ineligible man downfield and blocks in the back are rare, as in real games. (PR #578)
- Pass interference changes the catch, false starts climb on third and fourth down with the snap count, and offenses take a delay to back up a punt or try a hard count on fourth and short. (PR #578)
- Look at: a college game's play-by-play and its penalties. (PR #578)

## 0.2.657 (20 Nov, shipped): ground lane S6: the rival screen (PR #580)
**TLDR:** You can now see the rival staff's men on your ground, the race they run for your commits in dated signs, the claims they make about you and what you can do about it.
- A new Rivals page lists the men working your areas, your commits in play and the claims out there. (PR #580)
- A rival's page shows his style, his ground on the map, and his history with you. (PR #580)
- The race for a kid reads as numbered, dated signs, each with where you heard it. (PR #580)
- Answer a wavering commit with a call to the family, or a claim about his program (a risk if it isn't true). (PR #580)
- Look at: Ground, Rivals. (PR #580)

## 0.2.656 (19 Nov, shipped): talk replies that match the game (lane A, items 1-12) (PR #588)
**TLDR:** The people you talk to now answer what you actually said: they react to how your words landed, take your promises the way their trust in you says, name their price and hold you to your word.
- Promises get a real reaction, and saying the opposite later breaks the promise and he calls you on it. (PR #588)
- Coaches you interview name their number when you ask for a ballpark, and saying yes to their counter makes it your offer. (PR #588)
- A high school coach you interview names his best players and wants them recruited as part of the hire. (PR #588)
- Everyone has their own way of talking, remembers the whole conversation, and "Heard as" is shorter. (PR #588)
- Ending a talk always closes it; an open decision moves to its screen with a note in your inbox. (PR #588)
- Look at: interview a coordinator and ask "give me a ballpark", then accept his number. (PR #588)

## 0.2.655 (19 Nov, shipped): make group talks feel like a room (PR #561), memory diet lane M2: season rows in 104 bytes, leavers' ledgers dropped (PR #587), NIL: schools pay only recruits their next July paid set takes (PR #589), and 2 more
**TLDR:** 5 changes ship together. Talking to your team now feels like talking to a room full of people, not one captain. Each player takes what you say his own way, and the right man speaks up. Memory diet lane M2: season rows in 104 bytes, leavers' ledgers dropped Plus 3 more below.
- Make group talks feel like a room (PR #561): Talking to your team now feels like talking to a room full of people, not one captain. Each player takes what you say his own way, and the right man speaks up.
- A line to the defense, the seniors or the backups lands on them, and the room shows who's with you and who's trading looks. (PR #561)
- Captains and leaders pull their friends with them, and calling a man out in front of everyone stings him and his friends harder. (PR #561)
- A promise to the team is a promise to every man in it. (PR #561)
- Ask a full room if anyone has a problem and it goes quiet, but the man who held back may ask to see you the next day. (PR #561)
- Meet each position room once a week with its coach. (PR #561)
- Memory diet lane M2: season rows in 104 bytes, leavers' ledgers dropped (PR #587): no summary in the PR
- NIL: schools pay only recruits their next July paid set takes (PR #589): Recruiting money now works like real revenue sharing: schools pay the recruits they expect to play, and pay them what that role is worth.
- Group of 5 and FCS schools offer money to only a handful of each class, the recruits they see starting or rotating early. (PR #589)
- A paid Group of 5 recruit now signs for real money, not pocket change. (PR #589)
- Power 4 recruits who will be paid sign for what their role on the roster pays, so three-stars sign for far more than before. (PR #589)
- Everyone else signs for the scholarship alone. (PR #589)
- Read a pro's place from his games in talks and promises (code oddity 29) (PR #319): Your NFL players now judge your promises by how you use them this season, not by their college days.
- A pro who started in college but sits now is no longer promised he'll keep a starting job he doesn't have. (PR #319)
- Kickers, punters and long snappers judge a promise by the games they kicked in. (PR #319)
- A game a player missed hurt no longer counts against your word. (PR #319)
- Cut or trade a man you promised playing time and that promise is broken; take another job and a finished season's promises are judged, the rest close and count neither way. (PR #319)
- Coaching in the CFL or another league, promises run on that league's own games and calendar. (PR #319)
- EG2: ball security (live fumbles by each level's rules, fumbled snaps, strip sacks, backs' fumbles at the real rate) (PR #573): Fumbles now play out live on the field: the ball bounces loose, defenders scoop it up and run it back for scores, and snaps can hit the turf. Backs with sure hands hold on to it, and pass rushers knock it loose as often as real ones do.
- A fumble is a live ball that bounces, gets fallen on, scooped up or knocked out of bounds, with each level's own rules on who may run with it. (PR #573)
- Snaps go on the ground now and then, under center and in the shotgun, more often with a shaky snapper or quarterback and in the rain. (PR #573)
- Pass rushers strip the quarterback about as often as in real football, most of all when he never sees them coming or as he winds up to throw. (PR #573)
- Backs fumble at a real rate, and a sure-handed back fumbles far less than a loose one, at every level. (PR #573)
- The play log tells you who came up with the ball, for which side and how far he ran it. (PR #573)
- Look at: open a team meeting, say "Defense, you were flying around," then "Every job is open," then "Any questions?" (PR #561) the money other schools offer on your recruiting board, at a Group of 5 school and a Power 4 school. (PR #589) an NFL save, a one-on-one with a backup who started in college. (PR #319)

## 0.2.650 (19 Nov, shipped): make captain promises count (PR #565), fix main's Full tests: world log keeps spotlight, holiday hands yesterday's scenes (PR #566), memory diet lane M1: keep a person's college and recruiting parts only once used (PR #556), and 9 more
**TLDR:** 12 changes ship together. Promising a player he'll be a captain now means something. Keep your word when the team votes, or pay for it. Fix main's Full tests: world log keeps spotlight, holiday hands yesterday's scenes Plus 10 more below.
- Make captain promises count (PR #565): Promising a player he'll be a captain now means something. Keep your word when the team votes, or pay for it.
- "You'll be a captain" in a talk is now a real promise that shows on your promise list. (PR #565)
- It's judged when your team names its captains at camp. (PR #565)
- If the vote leaves him out, you name him anyway, and the locker room notices who he jumped. (PR #565)
- Your player believes it more when he's already one of the room's leaders. (PR #565)
- Fix main's Full tests: world log keeps spotlight, holiday hands yesterday's scenes (PR #566): no summary in the PR
- Memory diet lane M1: keep a person's college and recruiting parts only once used (PR #556): The game now needs about a gigabyte less memory in season, so clicks wait less on a Mac with 8 GB.
- High schoolers no longer carry college and recruiting records they haven't started yet. (PR #556)
- The game gives memory back after the transfer portal's busy weeks. (PR #556)
- Nothing in your world changes: the same seed plays exactly the same. (PR #556)
- Finish the development projects' follow-ups (PR #571): Development projects now feel like real staff work: your coaches tell you when one clicks or stalls, and you can read how a player takes to new work.
- Your position coach leaves a note when a project clicks, stalls or ends, and when one the staff before you set is still running. (PR #571)
- The Reports sub-tab shows your staff's clues on how fast a player picks up new technique and how his body takes to the weight room. (PR #571)
- A project now costs the rest of the room a little of the position coach's one-on-one time. (PR #571)
- The Squad's Development view has a Project column, and the Training screen can end a project the staff before you set. (PR #571)
- The coaches' season review reads the boss's record (PR #582): _Generated by Claude Code_
- SF2: personnel that fits the play, tight ends who run routes (scheme-fit items 1 and 2) (PR #574): Backup tight ends now catch passes, and the personnel your coaches send out fits the play they call.
- Your second and third tight ends run real routes and the quarterback reads them, so they earn targets, catches and stat lines, and their hands and route running count. (PR #574)
- Heavy sets with two or three tight ends come out mostly for runs and play action, light sets for straight dropbacks, about as real teams match their groups to the call. (PR #574)
- A head coach who prefers a personnel group leans his calls toward it instead of forcing it onto every down. (PR #574)
- Receivers line up off the ball beside an attached tight end, as in real two-tight-end sets. (PR #574)
- NIL pay gaps after the market fit (PR #572): The NIL desk's roster split now shows what other schools really pay a player like yours, and your players weigh the deal you set for next year.
- The roster split beside each player's box now matches what an AI school would pay him. It no longer reads well under it. (PR #572)
- A raise you give in the spring helps keep a player in the spring portal window. His own brand deals no longer count as pay. (PR #572)
- Rival schools now pay rotation players and backups their market price when it beats the split. (PR #572)
- Group of 5 schools pay their best signees about twice what they did. (PR #572)
- Support heads: a ready own assistant wins the head's post (minor bug 422) (PR #584): no summary in the PR
- The ear reads meanings: ear audit items 1 to 7 (PR #575): The people you talk to now understand what you mean, not only the words you pick. Say it your own way and you're heard right far more often, and you can turn to someone else in the room and ask him for something.
- Lines worded in ways nobody planned for are now read right about 19 times in 20, up from about 6 in 10. (PR #575)
- Turn to your scout or your assistant in the middle of a talk and ask him for something: he answers you by name and does it. (PR #575)
- A thank-you only ends a talk when you also say goodbye. (PR #575)
- Run checks in Settings lists every line that was misheard and why. A line whose call failed is left out of the score. (PR #575)
- Each line takes about two seconds longer to be heard. (PR #575)
- Make a recruit's answer to a visit the one he says, and read a firm recruit (PR #563): A recruit now answers your visit invitation in his own words, and what he says is what happens. When he's firm with another school, your staff tells you where you might still unsettle him.
- When you invite a recruit to an official visit, his yes or no in the conversation is his real answer. (PR #563)
- Confirming sets the visit he agreed to. He no longer says yes and then turns you down. (PR #563)
- A recruit firm with another school comes with your staff's read: the ground where a good point might unsettle him, or that he's locked in. (PR #563)
- Making those points really narrows the gap, but only good points on what he cares about can turn a firm commit. (PR #563)
- Fix minor engine bugs 409-412: the play action leftovers (PR #579): Quarterbacks now line up in the shotgun on dropbacks the way real teams do, and fast quarterbacks scramble faster than slow ones.
- Straight dropbacks come from the shotgun almost every time, as in the real league. (PR #579)
- The bootleg, the deep shot and the dig get called off play fakes more often. (PR #579)
- A fast quarterback outruns the rush when he breaks the pocket, and a slow one doesn't. (PR #579)
- Teams that run a lot of play fakes now read as play-action teams to their opponents' film. (PR #579)
- Recentre the five drifted 14-year-old tendencies (PR #583): no summary in the PR
- Look at: promise a backup a captaincy in the spring and see what camp brings. (PR #565) clicking around the screens in season, after loading a save. (PR #556) a player on a project, Development tab, Reports. (PR #571)
- Docs and tooling merged too, no game change: World test: the 2026 early entrant floor back at 30 (PR #577); Build a world: build the departments check on its own (PR #570); Docs: talk replies that match the game, and talks as a shortcut (PR #586); SF2 docs: the league's totals over main 349eefb, lane 9's kid test on the merged tree (PR #585).

## 0.2.638 (19 Nov, shipped): a rotating defensive line and real weather (PR #568)
**TLDR:** Defensive tackles now rotate like a real NFL line, and rain and strong wind hurt the passing game as much as they really do.
- Staffs rotate their tackles in waves. A star still plays most snaps, while a room of equals shares them. (PR #568)
- Rain makes long throws much harder to complete than short ones. (PR #568)
- A light breeze barely matters, but a 15-20 mph wind cuts passing the way it does in real games. (PR #568)
- Look at: a rainy or windy game's passing line, and your tackles' snap counts in the box score. (PR #568)

## 0.2.637 (19 Nov, shipped): make the 14-year-old tendencies test deterministic (PR #576)
**TLDR:** Make the 14-year-old tendencies test deterministic

## 0.2.636 (18 Nov, shipped): coaches answer with real specifics in live talks (PR #554)
**TLDR:** The coaches you talk to now give real answers about their scheme and their recruiting. Ask a coordinator what he'll run, or a recruiter who he's working, and you get specifics.
- Coordinators and candidates name their offense or defense, say how well your roster fits it, and say what it would take to switch. (PR #554)
- Assistants name the recruits they're working and the players who signed through them. (PR #554)
- In the holdover staff meeting, each coach answers for himself, and the right man speaks up. (PR #554)
- Coaches no longer act offended by a fair question. (PR #554)
- Holdover coaches only boast about what's actually true. (PR #554)
- Look at: a takeover's holdover meetings. Ask "What offense will you run?" and "Who have you been recruiting?" (PR #554)

## 0.2.635 (18 Nov, shipped): SF1: play action that works (scheme-fit item 3) (PR #545), negotiation lanes NG1, NG2, NG3, NG5, NG6: arguments that move a price, college and NFL (PR #567), ground lane G9: the race and the AI on Ground (PR #517)
**TLDR:** 3 changes ship together. Play action finally works: the run fake freezes linebackers and pass rushers, the line blocks for it, and coaches use it about as often as real NFL teams do. Arguments now work at the table: true numbers talk a player down to his real market, recruits hear the truth about your depth chart, and a veteran will take less if you promise to bring in help. Plus 1 more below.
- SF1: play action that works (scheme-fit item 3) (PR #545): Play action finally works: the run fake freezes linebackers and pass rushers, the line blocks for it, and coaches use it about as often as real NFL teams do.
- Any pass play can now come off a run fake, so you'll see play-action crossers, floods and even screens, not just three special plays. (PR #545)
- Defenders who read the backfield bite for a moment, longer for an undisciplined one and against a quarterback who hides the ball well. (PR #545)
- Play-action passes are no longer sacked one time in five: the back and the line protect the fake, and bootlegs get a pulling guard while the quarterback rolls away from the rush. (PR #545)
- Play callers fake most on early downs, in run-first systems like wide zone, and against defenses that keep biting. (PR #545)
- Negotiation lanes NG1, NG2, NG3, NG5, NG6: arguments that move a price, college and NFL (PR #567): Arguments now work at the table: true numbers talk a player down to his real market, recruits hear the truth about your depth chart, and a veteran will take less if you promise to bring in help.
- Tell a player or his agent what his season really was, and his ask comes down toward his market. Stretch the truth and he trusts you less. (PR #567)
- A recruit weighs what you say about his film and who's ahead of him against the truth, and an honest hard answer earns his respect. (PR #567)
- A short offer to a pro can come back as a one-year prove-it deal with incentives. (PR #567)
- Promise a veteran help and he'll take a little less, but he'll remember if you don't sign anyone. (PR #567)
- College prices now read each player's last season on the field. (PR #567)
- Ground lane G9: the race and the AI on Ground (PR #517): Every rival staff now recruits the way you do, on the ground, and you can see the race for each kid. Watch for the signs when a commit starts to waver, and make your call.
- Rival recruiters are people with their own styles, areas and favorite schools. (PR #517)
- You hear about rival visits from the schools and coaches who trust you. (PR #517)
- A wavering commit comes with a warning and one call from you. (PR #517)
- What you say about a rival gets checked, and a lie costs you. (PR #517)
- Other staffs find kids through the people they know, not by magic. (PR #517)
- Look at: a game's play-by-play for "play-action" calls, and how your quarterback does off the fake. (PR #545) a contract talk with a veteran after you quote his real numbers, then promise him help. (PR #567) the rival recruiters working your areas. (PR #517)

## 0.2.632 (18 Nov, shipped): end a development project when he moves to a new staff (PR #557), talks know the time of year (PR #558), a moved man isn't picked for either project at his first checkpoint (PR #562), and 4 more
**TLDR:** 7 changes ship together. Development projects now belong to the staff that set them, so a player who arrives on your team brings no one else's project and your rooms keep their real number of slots. The people you talk to now know what time of year it is. In January a player talks about winter workouts, spring practice and the portal window, not the next game. Plus 5 more below.
- End a development project when he moves to a new staff (PR #557): Development projects now belong to the staff that set them, so a player who arrives on your team brings no one else's project and your rooms keep their real number of slots.
- A player who transfers, signs or is drafted starts fresh with his new staff. (PR #557)
- His last staff's project shows as a note on his Development tab and takes no slot. (PR #557)
- Every staff in the world follows the same rule, so rooms never run past their slots. (PR #557)
- Talks know the time of year (PR #558): The people you talk to now know what time of year it is. In January a player talks about winter workouts, spring practice and the portal window, not the next game.
- Every conversation knows where your team is in its year and what's coming next. (PR #558)
- Players know when their place gets decided: spring practice, fall camp, OTAs or training camp. (PR #558)
- College players know when the transfer window opens and closes. (PR #558)
- Asking for proof, a player names the next real moment, not a game that isn't coming. (PR #558)
- A moved man isn't picked for either project at his first checkpoint (PR #562): no summary in the PR
- Negotiation lane NG4: each player's own lowest number and one trust (PR #546): Every pro now has his own lowest number, so a player who trusts you, plays for a winner or comes home will take a little less, and a lowball no longer slips past a man who claims not to care about money.
- Each player's lowest number reads his trust, his bond with the head coach, your club's winning, his home state and how much money matters to him. (PR #546)
- Before free agency his agent knows what other clubs would pay, and he takes a little less for a sure deal now. (PR #546)
- A talk that builds his trust in you now counts toward his contract too. (PR #546)
- Offers under his lowest number fall short, whatever else they promise. (PR #546)
- Coach bonds: the world measure and its two fixes (PR #564): Players now come to trust the position coach who works with them every day, and more of them follow a coach they were close to when he moves.
- Trust with an assistant grows over two years together. (PR #564)
- Close bonds ("in his corner") with position coaches are far more common. (PR #564)
- Players follow a close head coach or position coach to his new school about as often as before bonds, now for the bond's own reasons. (PR #564)
- NIL at market price: inherited deals, bids read at the school's level, Group of 5 money fitted to real pay (PR #544): College money now looks like the real market: your inherited stars keep what the market pays them, and every school pays at its own level.
- The roster you inherit keeps each player's market price or last year's pay, where that beats the roster split. (PR #544)
- The NIL desk marks the old staff's deals and shows each player's market price beside the roster split. (PR #544)
- Power conference starters are priced near real starter pay at every position. (PR #544)
- Group of 5 budgets and pay are now at real levels, with the quarterback paid the most. (PR #544)
- "Paid last year" counts only school and collective money, not his own brand deals. (PR #544)
- Talks: "Heard as" says how a line really went (the landing read) (PR #547): Heard as" under your typed lines now tells you plainly how each line went. A recruit's best point now lands on your case even when you say it with care, and a hello is just a hello.
- Each line reads as landed, helped a little, didn't move him, cost you a little or didn't land, instead of "hard to tell how it landed". (PR #547)
- With a recruit, the read is about your case with him. It also tells you when you've made your case for the day, or when nothing of yours backs up what you named. (PR #547)
- Saying your best point warmly to a recruit no longer cancels it. (PR #547)
- A greeting, a task, news about someone else or a goodbye gets no guess at how it landed, and a greeting is never taken as dodging his question. (PR #547)
- A warm word to one of your players can land now, and how he's taking things that day counts once a line. (PR #547)
- Look at: a transfer's Development tab, Focus, then Development projects. (PR #557) a one-on-one with a player in January or February. (PR #558) re-signing a veteran after a winning season, then after a losing one. (PR #546)

## 0.2.625 (18 Nov, shipped): coaches walk you through the season from the world's records (PR #540)
**TLDR:** Your coaches now really break down a season when you ask them, with the numbers, the games that slipped away and the players who struggled.
- Ask a coordinator how the year went and he walks you through it: points and yards against the conference, third downs, red zone, big plays, takeaways. (PR #540)
- He names the games that got away and the starters who struggled or stood out at their spot. (PR #540)
- A coach hired after last season tells you it wasn't his season, then gives what he saw on the tape. (PR #540)
- Push for more and he gives you the rest; sharper coaches see more. (PR #540)
- Ask a coach about one of his players and he knows how the player's numbers rank against the conference's starters. (PR #540)
- Look at: a staff meeting with a new coordinator at the start of a career. (PR #540)

## 0.2.624 (18 Nov, shipped): name a player's stat line by its year and show the season so far (PR #549), let you start development projects from the Development tab (PR #552), ask before a goodbye closes a live talk (PR #553), and 2 more
**TLDR:** 5 changes ship together. A player's card now says which season its stats are from, and shows the season being played so far, so you are not looking at last year's numbers by mistake. You can now start development projects for your own players: a skill project with his position coach, or a body project with the strength staff, with your staff's honest read before you commit. Plus 3 more below.
- Name a player's stat line by its year and show the season so far (PR #549): A player's card now says which season its stats are from, and shows the season being played so far, so you are not looking at last year's numbers by mistake.
- The hover card and compare name the season ("2024 season") instead of "Last season". (PR #549)
- Until a college season's title game is played, its numbers so far show on their own line. (PR #549)
- NFL players show this year's numbers so far until the regular season ends. (PR #549)
- A pro's card shows his pro seasons, not his old college year. (PR #549)
- Let you start development projects from the Development tab (PR #552): You can now start development projects for your own players: a skill project with his position coach, or a body project with the strength staff, with your staff's honest read before you commit.
- Start or end a skill project or a body project from a player's Development tab, under Focus. (PR #552)
- Before you confirm, see your staff's read of what it could add as a range, the practice time, what it costs his other technique, and the extra wear. (PR #552)
- Each position room keeps its real number of project slots, and the strength staff runs one body project a room. (PR #552)
- The Training screen's Players tab shows every room's projects at a glance. (PR #552)
- Ask before a goodbye closes a live talk (PR #553): If a line of yours sounds like a goodbye, the talk no longer shuts on you. You get a quick choice to keep talking or end it.
- When something you say sounds like you are wrapping up, a prompt asks if you want to continue. (PR #553)
- Continue keeps the talk going, and what you said still counts. (PR #553)
- End closes the talk the way it did before. (PR #553)
- Typing "end the talk" still ends it straight away. (PR #553)
- Support staff as full departments (PR #531): Your support staff are now real departments, and how many good people you can afford changes how your players grow, heal and keep their grades.
- Trainers, dietitians, sports scientists, tutors and a behavioral health clinician are people on your staff page, each with their own track record. (PR #531)
- A rich program with a deep staff finds injuries sooner and keeps its backups healthier; a thin one looks after its starters first. (PR #531)
- A good dietitian gets a young lineman to his playing weight sooner, and a clinician helps a player through a death in the family or a benching. (PR #531)
- Assistants step up to run departments, and other teams hire your best ones away. (PR #531)
- High schools have a full-time athletic trainer, a part-time one or none. (PR #531)
- Make the search bar fast (PR #555): The search bar (⌘K) now answers as you type instead of lagging behind, and tells you when it is still looking or could not finish.
- Typing no longer queues up a search for every letter. (PR #555)
- Players, coaches, teams, towns, records, notes and mail are found much faster in a big world. (PR #555)
- Shows "Searching…" while it works, and a plain message if the game is busy. (PR #555)
- Look at: hover a player in January, before the title game. (PR #549) a young player's Development tab, Focus, then Development projects. (PR #552) say "okay, that's all for now" in any talk. (PR #553)
- Docs and tooling merged too, no game change: Revert world additions 1, 6 and 7 (docs) (PR #551); Engine gaps: the 30 agreed items, lanes EG1-EG7, match_check's counts and how-it-works… (PR #541).

## 0.2.619 (18 Nov, shipped): capital lane CS5: the Pecking order screen (PR #539), coach and player bonds (PR #542), scheme-fit lane SF3: a blocked man is out of the play (PR #533)
**TLDR:** 3 changes ship together. Capital now has a Pecking order page: see where the press ranks your conference's facilities each July, how you have moved, and what your donors whisper about rivals' building plans. Players now build a real bond with each coach who works with them, from a stranger up to someone who sees you like a big brother, a father or a grandfather. How you handle the hard moments counts most. Plus 1 more below.
- Capital lane CS5: the Pecking order screen (PR #539): Capital now has a Pecking order page: see where the press ranks your conference's facilities each July, how you have moved, and what your donors whisper about rivals' building plans.
- Every program in your conference ranked on facilities, with its move since last July, its newest building and why the press rates it there (PR #539)
- The drive you know of for each rival: public with how far along it is, a building going up, or a rumor (PR #539)
- Your own rank over the years as a line (PR #539)
- A list of what your donors have heard about rivals' quiet campaigns (PR #539)
- Coach and player bonds (PR #542): Players now build a real bond with each coach who works with them, from a stranger up to someone who sees you like a big brother, a father or a grandfather. How you handle the hard moments counts most.
- Every player has a bond with you and with your staff that grows through the season, faster with the coaches he sees every day. (PR #542)
- Being there after a death, an injury or a hard loss moves a bond more than months of practice. (PR #542)
- Close players follow instructions more often, take your talks to heart, take coaching a little better and are slower to leave. (PR #542)
- Bonds have a cost: favoritism the room notices, real hurt when a coach leaves, and a colder start for the coach who follows a beloved one. (PR #542)
- Tell the game how you grew up in setup: a kid raised the same way finds something in common with you. (PR #542)
- Scheme-fit lane SF3: a blocked man is out of the play (PR #533): Your offensive line now decides how far your backs get. A great line opens real lanes, a weak one leaves its backs meeting tacklers early, and a defender tied up on a block has to get free before he can make the tackle.
- A defender locked on a block can no longer reach out and drag the runner down: only one who is beating his blocker gets an arm on him. (PR #533)
- As the back comes, the defender winning his block comes off it fast, and the one losing it stays stuck. (PR #533)
- Run blocking on your line and block shedding on your front now show in yards a carry. (PR #533)
- Backs read blocks the same way, so a walled-off defender no longer scares them out of a lane. (PR #533)
- Coaches pick their runs against each front from the new results. (PR #533)
- Look at: Capital, then Pecking order, after the July ranking. (PR #539) a player's People tab, "His coaches", and a coach's profile, "Closest to him". (PR #542) your backs' yards before contact behind your best and worst lines, and a run defense with strong block-shedders up front. (PR #533)
- Docs and tooling merged too, no game change: Negotiation that responds to arguments: the spec and lanes (PR #543); World additions: spec for the agreed items 1, 6 and 7 (docs) (PR #548).

## 0.2.616 (18 Nov, shipped): opening a save closes the open world before reading the file (PR #535)
**TLDR:** Loading a save is lighter on memory now: the game lets go of the world you had open before it reads the next one, so big worlds load on an 8 GB Mac.
- Loading a save while a career or world is open no longer holds two worlds in memory. (PR #535)
- Big worlds' saves and autosaves load again on 8 GB Macs. (PR #535)
- If a file can't be opened, you land back on the start page instead of a broken career. (PR #535)
- Look at: load your latest save from the Load page. (PR #535)
- Docs and tooling merged too, no game change: Design: coach and player bonds (proposed, not confirmed) (PR #537); Coach bonds: Cain agreed to the design and all 7 questions (PR #538).

## 0.2.615 (17 Nov, shipped): capital lane CS3: the drive screen (PR #526), capital lane CS2: the Donors screen (PR #525), coach fire: fire by the kind of work, targeting and the spark (PR #530), and 1 more
**TLDR:** 4 changes ship together. Your capital campaign now has its own page: see how close the goal is, who gave and what moved them, and make the calls that are yours. Capital's Donors screen shows who could fund your next building, how hot donors are for your program, and lets you book a lunch or dinner with one. Plus 2 more below.
- Capital lane CS3: the drive screen (PR #526): Your capital campaign now has its own page: see how close the goal is, who gave and what moved them, and make the calls that are yours.
- The drive page shows the goal, how much is paid in, pledged and still to raise, and the four stages of the campaign. (PR #526)
- Every pledge is listed with the moment that brought it, like a top-10 pick or a conference title. (PR #526)
- The lead donors who are waiting for you are named, with what they'd give to. (PR #526)
- Your AD says where he stands, and you can set the goal, go public early, work the lead donors yourself or push him to borrow. (PR #526)
- Capital lane CS2: the Donors screen (PR #525): Capital's Donors screen shows who could fund your next building, how hot donors are for your program, and lets you book a lunch or dinner with one.
- A new Donors screen under Capital lists your donors with what the development office thinks they could give, how close each is to you and when you last met. (PR #525)
- A fever bar shows how hot donors are after your big moments and when it will fade. (PR #525)
- Each donor has a page: what drives them, what they remember of you, who they talk to and your development director's read. (PR #525)
- Book a weekday lunch or dinner from the page, or call one off. (PR #525)
- Coach fire: fire by the kind of work, targeting and the spark (PR #530): Your pregame and halftime words now reach the field the way real emotion does: a fired-up hitter hits harder and goes for the ball, but a pocket passer pushed past his best pitch gets jumpy and misses throws.
- Every player has his own best pitch: a hot-tempered hitter plays best fired up, a calm pocket passer plays best calm. (PR #530)
- Fire adds strength, effort and hitting power up to that pitch; past it he loses accuracy, reads and discipline, and takes more chances. (PR #530)
- Big hits, forced fumbles and fourth-down stops lift the teammates on the field for a few snaps, and the man who got hit can hear footsteps over the middle. (PR #530)
- College targeting is called by its era's rule, with ejections and the next game's first half; the NFL fines its hits from what happened in the games. (PR #530)
- The play log shows it: big hits, players who came in hot, a receiver who heard footsteps, ejections. (PR #530)
- Capital lane CS4: the project screen (PR #532): The Capital section now has a Project page for the building going up, with the rooms it holds, its timeline and the strings donors put on it. When costs run over, you see what each answer would do before you choose.
- See the rooms a new building adds or moves, and what each one gives you (PR #532)
- Answer a cost overrun by cutting rooms, waiting a year or borrowing, with a preview first (PR #532)
- Grant or turn down a donor's call about his gift (PR #532)
- See how the team practices while the building goes up (PR #532)
- Look at: the Capital section's The drive, once your program has a campaign under way. (PR #526) Capital, Donors, in the sidebar when you coach a college program. (PR #525) give a fiery talk before a playoff game and read the play log for your hitters, then try a calm talk with your pocket passer. (PR #530)
- Docs and tooling merged too, no game change: Design: support staff as full departments (proposed, not confirmed) (PR #528); Support departments: Cain agreed to all seven questions (PR #529); Memory diet: the research and the agreed items (docs) (PR #534); GAPS.md: start the gaps list with the coach-depth findings (PR #536).

## 0.2.611 (17 Nov, shipped): capital lane C5: the facilities race and the press (PR #521), ground lane S3: the school visit screen (PR #514), capital lane C6: high school and NFL facilities (PR #523), and 1 more
**TLDR:** 4 changes ship together. The facilities race now has a voice. Rivals' new buildings can cost you recruits and you're told why, your donors pass on what rivals are quietly raising for, and every July the press ranks your conference's facilities. A school visit is now a scene you play: walk the stops, sit down with the head coach, and watch a new name's blanks fill as you go. Plus 2 more below.
- Capital lane C5: the facilities race and the press (PR #521): The facilities race now has a voice. Rivals' new buildings can cost you recruits and you're told why, your donors pass on what rivals are quietly raising for, and every July the press ranks your conference's facilities.
- When a recruit picks a rival, the reasons can name the rival's new weight room, locker room or other room over yours. (PR #521)
- Your donors tell you, over dinner or in the suite before kickoff, when a rival is quietly raising money for a new building, and roughly how far along it is. (PR #521)
- Rumors from a donor who was in the room are close to the truth. Word heard through friends is vaguer. (PR #521)
- Each July the press publishes a facilities pecking order for every conference, with where you stand and how far you moved. (PR #521)
- Ground lane S3: the school visit screen (PR #514): A school visit is now a scene you play: walk the stops, sit down with the head coach, and watch a new name's blanks fill as you go.
- The visit shows its stops in order, with the sign-in sheet of who came before you. (PR #514)
- You see where the school's kids went and where you stand with the coach. (PR #514)
- A new name appears with what the public thinks, what the coach says and five blanks to fill. (PR #514)
- It shows who heard of him first. (PR #514)
- Skip the visit and get its result line. (PR #514)
- Capital lane C6: high school and NFL facilities (PR #523): Facilities now matter at every level: high school coaches can work a stadium bond through town, and NFL head coaches ask the owner for the room they need.
- High schools have a weight room, film room, locker room, turf field and stadium, each helping its own part of the program. (PR #523)
- Stadium bonds go to the town's vote in May and November; your season and your nights at the Rotary club and the phone bank move the yes share. (PR #523)
- A new district stadium is shared, so your crosstown rival plays in it too. (PR #523)
- NFL clubs' rooms move the players' report card, and you ask the owner for one room a year; winning and other teams' interest make him hard to refuse. (PR #523)
- Capital lane CS1: the Campus screen (PR #527): Your campus now has its own screen: a map of your buildings and rooms, how each one stacks up against your conference, and a button to ask your athletic director for a renovation.
- See every building with its rooms and their levels (PR #527)
- Gold squares show what a building under way or a summer renovation will add (PR #527)
- Each room lists what it unlocks and how it reads against the conference's best (PR #527)
- Ask your athletic director to renovate a room and see his answer (PR #527)
- Compare your campus with your rival's (PR #527)
- Look at: your news on 1 July, and the why-lines on recruits you lost. (PR #521) open this week's scene on a road day from the week board. (PR #514) the owner meeting's room asks, and the boss meeting's facility ask at a high school. (PR #523)
- Docs and tooling merged too, no game change: CLAUDE.md: small fixes and docs merge on green (docs) (PR #524).

## 0.2.607 (17 Nov, shipped): capital lane C4: your week and scenes (PR #522)
**TLDR:** Your donors now live in your week. Dinners, the suite before kickoff and the spring caravan sit beside your other scenes, and you choose the rooms a recruit tours on his official visit.
- Your development office puts donors worth your time on your week, each with a reason, and you can book your own dinners. (PR #522)
- In season your only donor hour is the suite before a home game. (PR #522)
- On an official visit you pick the three rooms he sees, and he notices what you skip. (PR #522)
- When a donor whose name is on a building lands in scandal, you decide whether the name comes down. (PR #522)
- Groundbreakings, reveal videos and ribbon cuttings keep who was on stage, how the recruits took it and the next day's headline. (PR #522)
- Look at: a spring week's schedule, then an official visit weekend. (PR #522)

## 0.2.606 (17 Nov, shipped): speed lane: very fast players as rare as real ones (PR #512), coach voice: how you talk, read and reacted to (PR #519), capital lane C3: the money and the drive (PR #520)
**TLDR:** 3 changes ship together. Burners are as rare as in real football now: a 4.2 forty is a once-a-draft event, not a handful every spring. How you talk now matters. Your players, staff, boss and recruits hear your heat, your language and who you aim it at, and they react the way real people would. Plus 1 more below.
- Speed lane: very fast players as rare as real ones (PR #512): Burners are as rare as in real football now: a 4.2 forty is a once-a-draft event, not a handful every spring.
- Very fast prospects at the combine come up about as often as in the real NFL draft. (PR #512)
- A player's top speed comes from his body. Hard work in the weight room still trims a little, but no longer turns a 4.5 man into a 4.4 man. (PR #512)
- Freaks still exist: the fastest men still run 4.2s, and big men who fly are as common as real ones. (PR #512)
- Coach voice: how you talk, read and reacted to (PR #519): How you talk now matters. Your players, staff, boss and recruits hear your heat, your language and who you aim it at, and they react the way real people would.
- Pick how you talk in your coach profile, then let your real words reshape your reputation over a season. (PR #519)
- Fire aimed at the opponent reads as passion; aimed at a player with no trust behind it, it reads as abuse. (PR #519)
- Players answer in kind, from "Hell yeah, coach" to going quiet. (PR #519)
- A pattern of mistreatment brings complaints, an outside review and possibly a firing for cause. (PR #519)
- AI coaches have their own styles, and their players and staff react by the same rules. (PR #519)
- Capital lane C3: the money and the drive (PR #520): Winning now brings in money. Titles, a Heisman and top-10 picks set your donors giving, and every program raises its buildings through a real campaign with choices that matter.
- Big moments set off a giving fever that builds over a run and fades over two years. (PR #520)
- Each program's drive runs a feasibility study, a quiet phase, a public launch and a close, and rival schools run theirs on the same rules. (PR #520)
- Donors choose between NIL and buildings one by one. Pushing a donor toward the building leaves less for NIL. (PR #520)
- Some gifts come with strings that show up later. You can go public early, push your athletic director to borrow, or answer a cost overrun. (PR #520)
- Look at: the combine results in your first draft class. (PR #512) your coach page's "How you come across" after a few heated talks. (PR #519) the news after a conference title or a top-10 pick. (PR #520)

## 0.2.603 (17 Nov, shipped): capital lane C2: the rooms and the campus (PR #516)
**TLDR:** Your campus is now made of real rooms, from the locker room to the NFL wall, and each one does something. Build, renovate and watch rivals answer.
- Thirteen rooms per program, each with a level, starting from every school's real buildings. (PR #516)
- Rooms age and are read against the best in your conference, so a rival's new weight room makes yours look older. (PR #516)
- Each room has its own effect: the weight room grows bodies, the recovery center gets hurt players back sooner, the content studio helps your players' deals, the locker room makes visits count. (PR #516)
- In the year before a new building opens, your team works in temporary space. (PR #516)
- Recruits now care about campus life, some of them a lot. (PR #516)
- A crash a few seasons in, when the NFL added a team, is fixed. (PR #516)
- Look at: your program's rooms once the Campus screen arrives. (PR #516)

## 0.2.602 (17 Nov, shipped): days wait for a running autosave instead of copying the world (PR #515), talks that know where they stand and what is between you (PR #507), progression step 5: slower closing near the top and fitted trims hold the star count (PR #518)
**TLDR:** 3 changes ship together. The game no longer freezes for minutes when you press Continue while it autosaves. The people you talk to now know where they stand and what's between you: a senior talks about the draft, a player you met last week knows you're new, and one you've coached for years remembers your promises. Plus 1 more below.
- Days wait for a running autosave instead of copying the world (PR #515): The game no longer freezes for minutes when you press Continue while it autosaves.
- Pressing Continue during an autosave now waits a few seconds for the save to finish, then plays. (PR #515)
- The button says "Finishing the autosave…" while it waits. (PR #515)
- Macs with 8 GB of memory no longer run out of memory during an autosave. (PR #515)
- Talks that know where they stand and what is between you (PR #507): The people you talk to now know where they stand and what's between you: a senior talks about the draft, a player you met last week knows you're new, and one you've coached for years remembers your promises.
- Players know their eligibility, the draft and their place, and a man in his last season never talks about transferring. (PR #507)
- Everyone knows their history with you and the time of year: how long you've been there, the games and promises between you, your last talk, and how far they trust you. (PR #507)
- Your boss tells you his goals and how the money works, and writes down what you commit to without making you prove every sentence. (PR #507)
- People you push argue with reasons, ask one thing at a time, and take a no once you make it final. (PR #507)
- "Any questions?" gets a real question back, a thank-you no longer ends a talk, and calls end with a goodbye. (PR #507)
- Progression step 5: slower closing near the top and fitted trims hold the star count (PR #518): no summary in the PR
- Look at: press Continue a few times in a row over ten minutes of play. (PR #515) a one-on-one with a player in your first weeks, then your goals meeting with the athletic director. (PR #507)
- Docs and tooling merged too, no game change: Scheme fit lane SF0: fit_check, the audit's measuring tool (PR #513).

## 0.2.599 (17 Nov, shipped): ground lane S7: your men and your desk (the staff carousel and assistant desk screens) (PR #511)
**TLDR:** Your staff now has a home on the Ground menu: see who another school is after, counter before he walks, and see every man's ground, mood and record in one place. Assistants get their own desk.
- A warning when another school wants one of your men, with his face, what pulls him each way and your read of him (PR #511)
- Three counters (a raise, a title, a promise), each showing how far it reaches and what it costs (PR #511)
- Who could take his area, and what your standing loses with him (PR #511)
- Every man's areas, mood and record, and the areas nobody works (PR #511)
- An assistant's desk: your list, his answers, his memory of you and your goals (PR #511)
- Look at: Ground, "Your men" (head coach) or "Your desk" (assistant) (PR #511)

## 0.2.598 (17 Nov, shipped): ground lane S4: the lead card screen (PR #492), ground lane G10: your staff's ground and the assistant seat (PR #491), progression step 6: screens show "99+" where a read passes 99 (PR #503), and 2 more
**TLDR:** 5 changes ship together. Ground has a Leads screen: open a kid someone told you about and see who told you, which of the five blanks are filled and by whom, who else is on him, and what to do next. Your assistants now have ground of their own: each works his own areas on the map, and losing one costs you the people he knew. As an assistant, you bring kids to your head coach and earn his trust in your eye. Plus 3 more below.
- Ground lane S4: the lead card screen (PR #492): Ground has a Leads screen: open a kid someone told you about and see who told you, which of the five blanks are filled and by whom, who else is on him, and what to do next.
- Your leads sit in a strip; pick one to open his card. (PR #492)
- The five blanks show who filled each and when, with a button on the open ones. (PR #492)
- A timeline shows who heard about him and who offered, against the day the services update. (PR #492)
- Offer him, fill the open blank first, or let him go; each says what it risks. (PR #492)
- Once he's your find, the card follows how he blooms. (PR #492)
- Ground lane G10: your staff's ground and the assistant seat (PR #491): Your assistants now have ground of their own: each works his own areas on the map, and losing one costs you the people he knew. As an assistant, you bring kids to your head coach and earn his trust in your eye.
- Your recruiting coordinator gives each assistant his areas by who he knows there, and you can move anyone on a Monday. (PR #491)
- A young coach can ride along with a veteran and meet his high school coaches. (PR #491)
- When another school wants one of your men, you get a few days to counter with a raise, a title or a promise. (PR #491)
- A coach who leaves takes his ties with him, and the kids he recruited may waver until you call them. (PR #491)
- As an assistant, bring your head coach two kids a week; he signs them or says wait, and his August verdict follows you. (PR #491)
- Progression step 6: screens show "99+" where a read passes 99 (PR #503): When your staff thinks a player might be better than 99, his rating now says so: the range ends in "99+".
- A range that reaches past the top reads like "97-99+". (PR #503)
- Ranges below the top look the same as before. (PR #503)
- Fix the "Ask in your words" 400: nullable enums as anyOf, and a check on every schema (PR #509): Asking in your own words works again: type a search like "safeties from South Carolina" and the board fills in the search for you.
- The Find box no longer answers with an AI error on most questions. (PR #509)
- The analyst's stat questions no longer fail the same way. (PR #509)
- Capital lane C1: the donors (store only) (PR #510): no summary in the PR
- Look at: open Leads after your staff has been to a few schools. (PR #492) your inbox after the first day of a new college job, for your coordinator's areas letter. (PR #491) the best athletes' speed or strength reads on your roster. (PR #503)
- Docs and tooling merged too, no game change: Spec: how you talk, your coaching voice read and reacted to (PR #504); Scheme fit: the 25 agreed items and their lanes (docs) (PR #505); Coach fire on the field: the agreed spec (docs) (PR #506); Capital: the facilities layer spec and lane plan (PR #508).

## 0.2.593 (17 Nov, shipped): ground lane G5: the week's scenes played (PR #494)
**TLDR:** Your recruiting week now plays out as real scenes: walk into a high school coach's office, run your own clinic, sit with families on junior day and take the call the morning a kid decides.
- A school visit goes stop by stop: the sign-in sheet shows who was in before you, the coach's office gives you his list, and your eye can catch a kid in the weight room nobody listed. (PR #494)
- Your clinic, open practices and the state coaches' convention warm many coaches at once, fastest with the ones who run your scheme, and the hallway is where the names come out. (PR #494)
- Junior days, visit weekends and the spring game let you sit with families, hear from player hosts and offer on the spot; from 2027 the spring game is yours to hold or skip. (PR #494)
- Every scene ends on one line of what you walked away with, and any scene you hand to your coordinator still comes back with his line. (PR #494)
- Look at: your next school visit or your spring clinic from the week's plan. (PR #494)

## 0.2.592 (17 Nov, shipped): progression step 4c: no 99 wall, a thin top past 99, the bench by body weight (PR #502)
**TLDR:** The best players can now go past 99 under the hood, so true freaks stand out from merely great players. Big men's bench numbers now follow their weight, as they do at the real combine.
- Ratings no longer stop at 99. Past the mid-90s each extra point gets harder, so a 100+ arm is about as rare as a 4.25 forty. (PR #502)
- Elite prospects are as uneven as anyone else. A top talent can have one standout tool and a weaker spot. (PR #502)
- Bench press reps follow body weight, and the strongest men in the weight room can reach the 40-rep club. (PR #502)
- Vertical jumps top out near the real record instead of running far past it. (PR #502)
- Look at: the combine numbers of the biggest, strongest linemen in a draft class. (PR #502)

## 0.2.591 (17 Nov, shipped): CI: screen tests share each small world; retry runners that shut down (PR #495), live talks: your boss writes down what you commit to (PR #500), let updates skip a pending older version (PR #501)
**TLDR:** 3 changes ship together. CI: screen tests share each small world; retry runners that shut down Your athletic director now writes down what you commit to. Promise to keep the state's best player home or to win eight games, and it goes on his goals sheet, or he tells you why not. Plus 1 more below.
- CI: screen tests share each small world; retry runners that shut down (PR #495): no summary in the PR
- Live talks: your boss writes down what you commit to (PR #500): Your athletic director now writes down what you commit to. Promise to keep the state's best player home or to win eight games, and it goes on his goals sheet, or he tells you why not.
- Commitments to your boss become goals he judges you on, or he says they're already on his list, below his bar or not something he can measure. (PR #500)
- Promises to a parent, a coach on your staff or your boss now count, not only promises to players. (PR #500)
- "Heard as" now says how a line went with each person, on their own scale, and when you didn't answer their question. (PR #500)
- People stop asking the same question over and over once you've answered. (PR #500)
- Asked why he should keep his job, a coordinator makes his case. (PR #500)
- Let updates skip a pending older version (PR #501): If you leave AFM open after an update downloads, it now keeps looking and swaps in any newer version, so one restart gets you the latest.
- AFM keeps checking for updates while a restart is waiting. (PR #501)
- A newer version replaces the waiting one, and the prompt names the newest version. (PR #501)
- You still get the save-your-career prompt before restarting. (PR #501)
- Look at: the athletic director's goals meeting, then tell him what you'll deliver this season. (PR #500) leave an update waiting, then check for updates again after a newer one ships. (PR #501)

## 0.2.588 (16 Nov, shipped): ground lane S8: the ground report screen (PR #496), progression step 4b part 2: the 10-yard split from his own run, with a first-step gift (PR #497), college followers retuned so the biggest stars reach 500,000 (PR #499)
**TLDR:** 3 changes ship together. At the end of your first spring, Ground writes you a report: your goals as verdicts, the kids you found, where your ground grew and who outworked whom. The 10-yard split is now each player's own first step. Two men with the same forty can split 0.1 s apart, the way real quick-twitch players stand out. Plus 1 more below.
- Ground lane S8: the ground report screen (PR #496): At the end of your first spring, Ground writes you a report: your goals as verdicts, the kids you found, where your ground grew and who outworked whom.
- Your goals read as Met, Mostly, Partly or Missed, each with why (PR #496)
- Your finds show with their faces and how far they have bloomed (PR #496)
- Your ground by area, February to August, with lost ground marked (PR #496)
- Who outworked whom in each area, counted in signs (PR #496)
- The miss, a setback, your AD's word and the paper's (PR #496)
- Progression step 4b part 2: the 10-yard split from his own run, with a first-step gift (PR #497): The 10-yard split is now each player's own first step. Two men with the same forty can split 0.1 s apart, the way real quick-twitch players stand out.
- Every testing day's 10-yard split comes from the same run the player has on the field. (PR #497)
- Some players have an explosive first step for life, and some start slowly, at the same forty. (PR #497)
- Big men's splits follow the real curve by weight. (PR #497)
- Players get going a touch slower on the field, in line with real tracking, so scoring and sacks sit a bit closer to the NFL's. (PR #497)
- College followers retuned so the biggest stars reach 500,000 (PR #499): The biggest college stars now build national followings, and a Heisman or an All-America season makes a player famous, so college players can now have social media storms.
- College honors such as All-America seasons, national awards and the Heisman now raise a player's fame and following. (PR #499)
- The best-known college names now reach hundreds of thousands of followers, and a few reach close to a million. (PR #499)
- A college star with a huge following can now get caught in a social media storm, just like a pro. (PR #499)
- Most college players keep modest followings, the way they do in real life. (PR #499)
- Look at: Ground, Ground report, after the week before your first game. (PR #496) your linemen's 10-yard splits on the Body and testing tab. (PR #497) the follower count on a Heisman winner's player page after the February update. (PR #499)
- Docs and tooling merged too, no game change: Fix conflict markers in draft.md (PR #498).

## 0.2.585 (16 Nov, shipped): live talks: every person plays toward his own goals, and stays on topic (PR #480), ground lane G8: a following and famous names (GR42-GR46) (PR #472), ground lane G11b: favors, switched off (PR #488)
**TLDR:** 3 changes ship together. The people you talk to now know what the talk means to them, and they answer what you actually said. Famous NFL names now run in families, and a recruit's following matters: the hype kid makes national news, lifts your brand and weighs your stage when he picks. Plus 1 more below.
- Live talks: every person plays toward his own goals, and stays on topic (PR #480): The people you talk to now know what the talk means to them, and they answer what you actually said.
- A coordinator you inherit fights for his job: he makes his case from his record, asks where he stands and takes bad news his own way. (PR #480)
- Everyone knows who you are in the room, so nobody mixes you up with the coach you replaced. (PR #480)
- Small talk stays small: ask about the family and he tells you about his family. (PR #480)
- An offer gets a real answer before he brings up his own worries. (PR #480)
- The talk page now shows what's at stake before you start. (PR #480)
- Ground lane G8: a following and famous names (GR42-GR46) (PR #472): Famous NFL names now run in families, and a recruit's following matters: the hype kid makes national news, lifts your brand and weighs your stage when he picks.
- Sons and nephews of the world's Pro Bowlers and Hall of Famers come through high school with the family name and its hype. (PR #472)
- The commitments of the class's best-known recruits make big news, and the biggest one leads the national news. (PR #472)
- Landing a recruit with one of the class's biggest followings lifts your brand exposure for a year. (PR #472)
- Recruits with big followings care more about a program's stage. (PR #472)
- College players and recruits with huge followings can now land in a social media storm. (PR #472)
- Ground lane G11b: favors, switched off (PR #488): no summary in the PR
- Look at: meet a holdover coordinator in your first week and ask him why you should keep him. (PR #480) a recruit's family notes for a famous father, and the recruiting news when the class's biggest following commits. (PR #472)

## 0.2.582 (16 Nov, shipped): progression step 4b: drills on real, a jump knack, thin fast 3-cone and shuttle, no printed limits (PR #490), ground lane S5: the person screen (PR #489), ground lane G6: the offseason campaign (PR #493)
**TLDR:** 3 changes ship together. Combine numbers now look like a real combine: real jump averages by position, the odd explosive leaper, and agility records that are hard to touch. Every coach, trainer and family on your ground now has a page: his face, what he keeps of you in his own words, and what your standing gets you. Plus 1 more below.
- Progression step 4b: drills on real, a jump knack, thin fast 3-cone and shuttle, no printed limits (PR #490): Combine numbers now look like a real combine: real jump averages by position, the odd explosive leaper, and agility records that are hard to touch.
- The vertical and broad jump spread like real ones, and strong legs help. (PR #490)
- Quarterbacks and backs no longer broad jump like receivers. (PR #490)
- The very fastest 3-cones and shuttles are rare, as they are in real life. (PR #490)
- Drill results are no longer capped, so a record-breaking day prints as it happened. (PR #490)
- Ground lane S5: the person screen (PR #489): Every coach, trainer and family on your ground now has a page: his face, what he keeps of you in his own words, and what your standing gets you.
- Open a coach from the map or a school to see his memory of you, dated, newest first. (PR #489)
- See your staff's read of how good and how straight he is, and what kind of man he is. (PR #489)
- See what Known gets you with him, and what Trusted would. (PR #489)
- See where he stands with every other staff, and who he is tied to. (PR #489)
- The new People page lists everyone you have dealt with. (PR #489)
- Ground lane G6: the offseason campaign (PR #493): Your first college spring now has a shape: your AD sets his goals for the class the day after signing day, your coordinator brings his at the February meeting, and the verdict comes the week before your first game.
- Talk your AD's goals down, take them bigger or ask why, and pick your own from a list of 63. (PR #493)
- Every Monday you can change your own goal, and your coordinator warns you when one slips. (PR #493)
- Long shots pay the most when you make them; sure things cost the most when you miss. (PR #493)
- In your first offseason your coordinator walks you through your ground, three schools at a time, until you send him off. (PR #493)
- After the verdict, a ground report sums up the spring: your goals, finds, areas and who outworked you. (PR #493)
- Look at: a draft class's combine results. (PR #490) pick a coach on the map's "Who matters here" list. (PR #489) your coordinator's February meeting memo and the AD's office the day after signing day. (PR #493)

## 0.2.579 (16 Nov, shipped): ground lane G7: people in full (PR #482), progression step 4a: real body sizes, arms, hands and wingspans, and placement's fractional need (PR #487), ground lane G11a: the high school chain reaction (PR #473), and 1 more
**TLDR:** 4 changes ship together. The people on your recruiting ground now feel like people: coaches, families, counselors, trainers and 7v7 men each remember you, talk to each other and take what you built with them to their next job. Players now come in the real range of body shapes for their position, so you'll find short-armed tackles, long-armed corners, light receivers and the occasional huge guard. Plus 2 more below.
- Ground lane G7: people in full (PR #482): The people on your recruiting ground now feel like people: coaches, families, counselors, trainers and 7v7 men each remember you, talk to each other and take what you built with them to their next job.
- A recruit's family remembers you for his younger brother, and never forgets a lie. (PR #482)
- Word gets around: what you do for one coach's kid reaches his staff and his area. (PR #482)
- When a coach moves on, your standing goes with him, and his successor may already know you. (PR #482)
- Each person tells you a new level in their own words, and their page shows why you stand where you do. (PR #482)
- Progression step 4a: real body sizes, arms, hands and wingspans, and placement's fractional need (PR #487): Players now come in the real range of body shapes for their position, so you'll find short-armed tackles, long-armed corners, light receivers and the occasional huge guard.
- Arm length, hand size and wingspan follow each position's real spread. (PR #487)
- Receivers, backs and defensive backs vary in height and weight like real players. (PR #487)
- Linemen have a long heavy side, so a few very big men show up. (PR #487)
- High school coaches fill their rosters closer to real position shares. (PR #487)
- Ground lane G11a: the high school chain reaction (PR #473): High schools now rise and fall on their players. A school that sends kids to college and the NFL grows its name, and one that stops producing slowly fades.
- A school's name grows each summer with its former players who are in college and the NFL. (PR #473)
- Rising schools get more exposure, so their kids get seen and recruited more. (PR #473)
- Standouts transfer in to the risers, and families move into the district so their son can play right away where the state allows it. (PR #473)
- Each state's transfer rule now decides how many kids move. (PR #473)
- The news tells you when a school joins or drops out of its state's powerhouses. (PR #473)
- Ground lane G4: news in order, leads, finds and your board from your ground (PR #484): The ground now feeds your recruiting board. Coaches you know call you first with news and point you to kids nobody rates yet, and the kids you find early pay back when they bloom.
- News about a kid reaches the staffs his coach trusts first, and everyone else later. (PR #484)
- High school coaches give you their list, and they tell you more the better they know you. (PR #484)
- Each lead shows what you still don't know about the kid, and you can send your staff to fill it in. (PR #484)
- Offer a kid the world rates low and he becomes your find. Every step he climbs lifts the coach who told you and your name as a finder. (PR #484)
- Your board now shows the kids your own ground found, next to the ones everyone rates. (PR #484)
- Look at: a high school coach you visit often, and the family of a recruit you call. (PR #482) the measurables on a college player's page. (PR #487) a high school's page and the June news. (PR #473)

## 0.2.575 (16 Nov, shipped): ground lane S2: the meeting at the map (PR #486)
**TLDR:** Monday's meeting is a screen: your coordinator's letter, a map of where he wants to send each man, and the week day by day, which you can change by dragging.
- A new Ground screen, The meeting, with the road days and your free hours for the week. (PR #486)
- Each place that wants a man is a numbered stop on the map, with who goes and where you stand there. (PR #486)
- Your coordinator puts one call to you each week; make it or leave it to him. (PR #486)
- Drag a man to another day to change his road, or hand the whole week to your coordinator. (PR #486)
- Look at: open The meeting from the Ground section on a spring Monday. (PR #486)

## 0.2.574 (16 Nov, shipped): ground lane G1b: standing and one memory (PR #474), weigh typed plan asks and college calls as said, not as a chip (PR #462), ground lane G3: your week and road days (PR #481), and 2 more
**TLDR:** 5 changes ship together. The people around the kids now remember you. Every high school coach and counselor you deal with has a standing with your staff, from Stranger to Home, and it moves with the work you put in. Your coordinators and college recruiters now react to what you actually say. Ask for a lot or a little, give an order, or mix truth and spin on a call, and the answer follows. Plus 3 more below.
- Ground lane G1b: standing and one memory (PR #474): The people around the kids now remember you. Every high school coach and counselor you deal with has a standing with your staff, from Stranger to Home, and it moves with the work you put in.
- Your evaluation days, calls, camps and campus visits build standing with each kid's coach, his coordinators and his counselor. (PR #474)
- When a coach moves up a level he tells you himself, in his own words, after lunch in his planning period. (PR #474)
- Ground you stop working fades, and your staff warns you before a level slips, with who was there instead. (PR #474)
- Pulling an offer or breaking a promise costs you with his coach for years. His kids starting, graduating and getting drafted with you pays. (PR #474)
- Your own high school and hometown know you from day one. (PR #474)
- Weigh typed plan asks and college calls as said, not as a chip (PR #462): Your coordinators and college recruiters now react to what you actually say. Ask for a lot or a little, give an order, or mix truth and spin on a call, and the answer follows.
- A coordinator weighs your plan change against his own read of the last game and can push back or offer to meet you halfway. (PR #462)
- Make it your call and he'll put it in, but he'll remember if it goes wrong. (PR #462)
- On a college staff's call, every claim you make counts, and a bigger stretch of the truth costs more when it comes out. (PR #462)
- A sharp recruiter notices when you tell him two different things. (PR #462)
- Ground lane G3: your week and road days (PR #481): Your recruiting week now has a shape: a Monday letter from your coordinator, your staff out on the road day by day inside the real evaluation limits, and coaches who call you back when they're out of class.
- Every week opens with one line on what matters, taken from the real recruiting calendar. (PR #481)
- Your coordinator plans who goes where and why; you can change any man's days or hand the week over. (PR #481)
- Road days come off the spring and fall limits as your coaches travel, and your budget decides who flies. (PR #481)
- Calls to busy high school coaches leave a message, and they call back in their planning period; your men phone in from the road at night. (PR #481)
- The May list arrives the day after Memorial Day, and you can take a week off in July. (PR #481)
- Live talks: the ear reads asks and hedges as said, and a coach gives his read on a player (PR #485): Your staff now hear "take a look at him, I want to decide if we should cut him" as a request for their read, not as a cut, and they answer with what they actually think of the player.
- Saying you're thinking about benching, cutting or moving someone no longer counts as having decided it. (PR #485)
- Ask a coach for his read on a player and he tells you where that player stands at his spot, how high he could go, and whether he'd keep him. (PR #485)
- If you tell a coach about a cut you've made to someone else, that cut no longer lands on the coach. (PR #485)
- Softened announcements like "I think I'm going to have to let you go" still count as decisions. (PR #485)
- Ground lane S1: the map screen and the school page (PR #483): Ground has a map: see which programs hold each recruiting area in your state, where you stand, and who the people are.
- A new Ground section in the sidebar with The map. (PR #483)
- Each recruiting area is shaded by who leads it, with your standing beside it and fog where you haven't worked yet. (PR #483)
- Pick an area to see who leads it, where you stand and its head coaches by name. (PR #483)
- Open any school for its coaches, where its kids went, its seasons and the players you've signed from it. (PR #483)
- Look at: your inbox after a few spring evaluation weeks. (PR #474) a sit-down with your defensive coordinator, and the next college call about one of your players. (PR #462) the recruiting desk's Monday digest during the spring evaluation period. (PR #481)

## 0.2.569 (16 Nov, shipped): ground lane G1a: areas and map data (PR #471), NIL lane B: multi-year deals (the new NIL scheme, item 12) (PR #476), settings: install an older version and go back to the latest (PR #475), and 5 more
**TLDR:** 8 changes ship together. Ground lane G1a: areas and map data You can now sign recruits, transfers and your own players to NIL deals of up to four years. Locking in a star costs a buyout for anyone who wants to poach him. Plus 6 more below.
- Ground lane G1a: areas and map data (PR #471): no summary in the PR
- NIL lane B: multi-year deals (the new NIL scheme, item 12) (PR #476): You can now sign recruits, transfers and your own players to NIL deals of up to four years. Locking in a star costs a buyout for anyone who wants to poach him.
- A Years box sits beside every NIL promise and portal offer, and a Term column is on the NIL desk. (PR #476)
- Some players value a guaranteed deal and take less a year for it. Others would rather sign year to year and sell themselves again. (PR #476)
- A player who transfers out of a multi-year deal owes half of what's left. The school that takes him pays it to you. (PR #476)
- Rival schools now lock up their own blue-chips and top transfers, and renegotiate to keep them. (PR #476)
- Settings: install an older version and go back to the latest (PR #475): If a new build is too buggy to play, Settings can now put an older one back, and your saves are copied aside first.
- Settings has Other versions: every published build with its date and what changed, and an Install button. (PR #475)
- Before it installs, AFM tells you which saves a newer build wrote, and keeps a copy of all of them. (PR #475)
- While you stay on the older build AFM stops updating itself; Go back to the latest ends that. (PR #475)
- Progression step 3c: body projects on their leashes, by body knack and frame (PR #478): Strength staffs can now rebuild a player's body over several years, and some bodies take to it far better than others.
- College and pro strength staffs pick players whose bodies trail their position and put them on a strength program. (PR #478)
- A player who takes to it can add a lot of strength and carry more weight. One who doesn't gains almost nothing. (PR #478)
- Tall, light frames have the most room to fill. Short, heavy ones have less. (PR #478)
- A rebuild costs a little speed for the added pounds and adds some wear. (PR #478)
- World log: carry a person's testing days in his yearly row (PR #464): _Generated by Claude Code_
- Weigh a typed ask to your boss or a booster as said, not on the meeting's chip (PR #479): When you ask your boss or a booster for something in your own words, they now weigh what you actually said and tell you why. Put something on the line, like a top-3 class or nine wins, and see if they buy it.
- Asking your athletic director for NIL, staff or recruiting money in your own words is weighed on what you offer in return, your record, their trust in you and the budget, not a fixed answer. (PR #479)
- If you put up a bar like a top-3 class or a bowl, a yes makes it a goal your boss holds you to, and the next goals meeting keeps it. (PR #479)
- A yes stands for most of a year. Ask again for the same money before then and you'll hear why not. (PR #479)
- A no comes with the real reason: the budget, a recent no, a record that doesn't back your promise, or not enough trust yet. (PR #479)
- Asking for more time, for your boss to vouch for you with the big booster, or for a booster's money works the same way. (PR #479)
- Draft boards grade prospects for the job they'd play in each club's scheme; clubs can pick their own sleepers (PR #466): NFL clubs now grade draft prospects for the job they'd do in their own scheme, so boards differ from club to club and a 3-4 team chases a different edge rusher than a 4-3 team.
- A 3-4 club values the bendy stand-up rusher; a 4-3 club the power end who sets the edge. (PR #466)
- Slot receivers and nickel corners grade higher with clubs that play three wide or a lot of nickel, lower with two-receiver offenses. (PR #466)
- Single-high defenses look for a true deep safety and a box safety; two-high defenses want safeties who do both. (PR #466)
- Clubs can now take a sleeper their own scouts love even when the public boards barely rank him. (PR #466)
- Your war room's player card says what job your staff graded him for. (PR #466)
- Playing time grade reads next fall's depth chart (PR #467): A school's playing time grade now comes from its real depth chart, so a struggling team with weak starters shows the openings recruits expect.
- Playing time looks at every starting spot for next fall and how good the player holding it is. (PR #467)
- Teams with weak starters grade higher on playing time, even if those starters are young. (PR #467)
- Strong teams with good backups waiting behind their seniors grade lower. (PR #467)
- Recruits and transfers weigh the new grade when they pick a school. (PR #467)
- Look at: your NIL desk's Term column, and the Years box on a five-star's promise. (PR #476) Settings, Other versions (shows up after the next build is out). (PR #475) a lanky receiver's strength and weight over his college years. (PR #478)
- Docs and tooling merged too, no game change: Docs: multi-year deals, five-star money decision (by proxy) (PR #477).

## 0.2.561 (16 Nov, shipped): let a goodbye end a meeting cleanly (PR #463), every club's draft board reads scheme fit (PR #468), progression step 3: upper and lower body strength, the bench at the real slope, the weight room by body knack (PR #469)
**TLDR:** 3 changes ship together. You can now end any meeting just by saying goodbye. Nothing is held against you for leaving, and anything you didn't argue stands as it was. Every NFL club now grades draft prospects for its own scheme, so boards split the way real ones do. Plus 1 more below.
- Let a goodbye end a meeting cleanly (PR #463): You can now end any meeting just by saying goodbye. Nothing is held against you for leaving, and anything you didn't argue stands as it was.
- Say goodbye, goodnight or "that's all" and the meeting wraps up, or press Wrap it up. (PR #463)
- Your boss's goals stand as he set them when you don't argue them. (PR #463)
- When a real call is still yours (keeping a holdover, a punishment, a release), the talk ends and that choice waits for you on the page. (PR #463)
- The meeting's old answer buttons stay out of the way while you're talking. (PR #463)
- Every club's draft board reads scheme fit (PR #468): Every NFL club now grades draft prospects for its own scheme, so boards split the way real ones do.
- A 3-4 club and a 4-3 club now see the same edge rusher or tackle differently. (PR #468)
- Clubs where the head coach has the final say lean hardest on fit; owners a little less than GMs. (PR #468)
- Your own board reads fit too, and "Players who fit what we run" still leans on it more. (PR #468)
- Progression step 3: upper and lower body strength, the bench at the real slope, the weight room by body knack (PR #469): Players now have separate upper and lower body strength, and the weight room builds some bodies far more than others.
- A player's legs and his upper body are now rated apart: the squat and power clean read the legs, the bench the upper body. (PR #469)
- Leg strength drives blocks, bull rushes and runs after contact, and hand strength wins the hand fight and sheds blocks. (PR #469)
- College strength programs now show on the bench: a receiver can add a third to his max over four years. (PR #469)
- Some players respond to the weight room far better than others, and it shows in their strength and testing numbers. (PR #469)
- Look at: your boss's first meeting. Hear his goals, then say goodnight. (PR #463) your war room board against the mock drafts, for front-seven players. (PR #468) your strength coach's testing days over a player's first two college years. (PR #469)
- Docs and tooling merged too, no game change: Ground: the spec and the round files (PR #470).

## 0.2.558 (16 Nov, shipped): live talks: one strong line against generic praise (PR #435), the new NIL scheme, lane A: bidding, keep-him offers, NIL Go from the market, refit pots (PR #439), progression update steps 1-2: the split ceiling, knacks, skill projects, AI bets, no yearly cap (PR #456)
**TLDR:** 3 changes ship together. When you tell a player he's your guy and mean it, he weighs it like a real commitment. Players who trust you take it to heart, and empty praise stops piling up. College money now works like a real market: schools bid for the players they want, and the best players go where they're wanted most. Plus 1 more below.
- Live talks: one strong line against generic praise (PR #435): When you tell a player he's your guy and mean it, he weighs it like a real commitment. Players who trust you take it to heart, and empty praise stops piling up.
- A line where you stake yourself on a player now counts for far more than a pile of compliments. (PR #435)
- How much he buys it depends on his trust in you, the promises you've kept or broken with him, and where he sees himself on the team. (PR #435)
- A player who doesn't trust you shrugs off the big line and trusts you a little less. (PR #435)
- Saying it again right away adds nothing, and saying it again soon adds little. (PR #435)
- Generic praise counts a little each time and stops adding up after three or four lines. (PR #435)
- The new NIL scheme, lane A: bidding, keep-him offers, NIL Go from the market, refit pots (PR #439): College money now works like a real market: schools bid for the players they want, and the best players go where they're wanted most.
- Every recruit and transfer gets the price that wins him, not a fixed rate for his position. (PR #439)
- Schools make offers to keep their starters before the January window. (PR #439)
- The biggest programs have real 2026 money, and Group of 5 and FCS schools share revenue by what they can afford. (PR #439)
- NIL Go checks deals against what similar players are actually paid. (PR #439)
- Progression update steps 1-2: the split ceiling, knacks, skill projects, AI bets, no yearly cap (PR #456): Raw players with the right tools can now be coached into real technicians, and every staff, yours and the AI's, bets on its own projects.
- Every technique skill now has room above it that a player's body and makeup set, and coaching closes some of that room each year. (PR #456)
- Some players pick up technique fast and some never do. Staffs only see hints of it. (PR #456)
- Breakout years can lift a raw player's skill by a big jump. (PR #456)
- Other staffs now run skill projects on raw players, by how much they like to develop and how safe their job is. (PR #456)
- Growth no longer stops at 12 points in a year. (PR #456)
- Look at: in a one-on-one with a starter who trusts you, tell him he's your guy once, then compare that with a few rounds of praise. (PR #435) a top quarterback in the January portal, and what his school offered to keep him. (PR #439) raw college corners and edge rushers with big tools, over a few seasons. (PR #456)

## 0.2.555 (16 Nov, shipped): high school routes from his pass snaps, not 6 a catch (PR #459), recruiting: no staff cap on a class where the NCAA sets none (PR #460), a world from a newer game says "update the game", not a reader error (PR #461)
**TLDR:** 3 changes ship together. A high school receiver's film now shows the routes he really ran, so a starting tight end's hands and route running read from his tape even when he caught few balls. Small colleges now sign classes the way real ones do: as many as their roster has room and need for. Plus 1 more below.
- High school routes from his pass snaps, not 6 a catch (PR #459): A high school receiver's film now shows the routes he really ran, so a starting tight end's hands and route running read from his tape even when he caught few balls.
- Routes on a high school record come from his snaps on pass plays, not his catches. (PR #459)
- Tight ends who mostly block but start get their hands and routes read on film. (PR #459)
- Backs and receivers are counted by how often each really runs a route. (PR #459)
- A pass-heavy school's receivers show more routes than a run-heavy school's. (PR #459)
- Recruiting: no staff cap on a class where the NCAA sets none (PR #460): Small colleges now sign classes the way real ones do: as many as their roster has room and need for.
- Division II, NAIA, Division III and junior college staffs no longer stop at a fixed number of signees a year. (PR #460)
- A Division III program with a lot of holes can now sign a class in the 50s. (PR #460)
- A world from a newer game says "update the game", not a reader error (PR #461): If you open a world made by a newer version of the game, it now tells you plainly to update instead of showing a cryptic error.
- A world your version of the game can't read says it was made by a newer version and asks you to update. (PR #461)
- A world that is truly damaged says so instead. (PR #461)
- The technical reason still shows at the end, short, for bug reports. (PR #461)
- Look at: a high school tight end with few catches in your scouting file. (PR #459) the biggest small-college classes in a new world. (PR #460) nothing to try unless your game is behind; the message only shows when a world can't be read. (PR #461)

## 0.2.552 (15 Nov, shipped): college spending from what it earns, support heads on a market (realism audit items 9 and 10) (PR #448), fill the star when a player is on my players (PR #453), injuries drive lost growth: the yearly step reads his real injuries (realism audit 1, 2, 14) (PR #450), and 8 more
**TLDR:** 11 changes ship together. College programs now spend on their support staff from what they really earn, and strength coaches, trainers and other support heads move between jobs like real people. The star on a player's page now fills in once he's on your players, so you can tell at a glance. Plus 9 more below.
- College spending from what it earns, support heads on a market (realism audit items 9 and 10) (PR #448): College programs now spend on their support staff from what they really earn, and strength coaches, trainers and other support heads move between jobs like real people.
- The richest athletic departments spend the most on staff and recruiting, with no ceiling per level. (PR #448)
- Support staff heads have an age and a salary, and the best get hired away by programs and clubs that pay more. (PR #448)
- A new head coach usually brings his own strength coach with him. (PR #448)
- An interim head coach leaves the support staff as it is. (PR #448)
- Fill the star when a player is on my players (PR #453): The star on a player's page now fills in once he's on your players, so you can tell at a glance.
- The star is solid when a player is on My players and an outline when he isn't. (PR #453)
- Same star on the scouting file's button. (PR #453)
- Clicking again still takes him off. (PR #453)
- Injuries drive lost growth: the yearly step reads his real injuries (realism audit 1, 2, 14) (PR #450): Injuries now shape a player's growth the way they really happened, so a torn ACL in week 6 costs him, and a healthy season doesn't.
- When a player tears an ACL or breaks a bone, the injury he actually had now decides the growth he loses and whether his burst comes back. (PR #450)
- Shoulder, neck and concussion injuries cost a year's growth but never take a player's speed. (PR #450)
- A few injuries hit complications and keep a player out far longer than usual. (PR #450)
- A player who played every game no longer loses his burst to bad luck. (PR #450)
- Recruiting: blue chips counted at signing, officials to the schools he likes best (PR #452): Recruits now take their official visits to the schools they like most, and many commit right after the visit to their favorite.
- A recruit's official visits go to the schools at the top of his list, not to whoever offered first. (PR #452)
- After his official visit to the school he leans to, he can commit as soon as it clearly leads. (PR #452)
- More recruits commit in the spring and summer before their senior season. (PR #452)
- Every team keeps its testing history; call your own testing day (PR #451): Take over a team and you now get its strength staff's testing records on every player, seasons of them. You can also call your own testing day whenever you want, at the cost of that day's training.
- Every team at every level tests its players on its usual testing days, and the records stay with the team. (PR #451)
- A new job comes with the team's testing history, and your staff still runs its own baseline in its first week. (PR #451)
- Each player's Body and testing tab lists all his testing days at your team, with whose staff ran each one. (PR #451)
- From the training screen, pick a coming day to test on. That day's practice goes. (PR #451)
- Live talks: your word on his future and promise changes work when typed (PR #436): You can now tell a player where he stands for next year, and change a promise you made him, just by typing it in a conversation.
- Typing "you don't have a future here", "you'd play more somewhere else" or "you'll be my last choice" to a backup, a benched starter or a man eyeing the portal now settles his year, the same way the old answer buttons did. (PR #436)
- Naming one of his real strengths when you promise him a role makes him believe you more. If you name one that isn't really above his teammates, it sounds like a line. (PR #436)
- You can take back a promise, push its date, add a condition, put it in writing or tell him the real reason it hasn't happened, all in your own words. (PR #436)
- Recruiting: an open recruit spreads his official visits over his offers (PR #454): Recruits now plan their official visits around the schools that offered them, so more top recruits decide in the spring and summer before their senior season.
- A recruit with several offers takes his official visits through the spring and June, not on a random weekend here and there. (PR #454)
- Schools that offered him early get his visits too. (PR #454)
- More blue chips are committed by the start of their senior season. (PR #454)
- Plan ahead on By position, with signed and committed recruits (PR #455): Plan next season's depth chart position by position, with your incoming recruits already in it.
- The By position tab now has the Plan ahead row: pick a future fall and set each position's order for it. (PR #455)
- Signed recruits and committed recruits show up in the falls they arrive, ready to move up or down. (PR #455)
- A gold * marks a recruit or transfer who has committed but not signed yet. (PR #455)
- If a recruit backs out, he drops off your plan by himself. (PR #455)
- The stadium's plan shows the same * on its spots. (PR #455)
- Live talks: staff cards name the men they coach, and a draft-pick promise (PR #449): Talks with your staff and draft prospects now take you at your word. You can name the players a coach works with, and a promise to draft someone is judged on draft day.
- Your coaches know the players they coach, so "work with him on his releases" lands on the right man. (PR #449)
- Promising a prospect a round is now a real promise, kept or broken by your picks. (PR #449)
- If another team takes him before your pick, or he goes back to school, the promise falls away and nobody holds it against you. (PR #449)
- A broken draft promise costs his trust and your name with agents. (PR #449)
- Fix red live core test on main (PR #457): no summary in the PR
- Player page: when he can sign and his first day with you (PR #458): Every player page now tells you when he can sign with you and the first day he'd be with your team, or the day your signee arrives.
- Recruits show the early period, signing day, and January or summer enrollment. (PR #458)
- Transfers show the next portal window and when they'd arrive. (PR #458)
- NFL players show the draft, minicamp, the offseason program, camp or trades. (PR #458)
- Other leagues and high school seats get their own dates too. (PR #458)
- Look at: a program that just changed head coach, and who runs its weight room now. (PR #448) open any player and press Add to my players. (PR #453) the development history on the page of a player coming off a long injury. (PR #450)

## 0.2.541 (15 Nov, shipped): NFL pay: records can jump, the elite out-earn the top, real markets by era (realism audit 1, 3, 4) (PR #447)
**TLDR:** The NFL's money now works like the real market: the very best at a position can set records far above everyone else, and clubs bid against each other for the top free agents.
- An elite player is paid for how far he stands above the rest, so the best back costs much more than a good starter. (PR #447)
- Free agents with several suitors see clubs top each other's offers, as far as each club's price and cap room go. (PR #447)
- Each position's market follows its era: backs were paid far more in the late 90s, quarterbacks and receivers rose in the 2020s. (PR #447)
- After today the markets move with the deals your league signs. (PR #447)
- Look at: the biggest deals at each position after a free agency, and a record-setting extension. (PR #447)

## 0.2.540 (15 Nov, shipped): keep recruits signed elsewhere off the inherited board (PR #392), college conference tables: the champion first, one order everywhere (PR #389), team page: Every season moves into the left column (PR #398), and 43 more
**TLDR:** 46 changes ship together: keep recruits signed elsewhere off the inherited board; college conference tables: the champion first, one order everywhere; team page: Every season moves into the left column; read a high schooler's marks nationally, with his state as Near home; and 42 more.
- Keep recruits signed elsewhere off the inherited board (PR #392): At a new college job the board you inherit still listed recruits who had already signed with another school, with or without the old staff's offers.
- Verbal commitments elsewhere stay on the board as "committed elsewhere" (they can flip, and the daily scan reports flips); they leave when they sign, as before. (PR #392)
- College conference tables: the champion first, one order everywhere (PR #389): Cain: "the placement on the college makes no sense".
- The champion's row says "champions", and so does the place tile ("1st · SEC champions"). (PR #389)
- Team page: Every season moves into the left column (PR #398): Cain: "look at the every season section, it has a massive/gap dead space".
- Read a high schooler's marks nationally, with his state as Near home (PR #396): His overall headlines as a place in the class, in the services' steps: "About top 500 nationally at cornerback, class of 2027" (25, 50, 100, 300, 500, 1,000, 2,500, then a share).
- The Attributes tab's tick marks and the Shape tab read the national pool too. (PR #396)
- The squad boards still read a team against its state classification. (PR #396)
- One-on-ones: a subject chip only selects, and "your grades" gets a fitting answer (PR #395): no summary in the PR
- Early entrants: each underclassman weighs his whole situation; COVID decliners no longer withdraw (PR #377): His note says what weighed most ("Declared early ...
- Bug fixed: seniors who passed on their extra COVID year could "withdraw" and go back to school. On the test world that was 4,388 in the 2024 draft year and 394 in 2025. (PR #377)
- The calendar check's floor goes back to 40 (it was 30 after #333). (PR #377)
- Full tests: stat book prints the same every run; day-one inbox tests allow the world's portal mail (PR #401): Two of the three red Full tests issues on main.
- Live talks v3: shared types for N1, N3 and N4 (no behaviour) (PR #402): The contract every live talks v3 lane builds on, from docs/design/live-talks-persona.md (sections 3, 5, 8, 10, 11, 16.3).
- Individual practice part 2: flaws and tools as an engine layer (PR #394): Every size is proposed, not confirmed.
- Talk lane L8: discipline, booster promises, the four dead options (PR #356): Talk facts lane L8, items 14, 17 and 27 of afm/talk-facts/proposal.md (section 15).
- Split position groups and show roles in recruiting and the Needs map (PR #374): Cain 2026-11-14: don't lump position groups at pivotal spots, mostly in recruiting and the maps.
- Squad roster rail and stat leaders filter: one position each. (PR #374)
- Live talks v3, lane N1: people (PR #406): Lane N1 of live talks v3 (docs/design/live-talks-persona.md).
- Individual practice part 3: working on flaws and tools (PR #408): The tape book: every tagged rep of your players from games and practice, one row a player a game, kept two years.
- Team page: the high school middle (PR #407): The middle of a high school's team page, built from the mock-up Cain approved (https://claude.ai/artifact/DR7xPtSwGjthzr13HeauGQ).
- Top prospects: the three best reads on the roster, each with the ratings he is strongest and shortest in and where he stands with you. (PR #407)
- Talent by class: a dot per player, placed by the read that judges (yours, else your staff's, else film). Gold is offered or committed to you, outlined is committed elsewhere. (PR #407)
- SK77: CFL clubs scout their class and draft from their own reads (PR #378): SK77 from the missed-features list: a CFL club scouts players and makes its own draft picks.
- Each club's department: director, head of Canadian scouting, a Canada West/AUS scout and an American scout, with their own eyes; fall school calls, winter film, spring coaches' film. (PR #378)
- The Bureau's three top 20s (Sep, Jan, Apr), the invitational and national combines, NCAA pro days. (PR #378)
- Usage promises for every position, judged on the play log (PR #404): Spot keys split: tailback, fullback, each guard, each DT, Sam, Mike, Will, each corner, nickel and dime.
- Scouting: one "what matters at his position" cutoff for the file, the fit line and the team page (PR #411): no summary in the PR
- Live talks v3, lane N3: deals and requests (PR #410): Your own college player: his portal lean.
- Counters (question 3): built by the game from his heaviest want that the deal doesn't give. (PR #410)
- Taking time: a family decider takes 3 days, a handler 5 and an agent 2. A deadline inside a week makes him answer now. (PR #410)
- Each raise the AD already gave halves his next yes (PR #412): Before this, a yes to "a bigger recruiting budget" added a tenth with no ceiling.
- Live talks v3, lane N6: the conversation screens (PR #415): Lane N6 of live talks v3 (docs/design/live-talks-persona.md, 16.3): the screens for the six boards Cain agreed on 2026-11-15.
- Live talks v3, lane N4: the conversation (PR #409): Lane N4 of live talks v3 (docs/design/live-talks-persona.md, section 5), built on the shared contract (#402), lane N1's people (#406), lane N3's deals and requests and the usage promises (#404).
- Make the AD's staff money raise count (PR #418): Staffs::pool_bonus (the boss's yes to "more money for your staff") was shown on the staff screen and read by nothing.
- Live talks v3: wire the conversation page to N4 (PR #420): Heard as and marks: kept by scene in memory and put on your typed lines in the scene reply, so a reload still shows them.
- The browser fake's ear also hears "promise" and "bench" lines, so marks and the confirm card can be tried with no key. (PR #420)
- Live talks v3, lane N2: the rest of the promises (PR #419): no summary in the PR
- Squad boards test: the Needs map has 26 spots (PR #426): Full tests on main at 5ed1d35 failed in squadboards (the_boards_at_every_seat, college: left: Some(26), right: Some(24)).
- Live talks v3, lane N5c: staff, bosses and money (PR #425): Lane N5c of live talks v3 (docs/design/live-talks-persona.md 16.3, plus the section 17 Q10 items for the team doctor and coach references).
- a job offer through the hiring talks; (PR #425)
- a raise, more years, a title or the play-calling for your own assistant; (PR #425)
- Live talks v3, lane N5e: scouting and the draft (PR #424): no summary in the PR
- Live talks v3, lane N5b: negotiating (PR #422): Lane N5b of live talks v3 (docs/design/live-talks-persona.md, 16.3): agents, GMs, NIL, contracts, trades and the undrafted rush.
- NIL and revenue share for your college player land through the NIL desk. (PR #422)
- Requests: an agent's number, taking your offer to his client, holding other clubs off, getting a holdout to report, steering a client; a GM's heads-up and "not to your division". His own asks become real gives (question… (PR #422)
- Individual practice part 4: the Development tab (PR #416): A slim strip (growth, the year, practice, load, role) above four sub-tabs.
- Progress: each focus point with its stage ring, how often he lost the rep in its situation (his last four games against his first four), a chart from the tape book (games solid, practice dashed), weeks of work, minutes… (PR #416)
- Focus (n/2): flaws his coaches have seen with their gain if fixed, new skills he could learn, or a plain rating; the one you pick shows its projection: the rating in that situation now and fixed, the rating by the… (PR #416)
- Live talks v3, lane N5a: recruiting (PR #423): A promise counts as you say it (Q4), through the built pledges and portal promises, usage terms included.
- Rooms: his decider speaks for money and the school's questions; a family call goes through the decider. (PR #423)
- Live talks v3, lane N5d: game day and the room (PR #421): Your speech, man by man (6.12).
- The leadership council meeting. Once a week, half an hour: "How's the room?" Each member tells what he sees of the unhappiest men by N1's rules (straight, partly, a lie, or won't say). Works with no key. (PR #421)
- Your practice plan moves only on weeks with individual time (PR #427): Every block but the six quiet weeks gave a point the full 30 minutes, winter and summer included.
- Live talks v3, lane N7: checks for the ear and the voice (PR #428): Lane N7 of live talks v3: the checks.
- Talks: what you hand his coach is sized by the man at the seat today (bug 377 follow-up) (PR #318): PR #298 made the forecast on a one-on-one come from the man at the player's position coach seat today.
- Live talks: a dodged or repeated question wears his patience, by your Relationships (PR #430): N7 finding 2, Cain's yes on 2026-11-15 ("Sounds good for now, we'll review the numbers later").
- A line lands when a hit moves trust or mood, or a fresh question gets an answer (straight, partly or a lie). (PR #430)
- Lines that go nowhere for other reasons keep N1's rate. Finding 1 (line weight) is not touched. (PR #430)
- Stop Continue for an open meeting until you hold it or hand it on (PR #431): Playtest bug: with a meeting open, Continue skipped it.
- Patch notes write themselves when a Mac build publishes (PR #432): no summary in the PR
- Live talks checks: review fixes after lane N7 (PR #434): Labels: lines that fish for ratings, a scout grade or the depth chart take not talk or a quiet question, because the ear's rules call those not talk.
- Settings: Compare keeps the last finished run beside the new one, so each row shows both models' scores. (PR #434)
- Recruiting: AI offers and commitments on real days (PR #429): AI schools now offer and take commitments week by week through spring, summer and fall, not on five fixed dates. Each recruit commits on his own day, or sooner when one school clearly leads.
- Live talks v3: the money desks' boxes play on the call with the man across (PR #437): You can now type straight to the man across the money desks: an agent on a contract, another club's GM on a trade, or a recruit about NIL money. He answers in his own words on a real call.
- Typing on a contract page calls his agent, and your words go into that call. (PR #437)
- Typing on the trade desk calls their GM about the man you're after. (PR #437)
- Typing on a recruit's NIL promise calls him, and the usual contact rules apply. (PR #437)
- The old "bring it up" fact buttons are gone, so nothing tells you what to say. (PR #437)
- A real coaching market and firings during the season (realism audit 6, 7, 8, 12) (PR #438): Coaches now get paid what the market will bear, and nobody's job is safe mid-season. Hot names get bid up, schools fight to keep their stars, and a collapsing season can cost anyone their job.
- A hot coach's pay is bid up by the schools and clubs that want him, and his own school can counter to keep him. (PR #438)
- Winning coaches get raises and early extensions; NFL head coaches sign real deals that owners pay out when they fire them. (PR #438)
- NFL owners can fire a head coach in season; a coordinator takes over as interim and may keep the job. (PR #438)
- Coordinators and position coaches can be fired during the season at every level, high school included. (PR #438)
- A head coach who keeps his job can now clean out as much of his staff as he wants. (PR #438)
- Film reads what your tape showed: a skill his record barely tested, blocking in space (PR #440): Cain watched all of a tight end's tape and his catching stayed wide while other reads narrowed.
- Hand-off projections: what each hand-off does, side by side (PR #441): Before you hand a meeting to your staff, you now see what each choice would do, side by side, and what you give up. Try handing a one-on-one or a recruit visit on, or opening the holiday dialog.
- The hand button now names who takes the meeting, or says plainly that nobody goes. (PR #441)
- A sheet compares handing it on with doing it yourself, using your staff's read of the coach. (PR #441)
- The holiday dialog lists the meetings that fall inside it, and you can pick any to stop for. (PR #441)
- Each standing duty shows who runs it and what its next two weeks look like. (PR #441)
- Depth chart: a man who is out keeps the place you give him (PR #442): The flat Depth chart (views::depth, which the hover card's Move up and Move down use) listed the order the engine dresses for a game.
- Recruiting: no AI transfer stop in any era, no class cap under the House limit (PR #444): Other college programs now build their rosters the way real ones do: a portal-heavy staff can bring in as many transfers as it has room for, and classes under the 105 limit are as big as the roster needs.
- No more stop at ten transfers a year for other programs before 2025. (PR #444)
- Under the 105 roster limit a class has no fixed top: holes at each position decide it. (PR #444)
- The compliance office no longer quotes a signing cap that the rules don't have. (PR #444)
- Live talks v3: the older meetings play on the conversation, not on chips (PR #445): Typing in the older meetings is now a real conversation with the person across, not a pick of one of the buttons.
- A parent's call, a discipline meeting, the captains, the parents' meeting, a coach who calls you and your own job interviews all answer your words as themselves. (PR #445)
- Ask them things and they tell you what they know, by how much they trust you. (PR #445)
- In a job interview, how the committee takes your talk counts toward whether you get the job. (PR #445)
- The meeting's own buttons are still there to finish it, and everything plays as before without an AI key. (PR #445)
- Look at: a free agent's contract page, then type your offer and your reasons. (PR #437) the news during the season and the coaching carousel. (PR #438) open any meeting's hand button, then Go on holiday. (PR #441)
- Docs and tooling merged too, no game change: Design: live talks v3, exhaustive, every person, talk, term and rule, and football talk… (PR #393); Live talks v3: promises for every position (proposed) (PR #397); Decisions 22: the 18-hour live talks build go-ahead and the N0 mock-ups (PR #399); Design: the split ceiling in all growth (with the projects spec from #391) (PR #400); Live talks v3, section 8.4: what the usage lane builds and what's left for N2 (PR #403); Docs: the recruiting budget raise is already read (PR #371) (PR #405); and 6 more.

<!-- older entries below: hand-written, up to 0.2.492 -->

## 0.2.492 (15 Nov, shipped): live talks hear what a typed line said beyond its chip (PR #388)
**TLDR:** When you type a line in a talk, the coach now hears what you actually said, not only the closest chip. A pitch like "I trust you with the kicks" reads as the promise it is, and the reply answers your words.
- Each typed line gets a short "Also heard" note with what it said beyond the chip. The note shows on the answer and on the reading (PR #388).
- The recruit's writer reacts to the specifics you named, and the game's answer decides how he takes them (PR #388).
- A pitch like "you'll get the kicks" now counts as a promise, and asks first, instead of being ignored (PR #388).
- Shows and replies only. No results change (PR #388).
- Look at: type a pitch to a kicker with a specific promise, then read the "Also heard" line under his answer.

## 0.2.491 (15 Nov, shipped): typed one-on-ones (PR #365)
**TLDR:** In every one-on-one you can now type your own line instead of picking a chip. What you type scores the same way a chip does, so a good line helps and a false fact can cost you.
- The text box shows in every one-on-one. A typed line lands in the tone you said it in, and a line on another point or subject turns the talk there, just as the chip does (PR #365).
- A fact he can check is checked as you say it: injuries, a teammate's status, his case, his place, snap share and touches, and your record. A false one costs trust and lift. Praise is not checked (PR #365).
- A typed promise takes the kind and terms of the promise you picked, and is logged once (PR #365).
- No click or AI result changes. Only typed lines take the new path (PR #365).
- Look at: in a one-on-one, type a false fact about a teammate's injury, then type the same claim as a chip. Compare his reply.

## 0.2.490 (15 Nov, shipped): autosave every 10 minutes in the background (PR #385)
**TLDR:** The game now saves itself about every 10 minutes while you play, with one quiet line over the Save button, so you can keep playing without stopping to save.
- Autosave: after about 10 minutes of play the game saves in the background. The screen doesn't freeze, and the line over Save says when it last saved (PR #385).
- One autosave per coach, on the Load page. A save by hand, a new world or a crash never leaves a half-written file, so the old autosave stays whole (PR #385).
- It runs on Mac and Linux. No game change in this build (PR #385).
- Look at: play for 10 minutes and watch for "Autosaved" over the Save button. Then check the autosave on the Load page.

## 0.2.489 (15 Nov, shipped): NFL trade finder with offers, talks and closing (PR #384)
**TLDR:** You can now shop a player around the NFL over several days, see offers come in with their own expiry dates, and close the deal. Try a quiet shop and an open one to see how the league reacts.
- Shop a player quietly or openly. An open shop can leak, and each offer comes with its own expiry date (PR #384).
- Counter, ask for more, or name a rival team. A bluff that gets caught costs a year of trust (PR #384).
- Closing: owners sign off on big deals, the new contract is set, and the physical is checked. You can also pay down a contract, and there is a draft night step and a way to move a contract nobody wants (PR #384).
- AI teams can now make talks that fail, with packages of picks, players, conditional picks and swaps. Trade values follow age curves by position, the playoff race and a health check (PR #384).
- The screen has six tabs: Shop him, Offers, Talks, Closing, Draft night and Move a contract. It opens from the trades screen, or from "shop" on a player (PR #384).
- Numbers nobody has set yet are marked "proposed, not confirmed" in the docs (PR #384).
- Look at: open the trades screen, pick a player and choose "shop". Then ask for more on an offer.

## 0.2.488 (15 Nov, shipped): live talks check your facts and promises (PR #381), and an attribute hover explains the skill for the player's position (PR #383)
**TLDR:** Typed facts and promises in recruit and transfer talks are now checked against what he can see, so true facts land and a false one costs you. Hovering a skill name on a player's page now explains what it does at his position.
- Typed facts: when you type to a recruit or transfer, the game checks your facts. True facts work like the chip. A false claim he can check (titles, draft picks, record, who's leaving, how crowded his room is) does you no good, costs a little with him, and costs some of your name on the trail. An NIL number above your real offer is found out once he's on your roster (PR #381).
- Typed promises (start, role, position, early chance, no redshirt) ask first, then count as the chip's promise (PR #381).
- Not in this build: typed NIL talks (PR #381).
- Attribute hover: on a player's page, the skill-name hover explains what the skill does for that player's position, with a short "Elsewhere" line for other positions. It says plainly where the engine doesn't read a skill for that position yet (PR #383).
- Screen text only for the hover. No results change (PR #383).
- Look at: type a false claim to a recruit and watch his reply. Then hover a skill name on a player's page at a position other than his.

## 0.2.486 (15 Nov, shipped): AI staffs make and break promises (PR #375), a focus grows a rating by its minutes (PR #379), and Mac builds run side by side (PR #382)
**TLDR:** The training focus you set for a player now counts, at 30 minutes a week it adds about half again to that skill's growth. Rival coaches now make promises and keep or break them. Mac builds run side by side, and an older build can't replace a newer one.
- Focus: the training focus you set for a player counts for real. At 30 minutes a week it adds about half again to that skill's growth, and 60 minutes doubles it, up to his ceiling. His position's key skills grow a touch slower. For a veteran, the focus slows that skill's decline by up to a third. Sizes are proposed, not confirmed. Only your own team is affected, since the AI doesn't set a focus yet (PR #379).
- Rival coaches: they promise recruits at home visits and at the end of official visits, transfers when their staff calls, and their own backups at the portal window. Their own games keep or break each promise. A broken promise costs the player's trust and mood and can send him to the portal. A burned player believes later promises less, yours included (PR #375).
- Builds: Mac builds run side by side, and a build publishes only if it is newer than the one out (PR #382). No other game change in this build.
- Look at: set a training focus on a young starter for a season and compare his skill growth. Then open a rival coach's recruit file after a home visit.

## 0.2.485 (14 Nov, shipped): AI staffs make and break promises (PR #375)
**TLDR:** Rival coaches now make promises to recruits and transfers, and keep or break them, so their word means something to the player.
- Rival coaches promise recruits at home visits and at the end of official visits, transfers when their staff calls, and their own backups at the portal window. Their own games keep or break each promise (PR #375).
- A broken promise costs the player's trust and mood and can send him to the portal. A burned player believes later promises less, yours included (PR #375).
- No other game change in this build (PR #375).
- Look at: open a rival coach's recruit file after a home visit.

## 0.2.483 (14 Nov, shipped): big-moment reveals with a Big moments tab (PR #376), and one team page for NFL and college (PR #380)
**TLDR:** Big moments now play as full-screen reveals, like a commitment, a hire or a title, and you can replay any of them on Your career. Every team page now has the same clear top, with the key players, the next four games and the books for your level.
- Reveals: the hat ceremony, then a commitment or signing, play full screen. So do a quiet "he chose another school" miss, being hired or fired, state, national and Super Bowl titles, records falling (with the old holder named), the Hall of Fame class, and a player you noted at 14 to 16 starting his first NFL game (PR #376).
- Several reveals queue up, and Skip all clears the queue (PR #376).
- The Big moments tab on Your career replays any of them (PR #376).
- Team pages: a shared top with four tiles, the three key players and where they rank, strength in 12 units, and the next four games with win chances (PR #380).
- Season bars open each year's schedule, and the division, conference or group table sits beside them (PR #380).
- NFL books: cap shares, biggest hit, deals ending and next year's picks, with no dollar figures. College books: class needs by position, class rank, portal in and out, and the recruiting pipeline by state (PR #380).
- The seasons table's Points column fills in for older seasons, and Titles shows a dash when there are none (PR #380).
- The high school page is still to come (PR #380).
- Screen side only, no results change.
- Look at: win a title or sign a recruit and watch the reveal, then open Your career's Big moments tab. Then open a team page and check the four tiles and the seasons table's Points column.

## 0.2.481 (14 Nov, shipped): the What pulls him tracker on the recruit and transfer files (PR #368), a class filter under the depth chart (PR #366), live talks keep your typed question after a failed call (PR #367), a recruiting budget your athletic director grants (PR #371), reviews that hold the season to the bar you set (PR #370), NFL start promises that read his season (PR #372), and the Settings Test call (PR #373)
**TLDR:** The recruit and transfer files now show what pulls a player, with a line for your school. The depth chart has a class filter, and a failed live-talk call no longer loses your typed question. Your athletic director's yes to a bigger recruiting budget now does something.
- What pulls him: a panel under "What he weighs" on the race page and on the recruit and transfer files. It lists seven groups with a word each, the evidence with where and when, and the area recruiter's guess. A "Your school" line shows your best fact for each group, and Playing time shows the best blue-chip recruit still at his spot (PR #368). No game numbers change.
- Depth chart: a class filter sits under the field (PR #366).
- Live talks: a failed call no longer switches the question box off. Your words stay so you can retry, and an API error shows the API's own words. A call with a schema waits 30 seconds, not 6 (PR #367).
- Settings Test: sends a call the size of a typed line, so the seconds it shows match play (PR #373).
- Recruiting budget: when your athletic director says yes to a bigger budget, your recruiting line grows by a tenth. On Thursdays your coaches on the road can reach a second school. Your official visits and a transfer's campus visit pull a little more. Sizes are proposed, not confirmed (PR #371).
- Reviews: promising a title at the press conference, a win-now first team meeting, or raising the boss's goals now counts against you in college, NFL and high school reviews. It counts in full for three seasons, and half in the fourth and fifth. "It's a process" makes only the first review kinder. Sizes are proposed, not confirmed (PR #370).
- NFL start promises: a free agency start promise is judged on his own games and starts this season, never the depth chart (PR #372).
- Individual practice: the design is written up (PR #364). Nothing changes in play yet.
- Look at: open a recruit's file and check "What pulls him" and the "Your school" line. Then open the depth chart and try the class filter. Then run a Settings Test on the Live talks page.

## 0.2.474 (14 Nov, shipped): the Attributes tab lines up and zooms (PR #363)
**TLDR:** The Attributes tab lines up cleanly, and hovering a bar now opens a close-up of that skill's marks. Red numbers show your own read and grey numbers your staff's read.
- Your read and the staff read line up digit over digit, so the numbers are easy to compare (PR #363).
- The starter and elite ticks share one top and bottom line (PR #363).
- The read card opens on the numbers: red for your read, grey for your staff's. The bar itself no longer opens it (PR #363).
- Hovering a bar opens a zoom strip around that skill's marks, four points either side, with a tick on every point (PR #363).
- The summary strip stacks one skill per line, with the gap on the right. "Not formed yet" reads white, and strong skills show "+N" over the starter (PR #363).
- Checked in a browser harness, not yet in a live world (PR #363).
- Look at: open the Attributes tab on a player and hover one of his bars. Then compare your read and the staff's read on one skill.

## 0.2.471 (14 Nov, shipped): December signees count once, and AI staffs take January transfers up to their places (PR #333)
**TLDR:** A December signee now counts once, so February and the late signing days show the real room in each class. Under the House roster limit, AI programs take January transfers up to their open places.
- Class room: a December signee counts once, and a junior college signee counts at his new school. February and the late signing days see the real room (PR #333).
- Special admits are granted once per class, and staffs plan for the portal leavers their era really has (PR #333).
- January transfers: under the House limit, AI programs take January transfers up to their open places, instead of stopping at ten (PR #333).
- Recruiting board: the "more commitments" line and the class bars no longer take signees off twice (PR #333).
- Inbox: the "Portal landings" letter keeps a former player's line when the day's letter is rewritten (PR #333).
- Recruiting results change, so worlds play differently from this build on. The early entrant floor of 30 is proposed, not confirmed (PR #333).
- Look at: on the recruiting board in February, check a Division I board's counts against its slots, and the calendar's class bar.

## 0.2.470 (14 Nov, shipped): calls, texts and promises to recruits (PR #348), portal exits read the whole player (PR #351), and your own read on the rating card (PR #347)
**TLDR:** You can now call or text a recruit, and his family calls you when something he cares about changes. Portal exits now read the whole player, so a player's choice to leave follows his own view of his future, your promises and his trust. Hovering your own read now opens its card.
- Calls and texts: you can call or text a recruit. Under each era's real NCAA contact rules, a call counts as half a sit-down and a text as a quarter. You can do one of each a day, and emails only in the years they were allowed (PR #348).
- His family: they call you when something they care about changes, like a coach leaving, a commitment at his spot, your job in the news, or a better school's offer (PR #348).
- Official visits now end with a sit-down in your office (PR #348).
- Promises to recruits: you can promise a start, a real role, his position, an early chance or no redshirt. Once he signs, the promise is checked against what he sees in his first season (PR #348).
- AI staffs make the same calls and sit-downs, so who signs where shifts a little. The sizes are proposed, not confirmed (PR #348).
- Portal exits: on his decision day, a college player reads his whole situation: his own guess of next fall, your playing-time promise, whether he's a young starter, his trust in the head coach, his mood that day and his NIL pay. A coaching change pushes him by how close he was to the coach who left. Starters from Power 4 are no longer pushed to "good enough elsewhere". The sizes are proposed, not confirmed (PR #351).
- Your word in a one-on-one: a promise backed by a real strength is believed more. You can also say he has no future here, he'd play more elsewhere, or he'd be your last choice (PR #351).
- Your read on the rating card: hovering your own outlined bar opens the same card as the staff's range, headed "Your read" (PR #347).
- Look at: in the Mac app, open a recruit and try "Call him" and "Send him a text". Then start a one-on-one about a promise on playing time.

## 0.2.467 (14 Nov, shipped): the Attributes screen (PR #336), your own lines in talks (PR #350), the data for the Attributes page (PR #339), interview picks, sources on a player and a case you can argue in a staff meeting (PR #344), your team's rooms read the facts (PR #352), a staff read range is never too sure (PR #358), where you stand with a transfer (PR #353), a plan for the next three falls on the depth chart (PR #355), a commitment's letter and its pop-up at the same stop (PR #357), projected test numbers on the Body tab (PR #354), and what pulls him on the recruit and portal files (PR #349)
**TLDR:** The Attributes tab has a new screen, with each skill's move since last season. Your moves in talks now come from a bank of 9,448 written lines, and interview rooms offer your scouts' worst worries as picks. Your team's rooms read the facts, a transfer's file has a "Where you stand" panel, and the depth chart has pills for the next three falls. Scouting reads no longer show a falsely certain 1 for a very weak attribute.
- Attributes screen: the Attributes tab shows four cells on his strength, the eight families with a band word each, and "Also in play" with a reason per skill. You can compare with one of your players. Not checked in a live world yet (PR #336).
- Your own lines: your moves, answers and recruit pitches in talks now draw on a bank of written lines, with the old sentence as the fallback. Only the wording changes (PR #350). Checked in tests, not on screen and not in a full recruiting season.
- Attributes page data: the data the new Attributes page draws from is in place, including each skill's move since last season. Nothing on screen changes yet (PR #339).
- Interview rooms: your scouts' worst flagged worries (up to three) are offered as picks in the combine and visit rooms. Asking a worry outright costs room minutes but reads that trait more tightly than the general topic (PR #344).
- Sources: a call to his high school coach, a teacher, his trainer, a teammate, or his college position coach. Each call takes half an hour, once per source and topic a year, and the answer goes into your file. It works with no key, and typed questions reach the same answer (PR #344).
- Staff meeting: you can argue your own case, which can move the plan one step. The coordinator's trust in you is checked on the next game (PR #344).
- Attribute history: from the next season, the game keeps your staff's read and your own read of all 67 skills for each player you follow. Old saves start keeping at their next season. Nothing visible changes until the Attributes page ships (PR #337).
- Team talk: the room opens on the real day, result, streak, starters out and the next game. The five options and their effects are unchanged (PR #352).
- Parent calls: the call names the real complaint, with what the family can see: his practice group as he tells it, and his snaps and starts in your last two games. A punishment, pay or a position move can bring a call too, not only a role complaint. The call bars are the same (PR #352).
- Exit meetings: the real reason a player is leaving becomes the topic of the talk (PR #352).
- Game day: the playoffs, seniors' night, a starter out and big stakes reach your pregame and halftime words (PR #352).
- Scouting reads: a staff's read range is never narrower than 2 wide, so a very weak attribute no longer shows a falsely certain "1". Display only (PR #358).
- Where you stand: a transfer's file has a panel with your staff's read of what counts with him, the facts at your school and his top three, and who wins each row (PR #353).
- Why he left: a transfer who picks another school gets a message with his own word on why. A recruit who commits elsewhere gets the job and the money he was offered (PR #353).
- Plan ahead: the depth chart has pills for Now and the next three falls. Each fall opens a private plan that only the coach sees, saved beside the career in its own file. The game never reads it (PR #355).
- Plan ahead: positions you haven't touched follow the live chart. Once you edit a position in a fall, it keeps its own list. Commits are offered under "Who else could play it" and never placed for you (PR #355).
- Plan ahead was checked in a college head coach seat only, and not in the Mac webview yet (PR #355).
- Testing day: a switch beside Compare shows his numbers as of Now, Senior year, At the combine, or Next year in the NFL. Each drill starts from his last real test and comes with a likely range. Percentiles and the athletic score compare him with that day's pool (PR #354).
- Weight: a dashed line shows his future weight on the plot, and the combine line on the ratings card shows the projection with today's number below it (PR #354).
- Display only: no world step reads these numbers, so worlds play the same per seed (PR #354).
- What he weighs: the race page's squares start at 1 to 5 and narrow as your talks and his words give reasons. Each reason starts from his newest words on it (PR #349).
- Why you're behind: the reason line names miles, the collective, depth or a school only when your talks put that reason in his top two (PR #349).
- Who decides: what you were told when you asked, else the truth once your staff has been in touch, else "Not known yet" (PR #349).
- Inbox: a letter about a commitment, signing day, portal entry or a recruit lost to another school arrives at the stop where the news does. The pop-up waits for its letter, so nothing shows twice (PR #357).
- No game numbers change. Checked with unit tests, screenshots and a test career. Not checked in the Mac app.
- Look at: in the Mac app, open the Attributes tab on a player and hover one of his bars. Then open a transfer's file and check the "Where you stand" panel. Then open the depth chart, click a next-fall pill, and drag a backup. Then open a player's Body tab and switch the testing day.

## 0.2.454 (14 Nov, shipped): the Needs map shows the portal (PR #345), the depth chart plates look as they did before (PR #346), charted data for every seat (PR #343), typed lines in the pregame and halftime rooms (PR #340), your own potential read with one road for every projection (PR #342), depth chart backup drops (PR #338), and one-on-ones on the player's talking points (PR #323)
**TLDR:** The Needs map has a portal card that shows each man's place in the next two falls, and the depth chart keeps its familiar plates with backups you can drop into. Every seat gets full charting of its games from a third party, and you can type a line in the pregame and halftime rooms.
- Needs map: an "In the portal" card lists each man with his place in the next two falls, under the year cards. The commits box says which fall it counts, and a one-line note explains what the verdict compares against. The side panel stays beside the field at 1024 wide (PR #345).
- Depth chart: the plates look as they did before the pill change, with the starter's name large and the 2 and 3 rows small and grey. A man can still be dropped into a backup slot, and the row under him lights while you hold him (PR #346).
- Charting: NFL, FBS and FCS games are charted snap by snap at full depth the morning after, for every seat. Lower divisions get box scores and rankings. The lower-division cap is proposed, not confirmed (PR #343).
- Your own film: a college seat below FCS still charts its own division itself, set by your analytics head (PR #343).
- Pregame and halftime: type a line in the room. Before kickoff a clear reading lands at once and can be changed until the team is on the field. At halftime the reading shows first and lands only when you confirm (PR #340). The halftime confirm is a proposed, not confirmed, choice.
- Your read: once you have looked at a player, your own read of his potential judges him, and the staff's read stays beside it. Before your first look, the staff's read decides (PR #342). Your read is kept at each season's end.
- Projections: the Shape tab and the "at our place" and "best for us" views use one road for each player, so they agree (PR #342).
- Depth chart: each spot's first, second and third men are separate rows you can drag. You can swap two starters, move a backup up, or drop into the depth list (PR #338, playtest bug 16). Kickoff units keep only their first men, so a backup drop there is refused with a message.
- Depth chart: the rating card no longer covers the pills after a drop (PR #338).
- One-on-ones: the player opens on what weighs on him, with his talking points named. An arrest always comes up (PR #323).
- One-on-ones: lost jobs, a job won and "where he stands" come from his practice group and his starts. A player never sees the depth chart (PR #323).
- Checked in a browser for the player page, the Shape tab and the pregame room (PRs #342, #340). Halftime was checked by tests. Not checked in the Mac app.
- Look at: in the Mac app, check the Needs map's portal card, then drag a backup onto a starting spot on the stadium chart, then type a line in the pregame room.

## 0.2.441 (13 Nov, shipped): season review answers move the boss's trust, and the press asks the week before a case moves (PR #328), drag and drop on the depth chart saves in the Mac app (PR #330), the live talk boxes (PR #327), and the staff and scouting rooms read the facts (PR #325)
**TLDR:** Season review answers now move the boss's trust, and the press asks about a case the week before its next step. Drag and drop on the depth chart works with a plain mouse drag, and the staff and scouting rooms speak from your team's real record.
- Season review: owning a miss or asking what he needs adds a little trust, and pointing to a goal that was met adds a little more (PR #328). The sizes are the midseason check-in's own.
- Press: a reporter asks about an arrest or court case when its next step is 7 days away or fewer, so the charge and court questions come up in play (PR #328).
- Depth chart: pick up a man or a plate with a plain drag. The spot under him lights up, spots that can't take him step back, and Escape cancels. A drop that can't save says why in a message (playtest bug 14, PR #330). Checked in Chromium, not yet in the Mac app.
- Live talks: the talk box, the ask box and the settings card are in (PR #327).
- Job interview: an answer about your past is offered only when your record backs it, and the panel names what you gave them (PR #325).
- Weekly staff meeting: the case is worded with the game's numbers, with a small table beside it. "Agree" and "Halfway" move the plan the way their words say.
- Staff trees: the firing talk, the holdover's pitch and the proposals use the team's real record. When his unit did well, "Blame his unit" is not offered.
- Combine and visit rooms: the incident and family answers name his real trouble and home. Agents say what their client wants besides money.
- Look at: in the Mac app, drag a backup onto a starting spot on the stadium, then check the depth line and the saved message. Also a season review answer and a press question near a court date.

## 0.2.437 (13 Nov, shipped): bosses and outsiders talk from the facts (PR #324), with the depth order naming the line (PR #322)
**TLDR:** Bosses, boosters, the old coach, the GM and the backchannel now speak from the facts of your season, and the press asks about a player's real case. Your depth order now names each lineman's spot, so an OT you set at LT stays at LT.
- Press: the reporter asks about a man in trouble from his case, at the step it has reached, and your answers fit that step. A suspended man can't be suspended again. The injury answer names the real injury and weeks.
- Boss meetings: midseason options and replies follow the season's pace against his bar. A season review with a miss can be answered in words, with no effect.
- Boosters, old coach and GM: replies follow who holds the final say and the club's mode.
- Backchannel: calls name your chart at his spot and your cap room. A deal you can't pay is not on the table.
- Depth order: the first two tackles are LT and RT, and the first three inside men are LG, C and RG. A man you name stays in his spot on every snap, where before the engine could move a man dropped at LT over to RT (PR #322, playtest bug 12).
- Look at: a midseason boss meeting after a losing stretch, and a tackle set at LT on the depth chart.

## 0.2.435 (13 Nov, shipped): the talk fact sheet every talk reads (PR #320)
**TLDR:** Talks now have one sheet of facts that are true today and dated, which the later talk builds will use. This build is groundwork, so you won't see a talk change yet.
- Talk facts: talks will read from one fact sheet of points that are true today and dated. Hidden numbers only gate lines, and nothing reads the sheet yet, so no talk changes in this build (PR #320).
- Look at: nothing to see yet. The next talk builds use it.

## 0.2.434 (13 Nov, shipped): talks stop naming an old game (PR #307), the notebook per career (PR #317), and the NIL pull (PR #309)
**TLDR:** Talks and the press now name only a game from the last week, so an April talk no longer points at a January loss. Each career keeps its own notebook, and the NIL pull counts the clear top offer more for money-first recruits.
- Stale games: a talk or press question names a game only if it was played in the last 7 days. Otherwise the team talk says there is no game to talk about, or names the next game if it is within 14 days. No old score or opponent reaches a press question (PR #307).
- Notebook: each career has its own notes. Leaving a career clears the search and the category, so a note from one career never shows in another. The save format is unchanged (PR #317).
- NIL pull: the school that tops every other offer counts a little more, and a money-first recruit weighs it harder. A transfer weighs money by his situation (PR #309, playtest F3). In one test world, an SEC school at double the best other money went from 40% to 75% first place with a money-first recruit.
- Look at: a recruit who lists a school paying double the others, and the first place on his list.

## 0.2.431 (13 Nov, shipped): the top bar trail starts over at a sidebar click (PR #316)
**TLDR:** After a click in the sidebar, the top bar trail now shows only the page you landed on, so the old path is gone. Pages you open from there still add to the trail as before.
- Top bar: after a sidebar click the trail is that page alone. Before, it still showed the old path in front of the new page, such as Home › Squad › Player › Inbox (playtest bug 4, PR #316). Back, forward and the earlier dedupe are unchanged.
- Screens only, no results change.
- Look at: click a sidebar page several steps deep, then check the top bar.

## 0.2.430 (13 Nov, shipped): the inbox carries the season's news as messages (PR #315)
**TLDR:** The inbox now carries the season's news as messages with names linked, from the Monday recruiting digest to your bowl or playoff place. Each one is a click away, and the portal, honors and NIL answers all land there too.
- Around the trail: the Monday recruiting digest shows what happened to your board recruits and every 5-star at other schools.
- Signing days: a notice when the early period opens and on national signing day, with places filled and your class's rank once the services publish it.
- NIL answers come as one memo from the collective per batch, worst first, instead of a row each on the Continue card.
- Trainers' memo: who is out and for how long, after a game that hurt someone and on Wednesdays, with a "check in on each of them" answer.
- Coaching carousel and polls on Mondays, selection day with your bowl or playoff place, and honors with only your players' part.
- NCAA penalty letter and practice-case notice. A letter about an open meeting shows as Needs you while the meeting is open.
- Fix: the scan behind the NCAA and NIL letters now goes back by date, so a busy carousel day can't push older news out of reach.
- No world event or sim number changes. Screens and messages only.
- Look at: the inbox on a college seat in the Mac app, across a Monday and a signing day.

## 0.2.429 (13 Nov, shipped): the portal comes as inbox messages (PR #310), the live talks pipe (PR #314), the depth chart saves only what a drop touched (PR #313), scouted habits count film and live looks (PR #312, minor bug 382), recruiting talk lines (PRs #303, #311), held one-on-one lines (PR #308), the kid who pops off the tape (PR #306), calendar notes (PR #305), and drag and drop (PR #304)
**TLDR:** The portal now comes as inbox messages with names linked, and the depth chart, scouted habits and recruiting talks all got a step up. Drag and drop saves only the spots you touched, and watching film gives a read on a kid who pops off the tape.
- Portal: the portal comes as inbox messages with the names linked, in a two-pane inbox: a list on the left and the open message on the right. Holiday mode files the inbox at each new day it passes (PR #310).
- Live talks: the first piece of the pipe, with the key kept in the Mac Keychain and a $50 monthly spend cap. Nothing in the game uses it yet, so no talk changes (PR #314).
- Depth chart: a drop now saves only the positions it touched, so your staff keeps managing the rest of the formation. A swap saves the two positions, and Clear saves its one position (PR #313).
- Scouted habits: film and live looks now count toward a player's scouted habit. Before, the Find habit column read "Not seen" for everyone, and the tendency ranges never narrowed (minor bug 382, PR #312). Screens only, no results change.
- Talks that deny or admit his own conduct are held back until the world backs them (PR #308). Lines like "I've done nothing wrong" no longer reach a man with a fresh charge, and "I know I messed up" no longer reaches a man who did nothing. Questions, hopes and promises are unchanged.
- Film: a player who pops off another man's tape now comes with a read. He gets a film look in his file and one catch of your eye for each rating it caught, at three quarters of what the watch gave you of the main player (minor bug 379, PR #306). AI coaches are unchanged, so a world with no human seat plays the same per seed.
- Recruiting talks: the one-on-one lines for calls, home visits and portal calls gained 12,253 new versions, topped up to 17,960 (PR #311). The portal lines are used right away. The recruiting lines wait for the talk design. A full recruiting season has not been run yet.
- Calendar: each day's panel now says in plain words what the date does to a roster or a class, for the NFL, college and high school. A date with no line gets one of its own, and a "Roster" row shows under the day. The wording comes from each year's own rule book, so a rule change updates the note. No results change.
- Some wording differs from the first draft. Tag deadline reads "Last day to tag or tender," and trade deadline reads "Last day for trades. None from tomorrow until the new league year." Waiver claims read "the next waiver run."
- The Calendar's cutdown label now reads the rule book, and the "Tags" phase starts when the tag window opens.
- Every spot on the stadium is a drop target. Drag a man onto a spot from another spot, from the depth beside the field, or from "Who else could play it". Drag one spot onto another to swap the two.
- Only a spot in the man's own position group takes him. Enter or Space opens a spot from the keyboard.
- A short note under the depth line says your order picks who starts up front, and the engine lines them up by fit.
- The engine still seats left and right tackle, and left guard, center and right guard, by fit, so a man dropped at left tackle can play right tackle. Making those spots fixed would change your own results, so that waits for its own lane.
- The Overhead toggle now shows which view is on.
- No engine or result changes. Checked in a browser only, so please look at it on the Mac app.
- Look at: drag a backup onto a starting spot on the stadium chart, then swap two edges and check the depth line under the chart.

## 0.2.426 (13 Nov, shipped): scouted habits count film and live looks (PR #312, minor bug 382)
**TLDR:** Scouted habits now fill in from the film and live looks you have taken, so the Find habit column reads real results instead of "Not seen" for everyone.
- Scouted habits: film and live looks now count toward a player's scouted habit. Before, the Find habit column read "Not seen" for everyone, and the tendency ranges never narrowed (minor bug 382, PR #312). Screens only, no results change.
- Look at: open a scouted player's file after watching film, and check the Find habit column.

## 0.2.417 (13 Nov, shipped): praise that lands by the work a player puts in (PR #302, playtest bug F2), with the notebook (PR #300) and the rest of the batch (PRs #298, #301, #299, #295)
**TLDR:** Praise now lands with players who work hard, and a good reply on a college roster went from 44% to 74%. The notebook, talks, the scouting Ratings tab and the top bar trail are in this build too.
- Praise: when you praise a player's work, it now counts for players who put in the effort (work ethic and professionalism), and a starter's place is proof of it. Before, it was judged by last season's depth chart alone, so most players heard it as empty. A player who coasts still spots it (playtest bug F2, PR #302). The new sizes are proposed, not confirmed, and the page says so.
- Measured on a college roster: trust rose after praise for 68% of players (was 36%) and fell for 6% (was 23%). Good replies went from 44% to 74%. No world results change.
- Still in this build, from 0.2.416: the notebook (PR #300), talks that name the position coach's seat today (PR #298), the scouting file's Ratings tab (PR #301), the top bar trail (PR #299), and NFL tackles' finesse rush (PR #295).
- Look at: praise a hard-working backup on a college roster, then check his reply and the trust line. Then praise a player who coasts.

## 0.2.416 (12 Nov, shipped): a notebook in the top bar (PR #300), talks, the scouting Ratings tab, the top bar trail, and NFL tackles' finesse rush (PRs #298, #301, #299, #295)
**TLDR:** There's a notebook now. A book icon in the top bar opens a panel for your own notes, kept with each career and open across screens. Talks also name the coach at the position seat today, the scouting file's Ratings tab no longer goes black, and the top bar trail shows each page once.
- Notebook: a book icon in the top bar opens a notes panel on the right, and it stays open as you move between screens. Write a note with Ctrl or Cmd plus Enter, file it in a category you make, search your notes, and edit one in place. Renaming or deleting a category keeps its notes (deleted notes go to General). Your notes are saved in a small file beside each save, so old saves load as before (playtest bug 5, PR #300). Checked in a browser only, so please look at it on the Mac app.
- Talks: the line under each move is now said by the man at his position coach's seat today, not last season's coach. If the seat is empty, the coordinator reads him, then the head coach, else "Your staff" (bug 377, PR #298). Not played in the app yet.
- Scouting file: the Ratings tab no longer goes black. The look chips had a class name that clashed with the app's warm film room wash (bug 380, PR #301). Checked in a browser only, so please look at it on the Mac app.
- Finesse rush: a season's results are weighed by how much players at that rating really spread. Before, an NFL tackle rated 80 to 89 moved about 3 points a season at finesse rush, twice the design's limit. Now he moves about 0.4 (limit 1.5). Every rating band stays inside the limit, and the top bands no longer drift.
- Side effect: fewer named big or rough seasons. NFL starters with a named big game are now at 11% (was 17%). The threshold that names them will be resized, and that waits on Cain.
- Growth by level and role stays within 0.07 a season, and NFL points are about the same (21.02, was 20.95).
- Look at: a book icon in the top bar and a few notes in different categories. Then a scouting file's Ratings tab, a good NFL tackle's finesse rush over a few seasons, and the top bar trail while watching film.

## 0.2.408 (12 Nov, shipped): a position depth overview on the college pages (PR #293, with the Needs map change from PR #292)
**TLDR:** The Recruiting board, Find recruits and the Transfer portal now show a strip of nine position groups, so you can see at a glance where you're thin and why, and click straight into it.
- A strip of nine groups (QB, RB, WR, TE, OL, DL, LB, DB, ST) sits under the tabs of the Recruiting board, Find recruits and the Transfer portal. Each cell gives the Needs map's own words for where the group is weakest over the three falls, such as "Thin '27, hole '28". Amber shows only where something is low.
- Hover over a cell for a card with every player in the group by fall. Starters are bold, and tags show who is leaving, in the portal or committed. It also shows "If he goes" (his read minus the next man up), "Why it reads weak" and the group's class plan.
- Click a cell to filter the page. The choice carries across all three pages. Shift-click opens the Needs map beside the page.
- Four steps sit in a row (Roster cuts, Leavers, Portal targets, Class), each with the desk's own count, and each opens the right page and tab.
- Transfer portal: "Your roster" comes first when any of your players left. "Role" now reads "Last season", and two new "If he stayed '26 / '27" columns show what each portal player would have been.
- A portal position filter now takes the group names (OL, DL, DB, Specialists), the same as Find.
- No new data and no second calculation. The screens read the Needs map and the existing board, and nothing was removed.
- Fix: four index loops that Rust 1.100 rejected in the quick check are rewritten. Nothing changes in play.
- From PR #292, which was built as 0.2.407 (that build failed, so its change ships here): a player in the transfer portal counts as gone on the Needs map. The next man starts, he is listed under "In the portal", and the map shows the role he would have had if he stayed. Known gaps still open: bugs 372 to 376.
- Look at: open the Recruiting board, hover over the weakest cell, click it, then shift-click one to open the Needs map beside it.

## 0.2.406 (12 Nov): minor bugs batch 2 (PR #286, bugs 253, 334, 341, 342, 345, 354)
**TLDR:** Runs, the box, broken tackles, first-round picks and NIL deals now sit closer to real football, so a season's stats and draft boards look more like the real game.
- Inside and outside runs: the back on the side a run goes wide now takes the force once he is 4 yards outside the ball, and the run block starts further ahead. On the final engine, all designed runs average 4.53 a carry (real 4.50), inside 3.64 (real 4.05, still a bit short) and outside 5.85 (real 5.06). Part fix of bug 253.
- Eight in the box: the strong safety now spins down at his own depth, and zone defenders line up to the jet man before a motion. Eight-plus fronts show on about 14% of runs (real 16%), and they average 3.38 a carry against 8+ (real 3.40).
- Broken tackles now count from each level's typical man, so backs' broken-tackle numbers match real ones more closely (r 0.27, real 0.21).
- First-round reaches: the draft consensus board now ranks players the way public boards do. A class now has about 2.5 first-rounders from outside the top 50 (real 1 to 3).
- Race mix: the position odds were refit on the test world, so every cell now sits inside its real margin.
- Power 4 starters' NIL: the collective pays all of its July share in two pots, and each position's going rate follows the collective's market. Example, seed 41, July 2026: a starting QB with a brand deal is at $1.79M (The NIL Standard, $2M).
- Measured, still open: 255, 257, 278, 304 and 306, plus new bug 371.
- Look at: inside and outside run averages on an NFL team's box score, a safety in an eight-man front, and a first-round mock draft board.

## 0.2.405 (12 Nov): high school schedule strength and class labels (PR #291, minor bugs 362, 363)
**TLDR:** Find now judges a high school recruit's schedule by who he played, so a small school that beat strong teams reads as a real test. The class label reads correctly too.
- Schedule strength for a high school recruit now comes from his opponents' quality, the way college players' already does and the way MaxPreps and CalPreps rate a schedule (bug 362). Before, it read his school's size class and his state's football culture, and the size part ran backwards: the smallest schools read up to 5 points harder.
- Each high school season now stores its schedule strength when its state's finals end. It is the opponents' average against the average of every high school team that played, in rating points. Above 0 means a harder schedule.
- The column is labelled "Schedule strength (points)".
- The class label now reads "State classification (1 the biggest)". It said "1 the smallest" before (bug 363).
- Older world seasons show "—" until the next season's finals fill them in.
- Not changed: the scouting tape's high school comp still uses classification and culture. It is a separate feature, for its own call.
- Look at: Find's schedule strength for a small school that met strong teams, against a big school that met weak ones, and the class column's label.

## 0.2.404 (12 Nov): the edge sack tail (PR #290, minor bugs 358-360)
**TLDR:** Edge rushers now share sacks and finish like real ones, so a heavy edge no longer piles up extra sacks, and tired edges rotate in sooner to keep the line fresh.
- Sacks are shared now. The nearest other rusher within 2.25 yards of the quarterback shares the sack and gets an assist, if he is free or winning his block.
- Heavier edges no longer finish more sacks. Every 10 lb over the typical edge gives him 0.07 yards less reach to the quarterback, and every 10 lb under gives him more. Strength doesn't count here.
- Edges rotate sooner when they're tired. Your own rotation plan still overrides it.
- One fresh backup now spells one tired starter, at every position.
- A rusher who wins his block counts for more on the quarterback's feel for the pocket (1.0, was 0.6).
- The A/B tool puts drawn athletes on their position's weight program, and counts a shared sack as half.
- Results on seeds 86-95: NFL sacks a team game went from 2.57 to 2.39 (real 2.41). The top 1% of edge seasons went from 24.0 sacks to 19.5 (real 17.5). The best NFL season is 32.5 sacks (real 22.5 and 23).
- NFL points rose 0.27 a team game, to 24.03 (real 22.51). That is about what 0.18 fewer sacks is worth.
- Still open: the sack tail is shorter but still long. Pressure carries over from season to season more than real (bug 368 and the rush craft work). AI teams rotate the line only when tired, so too few edges and tackles play (bug 368). NFL edges are about 15 lb heavier and their arms about an inch shorter than real (bugs 369, 370).
- Look at: compare a heavy edge's sacks with a light one's over a few seasons, and look for shared sacks in a box score.

## 0.2.403 (12 Nov): practice snaps count at a fortieth (PR #289)
**TLDR:** Practice now helps players grow without drowning out their games, so starters' big seasons look realistic again.
- Practice snaps now count toward growth at a fortieth of a game snap, down from a twentieth. The size is proposed, not confirmed.
- At a twentieth, NFL starters' named big games rose 3.5 to 6.4 points above games alone on the checks. At a fortieth they stay within 1 to 3 points of games alone, on seeds 89 and 90.
- Practice is now about 14% of an FBS starter's trials and 18% of an NFL starter's (at a twentieth, 24% and 30%).
- Big and rough seasons stay at 3.7 to 5.7%. Growth by level and role stays within 0.07 a season. College sacks a dropback move by 1% to 2%.
- Still open: bug 367. The NFL starting tackles' finesse rush spread is still wider than games alone gave, by 6% to 20%. Their average doesn't move.
- Look at: a starter's named big games after a season, and a tackle's finesse rush spread (still open, bug 367).

## 0.2.402 (9 Nov): edge rushers win with bend, arms and mass, NFL practice squads practise, and growth stops drifting (PRs #279, #288)
- Edge rushers now win the way real ones do (E1-E3, your yes). Every size is proposed, not confirmed, and nothing caps strength or a rare freak.
- Bend finishes the rush: Flexibility gives an edge reach to the quarterback on the sack, more so for a tall man, and the 3-cone reads more bend.
- Arms: a long-armed edge's stab from his block counts more the heavier he is, and a quick edge's arms reach farther on runs.
- Strength pays with mass, up to 20 lb above the typical edge's weight. At or below it, Strength keeps its full value.
- Every rusher finishes sacks better with good Tackling and Pursuit (bug 339).
- An edge's get-off now reads his rush craft, not raw Acceleration, and a quick edge is never slowed on a bad day (bugs 286, 328). Tall edges are generated with more rush craft (bug 330).
- NFL practice squads and the week's healthy scratches now practise (bug 361). Before, only the game-day actives took practice snaps, so the scout team never practised. Now each club practises with its whole healthy roster and practice squad, your club too. Men out hurt, sitting out or away still don't practise.
- A practice squad player's practice share of his results went from 10% to about 32%.
- Fix: each season, growth from results no longer leans back to zero when it judges a player against his peers (bug 348). That lean had nudged NFL linemen's block shedding and power rush up every season, for example tackles' block shedding by +0.18 a season. It is now about +0.03.
- On this code, practice snaps at a twentieth still count a bit too much at the NFL. The next fix sizes them down.
- Look at: compare a long, bendy edge's sacks with a short, stiff one's, and look for a rare undersized freak with top Strength. Then check an NFL practice squad player's page for his practice.

## Worlds seed 51 and 52 (9 Nov): the first worlds that stop on Jan 1
- Two new 30-year worlds, on new seeds, are on the worlds page: world-2026-seed51-jan2026-da62a63 and world-2026-seed52-jan2026-da62a63.
- They stop on Jan 1, 2026, the day before the January portal, so a new career starts with the winter takeover from 0.2.393.
- You asked for them early, so they were built before these merges and their history doesn't have them: the real 1979-83 start (bugs 294-296), ratings that move their stats (rest of bug 283), practice snaps counting (item 16) and the edge lane. All but the real 1979-83 start still apply to the seasons you play on the latest app. The refits were skipped too. Facilities from real buildings is in.
- Play them on the latest app, 0.2.400.
- Look at: start a new career on seed 51 or 52 and go through the Jan 1 and 2 welcome days.

## 0.2.400 (8-9 Nov): practice snaps count toward growth (PR #284)
- Practice snaps now count as results for growth, at a twentieth of a game snap (item 16, your yes). The size is proposed, not confirmed. At a quarter, a starter's practice outweighed his games, so the check on new seeds 85 and 86 settled on a twentieth.
- A walk-on who never plays a game snap now grows from his practice too.
- Your own team's practice counts only at a college or NFL seat, where the world's teams practise on the engine. A high school team plays by the AI's rules.
- Fix: your live games and their morning build now carry the season, instead of starting from a year-0 form (bug 364).
- Fix: a playoff place is tagged only once (bug 365).
- Look at: after a season, check a redshirt's or a backup's page for growth with few game snaps.

## 0.2.399 (8 Nov): programs start from their real past, a sharp eye pays on film, and passing and coverage ratings show in the stats (PRs #272, #282, #287)
- Every program now starts the world from its real past, not from today's numbers (bugs 294-296). A real world starts in 1984, so recent form reads each program's 1979-83 record. James Madison starts on 22-30, not its 2021-25 52-13.
- Tradition counts the real national titles won before the start, at every level. Alabama has 16 before 1984, not 24, and screens can show lines like "10 FCS titles · 5 Division II titles". A title won below a program's current level counts by that level's scale (proposed, not confirmed).
- Home seats follow the real stadiums season by season through 2025. JMU has 12,500 seats in 1984 and 24,877 from 2011, and Baylor moves to McLane Stadium in 2014. From 2026 every program plays in today's seats, and 28 out-of-date capacities are fixed.
- A strong eye now pays on film (bug 352, your "Bigger gap"). After a season of a man's tape, a 20 eye reads him within about ±1 and a 10 eye about ±4. Before, the gap was only 1 to 2 points.
- More tape narrows your read toward your eye's own lasting misjudgment, never past it. Your tape, your other looks and your analyst's points now combine as three separate reads.
- The film room's first question is the one with the most left to learn.
- Ratings now move their own stats (the rest of bug 283, PR #287). Before, Decisions, Football IQ and Play Recognition barely changed picks, sacks or passing value, and Decisions even moved it the wrong way.
- A good reader throws fewer picks and takes fewer sacks. Football IQ sees the free rusher sooner and gets rid of the ball.
- Short, medium and deep accuracy now each move completion clearly at their depth. Man and zone coverage move the catch rate allowed.
- League totals hold, because every change pivots on the typical starter at each level. All the sizes are proposed, not confirmed.
- Growth from game results now rewards passers and the secondary properly, and an FCS or small-college player who plays half his side's snaps counts as a regular.
- Look at: compare the pick and completion rates of a sharp passer and a poor one. Then start a world and check JMU's and Alabama's program pages for their starting record, titles and seats. Then compare how tight your own read's range gets after a few hours of film with a high eye and with a low eye.

## 0.2.396 (8 Nov): facilities from real buildings, faster seasons and more varied talk (PRs #281, #280, #283)
- Each FBS school's facilities in the world's past now come from its real football buildings and the years they opened, not from stadium seats (PR #281). That's 637 real projects across all 138 FBS schools. Old buildings count for less as they age, and seats count for nothing.
- Real projects break ground each July with their real cost and debt. The biggest programs and your own school get a news line when they do.
- Recruits react when ground breaks. A school's facilities grade jumps to where the finished building will put it, and holds there while it's built. A building under way pulls recruits about half as much as a finished one.
- For example, Northwestern now ranks 8th in FBS with the new Ryan Field under way, up from 74th. Ohio State, Alabama and LSU read lower until they build again.
- The FBS average and spread stay as before.
- College and NFL games run 25% faster, high school games 7% faster, and a full-size season about 5% faster (PR #280). Every seed gives the same world as before, and nothing changes in play.
- 16,872 new talk lines fill what the first line bank run left short. Haiku wrote them and Sonnet checked them.
- The talk families now hold 97,900 of their 99,988 planned lines. One-on-ones are at 96% of target. Game day, staff, recruiting, the AD's office, agents, the room and boosters are each within 1%.
- No game rules change.
- Look at: check the facilities grades of Northwestern and of a school with old buildings, and watch July's news for a groundbreaking. Time a week's advance against before, then hold a few one-on-ones and booster talks and check the lines don't repeat.

## 0.2.393 (8 Nov): careers start on Jan 1 (PR #266)
- A new career now starts on Jan 1 by default, the day before the January portal opens. Feb 9 is still a choice.
- A job taken in the winter packs every welcome meeting into Jan 1 and 2. Day one is the staff: the boss, then keep or let go for each holdover, then the press conference. Day two is the roster: flight risks, leaders, commits, boosters and December signees.
- The Handbook lists the first week's tasks in order and ticks them off.
- An interim coaches the games your team still has: the sideline coach at a college, the best coordinator at an NFL club. The man you replaced keeps the games already played and any title already won.
- A December signee whose head coach is gone can ask out. You can let him go, ask him to visit, or hold him to it.
- A Feb 9 world in the library is played on to the next Jan 1 once. New worlds can be built to stop on Jan 1.
- AI colleges play their bowls with the sideline coach.
- Fix: a club at its roster limit no longer cuts a big contract to make room for a waiver claim (bug 356).
- Look at: start a new career on Jan 1 at a college, go through the two welcome days, and check the Handbook's task list. Look for a December signee asking out.

## 0.2.392 (8 Nov): the Shape tab no longer crashes (PR #278)
- An unscouted player on another team now shows "Not seen" on the Shape tab instead of crashing (bug 355).
- The line under the outlook says how many looks your staff has had and how sure they are, for example "6 looks in your staff's file · fairly sure".
- Look at: open the Shape tab on a player from another team your staff hasn't scouted.

## 0.2.391 (8 Nov): every player you need to judge has film, plus a batch of realism fixes (PRs #276, #269, #275)
- Your own players always have film: your games with them, otherwise their practice tape, labelled "Practice 1, 2, 3" against the looks of teams at their level (bug 353).
- A transfer's tape is his last college team's games, not his new team's.
- A college player with no college snap, such as a redshirt or a transfer who sat, gets his last high school season's tape.
- The portal file now has a "Watch his film now" button, and the film room says whose tape it is when it isn't his team today.
- The world's own scouting reads are unchanged, so no world result moves.
- A great season now holds when a player then plays to his ratings. Before, it faded over the next few seasons, and for pass rushers it even turned into a loss (bug 351).
- The NFL clock runs a moment past a dead ball, so an NFL game now has the real number of plays (bug 254).
- Recruits judge distance from their own home town (255, part fix).
- The service academies and the top academic schools recruit across the whole country (256).
- The best NFL player at a position can sign a record deal, not only one in the top five.
- Clubs that share a city split its market, and the Cowboys lead the league in income (270).
- Games missed in college and high school now come from real injuries, game by game (315).
- A college player's role follows the game-day depth chart through the season (316).
- Kickers have good and bad seasons (334, part fix).
- From July 2025, schools spread their whole revenue share over the roster by position and role (336). Your desk's going rate keeps 40% of the share free for your own offers.
- Look at: open the More menu on one of your redshirts and on a portal transfer, and check "Watch his film" is there and plays the right team. Then an NFL box score's play count, a kicker's year-by-year page, and the NIL desk's going rates in 2025 or later.

## 0.2.388 (8 Nov): players grow from what they show in games, and the NIL boxes say which pot is which (PRs #259, #273)
- After each game, a player's skills move toward the level his own plays showed. The game reads 30 skills from his personal stats, such as throws by depth and on the move, broken tackles, routes, contested catches, pass and run blocking, rush moves, coverage and tackling.
- Each game is judged against what his ratings should produce, against peers of his skill and snap count, and against the strength of the opponent.
- These results add on top of the usual growth dice. A season below his normal can pull a skill down. One season moves a skill by at most about 1.5 points, and never more than 12 points on one skill.
- Snaps now count in the week he plays them, not all at the end of the season.
- New named moments: a big game (one skill up 0.3 or more) goes on his season row and in the news, and so do big or rough seasons (a skill moved 1.0 or more).
- Every level grows within 0.15 a season of before, and NFL scoring holds (20.81 points against 20.84 in the check).
- Practice snaps counting as results (item 16) is built but switched off until a world check on a new seed passes.
- Each NIL money box now names its pot (PR #273). From July 2025 the portal table shows Share and Collective, the portal file shows Revenue share and Collective deal, and the NIL desk shows Your share and Your collective. Before July 2025 there is one box, with no label.
- The inherited roster keeping the old staff's deals is now marked confirmed in the docs (no code change).
- Also merged: the how-it-works pages now show the measured facilities numbers (PR #251, docs only).
- Look at: after a few games, open a starter's page and look for a big-game line on his season row and in the news. At season's end, compare a player who had a strong year with one who struggled. Open the portal table and the NIL desk and check the box labels.

## 0.2.386 (8 Nov): the game never sets NIL money for you (PR #271)
- The going rate is now only an estimate shown beside each box. No box is filled with it unless you press "Fill blanks with the going rate".
- A walk-on, a transfer your staff brought in or a player who comes back has no deal until you set one, and July 1 pays him nothing until then. A signee starts on what he signed for and a transfer on your offer, as before.
- The roster you inherit keeps the old staff's deals, written once when you take the job.
- Your staff's offers no longer carry NIL money. Your recruiting coordinator's offers and your staff's portal offers are the scholarship or the place alone until you set a number.
- Nothing is sent while you type. A Set button appears on a NIL desk row once you edit it, and a Change button on an open portal offer. Enter presses either one.
- Old saves: every deal you set stays. Anyone else has no deal, and the inbox tells you how many players have none.
- Look at: open the NIL desk, clear a box and type a new number, and check nothing is sent until you press Set. Then check what a staff-made offer carries.

## 0.2.385 (8 Nov): faster world builds, and one seed always gives one world (PR #267, bug 343)
- Building a world is about 12% faster at full size. More of the work runs on all cores, and the world builder uses a faster memory allocator. A full-size test went from 3,080 to 2,702 seconds.
- The faster allocator raises peak memory while building, from 3.69 GB to 4.30 GB in that test.
- Every seed still gives exactly the same world as before. This was checked season by season on four seeds.
- Fixed: the same seed could give two slightly different worlds, because a few spots read lists in a random order (for example, "Texas" could take "Texas A&M"'s place in a news line). They now always run in a fixed order.
- Look at: nothing to check in play. The next world you build should finish a little sooner.

## 0.2.384 (8 Nov): scouts' track records at real hit rates (PR #256, bugs 332, 333)
- The "Look-backs" column is now "Track record", with a hover that says what being right means. Cells read like "Right on 10 of 60 (17%)", and for his time with you "Right on 12 of 30 (40%) · 8 too high · 10 too low".
- Fixed: other clubs' scouts were right less often than a random guess would be (10-70%). They're now right 37-52% of the time depending on their judgement, 44% on average. That matches real NFL drafts from 2000-2015, where the draft order held 47% and a random board 30%.
- Fixed: a recruiting class's look-back called almost any order right (82% for a random one). Small classes now use a fair margin, so a random class of 20 holds 28%, the same as the draft board.
- Side effect: AI scouts' growth and market pay rise a little, since their records look better.
- This covers the evaluation desk (scouts, scout market, personnel market, analytics) and the department's Staff tab.
- Look at: open the scout market and hover over "Track record". Compare a high-judgement scout's record with a low one's.

## 0.2.383 (8 Nov): recruit transfers like high school players, and the satisfaction bar (PR #261)
- Transfers now get the same options as high school recruits. You can call one a day from the day he enters the portal. He opens on what he weighs most, you listen or make one of seven pitches, and you can promise a starting job or a real role.
- With an offer out you can set up a campus visit and, in contact periods, a home visit. He says yes if you're among his finalists.
- How much a promise pulls depends on how much playing time means to him, how well you keep your word, and how close he is to the starter he'd have to beat. It gets checked after the first game (starting job) or at season's end (role).
- AI staffs call the transfers they want too, and his finalists host him on campus.
- New satisfaction bar: every player has his own bar, set by his traits and a draw of his own. A transfer says yes the moment you lead his race by that bar, and lands that night. His bar drops to half by his decision date.
- High school recruits signing next have a bar too. Once you lead by it, he commits on the spot, or flips if he's committed elsewhere.
- A transfer now has his own portal file, laid out like a recruit's, with a meter for how close you are to his bar. Player pages get "His portal file" and "Call him".
- Look at: call a portal player, pitch him and make a promise, and watch his meter. Then lead a high school recruit's race and see whether he commits on the spot.

## 0.2.382 (8 Nov): defenders play their bodies, and spring and summer roster moves (PRs #264, #270)
- Your depth chart now names the defensive jobs: Sam, Mike and Will linebackers, the two outside corners and the nickel, and free and strong safety. The engine keeps your picks. A man new to a job reads a bit slower and busts more until he learns it, and your named men learn their jobs in spring practice and NFL camp.
- Bodies now play out in those jobs. Put a light Will at Sam and he makes fewer run tackles and misses more. Put a heavy Sam at Will and he makes more run stops and draws fewer targets.
- Heavy, hard-hitting safeties play closer to the line and rotate down more. A defender closing fast at the catch can knock the ball loose, and a hit on a defenseless receiver can draw a flag.
- Corners travel with the deep threat in man coverage. Pass interference is now near the real rate (0.40 a team game, real 0.42). Linebackers make more of the first run tackles (24.8%, real 28%) and safeties fewer.
- Heavy defensive tackles win more bull rushes but get home less often, as in real life.
- The transfer portal has no deadline. A player who finds no school keeps looking week by week until fall camp.
- Late signing days: seniors and junior college players nobody signed in February can sign on Wednesdays through spring, until June. Find recruits has a "Still unsigned" filter.
- New Walk-ons screen under Your team. Hold an open tryout once a season, from June to three weeks into fall camp. Up to a dozen students come out, each with a forty and your staff's read, and you keep the ones you want.
- You put walk-ons on scholarship yourself, from the Walk-ons screen or his player page. At fall camp your staff tells you who earned one.
- Fixed: a freshman walk-on's high school role no longer earns him a scholarship at his first camp. Other programs' open tryouts find students again.
- Look at: name a Sam, Mike and Will on your depth chart, then swap two of them and compare their tackles. In June, open Walk-ons and hold a tryout.

## 0.2.380 (8 Nov): the film room overhaul, 81,000 new lines, and transfer NIL at real prices (PRs #265, #268, #258)
- 81,028 new lines of dialogue across one-on-ones, game day, staff talk, recruiting, the AD's office, agents, the locker room and boosters. A full season of each now has no line said twice by the same person. "Sir" or "ma'am" in the new lines follows your coach.
- An hour of film now studies about a full game (36 seconds a snap plus its run-back), instead of about 12 snaps. A cut-up holds up to 60 snaps. The quick watch plays them once at game speed, 20 minutes at most.
- Each snap now shows every rating the play tests for his job, not just the first three. Pass-rush moves, a zone defender's speed on deep throws, a lineman's pursuit and more are now on tape, so questions like "Does he hang in the pocket under pressure?" now narrow composure.
- Watching again plays snaps and games you haven't seen first, starting with the question's rarest rating.
- One game counts as one look, so a 35-minute watch no longer reads a man as well as 15 hours, and a weak eye no longer reads like a strong one. Your eye's lasting misjudgment of a trait stays in what tape shows you.
- Each question now names the ratings it watches. Each cut-up shows its snaps, how many are new to you and how many show each rating. The report lists every rating that narrowed, before and after, and says why when nothing did.
- A full tape now puts your read's answer on the record for the three-year look-back.
- Fixed: transfers were paid on their high school stars. A decent interior lineman moving up from FCS could get $1.2 million. Pay now follows college play once a player has a season in. Guards, centers and defensive tackles cost less than tackles and edge rushers, as in real life. A Power 4 interior line starter now lands at a median of $503K, against a real $525K.
- Look at: play a few weeks and listen for repeated lines in talks and on game day. Watch an hour of a quarterback's film on "Does he hang in the pocket?" and check that the report shows composure narrowing. Then look at a transfer interior lineman's NIL ask.

## 0.2.377 (8 Nov): sandbox mode, staff turnover, recruit NIL, strength coaches, and fewer repeated lines (PRs #263, #257, #260)
- New: Sandbox mode in Settings, for testing. Twelve switches each lift one of your own limits: time (film hours, fresh eye, your hours, staff time), money (NIL budget, NIL Go, money, salary cap), rules (contact, roster limits, practice) and no-fire. The AI keeps the real rules.
- Sandbox mode also has "Jump to a date", which plays up to two years of days for you. Your staff makes the calls you leave.
- It works on existing saves. The first time you turn it on, the career is marked for good with a gold Sandbox badge in the sidebar and on Load game.
- College head coaches who keep their jobs now review their staffs after the season. The weakest assistants go first, up to four a year, and coordinators under a coach on the hot seat go more often. FBS on-field hires are now about 519 a season, against a real 529-570 (before: about 230).
- Recruit NIL offers come down to real levels. Power 4 four-stars now sign for $182-194K (before: $406-485K) and three-stars for $60-66K. A top class averages about $200K a recruit, against a real $155-253K.
- The strength coach now drives strength, stamina and speed growth in college and the NFL, and a good one trims soft-tissue injuries such as hamstrings and groins. A typical strength coach gives what the game gave before.
- Smaller fixes: five-star and four-star counts match ESPN's numbers (46 and 301 a class), Patriot League aid starts at the right year, NFL clubs count only FBS titles when they look at a college coach, and power programs read the conferences of their era (Pac-10, Big East, Big Eight, SWC).
- Fewer repeated lines: a wording now waits until you have heard every other wording of the same moment, from anyone. Game day lines and agent lines now follow this rest too (bug 314), and an agent remembers what he said to you in contract talks.
- A captain's talk now always goes to a captain: the one you named, or the first one.
- Most of the world changes show fully in newly built worlds. In a running save it applies from the next season.
- Look at: turn on Sandbox mode, lift film hours and watch tape without limits, then try Jump to a date. After your next college season, check the coaching carousel for how many assistants moved. Then open a four-star recruit's NIL ask, and a strength coach's page.

## 0.2.374 (8 Nov): every NIL dollar is yours, and contact and placement fixes (PRs #262, #254)
- NIL is always your call. The staff can't run college NIL for you any more. A save where the staff ran it switches back on load, with every player on his going rate.
- From July 2025 each player, recruit and transfer has two numbers: revenue share and the collective's deal. NIL Go still reviews each collective deal and clears it up to the top of his range.
- Deals now carry over from one year to the next until you change them. Every player always has one, at least his going rate.
- Fixed: a blank NIL box showed an amount in grey but paid $0. It now reads "none" and the screen says so.
- The NIL desk is redone from the mock-up: a tile per pot, three cards on who pays what, a grouped table, and "Fill blanks with the going rate" and "Clear every deal" buttons. On June 15 a reminder says how many players have nothing set or are under half their going rate.
- Fixed: the NFL cutdown swap always worked. The other GM now has to agree on his own board, both caps have to hold, and only a head coach can make it.
- Fixed: a word to a college or NFL staff about a player now lasts, the same as the high school seat's. A placed player's bond holds until he actually picks a school in the portal.
- Fixed: favour balances with contacts stay within five either way. A favour is owed only when the contact does what you asked.
- Fixed: your own player's no-trade clause now holds. He waives it only for a club at least two points stronger.
- Look at: open the NIL desk at a college job and check the two pots and that last year's deals are still there. Then try a cutdown swap with a GM who doesn't want your player.

## 0.2.372 (8 Nov): full tape is one click, school players stay respectful, and season roles tell the truth (PRs #252, #227, #253)
- "Watch the full tape" now plays every snap and saves the report on one click. It no longer stops on the field stills or asks for a verdict.
- A full tape an older version left open is finished and saved when you open the film room, so it no longer blocks the next tape.
- Full tapes have no verdict, so they don't get the three-year look-back.
- High school players no longer talk back in your office. A college player mouths off only when he has a big ego, a hot temper and little trust in you. NFL players with an ego or a temper keep their edge.
- The 542 one-on-one lines that brush you off, get sarcastic or make demands are now said only by those players.
- A college player's season row now shows the role he really played once the season ends. A camp starter who sat behind younger players all year now shows as Rotation or Backup, not Starter. Starter means he started at least half his games, or played half a starter's snaps (a third receiver or nickel corner counts).
- Also in this build: A/B test tooling for edge rushers (PR #250). It changes nothing in the game.
- Look at: click "Watch the full tape" on a player and check that the report lands straight away, with no questions and no stills. Then talk to a high school or college player and check the tone fits who he is. After a college season ends, open a deep roster such as Alabama's and check that benched camp starters no longer say Starter.

## 0.2.368 (7 Nov): bodies and ratings matter more like they do in the NFL (PR #249, bugs 274-289)
- Size now counts where it should. A tall defender with long arms reaches more balls at the catch point. Passers trust big receivers in tighter windows downfield and in the red zone. Tall passers trust tighter windows over the middle.
- Fast quarterbacks hold the ball a little longer before panicking, and scramble a bit later. Deep throws now lean on the receiver's speed and the passer's arm.
- Missed tackles read the runner's Elusiveness and Speed, not his weight. A tackle's arm length helps his pass set. A spy watches for the QB's habit of scrambling.
- Smaller fixes: corner Discipline cuts holding flags, big hitters force more fumbles, punt distance per Punt Power point is toned down, and Decisions, Pocket Presence and Route Running now matter more.
- Players now have good and bad days. Each player's form changes a little from game to game, more for inconsistent players.
- Pressure is now counted the way Pro Football Reference does. NFL pressure went from 31.8% of dropbacks to 23.3%, against a real 22.2%. Scoring held at 24.5 points a team game.
- Still off: heavy backs gain too few yards before contact (new bug 304), and a few line and linebacker effects still wait on role fixes.
- Look at: play or sim a few NFL games and check the pressure rate in the box score. Then compare a tall, long-armed corner against a small one, and look at a big receiver's red-zone targets.

## 0.2.367 (7 Nov): titles keep the level they were won at (PR #246, bug 293)
- A college title now carries the level of the season it was won in. FCS titles, such as James Madison's before it moved up in 2022, now show as FCS, not FBS.
- This shows on the world card, History, the team banner, the season list, the schedule summary and the job file.
- Also in this build: test tooling for linebacker body checks (PR #248). It changes nothing in the game.
- Look at: open History, or the team page of a school that moved up from FCS (James Madison, App State, Liberty), and check that its old titles say FCS.

## 0.2.365 (7 Nov): no game changes
Only test tooling changed (PR #245, A/B checks for corner body size). No need to update.

## 0.2.364 (7 Nov): no game changes
Only test tooling changed (PRs #243, #244, A/B checks for pass rush and safety run support). Nothing to look at in the game.

## 0.2.363 (6 Nov): delete a world from the World step (PR #237)
- The World step has a new "Delete this world…" button in the world's story panel. It asks first, then removes the world with its log, its data and any half-finished download.
- Saves are never touched, since each save carries its own copy of the world. A world can't be deleted while it is being built or downloaded.
- Before this, removing an old world meant going into the AFM folder in Library by hand.
- Look at: start a new career, pick an old world on the World step and delete it. Your saves from that world should still load.

## 0.2.362 (6 Nov): faster world downloads, and full tape catches more (PRs #239, #240, #242)
- Worlds now download in pieces over eight connections at once, and a download picks up where it stopped if the connection drops. In a cloud test, downloads ran at 48 MB/s instead of 20.
- Full tape in the film room is now worth its extra time. It studies the same 12 snaps as the quick watch, and each trait gets 10 points more chance of being caught. It takes about 74 minutes.
- On four NFL players, full tape made 30 eye catches and named 6.2 traits. The quick 20-minute watch made 21 catches and named 5.2. A test now makes sure full tape always catches more.
- Also in this build: A/B test tooling for attribute effects (PRs #238, #241). It changes nothing in the game.
- Look at: download one of the new worlds (seed 21, 31 or 41) from the worlds page. Then watch a player's full tape and compare it with a quick watch.

## 0.2.358 (6 Nov): NIL is optional on your offers (PR #236)
- NIL money is now optional when you offer a scholarship. An offer with no number is the scholarship alone. In two-pot years, the collective's own deal (cleared by NIL Go) still comes alongside it. Before, every offer carried the usual money whether you asked or not.
- A recruit judges your money only against the usual money of the schools that offered him. That reads his public stars, his position and each school's budget, never hidden ratings. If nobody else has offered money, any amount pleases him and none is fine, so a lone offer is never a lowball.
- An offer before his class's first commitment wave (20 March of his junior year) now counts as early, so he remembers you came first.
- The recruit file lists every offer in order. The NIL box starts empty and marked optional. It shows what you promised, what schools like yours usually pay a recruit like him, the going-rate top, and your budget left.
- Look at: offer a junior with no NIL, then open his file and check "His offers in order".

## 0.2.357 (6 Nov): film room replays (PR #234)
- "Watch again" now replays the same film length you picked.
- Full tape now plays straight through, with no snap questions. This is a temporary switch, and the old version is kept.
- Next up, a fix that gives full tape a better chance to catch things.
- Look at: watch a player's full tape in the film room, then press "Watch again".

## Worlds seed 21, 31 and 41 (6 Nov): the next build's rebuilt worlds
- Three new 30-year worlds, all on new seeds, are on the worlds page with their World Reader books: world-2026-seed21-cb1d1bf, world-2026-seed31-cb1d1bf and world-2026-seed41-cb1d1bf.
- They are built on 0.2.353's game, so the whole next build is in their history from the first day: the run game, passing and the pocket, coaches' backgrounds, where players come from, NIL's two pots, high school NIL, growth from real snaps, the coaching carousel fix and scouting assignments. An old save keeps its old past. You don't need a new app for them: 0.2.356 is fine.
- From seed 31's book: 124 checks near real, 53 off and 23 far off.
- World Reader fix (PR #235): the record book's "Longest FBS winning streak" was reading the single-game passing yards record (652 against real 47). It now reads the real streak: 44, 43 and 37 on the three worlds. The high school record now reads the state books too: 110, 147 and 96 (real 151).
- Look at: start a new career on seed 21, 31 or 41, then open its World Reader book.

## 0.2.356 (6 Nov): "You vs the services" explains itself (PR #233)
- The "You vs the services" column (college) and "You vs the desks" (NFL) now have real hover text. The header says what is being compared.
- Each value explains itself. "Level" means your staff's ceiling read lands in the same star tier as the services' rating. "Higher" or "Lower" means a whole tier above or below.
- Look at: hover over that column on Find recruits or the draft board.

## 0.2.355 (6 Nov): a tidier filter popup (PR #232)
- The "+ Filter" popup on the recruiting board and the player finder now fits without scrolling.
- Fields have short names, such as "Your order" and "Stars". Hover over one for the full detail. Filter chips say "at least".
- The fields have a calmer look, and the white Add button is gone.
- Look at: open "+ Filter" on the recruiting board and add a stars filter.

## 0.2.354 (6 Nov): a cleaner stop card (PR #229)
- The stop card under the date now shows Now and Due as two clean tiles side by side, so the text no longer wraps in cramped lines.
- Deadline times are in gold, and Next sits under a thin line.
- Look at: press Continue to the next stop and read the card.

## 0.2.353 (6 Nov): CPOE refit before the world rebuild (PR #228)
- CPOE (completion % over expected) has been refitted on today's engine. The old model was fitted before the run game and passing changes, so it read -0.1 to +0.3 for everyone. Now it spreads the passers properly.
- The other analytics models (fourth-down calls, expected yards, expected passing) were checked and still fit, so they're unchanged.
- Behind the scenes, a world build can now be split across two machines. This lets the new worlds (seeds 21, 31 and 41) fit GitHub's time limit. They should arrive around 15:00 UTC.
- Look at: the CPOE column in the Data section's passing views. It should now spread the good passers from the poor ones.

## 0.2.352 (6 Nov): the six-part day (PR #224)
- Continue now stops six times a day: 5 AM, 8 AM, 1 PM, 4 PM, 7 PM and 10 PM, on your team's local clock. It also stops at live moments: your kickoff and final whistle, each draft night, the trade deadline, cutdown day, signing day and your meetings. Holiday mode skips the stops.
- A decision you make at a stop counts for the rest of that day. Stopping doesn't change the world: stopping at every section plays the same world as running straight through.
- Times are local to your town, with real time zones and daylight saving. The top bar reads like "Fri 30 Oct, 7 PM".
- Nothing shows before its hour. Results come at the final whistle, each draft pick at its minute, and mail at its time.
- A new stop card under the date shows what happened since the last stop, what you're doing now, and what's due before the next stop.
- Things that used to land in weekly batches now come on their own day:
  - Practice injuries come when that day's practice ends.
  - Arrests happen overnight, and court rulings come in office hours.
- The draft runs over three days, with your war room waiting between nights.
- Every team practices at its staff's hour. You set your own hour in the training week.
- The stop hours are proposed, not confirmed.
- Look at: press Continue through one game day and watch the stop card, then follow one draft night pick by pick.

## 0.2.351 (5 Nov): high school NIL, and scouting assignments that work (PRs #222, #225)
- High school players can now earn NIL money where their state allows it. The rules are the real ones for every state:
  - 43 states are open to every high schooler.
  - Arkansas and Missouri allow it only for seniors who have signed with an in-state college.
  - Texas allows only college deals, paid after high school.
  - Alabama, Hawaii, Mississippi, South Carolina and Wyoming bar it.
- How much a player earns depends on his fame and Aura. Some families turn deals down. Deals over $100K make the news.
- In a test world, 296 high schoolers had deals. 8 were over $100K, and the top one was a five-star QB at $246K.
- Older world files are fixed when they load: Arkansas, Missouri and Texas close up as the real rules say.
- The amounts are proposed, not confirmed.
- Scouting assignments now do their work. Before, most did nothing:
  - NFL: a scout on a region calls its schools each week during the season, then studies film of its top prospects until April. A scout on cross-checks looks at three men a week from the top of your board. Assignments cost him calls in his own region.
  - College: a coach on a state, position group or cross-checks spends his evaluation days there, seeing recruits your staff hasn't seen in person.
  - Personnel staffers study their target's film on Mondays.
- Fix: the December scouting wrap-up no longer wipes every NFL club's fall files, yours included.
- AI clubs now use their GMs' fall looks, and their lists drop underclassmen who stay in school.
- Look at: the "NIL deals" line on a top high school recruit's page, in an open state and in a barred one. Then put a scout on a region and see his files fill up week by week.

## 0.2.349 (5 Nov): a new staff resets the recruiting board (PR #226)
- New save switch: "Start with no offers out", for a college head job. It is off by default. When it's on, the old staff's offers to unsigned recruits are pulled on day one, along with their commitments. Signed players and walk-ons stay.
- Every new college head job starts with a 30-day fresh start. During it, you can pull the old staff's offers for free: no cooling with the high school, no news story. Your own offers cost what they always did.
- Bulk pulls: the recruiting board shows a panel with "Pull all" while old offers are out. The full board can pull or remove many recruits at once. Tables have a tick-all box, and the limit went from 60 to 300. A new filter shows whose offers they are.
- Fix: a pulled offer no longer brings the school back onto the recruit's list later.
- The 30 days, and that only the old staff's offers are free, are proposed, not confirmed.
- Look at: start a new college save with the switch on, or take a new job and use "Pull all" on the recruiting board.

## 0.2.348 (5 Nov): talks matter (PR #223)
- When a close friend leaves your roster, a player now has that as his worry for four weeks. The talk names the friend who really left, and his chip (for example, "Preston leaving") shows first on his page. You can ask how he's holding up, tell him straight, promise his place, ask a teammate to look out for him, or just let him talk.
- You can now make a promise on every kind of worry. It is checked at the end of the season. If you cut, trade or dismiss him, the promise is broken. If he leaves on his own, it lapses quietly.
- A starter thinks about his role before following a friend into the portal. He is much less likely to go than a backup. This changes college world results (sizes proposed, not confirmed).
- In a talk, the trust and mood bars move after every line. Under each answer you see how it went over, as far as your staff's read catches it.
- Players call a woman coach "ma'am" instead of "sir".
- Look at: talk to a player whose friend just left, make a promise, and watch the bars move.

## 0.2.347 (5 Nov): growth follows who really plays (PR #221)
- Your depth chart now sets your college and high school players' roles for growth. Before, the staff's camp ranking set them. At high school, a player you move to JV keeps a JV starter's role. Other teams still use their staff's ranking.
- College and high school growth now reads last season's real snaps, as the NFL already did. A starter who barely played grows less than before (+1.96 a year, was +2.34). A backup who played a lot grows more (+1.92, was +1.44).
- Freshmen, redshirts, transfers sitting out, suspended players and specialists still go by role alone.
- Fix: NFL starting kickers stopped growing like backups.
- Look at: move a young player up your depth chart, play him, and watch his growth after the season.

## 0.2.346 (5 Nov): scouting, recruiting and money data, and where coaches come from (PRs #219, #220)
- More views in the Data section:
  - Your numbers: a verdict in words, eight tiles with your rank and five seasons, what drives it, this week's movers, and the players who stand out or worry you.
  - Next opponent: their numbers beside yours, their tendencies, their best players and the matchups that tilt. The game day page links to it.
  - Prospect cards: college prospects get dominator rating, breakout age, combine percentiles, career comps and your staff's read as a range. High school prospects get their game log, state percentiles, camp times, offers, visits and stars over time.
  - Draft, recruiting and portal data: hit rates by round, position, conference and school beside the real NFL, class rankings, state pipelines, and portal moves by program and reason.
  - Judging coaches: coordinators and head coaches ranked by their units against the talent they had.
  - Money: spending by position group against results, money against wins, and a high school's budget line by line.
- Fix: three-and-outs now count properly. Before, almost none counted.
- Where coaching staffs hire from is closer to real life:
  - College assistants come less often from FCS staffs and more often from their own off-field staff and other FBS staffs. FBS hires from FCS staffs fell from 64% to 34-38% (real 13-16%).
  - Head coaches who move bring some of their staff.
  - Coaches who are let go wait a year as analysts instead of dropping two levels.
  - More FBS position coaches are Black: 31-35% of staffs, up from 28% (real 44%).
  - NFL owners hire fewer college head coaches. From 2003, a candidate of color gets an interview (the Rooney Rule). NFL head coaches of color are now 5-9 a season in 2019-25 (real 6).
  - These numbers are proposed, not confirmed.
- Look at: Your numbers, then Next opponent before your next game, one prospect's card, and the next coaching carousel to see where new hires came from.

## 0.2.344 (5 Nov): Trends, Compare, Career comps and the Stat finder (PR #218)
- Four new views in the Data section:
  - Trends: how a league changes year by year, for a college division, the NFL or a state. It covers team numbers, style (deep throws, play action, personnel, blitz, man coverage and more) and starters' sizes. It also shows a team's last 10 seasons against its league, and a player's seasons against the usual age curve at his position. The player page gets a Trends tab too.
  - Compare: 2-4 players on percentile bars, by season, class, age or career, plus what came next. Or compare 2-4 teams on every team number.
  - Career comps: drafted players whose first or latest 1-4 seasons look like his, with a match score and what came next.
  - Stat finder: seasons, careers, games or streaks that meet up to 8 conditions. You can save a search, and it marks new matches after each game day.
- Every new number explains itself when you hover.
- World results don't change.
- Look at: a player's Trends tab and his Career comps, then save a Stat finder search and check it after the next game day.

## 0.2.343 (5 Nov): game pages and decision data (PR #215)
- Every game now has its own page.
- The Data section adds three views:
  - Situations.
  - Decisions: fourth downs and tries, each judged against a model fitted on the engine's own plays.
  - Concepts against coverages.
- Every new stat explains itself when you hover.
- World results don't change.
- Look at: a recent game's page, then Data's Decisions view for your team's fourth-down calls.

## 0.2.342 (5 Nov): NIL's two pots (PR #217)
- From July 2025, NIL money comes from two pots. One is the school's revenue share, which you set. The other is collective deals, which NIL Go reviews.
- Players answer your offers right away.
- In two test worlds, Power 4 payrolls came out 6-11% lower, and NIL Go held back 16-28% of collective money (real 19%).
- Look at: set your revenue share, make a few offers, and see which collective deals NIL Go clears.

## 0.2.341 (5 Nov): film room reads you can use (PR #216)
- The film report has a Watch again button.
- Your own film now counts right away; it used to take up to three weeks. One cut-up gives a read on all 67 attributes, and the reads narrow the more you watch.
- Notes build up as you watch: one note per trait, like "caught on 4 of 6 snaps", ending in a call. (Overnight pick, proposed, not confirmed.)
- Fixed: Find recruits works again.
- Look at: watch one cut-up of a recruit and check his attribute reads, watch again and see them narrow, and run Find recruits.

## 0.2.340 (5 Nov): team data pages and squad quick filter (PRs #213, #214)
- Every team now has Data tabs. They cover analytics with ranks, tendencies, game-by-game grades and snap shares, the roster and returning production, and a power rating with odds.
- Stats by season show who the coordinator was.
- Team leaderboards come with a tiers chart.
- Stat names explain themselves in plain words when you hover.
- World results don't change.
- Every squad view, other teams' squads included, has a quick filter bar.
- Type a name, or pick any attribute or stat, compare it with <, ≤, =, ≥ or > against a number, and tick the positions you want.
- Attributes are filtered on your staff's reads.
- Look at: your team's Data tabs, the power rating and odds, the team leaderboards' tiers chart, and the quick filter on your squad and another team's.

## 0.2.338 (4 Nov): film room stills redrawn (PR #208)
- Film room stills are drawn on a true-scale field.
- The key men are named, with their paths and the first-down line shown.
- Fixed: about half of the shotgun-snap stills were drawn upside down.
- Look at: a few stills in the film room, especially shotgun snaps.

## 0.2.337 (4 Nov): where players come from (PR #211)
- Each state now grows talent at its real rate. Iowa, Wisconsin and Minnesota were short of Division I players, and Mississippi had too many. All four now sit near real.
- Recruiting reach is realistic. A 3-star is no longer seen in every state. A program's home region grows with its level and prestige, only the biggest names recruit nationally, and far states are read only for higher-star players.
- D2, NAIA and D3 staffs pull transfers only from their own region or state.
- Each state now has its own racial mix. Deep South rosters run about 63% Black and upper Midwest rosters about 34% (real 66% and 30%). D3 drops from 42% to 29% (real 17-25%).
- Old saves update this when they load.
- Still off and logged: big-state recruits stay home too much, academic schools and the academies recruit too locally, and Iowa still signs Florida and Texas 3-stars.
- Look at: where a few programs' signees come from on the recruiting screens, and the home states on an Iowa or Mississippi roster.

## 0.2.336 (4 Nov): player data pages (PR #210)
- Each position group now has its own analytics cards: QB, RB, WR/TE, OL, DL/EDGE, LB, CB/S, kickers, punters and returners.
- New deeper numbers: play action, the blitz and pressure, routes, blocking, the pass rush, coverage and kicks, plus rush yards and YAC over expected.
- Hover any column to see the level average. A new Glossary page lists every stat.
- Facet grades, an era index and opponent-adjusted numbers show next to the raw number.
- New filters: team, conference, exact spot, draft eligible, transfers, stars and home state. Saved views come back on each visit.
- A player's page has a new Data tab. It shows his splits (situation, home or road, weather, ranked and playoff opponents), his games, his throw map, run paths, route and pressure maps, and where he lined up.
- Fixed: separation at the catch point read too low.
- Look at: Player analytics for a few positions, the Glossary, and the Data tab on a QB's and a receiver's page.

## 0.2.335 (4 Nov): passing, the sideline and the pocket (PR #209)
- Tight ends run real routes now (slants, crossers, digs, posts, corners) and are the first or second read in five concepts. NFL targets: tight ends 12.8% to 17.2% (real 21.9%).
- NFL coaches rarely go four-wide any more: 10 personnel drops from 19% of dropbacks to about real (1%).
- Quarterbacks give up on a covered play and throw it away, with the chance set by Decisions and Football IQ. NFL throwaways rise from 0.4% to 2.3% of attempts (real about 3%).
- A passer with a lane can break the pocket with his eyes downfield and throw to whoever comes open, throw it away, or run.
- Tacklers can push a runner out of bounds from 8 yards off the sideline (was 6). NFL plays ending out of bounds: 5.9% to 6.6% (real 10.7%).
- Still off: designed runs rarely end out of bounds (1.0%, real 5.5%), and NFL points are a bit high (24.4, real 22.5). Both are logged.
- Look at: tight end targets and throwaways in a box score, and a scramble in the play-by-play.

## 0.2.334 (4 Nov): coaches' backgrounds match real life (PR #207)
- High school coaches now reflect their state's people. Texas is about 14-20% Black and 8-14% Hispanic (real 18% and 11%), and Georgia is 26-33% Black (real 29.5% of color).
- A high school hires only out-of-work coaches who last worked in its state, and a public school also wants high school experience.
- Hiring bias now works by position room, as in real college staffs: few Black OL and QB coaches, many on the defensive side.
- Black coordinators and head coaches now sit near the real shares: FBS OCs 6-9% (real 7-9%), FBS head coaches 7-13% (real 12%).
- FBS position coaches now come from high schools about one search in five.
- Made-up ex-pro candidates in job searches drop from 4% to 1%.
- New hires follow this from now on. Coaches in old seasons change after the next world rebuild.
- Look at: the coaches at a few Texas and Georgia high schools, and an FBS staff's position coaches.

## 0.2.333 (4 Nov): the run game fixed (PR #206)
- Runs stuffed at or behind the line drop from 29.9% to 16.7% (real 17.6%).
- Linemen now make first contact about 2.1 yards downfield, as in real games.
- Yards per carry rise from 4.13 to 4.38.
- An eighth man in the box now costs a run about 0.44 yards a carry.
- New games show this now. History seasons change only after the next world rebuild.
- Look at: yards per carry and stuffed runs in your next few games, and how runs go against a stacked box.

## 0.2.332 (4 Nov): film room shows the right snaps (PR #204)
- A cornerback's tape now shows only his defensive snaps.
- "Against press and man" pulls his man-coverage snaps and asks "Can he play press?".
- Look at: a cornerback's film room, and the press and man clip.

## 0.2.331 (4 Nov): the data base for analytics (PR #205)
- As games are played, the world now keeps running tallies for players, teams, games, draft and signing classes, and coaches. These feed the coming Data pages.
- Each world or save keeps its tallies in a small folder beside it (name.afmdata). Open, save, rename, delete and import all carry the folder along, and world downloads include it.
- Your analytics head's rating now sets how deep your charting goes (play-by-play, film, or tracking-style) and how many days after a game it arrives. The Sources line says this in words.
- Scramble EPA is now kept, and a dropback's EPA counts it.
- The same seed plays out the same with tallies on or off.
- Look at: the Sources line on a stats page, and the .afmdata folder beside a save.

## 0.2.330 (4 Nov): recruiting screens fixed, batch 7 (PR #203)
- The college roster you take over now has your staff's reads, because the old scouting file carries over.
- The ask buttons on a recruit's page are readable: solid, with dark text.
- The Position filter in recruit search works, including the OL, DL and DB groups.
- "+ Filter" has a search box.
- The Find header is fixed.
- Look at: your new college roster's ratings, a recruit's ask buttons, and recruit search filtered by OL or DB.

## 0.2.329 (3 Nov): real rules everywhere, batch 6 (PR #201)
54 small rule fixes so each level follows its real rules for the year.
- College: official visits, evaluation days, recruiter counts, the redshirt line, transfer sits (only four-year moves count, the 2024 vote by season), the January window, coaching-change windows and the revenue-sharing cap all follow their era.
- High school: NIL starts in each state's own year. Part-season transfer sits are added. Helmet radios depend on the level. "Out for grades" shows only in the weeks a player sits.
- NFL: minimum pay goes by credited seasons, the practice squad holds 16 plus one IPP player, IR rules follow the era, the tiebreakers are right, vested veterans have their own waiver rule, the 2026 cutdown is right, and you get three press days a week. A club dresses 48 only with eight offensive linemen, otherwise 47. Coach, Assistant Coach and Protector of the Year are added. There is one Hall of Fame with a seat for coaches, the owner is your boss, and the Rooney Rule applies.
- Kickoffs in old seasons: college kicks off from the 30 only in 2007-2011, and the fair-catch touchback applies from 2018 in college and only in 2023 in the NFL. FBS 2009 touchbacks drop from 56% to 28%. Today's seasons are unchanged.
- Other leagues: the CFL and UFL openers, rosters, ratio and draft timing follow the real calendar, and the UFL has its 2026 clubs.
- Screens: depth proposals and the kicker's range come from your staff's reads. Fixed: the college Draft view, the Handbook's player links, all ten player instructions, firing dates, and the holiday's big moments.
- Saves move to the new January window, cutdown and squad size when they load.
- Still to come: the NIL Go review waits for the NIL update.
- Look at: a recruit's visits and a transfer's sit-out, the NFL practice squad and IR, the new coach awards, and kickoff returns in a 2009 college box score.

## 0.2.328 (3 Nov): captains are starters (PR #200)
- Team captain votes now weigh a player's role on the field, so captains are mostly starters.
- On the seed 1 world, the share of FBS captains who start rises from 53% to 92%.
- Look at: a college team's captains after the next captain vote, and whether they start.

## 0.2.327 (3 Nov): college clock rules by year, and the menu keeps its place (PRs #197, #199)
- College games now have the two-minute timeout from 2024 on.
- Through 2022, the college clock stops after every first down, as the real rule did.
- FBS plays per team game rise from 64.1 to 65.3 (real 66.6), and points from 20.4 to 20.9. The NFL is unchanged.
- The menu on the left stays where you scrolled it on every click. It only moves when you go to a screen whose item is out of view.
- Look at: a close college game's last two minutes, plays and points per game on the FBS leaderboards, and the left menu after scrolling down and clicking a few items.

## 0.2.325 (3 Nov): stat names explained (PR #198)
- Hover a stat name to get a card that says what it means in plain words. This works on Player analytics, Leaderboards, Stat history, box scores and the finder.
- On Player analytics the card also shows the median among qualifying players.
- The explosive runs label now says 10+ yards, which is what it counts (it said 15+).
- Passes defended (PD) now counts interceptions too.
- Look at: hover a few stat names on Player analytics and in a box score, and check that PD includes interceptions.

## 0.2.324 (3 Nov): fitting replies and he or she (PR #195)
- Each ambition and promise now asks its own question, with replies that fit it.
- "How it went" now says whether your answer landed.
- Career setup asks he or she once, next to heritage. Stories, fan lines, news and your coach page follow that choice.
- Old saves read as he.
- Look at: answer an ambition or promise talk, then check "How it went"; start a new career and pick she.

## 0.2.323 (3 Nov): analytics filters and fair CPOE (PR #196)
- Player analytics can filter by class: Freshman to Senior, redshirt, and age.
- NFL analytics can filter by years in the league.
- CPOE (completion % over expected) now uses its own model for each level, so passers centre on zero instead of sitting 12 to 24 points under.
- Look at: filter analytics by class and by NFL years, and check that CPOE spreads around zero.

## 0.2.322 (3 Nov): player pages keep their place (PR #194)
- The player sidebar and the player page stay where you scrolled when you pick a tab.
- They also keep their place when the screen behind them redraws.
- Look at: scroll down a player page, switch tabs, and wait for the screen behind to refresh.

## 0.2.321 (2 Nov): player page links fixed (PR #193)
- Clicking a name in any table opens that player's page again.
- The player sidebar switches tabs again.
- Redshirt years show as rows on the Stats tab.
- Look at: click names in a few tables, switch tabs in the player sidebar, and check a redshirted player's Stats tab.

## 0.2.320 (2 Nov): newest worlds first (PR #192)
- The game's world library and the World Reader now list the worlds-page worlds newest first.
- The game now offers the newest seed 2026 world (the 1 Nov rebuild) instead of the 21 October one.
- Look at: the world library on the start page. The 1 Nov worlds should be at the top.

## 0.2.319 (2 Nov): minor bugs batch (PR #191)
- Coaches' ages come from their birth dates. Their jobs no longer overlap, and a job keeps its first season ("head coach since 2026" for a February 2026 hire).
- Coordinator hiring: the share of Black offensive coordinators drops to close to real (about 6-8% of recent hires, real 7-9%), while defensive coordinators and head coaches stay near real. The new weights are proposed, not confirmed.
- Long snappers: camps no longer turn recruited athletes into snappers, so the race mix of NFL snappers is now real.
- NFL schedules: 1999-2001 now play every game, and byes stay in the right weeks for each era. High school brackets have one champion each.
- No first-year college captains. A shared sack counts as half a sack each, as in the real record books.
- Screens: one cast of off-field people everywhere, one trust scale, "the Carolina Panthers", money shown as "-$14.2M", and ages as of today's date.
- Record books show whole yards and half sacks, by level, conference or state. Hall of Fame members link to their pages. Leaderboards get age and class filters.
- Camp and showcase rows show the laser forty from that day.
- Look at: a coach's job history, the coordinator hiring market, record books, and a recruit's camp times.

## 0.2.318 (1 Nov): the Home hero (update 3 lane 16, PR #132)
- Home opens with three new slides. Under the lights: your stadium at night in team colors, seats filled to last season's real crowd, the captains at midfield with drawn heads, and "Welcome, Coach" on the board. Cards show the next seven dated things, the crowd and tickets, and what your boss expects.
- The program's story: "You are the Nth head coach since 1996", every season as a bar shaded by coach with gold for titles, a target line, what you could be the first to do, and the legends on the wall.
- The room: a team photo of your starters on risers with an empty "You" spot, plus the count, the unhappy, the hurt, and the mood.
- After day one the slides update: the next game, the last result and crowd, marks done or missed, and this season's starters, record and mood.
- All the old slides stay, with arrows and dots always visible, and Home remembers the slide you picked. Under the hero: shortcut chips and "People to know first". Home has its own Handbook page.
- Look at: Home on day one, then again in October.

## 0.2.317 (1 Nov): the Data section (update 3 lane L20, PR #137)
- A new Data section with four screens: Stat history, Player analytics, Leaderboards and History.
- Record books at every level: college divisions and conferences, the NFL, and each state's high schools. Each has season, career and single-game lists, rate records, an era column and each year's leader. Real NFL records sit on top of the NFL lists.
- Team books for every college program, NFL club and high school. A player traded in-season gets a line with each club.
- Records broken this season, and who is chasing a record now.
- Analytics cards for 12 position groups, with percentiles within each season and a "seasons like his" match for the closest five.
- History shows conference and state champions and awards, by year or by award. NFL playoff games are fixed (minor bug 53).
- Proposed, not confirmed: the rate minimums for college and high school, the chase thresholds, the closeness measure, and who sees charted college data.
- Look at: the Data section's four screens, a team book, and the records broken after a season.

## World seed 11 and seed 1 (1 Nov): two more worlds on the big update
- No new app: 0.2.316 is still the newest. These worlds are built on the same game as the 1 Nov rebuild.
- Seed 11 (world-2026-seed11-e581227) is on the worlds page with its World Reader book.
- Seed 1 is only in the project folder at afm/worlds/seed1/, so you add it with Import world (choose the folder).
- Look at: a new career on seed 11 or seed 1, to see a different 30-year past on the same rules.

## World 0d6b38c and efbe432 (1 Nov): the big update's rebuilt worlds
- No new app: 0.2.316 is still the newest. These are two new 30-year world files built on that game: seed 2026 (world-2026-seed2026-0d6b38c, 1.48 GB) and seed 2027 (world-2026-seed2027-efbe432, 1.47 GB). Each comes with its World Reader book.
- A new world gives you everything from 0.2.285 to 0.2.316 from the very first day: the history is played under the new engine, recruiting, coaching carousel, NFL league and people rules. An old save keeps its old past.
- From seed 2026's book: 111 checks near real, 62 off, 27 far off. NFL trades are 91 a year (real: 91), compensatory picks 32 (real: 32), and holdouts 3.7 a year (it was 5.6).
- One season was tested in each seat. High school and college ran with no errors. In the NFL seat one game's film won't play back, and a pregame talk lists a player with no name (bugs 176 and 177).
- Look at: start a new career on seed 2026 or 2027, then check the coaching carousel, where recruits sign, NFL box scores and the trade log.

## 0.2.316 (31 Oct): people, text and log fixes (PR #178), and kickers and punters (bug 165, PR #188)
- Press questions name the right player: the one in trouble, the injured starter, or the leader of a QB battle. Stories with no single star quote the head coach. Retired players speak at the level they last played.
- College players get in off-field trouble about 3% of seasons, as designed (it was 2.5%). The 3.6% base is proposed, not confirmed.
- A pro's trust in his club now moves each camp with his role, pay and tags, instead of sitting near 1 for everyone. The new-club start of 0.75 is proposed, not confirmed.
- Repeated career lines dropped from 967 to 24.
- Your boss's season goals, midseason check-in and review now stop Continue on their morning. Draft picks are timed by the board's real rounds.
- The game log keeps pick sixes and overtime two-point tries. The high school week says JV and freshman games play Thursday, and the holiday dialog explains when the game comes back early.
- High school coaches no longer move their best athletes to kicker or punter. Only boys who are natural kickers or punters get listed there. A back with a strong leg punts only when his team has no punter.
- The number of Black kickers and punters is now close to real at every level.
- Look at: press conferences, your boss's meetings during a season, career pages, and where a team's kicker and punter came from.

## 0.2.314 (31 Oct): recruiting and college fixes (16 minor bugs, PR #184)
- The portal plans for next season's roster, so FCS players are now about 6% of draft picks (real: about 6%, it was 12%).
- A head coach who moves to a head job at his level or higher brings some of his tied players with him. A coach leaving now starts the portal push the day he goes, and a late departure opens a late window.
- Collectives pay by role, stars and playing time, so most P4 players now get modest NIL. Star ratings shift with the services' standard over the years.
- A quarterback recruit looks at his path to the starting job before signing, so fewer schools stack quarterbacks. IMG takes boarders from other states.
- Scholarship limits count only players on aid, so FBS signs about 2,600 a year (real: 2,900). Group of 5 and high school boosters give closer to real amounts.
- Players stay inside the field's lines.
- Look at: the portal after a coach leaves, a QB recruit's choice, NIL for a P4 roster, and where draft picks come from.

## 0.2.313 (31 Oct): long runs (bug 163, PR #186)
- Fewer breakaway runs and returns. Designed runs of 40+ yards drop from 0.9% to 0.4% (real: 0.48%). Return touchdowns drop from 0.042 to 0.023 a game (real: 0.024).
- NFL yards a carry go from 4.69 to 4.33 (real: 4.50).
- Look at: long runs and kick return touchdowns in box scores over a season.

## 0.2.312 (31 Oct): yards after the catch (bug 162, PR #185)
- Ball carriers gain more after the catch and after contact. NFL yards after the catch go from 4.4 to 4.9 (real: 5.2), and yards a carry from 3.99 to 4.69 (real: 4.50).
- Scoring is back near real: NFL points per team game go from 19.9 to 22.8 (real: 22.5), and yards per attempt from 6.71 to 7.06 (real: 7.05). FBS points go from 21.1 to 24.1 (real: 27.0).
- Look at: NFL and FBS box scores, and how far receivers run after the catch.

## 0.2.311 (31 Oct): NFL passing depth and season lines (bugs 135 and 93, PR #183)
- NFL throws go to a real depth. The share of throws of 20+ air yards drops from 19.0% to 12.7% (real: 11.5%).
- 4,000-yard passers drop from 17-19 a year to 4-5 (real: 6-10). Playoff games no longer count toward season stat lines.
- Look at: NFL passing leaders after a season, and how deep QBs throw in a game.

## 0.2.310 (31 Oct): coaching carousel fixes (minor bugs 124, 127, 128, 129, 148, PR #182)
- The carousel moves at a real pace: 17.7% of FBS programs get a new head coach each season (real: 17.6%, it was 23%). Coaches last about four seasons, and more of them get a second head job.
- An interim no longer gets a season of his own. Searches call the hottest coaches who have been out of work for the last three seasons.
- No coach holds two head jobs at once anymore (there were 631 overlaps).
- Head coaches of color now come close to real numbers: about 25% in the NFL from 2005, after the Rooney Rule, and 11% of FBS head coaches are Black (real: 12%).
- High school coaches who win state titles keep their jobs.
- Look at: the coaching carousel after a season, a coach's job history, and who gets NFL head jobs.

## 0.2.309 (30 Oct): NFL league fixes (13 bugs, PR #179) and rookie-deal holdouts (bug 160, PR #181)
- Trades: an in-season trade now splits that year's pay between the two clubs. New trade windows: cutdown week, a second March window, mid-August camp and a quieter September. About 89 trades a year (real: 91), and the months now match real ones.
- Free agents: a season counts after six full-pay weeks. Good QBs no longer go unsigned and retire, because a backup is priced as a backup and an unsigned player's price drops after six weeks. A player owed big money next year rarely retires.
- Rosters: practice squads fill by real positions (no more squads full of kickers). A player who started half the games counts as a starter.
- Draft: 330 combine invites a year. Supplemental entrants come only with a round 3-4 grade.
- Byes fall in the real weeks for each era, and the Hall of Fame Game is played.
- 2020's empty stadiums, club sales and values, nicknames, jersey sales, fines and parades now happen at real rates.
- Hall of Fame: seniors and one retired coach a year can go in, and the Hall page shows them.
- From 2011, stars on rookie deals need a higher bar before they hold out, as under the real rookie wage scale. This fixes too many rookie-deal holdouts in 2014-2019. The 2011 date is proposed, not confirmed.
- Look at: the trade log by month, a free agent QB's market, practice squads, the Hall page, and holdouts in NFL news across the 2010s.

## 0.2.307 (30 Oct): on-field engine fixes (minor bugs 96, 132, 136-145, PR #180)
- Pick sixes are back. A player returning an interception was chasing himself and slowing to a stop. Pick sixes went from 0.005 a team game to about 0.05 (real: 0.05).
- NFL fourth-down tries drop from 1.9 to 1.5 a game (real: 1.46). The hurry-up is closer to real, and so are the number of plays and late pass rates.
- Wind now costs accuracy, and bad weather leans play calls toward the run. Completions drop about 2 points in 5-18 mph wind and about 3 in rain, as in real games.
- Home teams have a real edge: about 2.2 points in the NFL and 2.5 in FBS, up from 0.8 and 1.2. Road teams struggle with the silent count and miss more calls.
- Punt returns: fewer fair catches, and returns average 8.6 yards (real: 9.5). Challenges and the coin toss are judged against a typical coach at that level.
- Six new injury types: foot, groin, calf, neck, hip and quad. A player still hurt at kickoff now counts a missed game.
- NFL yards per attempt went from 7.81 to 7.67 as a side effect.
- Still off: wide receivers get too many of the targets, and too few plays end out of bounds (4.6% against a real 10.7%).
- Look at: interception returns, fourth-down calls, and games played in wind or rain.

## 0.2.306 (30 Oct): the fans' lines (lane 13f, PR #175) and portal talks in his own words (bug 155, PR #176)
- Fans now have 10,428 lines across their 63 places, up from 496. Lines vary by level, kind of fan, age, temper (hot, calm, homer, doomer), region and era. About 1,000 were cut or fixed in review.
- The crowd has its own lines for high school, college and the NFL. The NFL crowd had 4 score lines and now has 105.
- Fans no longer talk spring talk during an open week; they know whether a game is near.
- Fixes: a high school alum's class year now comes from his birth year plus 18 (it was 22). Eleven lines had bad grammar ("the Bills is", "a Austin kid") or named weekdays.
- A player who asks to see you before entering the portal now opens with one of 290 lines that match his mood. About a third say why he wants to leave.
- The whole line bank is now about 54,700 versions.
- Look at: the news page's radio callers and message board over a season (lines should rarely repeat), and the "He asked for this meeting" talks in the portal window.

## 0.2.303 (30 Oct): the fans speak (lane 13f, PR #173)
- Fans now speak in 63 places at every level: the town after a game, radio callers and a message board on the news page, and the crowd on game day.
- It starts with 495 lines. About 8,000 more are being written.
- Look at: the news page's radio callers and message board after a win and after a loss, and the crowd on game day.

## 0.2.302 (30 Oct): recruits spread out like real life (PR #164) and players-only meetings can go either way (PR #172)
- To a recruit, any program at 85% or more of the biggest name now counts as just as big a name, so the top few no longer take everyone.
- Home-state pull weakens once a recruit gets power offers from out of state.
- Across seven 30-year worlds, blue chips signed in their home state 40-41% of the time (real: 41%), and 5-stars 46-56% (real: 45%).
- A players-only meeting no longer gives a small free boost every time. Whether it helps or hurts now depends on how the leaders who run it compare with the usual captains at that kind of team.
- Look at: where the top recruits sign over a few seasons (fewer should stack at the same handful of schools), and the next players-only meeting after a losing streak (it can now backfire).

## 0.2.300 (30 Oct): more one-on-one lines (lane 13b, PR #155)
- One-on-one talks get 8,375 new openings and reveals. Openings go from 1,604 to 6,884 versions, and reveals from 525 to 3,588.
- Team and life reveals now show the real cause next to the line. Money reveals lean to the NFL and future reveals lean to college.
- Over a season, the share of lines you hear again dropped from 47% to 36%, and no player says the same line twice.
- Look at: a few one-on-ones over a season. They should repeat much less.

## 0.2.299 (30 Oct): portal talks first (PR #145), a no-fire setting (PR #140) and World Reader coach pages (PR #165)
- At your program, a player who wants to transfer asks to see you first. You get a one-on-one about his future, with up to six a day (the six is proposed, not confirmed). He decides the next day at the earliest, and he enters only if he still leans that way. You can hand the talk to his position coach.
- Fixes: after a takeover, the portal window was deciding everyone before your meetings. The February window was running a second full cycle. A transfer could be drawn twice.
- New setting under Settings, Testing: No-fire. It asks first before turning on. While it's on, nothing ends your job, and each time it saves you, you get an inbox note. Saves made with it on show "no-fire" on Load game.
- Fix: "walking away on top" could retire your own coach. Now only you choose when to retire.
- World Reader (lane R7, PR #165): The World Reader gets new Programs, High school and Coaches sections, with 203 panels, 22 checks against real data and 9 consistency rules.
- New pages for each program, program season, high school, coach and conference. A coach's page shows his coaching tree and why he got each job.
- Fix: two high school money panels clashed with R8's, so one was overwriting the other. The reader now keeps one panel, spending by state.
- What it found went on the minor bugs list as 124-129.
- Look at: the portal window at your program (the "He asked for this meeting" talks), Settings, Testing, and a coach page in the World Reader.

## 0.2.297 (30 Oct): speed in recruiting and on the field (update 3 lane 4, PR #148)
- Recorded times: spring track and the state meet, June camps, showcases and the national finals, and school hand-timed forties. Each is stored when he runs it.
- Stars and offers read speed only from recorded times. The fastest 1 in 100 timed at his position is at least a 3-star, and 1 in 1,000 a 4-star. Desperate schools offer raw burners.
- On the field: fast players get returns, jet motion, deep shots and gunner duty, and defenses play deeper and show more two-high shells against them. Weight counts in every make-a-man-miss check. Blitzes are layered, with more simulated pressure and disguise.
- NFL injuries heal day by day. A high school ejection sits the next game. Holiday games are on their real days, and NFL players can wear 0 from 2023.
- Your staff's reads: a kid nobody of yours looked at is "Not seen", and an outside high schooler shows his school's listed body until he is measured. Staff go to camps and showcases. Every comparison dot names its player on hover and opens his page.
- Look at: a recruit's recorded times and stars, a burner's role on game day, and hover on comparison dots. Screenshots are in afm/next-updates-plan/lane4/.

## 0.2.296 (30 Oct): the cast's extra lines (lane 13e, PR #159)
- About 8,450 new versions of lines for the cast, players, coaches and parents, so the same moment reads differently more often.
- Lines fit the level (Friday nights, scholarships, the cap) and the speaker. Midseason lines don't judge the record, and parents' calls fit high school and college.
- Look at: inbox mail and talks across a season. Repeats should be rarer.

## 0.2.295 (30 Oct): World Reader pages (lane R8, PR #170) and safer world builds (PR #171)
- The World Reader, the tool that checks a world, gets four new sections: Games and stats, NFL, Money, and World and time. In all it has 256 panels, 218 checks against real data and 23 rules for internal consistency.
- Game pages show drives, scoring plays, and play-by-play with the reason for each play. There are new pages for each club, club season, draft class and agent.
- Books build faster on big worlds, and `afm_read refresh` reruns everything.
- What it found went on the minor bugs list as 132-152. The biggest: NFL interceptions are almost never returned for touchdowns (2 pick sixes in 999 games).
- Look at: the reader's game pages and the NFL page. Nothing changes in the game itself.
- Building a world now publishes the world first and builds its book on a separate machine, so a full disk can no longer lose the world (PR #171, tooling only).

## 0.2.294 (30 Oct): dialogue talks (lane 14, PR #166)
- Pregame and halftime talks in the locker room, with your staff's read of each unit and the key players. Sideline words after a turnover, a costly flag or a blown assignment move a player's trust in you a little.
- Home visits with the recruit and whoever decides in his family, with seven pitches. AI head coaches visit too.
- Interview rooms are timed talks: "Sit down with him" in the scouting file, with 18 minutes at the combine from 2020 (15 before), plus top-30 and official-visit rooms.
- College staffs call the high school coach, and your word is checked a year later. Agents talk in their own voice. Your job interviews for head jobs are real talks with the AD, president or owner.
- The staff meeting the morning after each game: a coordinator argues a change from the numbers, and the next game settles it. Players-only meetings after a third straight loss, heard secondhand or leaked.
- Face to face: one-on-ones and interview rooms show his drawn head up close, and his expression follows what your read caught. About 330 new lines.
- Look at: a pregame talk, a home visit, "Sit down with him" at the combine, and the morning-after staff meeting. Screenshots are in afm/next-updates-plan/lane14/.
- Also in this build: test tooling only (PR #169), nothing to look at.

## 0.2.292 (30 Oct): the hunt (lane 11, PR #163)
- Name one target at a high school, a college or an NFL club and chase him over seasons, at every seat. Every game he plays is watched the next day from your own film hours (1 h a high school game, 1.5 h a college game). A week with no hours left misses it and says so.
- Reaching him costs something real: NIL money and a held scholarship at college, or your place on the public's board and your first pick at a club.
- Keep it quiet or say it out loud. Being seen on trips, your offer, his visits and leaks raise the heat, and rivals pile on. A recruit who keeps you out of his top three tells you to stop calling. Your boss loses patience with a public chase while you lose, and three years after you land him a look-back moves your reputation.
- AI programs, clubs and powerhouse high schools run hunts too. A generational prospect gets hunted by every power program, or by the five worst clubs in his draft year.
- Fix: every player page was showing parts of the wrong player's reads (staff read, your read, stake, pitch). Now fixed.
- Look at: the hunt page under Scouting, starting a hunt from a player page, and a player page's reads.

## 0.2.291 (30 Oct): no more click freezes (PR #167)
- Player heads now draw only when they're on screen, and wait while you click or a page loads. Clicks that took 7-22 s now take 0.1-0.4 s.
- Look at: clicking around the squad and player pages with drawn heads on.

## 0.2.290 (30 Oct): moves where you look (PR #153, minor bugs 62-81 and SC1-SC7)
- One list of moves for a player, the same wherever you open him, by your seat and who he is to you. A coach's moves include a raise, letting him go, an interview or an offer for an open job. Moves that are the head coach's job need the head coach.
- Pinned decisions, the Continue stop and Calendar deadlines open the right desk on the player.
- Injured reserve: the medical staff recommends and you decide, under each era's rules. Redshirts: "Redshirt him" or "Play him" on the Eligibility view and his page.
- A move you make yourself stands while the duty stays with your staff (cutdown, claims, tags, NIL deals, visits, portal offers and more). While you're talking with a player, AI offers and tags leave him alone. A withdrawn tag stays withdrawn.
- Links: numbers with a story are links, every NFL Contracts link opens the Cap sheet, and links that only navigate are no longer drawn as buttons.
- Sidebar: one entry where two did one job, related pages as tabs, clearer names. Plans is now Playbook, and Follow is now Add to my players.
- Squad: the college staff gets a Draft view, and high schoolers get a School tab. Two review passes fixed 47 more bugs.
- Look at: a player's moves from different screens, Redshirt him, an injured reserve call, the sidebar's new names, and the Squad's Draft and School views.

## 0.2.289 (30 Oct): new teams and Ground zero (lane 10, PR #151)
- New teams (lane 10, PR #151) join the world after 2026 at real-life rates: NFL expansion clubs, colleges starting football and new high schools. Ground zero is a fourth way into setup: start at an expansion club, a college in its build year or a new school.
- Fixes found on the way: made-up coaches only list colleges that had a team in their day, pro days only at programs that played last season, and the playoff race board no longer crashes for a brand-new club.
- Look at: Ground zero in a new career setup, and new clubs, colleges and schools appearing after 2026.

## 0.2.288 (29 Oct): the Handbook (lane 8, PR #146)
- The Handbook (lane 8, PR #146): a new sidebar screen under World with 14 pages (ratings, body and speed, scouting ranges, development, tendencies, recruiting, the draft, contracts and more). A "?" in every screen header opens that screen's page in the side panel.
- Your first week: your No. 2 sends one memo a day for six days, each with one task, why now and two links. The first time your calendar reaches signing day, the portal, the combine, the draft, the trade deadline or the playoffs, the staff member in charge sends a short memo. Never a pop-up.
- A Help setting (Full, Hints only or Off) on setup's last step and in Settings. Old saves load.
- Look at: the Handbook, a screen's "?", and the first-week memos in a new career.

## 0.2.287 (29 Oct): help on every screen (lane 6, PR #144)
- Help on every screen (lane 6, PR #144). Hover an attribute's name to see what it is, what it does on the field, how it grows and which positions it matters for. Hover a level rating to see what it ranks against and how many rate above him.
- A rating range card shows how it moved since the end of last season, with up to three reasons your staff can see.
- Depth chart plates get Y/C/A badges (you, coordinator, auto). Each spot has "Why is he here?" with the reasons and who else could play it. The evening before a game, a coordinator writes if a healthy bench player clearly reads better than your pick. It never blocks.
- "Why, as your staff sees it" lines on recruit commitments, portal entries and losing streaks, plus a Monday memo on moods that fell. About 60 football terms explain themselves on hover the first time they appear.
- Look at: hovering an attribute and a level rating, and "Why is he here?" on the depth chart.

## 0.2.286 (29 Oct): the film room (lane 9, PR #152)
- The film room (lane 9, PR #152) opens the same day you choose to watch film. Your film hours come from one weekly pool that follows the calendar. A recruit's tape is played on the match engine against 3 opponents of his level. "Watch it quick" takes 20 minutes. Your work ethic sets how worn you get, and long weeks bring a small eye gain and your boss's trust.
- Look at: the film room's tape against three opponents, and "Watch it quick".

## 0.2.285 (29 Oct): scouting reads (lane 7), hiring coaches, race by position, Continue stops, the game log, talk replies and the World Reader app
- Scouting reads and offers (lane 7, PR #147). Every rating on screen is now your staff's real read from the scouting file, with your own read beside it. The old "truth with a blur" read is gone.
- "Watch his film" now runs the same day on your own weekly film hours instead of going on the staff's to-do list. When your hours are used up, the button says so.
- The offer chain: position coaches recommend recruits after a film look, and you sign or decline each one. Overruling a coach costs his trust.
- Favour calls need a real reason the public missed the kid. A small school's coach can offer his five-star in exchange for a job on your staff. A coach's famous playing name is worth up to 3 recruiting points for a few seasons.
- Draft fixes: the December read, private workouts, AI medical reads and the analysts' production lean.
- Finding and hiring coaches (PR #136): search every coach, read any coach on the new Ratings tab, and offer any open job with promises and clauses. Coaches weigh your offers and AI teams' offers the same way. A new Coaches to watch tab. College players develop a little better, and the FCS share of draft picks rose from 4.1% to 6.5% (real about 6%).
- Race by position (PR #160): every position's racial mix now sits close to real at FBS, FCS and the NFL. FBS is 48.7% Black (real 48.9%). Needs a new world to show fully.
- Continue stops on key dates (PR #161). NFL: the combine, the tag window and deadline, free agency, the draft, cutdown and the trade deadline. College: signing days, the portal and the declaration deadline. High school: signing days.
- The game log (PR #133): the world log now records every game at every level, every college and pro snap, and situation totals, and the book reads them. It costs about 556 MB of disk a season, and a season sims about a fifth longer. Memory use is unchanged.
- New separate Mac app, the World Reader (PR #139). Its library opens books in one click, and it can build a book from a world or a save on your Mac. Every page has search, filters, a year slider, hover cards, Copy for Claude, a hidden-truths switch and Compare. World log records are unpacked, and growth steps show what drove them. It downloads as reader-latest on the downloads page once its first Mac build finishes.
- World Reader People and Recruiting pages (PR #158): 193 panels, 45 checks against real data and 4 consistency rules. New class and state pages, and a player page with every season's stat line and the reason behind it. A book builds faster and lighter (the panel step went from 401 s to about 210 s, and peak memory from 1.7 GB to 0.7 GB).
- Player talk replies (lane 13c, PR #157): 8,349 new one-on-one lines (how a player answers you, leaves your office or brushes you off), bringing the bank to about 26,500. 26 older lines that mentioned family now say "back home".
- Look at: Watch his film on a recruit, a recommendation from a position coach, the coach search and a coach's Ratings tab, Continue through an offseason, how long a season takes to sim, a one-on-one talk, and the World Reader on your save.

## 0.2.278 (29 Oct): faster saves, Cut him, more dialogue, real bodies and scholarship offers
- Faster saves (lane 19, PR #134). Saving takes 17-18 s, down from 96-106 s. Loading takes 14 s, down from 87 s (peak memory 3.77 GB). Opening the library world takes 50 s, down from 70 s.
- The save format is now 2. Old saves still load, but a save made with this version needs this version or later.
- Cut him (minor bug 60, PR #142). "Cut him" on your own player's page cuts him. It asks you to confirm and first says what happens to his scholarship.
- More dialogue (lane 13, PRs #141 and #156). The line bank grew from about 1,400 to about 18,100 lines, and a player never repeats a line within a season. Reporters' questions went from about 890 to 5,740, and story quotes from about 860 to 6,440. Only the words changed, not behaviour.
- Real bodies (lane 1, PR #129). Bodies grow on the real height curve and by birth date. Freshman linemen start at 96% of their grown weight. Grown heights and kicker and punter weights match real life.
- The forty, 3-cone and shuttle spread by position the way they do at the combine. Speed comes from the body, unrelated skills stop growing, and every season adds wear.
- Scholarship offers and NIL (PR #149). A recruit's player page has Offer a scholarship and His recruit file. The file has a Promise box for NIL, which works whoever runs NIL. Recruits no longer have an NIL ceiling, so the budget is the only limit. Only rising schools whose money outranks their standing pay over the going rate (0-2 schools a year in test worlds, never a top-10 program).
- Tooling (PR #143): each world release now publishes a world-reader book beside the world. No change inside the game.
- The builds from 0.2.215 to 0.2.253 timed out, so all of this ships together.
- Look at: how long a save and a load take, Cut him on a college player, how varied the press and players sound, freshman bodies and forty times by position, and Offer a scholarship on a recruit's page.

## 0.2.214 (29 Oct): the world log (world reader R2, PR #138)
- Each world and save gets a name.afmlog folder beside it. It keeps yearly rows for every person, coach, program, school and club, with growth and dated reasons, exits, snapshots and fingerprints. Results are identical with it on or off.
- The log costs about 0.9 GB of disk a year, runs about 1.5% slower in season, and adds 17 s on book day.
- Look at: the .afmlog folder's size beside your save after a season.

## 0.2.197 (28 Oct): text fixes (PR #135)
- The welcome-back (Previously) card shows the link's title instead of raw link text.
- About 160 counts of one now read right ("1 interception", "1 day", not "1 interceptions", "1 days").
- Look at: the Previously card when you load a save, and any stat line with a count of 1.

## 0.2.192 (28 Oct): update 3, code fixes (lane 3, PR #127) and logo packs (lane 15, PR #131)
Code fixes:
- College and high school game injuries now keep a player out after the game, on every team. Your players get a hurt row and a trainers' note.
- A player playing hurt loses what his injury actually limits, not a flat 3 points. Fatigue raises the injury chance. AI college and high school teams get practice injuries.
- Turf follows real fields: NFL clubs by their real turf seasons, colleges and high schools by level, year and money.
- A holdout's missed camp lowers his year. A veteran cut early, or traded after years at a club, can hold a grudge. AI teams keep their own team rules.
- Heat-rule states cut a hot day's field work to an hour. A player absent from a voluntary week takes no load and no practice injury. Study hall uses each level's real eligibility line.
- NFL and college games play their year's rule book, playoffs included, so NFL playoff overtime can no longer end in a tie. College overtime reaches the era's shootout.
- Your designed plays are called by your own coordinators, and they show on the other side's film as the library concept they look like.
- Below the NFL, fourth downs and win chance read a real college expected-points table.
- Measured: blitz share NFL 20.7% to 23.2%, FBS 20.3% to 23.0%. Long injuries per game NFL 1.04 to 1.10, FBS 0.74 to 0.82. Scoring barely moved.
- Look at (fixes): an injured college player's hurt row after a game, a hot August practice week, and a playoff overtime.

Logo packs (their own build, 0.2.182, was cancelled, so they ship here):
- The game still ships no logos. Settings > Logos installs a folder of pictures, the way Football Manager's logo packs work. A review step sorts the files into matched, unsure, no match, spare and skipped, with Find a team to fix them.
- Logos are tied to a team's real name, so each one covers only the years the team had that name.
- They show everywhere a team appears: team marks, the team page, letterheads, the score bug and midfield, schedules, standings, player pages and the setup screens.
- "Change logo" on any team's page sets your own logo, which wins over a pack's. Dark logos get a light disc behind them. Pack logos stay off in fictional-name worlds until you switch them on.
- Drawn heads' jerseys carry the college logo under the V-neck and the NFL shield on the collar.
- 0.2.176 (PR #130) added the real-data index and seven open-data files. No game change.
- Look at (logos): Settings > Logos with a pack folder, then a team page, a game's score bug and a drawn head's jersey.

## 0.2.175 (28 Oct): update 3, coaching people (lane 5, PR #128)
- Coaches now have a playing past, and new coaches come from former players. A coach has a standing in the game and, separately, a name the public knows.
- Tips from people you know: contacts send tape on kids, and each claim weighs the sender's eye, honesty and agenda. Every tip is settled on 1 September and goes on that person's record.
- The backchannel, under each era's rules: a head start before the portal opens, placing a player with a friend (at a college, or at NFL cutdown), hiring a recruit's high school coach, 7v7 and transfer calls, and an agent's first word. AI teams use the same paths.
- New Contacts screen: everyone you know, with "His word" (their tip record), a tips panel and a panel for placing a player with a friend.
- Bugs 19 and 21: NFL scouts' names follow the staff ethnicity shares. A high school coach's word now keeps the warmth of your tie instead of being reset at each signing stage.
- Look at: the Contacts screen, a tip and its record, and a coach's playing past on his page. Pictures are in afm/next-updates-plan/lane5/.

## 0.2.168 (28 Oct): four-stars land at the right level (update 2, lane 10 follow-up, PR #126)
- Group of 5 and FCS schools now sign far fewer four-stars, and the SEC and Big Ten sign more. Four-stars per school over four classes in a 30-year world: Group of 5 2.5 (was 4.4), FCS 0.7 (was 1.1), SEC 19.9 (was 14.7), Big Ten 16.5 (was 11.7). Real figures: 0.9, 0.1, 30.3 and 18.3.
- Why: recruits now see the Group of 5 as a step below the rest of FBS. Staffs weigh the services' stars. The services read a kid's committed school, not his best offer.
- Still off and left for your call: the dynasty check still fails (SEC 24 of 30 titles). Group of 5 schools sign more unrated kids, and stars for December and February signees come from the rating before they chose.
- Look at: four-star counts on a Group of 5 squad and an SEC squad. This needs a new world to show fully.

## 0.2.166 (28 Oct): update 3, the calendar and the setup screens (lane 2, PR #125)
- The calendar is rebuilt to board 41. A year strip shows the phases and the recruiting periods (draft and scouting at the NFL), a gold line for today, and diamonds for signing days, the draft and the cut to 53.
- Day cells hold up to three titles of four kinds: game, needs you, recruiting or scouting, and the world. Game days show the result or Home/Away. There's a week column with the practice plan, the picked day hour by hour with a gold button for what waits on you, and an Ahead box with the one number that counts. A List view is there too.
- Coaching roads (board 40): each road locks its own strengths, and everything else starts at the road's level. The position you played or the group you coached sets your play-calling side and your starting group. The roads screen compares you with the world's real coaches.
- High school ties from your road: 30 programs for a high school coach, 25 for a college assistant, or your own high school if you came up playing.
- Saved coaches: your coach is kept outside the save, so a new career can reuse him as he is or with changes.
- Look at: the Calendar (the year strip, a game day, the Ahead box), and the new career's roads screen and saved coach.

## World 81c9f0c (27 Oct): update 2 finished, rebuilt world
- No new app: 0.2.160 is still the newest app. This is a new world file built on that same game (seed 2026, 30 years, 1.36 GB). It's on the worlds page, and the start page offers it as a NEWER BUILD with an Update button.
- What a new world brings that an old save can't: live storylines from the 30-year history, the recruiting services' new star counts (far more three-stars on big rosters), the five-season level ratings from day one, and each staff's scouting reads built from the new tape rules.
- Look at: start a new career on this world. Then check Home's stories and a job's volatility word, an SEC squad's star mix, and the first opponent's film.

## 0.2.160 (27 Oct): update 2, the draft room (lane 9C, PR #122)
- NFL: the draft room replaces the war room screen and keeps the same actions. Your top 40 are shown in tiers as cards, each with his board number, public rank, need fit, grade words, flags (visit, major medical, character) and the chance he's still there at your pick.
- That chance comes from your staff's mock (400 runs on public grades and each club's needs), never another club's own board.
- A strip shows the picks before yours: each club's needs, its likely pick and the price to move up.
- His file has tabs: Report, Testing (with percentiles), Medical and The room. Trade calls are priced on your GM's chart.
- College and high school get a new Draft outlook page in the sidebar: your players by last draft, this class and next year, with the advisory grade, the scouts' word, public rank and your staff's read.
- Look at: the draft room in April at an NFL save, and Draft outlook at college.

## 0.2.158 (27 Oct): update 2, the scouting fresh look (lane 8, PR #123)
- New Evaluation screen in the sidebar's Scouting section at every level. The NFL gets Scouts, Days out, Meetings, Minimums and Service. College gets Personnel, Days out, NFL on campus, Pro day, Advisory, Meetings and Minimums. High school gets Athletes and Days out. Every scouting file has a "Your look" section.
- Tape now holds what a player really did: his starts and snaps by role. A skill he has shown on fewer than 60 snaps stays unread. NFL clubs (from 2003) and FBS programs (from 2016) have analytics staff who read the numbers.
- Scouts and personnel staff now have careers.
- Your own days out follow each level's real rules: games, practices, pro days, private workouts, all-star week and old film.
- Board meetings on players your room splits on, where you settle the call and it gets judged later. You can set hard minimums at a spot.
- College: NFL scouts on your campus, your pro day and the advisory committee.
- Bugs 18-19: the room's voices speak from each scout's own read. Scouts come from seven backgrounds by era.
- Every staff's reads change with this, and nothing has been tuned yet.
- Look at: Scouting > Evaluation, "Your look" on a scouting file, and a board meeting.

## 0.2.137-0.2.154 (26-27 Oct): update 2, game plan, recruits, boards, two bugs
- 0.2.137 (PR #118), the deeper game plan. Plans opens on Identity, where you set guidelines for your coordinators: front, man coverage share, pressure, tempo, run share, "stick to the card". They lean his calls without forcing them (firm 85%, a lean 55%, his call 15%). Game day's Game plan and Report tabs hold the week against one opponent. Look at: Plans > Identity, and the game day tabs in a game week.
- 0.2.139 (PR #120), player and roster boards. The depth chart in the stadium with a plate per spot. A needs map for now, next fall and two falls out. The Squad's new Overview. On the player page: a Shape tab, a career arc on the Career tab, and a Body and testing tab. All ratings are your staff's ranges. Look at: Depth chart, Squad > Overview, and a player's new tabs.
- 0.2.147 (PR #117), Find recruits as a real scouting search. Filters and columns show only what your staff or the public knows, and a kid you haven't seen reads "Not seen". It adds the recruiting map (board 7), the recruit race (board 8), Find prospects for an NFL club, and Colleges calling for a high school coach. Minor bugs 12-16 are fixed. Look at: Find recruits, the map and the race.
- 0.2.149 (PR #121). Every college and NFL staff now drafts a call sheet, and play callers call from it by feel instead of drawing the top line. Fake punts are played against the return unit. Look at: AI teams' play calling in a game log.
- 0.2.153 (PR #119), game boards. Game flow with your win chance after every snap (the game page's first tab), Line battles, a Pass map (a quarterback's Passing tab), Where the money goes, Locker room and The race (polls). Look at: a finished game's page.
- 0.2.154 (PR #124), two bugs. Mail no longer flashes a blank white page before the letter opens. Recruiting services now count about 2,800 three-stars a class and read a kid's offers, so SEC rosters have far more three-stars (25 to 44 each). Look at: opening mail, and a big school's star mix on the Squad page. This needs a new world to show fully.

## 0.2.135 (26 Oct): update 2, schedule page (lane 6, PR #114)
- New schedule page in the Press Box look, at all three levels.
- Each game shows kickoff and TV network (college times say TBA until 12 days out), ranks (AP, then the playoff committee from 2014; state polls in high school), both records, byes and rest days (a short week is the only amber), the stadium by its name that year, and the weather.
- The year board (board 13) is in.
- Look at: your Schedule in-season at high school, college and the NFL; a short week; a bowl or Super Bowl row.

## 0.2.124-0.2.128 (25-26 Oct): update 2, the training week (lane 4, PR #113)
- The This week tab rebuilt to the mock-up: a clock-time week grid around classes, who runs each period, rule cards and a year strip.
- About 20 new kinds of period (meetings, installs, film, walkthroughs, recovery, mental skills, crowd noise and more). AI teams use them too.
- Prep now matters: five words from unprepared to sharp. A poorly prepared player busts more in that week's game, never through a rating cut. Two poor weeks in a row start rust (up to 3 points after five) and slow his growth.
- Fixed: a player hurt in practice now sits out games and shows on the injury report.
- Look at: a September game week's This week tab, a player's prep word, the game day injury report.
- 0.2.126 and 0.2.128 added the how-it-works reference pages (PRs #115, #116). No game change.

## 0.2.122 (25 Oct): update 2, rating ranges and staff quality (lane 3, PR #112)
- Ratings read against real players at the same level and position this season: typical starter, typical backup, elite.
- Combine ranges: the expected drill results from a player's ratings and body.
- Your read of your own staff: each coach's job ratings shown as a range that narrows with seasons of work.
- Look at: a player page's rating ranges (boards 17 and 18), and your staff's ratings.

## 0.2.120 (25 Oct): update 2, systems to chase (lane 2, PR #111)
- Ambitions: a new job opens a picker with up to eight goals from your real situation. Pick three, private or out loud. Steps pay lesson points and reputation.
- AI coaches have ambitions too (homecomings, revenge, retiring where they are), and the news says why they moved.
- Your coaching tree, your scheme as a legacy, your guys for life, the Hall of Fame race, each level's five.
- Look at: the picker on a new job, Home's "Your chases" panel, the Legacy page.

## 0.2.118 (25 Oct): update 2, storylines (lane 1, PR #110)
- A storyline engine: 111 kinds of story that grow from what really happens (heat, phases, endings), told through news, press questions, staff memos and fans.
- Stories change moods, the locker room, recruits' reads, your boss's review and the fans. Nothing bends the odds.
- A new world starts with live stories from its 30-year history. Job offers show each job's stories and a volatility word (Calm to On fire).
- Look at: a story's page and Follow, the job pick's volatility word. A world built before this has no history stories.

## 0.2.104-0.2.110 (24 Oct): update 1
- 0.2.104 (PR #106): a new career's first opponent has film; jobs in the CFL, arena and spring leagues; a recruiting Map tab and a high school town map; faces split by heritage, your own photos, a photo folder import, and AI prompts.
- 0.2.107 (PR #107): level ratings ("89 among seniors") rank against the last five seasons, so a loaded year shows more 90+ players.
- 0.2.109 (PR #108): the 3D view's new look and the drawn heads are on by default.
- 0.2.110 (PR #105): the start page offers a newer build of a world you already have, with an Update button.
- Look at: the opener's film room, an Other leagues job, the Map tab, a player's drawn head, the 3D view.

## 0.2.94 (23 Oct): the final build
- The last of the final build's lanes, ending with the app showing its real version number (PR #104). Baseline for the notes above.
