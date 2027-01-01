# Coach system guidelines (Cain's own, the new coach design)

Cain is designing the coach system himself ("recruiting re-design", thread "Design a new coach ratings system", 2026-12-02 to 2026-12-04). This file keeps his four guidelines unchanged and the status of the design. Read it before any work on your coach's ratings, perks, archetypes or how the coach affects recruiting.

**Rule: never build on or refer to the old coach rating system.** Cain rejected it. Everything listed under "Replaced" below is history, not a base.

## Status (as of 2026-12-30)

- **Only for him.** Cain, 2027-01-01: "my new coach system was only meant for me, the user player. Never for the coaches in the game". Built for every coach on 2026-12-30 by mistake; to be taken off every other coach.
- **Built:** the ten attributes every coach has and the first archetype, the Headhunter, with his two abilities (`docs/design/headhunter.md`; how it works in `docs/reference/how-it-works/coach-attributes.md`). Cain, 2026-12-30: "I like the idea and i'm fine with implementing it now and removing the old [...] i'll eventually finetune it or change it."
- **Every size sits in one file**, `crates/afm-engine/src/world/ten/sizes.rs`, for him to tune. All of them are proposed, not confirmed.
- **Still to come:** the five other archetypes (Heartbeat, Architect, Icon, Film Rat, Taskmaster). They are agreed as archetypes, their abilities are not.
- **Replaced and removed from the game:** the coach ratings before it (seventeen for every coach, four more for yours), the roads' locked ratings and points, the lesson points, `coach_check` and the plan built on them (`docs/design/coach-ratings-earned.md`, kept for history).

## Cain's guidelines, word for word

Thread "Design a new coach ratings system". These are Cain's own messages, copied unchanged (typos included).
Read them in full before any work on the coach system. Times are UTC.

## 2026-12-02T22:53:30Z

~~~text
A system has to have:


1. Customability, when starting your choices have to matter, if i decide to play as a former D1 player it should have profound difference compared to a scout, every decision must have a sensible and noticable pro and a con that has you thinking but also makes you want to try out other combinations in the future. No build has to be overpowered but should have a signgicant effect, even if it somewhats becomes unrealistic/gamfiied ? 
2. I should be punished for chosing wrong schools + there should be a concise but detailed school compilation when i choose a school, i should be able to get a page summary of that school if i chose it, if i then decide to go that school it should judge my coache compatability. If i'm a D-line, former player coach and i go to a school like Oregon with already elite d-line coaches and players. My impact should be minimal and even negative to the offense buuuuut if i'm a former d1 d-line player, going to a smaller/bad record team that has elite d-line (relative to overal of the team) it should basically give us a massive boost, make that school a D-line monster, it should influence recruits heavily, i should become d-line-u. Obviously that's not in every case but if there is a big incentive to selecting the right school, it incentives players to mix and match, it gives you a reason to look forward to. Same with Playing as a former scout/analyst, i should have some insane recruits, or get a clear view on some hidden under-recruited gems that borders un-realistic but if those recruits pan out, in 2-3 season i should really develop a name and get a HUUUUUUUUGE boost in recruits, or even a multiplier on developemnt speed on certain attributes. "You're recent safeties have all been ball-hawks that went to the league, you're current players are on pace to reaching 90% of their football-IQ by their senior year." it gives you something tangible to look forward to other than a "fix his feet"  
3. 


I have more guidelines so don't build yet, let's discuss what we have so far
~~~

## 2026-12-02T23:27:04Z

~~~text
don't make it so cut and dry, there can be multitude of causes, to early to try to calculate until you know more
~~~

## 2026-12-02T23:44:41Z

~~~text
if 1 & 2 went well, step 3 has to be that the system should have a cut and dry point to work towards too. 

(First few months/ first year)
Like i said a Former player D1 D-line knows, my D-line has got to fucking obliterate, and there has to be a rewarding system for him to work towards in the next few years while still having a immediate effect, if i take over, d-line players that are already commited but not signed should feel triggered to sign because their favorite school has a coach specifically for their position. Ofcourse the normal dynamics still count, a 5* player at a top school is less easy impressed then a 3* at a south carolina at the same time  a Wide receiver understands that while the school is still a favorite the focus is probably shifting towards defense. This doesn't mean massive decommits or commits but they should seize the opportunity soon. It can still be saved by the school having a good OC/DC, position coach. This goes for all the position groups when it comes to former players. It's should unlock perks immeidatley 

Ofcourse there are also - non players/ scouts / NFL head coach/ OC/ position coach which should all have their own unique system, i repeat they should all have unique pro's and con's that make a genuine difference and feel like a different game, use the example i gave for former players as a floor, not as the ceiling. Upto the season start effects should already be clear, a former players position group or side of the ball should have objective improvements, tangible boosts, we should already build the engine to reward schemes over raw talent, so giving a player +15 sack should be possible without breaking the game, because it's relative and compatible to the right call on the right scheme, also the engine should punish players for not performing well skill wise, so if i give a player +15, +20 sacks but use him wrong, the games engine should already punish him by dropping attributes. 

I used +15, +20 as a example if those numbers don't work we can change it

what you're thoiughts before we move on ?
~~~

## 2026-12-03T11:50:14Z

(He edited the first line 18 seconds later to "4. year - 3 years."; the rest is unchanged.)

~~~text
4. After 1 year - 3 years.


When it concerns recruits, players shouldn't just look at main results like 6-6 or 4-8. If i'm top 10, top 20 in defensive but 115-125th in offense. A defensive player should still love the prospect of playing, especially if the position groups matches the HC or DC. THen also the offense should see a 6-6 with a horrible offence and great defense and either be inspired to go their, knowign that if the offense does well the team can be great but also think "i just want a easy 3 years, i'll go to a program with a good offense regardless of potnetial or" 

Again it's a nuanced but detailed decision, ways to do this is maybe adding a postiion group rating, it goes hand in hadn with part 1 & 2 where we alraedy discussed chosing a school more informed.

So far we only discussed recruiting, on purpose because i feel the heaveist about that, that being said that's just 1 out of at least 10 aspects, so i first want to know, looking at the improvements so far how you'd flesh out the remaining HC duties/difference ? 

I'm not asking for a system yet, just checking you understand there is more to be done and we're not just tunnelvisioning on recruiting.
~~~
