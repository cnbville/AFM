# A staff that carries the load

Designed with Cain 2026-12-26 (thread "Make delegating to coaches worth it"), his eight answers 2027-01-01. The full text with the counted numbers, real-life sources and four worked examples: https://claude.ai/artifact/85wSqV9Xmbq53NYNvVaQCw. Steps 1 (`docs/design/calm-month.md`) to 5 are built. Steps 6 to 8 aren't. Every size here is **proposed, not confirmed**.

## His words

2026-12-26: "maybe we have been underestimating just how much delegation a head coach does". The head coach is "like this dessert that you work up to". "If I want to have the player signed today, only I can do that." "You can offer the player, but this is my limit. Check how much he wants. And depending on how good my coach is, he can even give me a solid discount on a player if the other aspects are going well as well."

2027-01-01, on the eight questions:

1. The men who may leave come on one page: "agreed". Built in step 1.
2. May a coach say yes under your limit? "Make it so a quick text message pops up un screen, with the conditions and a button for me to say yes or no."
3. Your Negotiation and his multiply: "Yes".
4. A talk with you weighs less when you repeat it: "Yes".
5. A man you never stop for loses nothing when his position coach looks after him: "agreed".
6. Finding out rival offers: "Own errand but a few hours instead" (the proposal said two or three days).
7. About five errands a coach at once: "perphaps later for now no limit."
8. The calm first month first: "Yes". Built 2026-12-31.

Decided earlier (2026-12-26): no daily limit on your own talks; a man who may leave always reaches you; the filter runs all year; Calm or Full, Calm the default.

## Today, and why handing off feels bad

- A handed-on player talk gives half the trust and 0.02 x (Relationships - 9) / 5 mood (`folk/talks.rs`, `hand_step`). A good position coach's talk is worth about a fifth of yours. The player's bond with him is never read.
- Many meetings cost a fixed amount whoever goes (`folk/handoff.rs`, `fixed`).
- A player who asked for you reads a hand-off as being ignored (`persona/coming.rs`).
- Your staff can't talk money (`FrontOffice::owner`).
- Your own look at a player says 1.5 times what a coach's does (`world/scouting/readers.rs`).

These were read on main of 2026-12-26. Read them again before building.

## Whose talk it is, all year (step 3)

| Talk | Owner | Climbs to you when |
|---|---|---|
| Playing time, effort, mood, a bad week | His position coach | He may leave, or you promised him something yourself |
| Role, scheme, a new position | The coordinator | He is a starter and says no |
| Grades, weight, injuries | Academic support, strength, trainer | He would miss games |
| Money for one of your players (his agent or family asks, never him) | The general manager or the director of player personnel | It goes past the limit you set |
| Parents about playing time | The position coach | The son may leave over it |
| First contact and weekly calls with recruits | The position coach or area coach | He is close to deciding and the race is tight |
| A family with news or a question | The coach who recruits the son | A decision within about three weeks, or your own commit wavers |
| Portal players, first call | Personnel director, then the position coach | He is ready to be closed |
| Small donors, beat reporters, tours | The office staff | A big donor, or a story about you |

Always yours: a man who may leave, a death or serious illness in a player's family, an arrest or a man you may have to send home, your boss, coordinators and captains, the first team meeting, hiring and firing.

A coach who reads people well warns you in October that a backup is drifting. A weak one says he's fine until the man asks to see you.

To trace first: at Arkansas 40 recruits' families still rang the head coach in the first two weeks of July, though calls about kids up to three stars should go to the recruiter.

**Built 2027-01-02.** How it works: `docs/reference/how-it-works/people.md`, "Whose talk it is, all year". The owners run every day of the year with the switch on Calm, in a college head coaching job (the NFL, high school and assistants are step 8).

The cause of the calls (counted on the same summer world, 8 to 21 July 2025): the up-to-three-stars rule held. Of 94 families' calls 50 went to recruiters, and the 44 that rang the head coach were all the rule's own exceptions: a son with four or five stars, or one committed to him, most of them only about his job being in the news. On Calm neither is a reason any more.

Measured on one job, Arkansas, in one world that starts on 8 July 2025 (`first_days_check`), all sizes proposed, not confirmed. The first two weeks:

| 8 to 21 July | Full | Calm before | Calm now |
|---|---|---|---|
| Talks that stop your day | 54 | 22 | 16 |
| Talks that wait for you | 50 | 97 | 28 |
| Talks your staff has | 50 | 43 | 120 |
| Recruits' families who ring you | 44 | 92 | 26 |
| Your men into the portal | 9 | 8 | 8 |

Of the 26 families who still ring you, every one has a son who decides within three weeks or a commit of yours who wavers.

The same job from 8 July to the end of November (145 days), counted once each way:

| July to November | Full | Calm now |
|---|---|---|
| Talks that stop your day | 113 | 53 |
| Talks that wait for you | 203 | 119 |
| Talks your staff has | 135 | 324 |
| Recruits' families who ring you | 126 | 64 |
| Your men into the portal | 11 | 10 |
| Trust your players lose and win | 35.0 and 43.0 | 36.9 and 45.2 |

What still stops you on Calm in the fall is your staff meetings, your big donors, your own commits and your captains.

Claude's picks, **proposed, not confirmed**:

- **A man who may leave** is one who asked to see you about it, whose talk is out, whose coach warned you this fall, or whom your staff's read has among the likeliest to go.
- **A captain's ask** is always yours; so is one from a man you gave a word of your own that is still open.
- **Team rules**: what your book answers with a talk, a fine or running is ruled by the book. What costs him a snap is yours.
- **A big donor** is one of the five richest as the development office reads them, one leading a drive, or one you booked.
- **A transfer's first call** is made the morning after you put him on your list, if you haven't called. He is ready to be closed when your offer is out and it is close or you are ahead.
- **Money** still waits on your list after the first month. What an agent asks is past the number on your desk, and until you can set a limit (step 4) that number is the limit. Nobody but you says yes to NIL money.
- **The October warning** comes the day after the ninth week, and a new name on any Monday to the end of December. Of every 100 men who were seriously drifting, the best people-readers (Relationships 16 or more) named 60, middling coaches (12 to 15) 35, and weak ones (under 12) 2. A team hears about 6 names. Half of them entered the portal by February, against 24 of 100 of all players. Measured on all 140 FBS teams of one world, October 2025 to 5 February 2026.

## What a talk is worth (step 2)

A coach's talk beside a normal talk with you, by his Relationships and his bond with the player:

| Relationships | Good bond | They barely know each other |
|---|---|---|
| 17 | as much as yours | two thirds |
| 13 | three quarters | half |
| 9 | a third | next to nothing |
| 5 | nothing | it hurts a little |

- Your own talk: the first in two months does about twice what it does today, the second in a month as today, the third about half. Nobody loses trust because you talk a lot.
- No trust is lost for an ordinary week without you, when his position coach looks after him. This replaces the coach's day rule that a man you always walk past loses a little trust.
- "I wanted to hear it from you" stays where a real player would say it: he asked to leave, he lost someone, you take his place away for good, or you gave him your own word.
- The fixed hand-off costs go. What a hand-off does depends on the man you send.
- Check: the number of men who really transfer stays where it is.

**Built 2027-01-01.** How it works: `docs/reference/how-it-works/people.md`, "What a talk is worth". Claude's picks, proposed, not confirmed:

- A man who asked to see you about leaving never counts your talk double, or far fewer would leave than today.
- "You take his place away for good" is read as: he lost his job on his play in the last four weeks. Pay and an agent's deadline also stay yours, since only you can sign.
- Where he wanted you, his coach's talk still lifts his mood but wins you no trust.
- An ask his coach can answer that waited a week goes to the coach on its own.
- "Looks after him" means the coach's talks do him good (from about 9 in Relationships with a man he barely knows, 5 with a man close to him).
- A coach's repeats wear out as yours do. A harsh word of yours never hurts less for being one of many.
- The weekly lines ("stay on him", "keep him level", "push him") are unchanged.

## Sending a coach with orders (step 5)

For recruits, transfers, your own players and their families. The order: who goes (the game lines up who fits, with why), what for, the limit, what he may promise (nothing ticked means nothing promised), and what to do when it isn't enough (text you the counter, or walk away). The usual choices are filled in.

**The text message.** Nothing is agreed without you.

- When he has a deal, a short message pops up on your screen with every condition: "Tyrell says yes. $170K a year and an official visit. OK?" Two buttons, Yes and No.
- When the man wants more than your limit, the same message comes with his number. Your Yes raises the limit for him alone.
- After a No the coach goes back in once or comes home.
- A promise he wants that you didn't tick is in the message too, so your Yes makes it yours and it goes on your promises list.
- Going back in once, the limit raised for him alone and the clock waiting for your answer are Claude's picks.

A phone call is back the same day. A visit takes a day or two, on days the recruiting calendar allows.

**No limit on errands for now.** A coach carries as many as you give him, and his own room doesn't see less of him for it. Cain may look at it again later.

**How it goes wrong.** He pays close to your limit when less would do. He misreads the man. He oversells: the man says "Coach Davis told me", and you back it or correct it. He pushes too hard and the man stops picking up.

The bond belongs to the coach who built it. His recruits and players already think about following him when he leaves.

**Only you:** push for a signature today, go past the limit, promise a starting job or a number of snaps, the head coach's visit, the last word with a man who is leaving.

**Built 2027-01-02.** How it works: `docs/reference/how-it-works/recruiting.md`, "Sending a coach with orders". A college head coach sends; the NFL, high school and being sent yourself are step 8. Claude's picks, proposed, not confirmed:

- What for: a recruit's or transfer's commitment, an official visit, or your own player's word that he stays. One errand a man at a time.
- The sheet opens on the best fit, the usual price as the limit and only an official visit ticked. He may promise a visit, a real role, a place for a brother or friend, a tutor or a seat on the leadership council.
- A promise you left off that would close it inside your limit comes in the message as yours to promise, before his higher number does.
- Continue stops on the message, and a holiday comes back for it. After three days without an answer he comes home.
- He shows his hand by his Negotiation: up to 60% of the way from the man's number to your limit. He misreads the man 3% to 30% of the time by his Relationships and their bond, less in person, and hears a tenth to a quarter too much. Your Yes tells you afterwards what it cost.
- He oversells a role 3% to 20% of the time. The man asks you about it before he says yes: back your coach and the promise is yours, or correct it and hear his honest number.
- He pushes too hard 2% to 40% of the time when he comes up short. Then nobody on your staff gets through for 7 to 14 days. You still can.
- The second try wins back up to a third of what the first left on the table.
- The price the two of you struck stands with that money. Raise him yourself later and your own Negotiation never makes it worth less to him.

## Negotiation, yours times his (step 4)

- A man has an asking price and a lowest number he would say yes to today (`docs/design/negotiation-arguments.md`). Negotiation decides how much of that gap you win back. It never goes under the lowest number. His bond, his spot, home and your record with players like him move that number.
- Yours is the plan, his is the room, and they multiply. Share of the gap won = (0.5 + 0.025 x yours) x his / 20 against an average agent; a good agent wins part of it back.
- Example, ask $230K, lowest $185K: 17 and 18 pay $193K, 17 and 13 $203K, 8 and 13 $210K, 17 and 6 $218K, 8 and 6 $221K.
- **The ten attributes stay his alone** (Cain, 2027-01-01: "Never for the coaches in the game"). Yours is the built Negotiation of the ten. A coach's is an ordinary rating beside the ones every coach already has, never one of the ten.
- Your built 2% a point (`ten/sizes.rs`, `price`) holds when you negotiate yourself. On an errand the product replaces it. The two never add up.
- Other programs: their assistant's rating and their head coach's ordinary one, same formula.
- Check on a full world: the money paid across college football stays realistic.

**Built 2027-01-02.** How it works: `docs/reference/how-it-works/recruiting.md`, "Who bargains over the money". The formula is in the game for every other college program; you feel your own times a coach's once you can send one (step 5), which reads the same two functions (`dealing::share`, `dealing::number`). Claude's picks, proposed, not confirmed:

- A coach's Negotiation is his own rating: a little from his recruiting (0.35) and how he is with people (0.25), the rest his own. Two good recruiters can bargain very differently. It shows on his page beside his recruiting, as a read that narrows like every other.
- A man asks about 10.5% over his market price, more the greedier and prouder he is, and his lowest number sits about 10.5% under it: your example's gap. His home state's school has 3 points more room, and his own school up to 6 more by his bond with the coach across the table and 4 for a loyal man.
- Who speaks for him decides how good the other side is: a handler is the hardest, parents by what they've seen of the world, a boy on his own the easiest.
- Who bargains at another program: the assistant who works a recruit's home state, or a college man's position coach.
- A better bargain doesn't make a school's offer worth less to the man. He takes the smaller number from the coach who talked him into it, so a good pair's budget goes further.
- No school goes past its own top bid, however badly it bargains.

## Finding out what others offered (step 6)

- Its own errand. It takes **a few hours**: sent in the morning, back by the afternoon.
- He asks the high school coach, the trainer, the family and coaches he knows at the other schools. Who he knows decides who picks up. Negotiation decides whether he believes what he hears.
- He brings a range and how sure he is. A weak negotiator can be fooled by an agent's made-up offer.
- It can leak: the others hear you are serious.
- A player at another school is off limits until he is in the portal (tampering).

**Built 2027-01-02.** How it works: `docs/reference/how-it-works/recruiting.md`, "Finding out what others offered". Claude's picks, proposed, not confirmed:

- Three hours on the phone. He asks about the six schools that mean most to the man.
- A coach at the other school knows best, then the man's family or agent, then his high school coach, then his trainer.
- He names who told him and how sure he is. A poor negotiator is further off than he thinks.
- A made-up offer is 1.25 to 1.75 times the best real one, about one man in seven. Your coach sees through it half the time at 10 Negotiation, nine in ten at 19. Other programs fall for the same story and bid too much.
- A school that hears you are asking goes half the way to its best number.
- The same coach hears the same all week.
- What he heard sets the limit the order sheet fills in. Before anybody asked, a transfer's limit is what the market pays for a man who played like him. A man says what it would take up to twice the best other school's money, to your coach and to you; before, he stopped counting at a 2024 top for his position and said nothing would help.

## Scouting: you look last (step 7)

Your staff looks at everyone first and cuts the list. You get a handful a week marked as worth your eyes, with the question they disagree on. Your look after two good reports is what settles it. Alone, on a man nobody studied, it is one opinion. You can still watch anyone.

## Same rules for everyone

Other programs send coaches, overpay on bluffs and lose recruiters with their kids. As a coordinator or position coach you are the one sent, with your head coach's limit.

## Steps

Each is its own fresh thread.

| Step | What | State |
|---|---|---|
| 1 | The calm first month | Built 2026-12-31, PR #1775 |
| 2 | A coach's talk counts; your own weighs by how rare it is; no fixed hand-off costs | Built 2027-01-01 (`world/folk/talk_worth.rs`) |
| 3 | Owners all year, early warnings | Built 2027-01-02, PR #1814 |
| 4 | Negotiation for every coach, yours times his | Built 2027-01-02 (`world/dealing.rs`) |
| 5 | Send someone: orders, the text message with Yes and No, what goes wrong | Built 2027-01-02 (`world/front_office/errands.rs`) |
| 6 | Finding out what others offered | Built 2027-01-02 (`world/front_office/asking.rs`) |
| 7 | Scouting: you look last | Not started |
| 8 | The NFL, high school, and being the coach who is sent | Not started |
