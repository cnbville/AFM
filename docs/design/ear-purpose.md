# The ear hears what a line is for (2026-12-20)

Thread "Find why the team room turns negative". Agreed by Cain on 2026-12-20 ("then continue", 20:01 UTC, to the 24 items below). Every size is proposed, not confirmed.

## Where it started

Cain's first team meeting at South Carolina, as a Firebreather (114 players). His second line: "Let me tell you who I am and why I'm here. I fucking hate losing, i despise it. Seeing y'all go 2-10 last year made me physically sick and before that i thought the only thing that could make me sick is fucking Clemson." The game heard "a true argument the room knows; it didn't land with a good part of the room". Most players showed "Stung" and "Eyes on the floor", someone muttered "Here we go", and the room went "Leaning away". The captains still answered warmly.

Cain (2026-12-20, 18:52 UTC): "I am a fire breather coach. So I talk loudly, I curse, I hype up, and I do that by being harsh and demanding ... I'm motivating them that last season made me sick. That should be a sign of, oh shit, we're going to do this differently. And that is a nuance that I feel like the game doesn't pick up." At 19:02 UTC: "do this with all types of nuanced talks, being gloom etc. I want a exhaustive read for the ear."

## The root

The ear (`crates/afm-game/src/live_talk/persona/ear.rs`) hears two things about a line. First, what it touches and how: reassured, respected, stung, insulted, doubted, flattered, threatened or staked. Second, the delivery: heat, language, aim, care, and whether you tell or ask. It never hears what the line is **for**. So the surface decides: a hard fact stings, big praise flatters, and a question is a real question.

Two more gaps add to it:

- **Your style is hidden from it.** Your profile's pick (`manner::start_pick`) reaches only the voice card (`cards::coach_read`). The ear card has no line on it, and neither does the player's mind (`live_talk/mind/player.rs` uses only `cards::coach`).
- **The room makes it worse.** One hit on the whole room reaches every man at the same size (`crowd::expand`), freshmen and transfers included.

## What the real ear does today

These are from one run each on Haiku, on main at `918da1a`. The logs are in the project folder at `afm/room-sting/`.

| Line | Ear today | Result |
|---|---|---|
| Cain's 2-10 line (two runs) | stung the whole team (once with reassured winning too); manner hot, profane, aimed out | once "split, leaning with you", once "didn't land with most of the room" |
| I'm not going to lie to you. This roster isn't ready, and this could be a long year. | stung the room | Against you, Stung 34, "Here we go" |
| That 2-10 isn't on you. It's on the coaches, and now it's on me. | reassured the room; stung all 10 of your new staff | Leaning your way |
| Nobody in this conference thinks we can win six games. Good. Let them. | reassured winning | With you |
| Do you want to feel like last November again? | a question; stung | the room shouts "Good, Coach!" (the "how is everyone feeling" cheer) |
| The papers say we're soft. I don't care what they say. | stung the room | "didn't land" |
| Maybe some of you aren't tough enough for what's coming. We'll find out. | stung, threatened and doubted, all at once | Stung 26, Insulted 3 |
| That's not good enough. Not here. | stung | a few cooled |
| I know you're better than what you showed last year. I expect more from you. | stung his pride, respected | didn't land |
| Nice haircut, did your little brother do it? | reassured his family | landed |
| You played great Saturday, now do it every week. | flattered | helped a little |
| You lowkey been cooking in practice, ain't nobody fucking with you. | flattered | didn't move him |
| Your gonna be a stater for us if you keep this up | a promise of a starting job | landed |

These already work and stay as they are: sarcasm (read as the criticism it is), owning a loss, apologies, consoling after a loss, stories about yourself, jokes at your own expense, typos, and warnings with a condition.

## The 24 items (agreed)

### Hearing the line
1. **The ear reads what the line is for.** Beside what it touches, the ear names the line's purpose from a closed list: rally, dare, challenge with belief, set a standard, honest gloom, own it, console, apologize, tease, joke, brush off outsiders, warn, inform, sell, ask. The purpose sets how the content lands, man by man.
2. **The team card knows your style.** The ear card for a room says how the room knows you: by reputation first, then by what they've seen.
3. **The player's mind knows your style too.** One plain fact goes in his picture, with no instruction added.

### How each kind lands (sized by each man's makeup, never flat)
4. **Rally.** Hype from a bad past, or us against the world, is a lift.
5. **Rhetorical questions.** A rally with no answer owed. The room's call answers the question actually asked ("No, sir!"), never the feeling cheer.
6. **A dare.** Competitors rise; shaky and proud men sink.
7. **Belief with a demand.** A challenge that most players take well from their head coach.
8. **Praise with a standard.** Sincere praise, not flattery.
9. **Player slang.** Strong praise said in players' words reads as sincere praise.
10. **Honest gloom.** Candor earns some trust, belief dips a little, and competitors take it as a dare.
11. **A standard set for the room.** Expected from a new head coach and accepted by most; not a criticism of the men.
12. **Brushing off outsiders.** Quoting critics in order to reject them takes the room's side.
13. **Teasing a man.** Banter lands by your bond and his makeup. Personal talk's rule stays: bringing back something he told you about his life respects his life.
14. **Encouragement with a condition he controls.** On the ear's route this is encouragement, not a promise, unless you give it as your word. The mind route keeps its own read of your word.
15. **Blaming the old staff.** Blame on the staff before you is not on your new staff.

### Delivery (`manner::land`)
16. **Harsh and demanding about effort isn't abuse.** Only fire aimed at the man himself runs the harm path, softened by the bond.
17. **Cursing about the work doesn't offend a team room.** Cursing offends only when aimed at him, or in front of family.
18. **A losing room wants change.** After a losing season, fire aimed at losing and rivals lifts more of the room, not only the men who want a hard coach.
19. **Your reputation counts from the first line.** A man who knows you as a Firebreather expects the heat, and a known calm coach's outburst lands as rare. Today your reputation counts only after his own two talks with you.

### What the room shows
20. **Each kind of line has its own words.** "Heard as", the badges, the room's sounds and the body language show it; a fired-up room shows it's fired up.

### Bugs
21. **A true point counts beside a sting.** In `weigh::room`, a man stung on the room still takes the true point on his own want unless the sting is on that same want. "Heard as" says when a point reached nobody.
22. **The badge and the words match.** The man who answers speaks from his own take, so a man shown as "Stung" doesn't say "Hell yeah, Coach".

### Game day and proof
23. **Game day reads the purpose.** A typed pregame or halftime line maps to its game-day move by purpose (rally and dare to a challenge), not a sting to criticism (`gameday/speech.rs`, `move_of`).
24. **A check set proves it.** A fixed set of nuanced lines for each purpose, team room and one on one, run twice on the real ear before and after the change. One run is noise.

## Lanes

- **EP1, the ear:** items 1 to 15, 20 and 24, on Opus.
- **EP2, delivery, bugs and game day:** items 16 to 19 and 21 to 23, on Opus, after EP1.

The mind routes (player and donor talks on their own minds) don't use the ear, the delivery table or the room hand-out. Only item 3 touches them. Both lanes replay the mind's facets and personal talk on the real model before merging.

EP1 built 2026-12-20 (PR 1262). EP2 built 2026-12-20: how it works in `docs/reference/how-it-works/live-talks.md`, "Delivery, the room's true point and game day". Sizes proposed, not confirmed: `CHANGE_LIFT` 0.6 and the losing scale (0 at .500, 1 at .100), `USUAL_WEIGHT` 1.0, and the moves each purpose takes on game day. Item 18 reaches AI coaches too (2026-12-21): an AI head coach's season on his men (`manner::ai_fit`, the camp read and the bond's fit) reads his own team's last finished season the same way (`losing_team`). The lift is a new coach's only (2026-12-21): the head coach who lost that season gets less patience for his fire, the room's want for a hard coach read 0.6 × losing × aimed out lower (`Setting.lost_it`, `WORN_PATIENCE`, proposed, not confirmed), on your typed lines and an AI coach's season alike.
