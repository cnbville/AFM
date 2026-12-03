# The portal's opening day (sanity check J8)

Written 2026-12-03 with the build. Cain's yes to the item and to "one live day per window" is 2026-12-02 (`docs/trials/sanity-check-seed402-hands-on-plan.md`, J8). Cain agreed to all seven picks at the end on 2026-12-03 ("agree on all"), so the sizes and hours below are confirmed.

## The problem

On 4 January the portal opened and the game gave me 36 letters in 49 minutes and six meetings. Nothing said that this was the one day of the year where the order I see my men in decides who stays. Signing day has its own room. This day didn't.

## What it is

The first day of an era's transfer window is a live day for a college head coach, like signing day. The later days of the window keep the daily memo (confirmed 2026-12-02).

- **Which days.** The winter window of the season just played and the spring window of the one before, in the eras with windows (2022 on: `calendar/rules.rs`, `TransferRule::Windows` and `January`), `world/portal_day.rs`, `opening`. Not the older rule books: before 2018 a transfer asked his school for a release, and 2018-21 the portal was open all year. Not a coaching change's own window.
- **When it opens.** At the office hour (10 AM Eastern), because that is the step where the world opens the window and where my men who want out each ask to see me (`clock::office`, `recruiting::portal_open`, `ask_first`). Signing day opens at 7 AM on my clock, before the letters land at the same office hour. Here the board opens after, so it has something to show.
- **When it closes.** At 7 PM on my clock, with the evening.
- **A team still in the playoff.** Its men who mean to leave are held until its run ends (T3, the 2024-25 rule), so none of them asks to see me that day; each asks within five days of the last game, six talks a day with no hours. The board still opens for the pool and my targets. Saying why the first column is empty is in `GAPS.md`.

## The board

One screen, `portalday`, in my colours (signing day's room). Three columns.

1. **Asked to see you.** The men who want to leave, ranked by what each means to the team: a starter before a rotation man before a backup, the better known first (public facts only: his place last season and his stars). Each row has the staff's read from J1 (how set he is, in its words, and the reason he gave once he has told me) and three choices:
   - **See him today.** His talk takes one of today's six hours. When all six are held, the man who means least to the team of those still to come gives his hour up and takes this man's day, and the game asks first.
   - **Hand it.** His position coach has the talk (the meeting's own hand-off).
   - **Let him go.** No talk. He decides tomorrow, with nothing said to his lean. The game asks first. A man who asked for my time and had none of it: a hundredth of his trust.
   Under the list: **my six hours**, 11 AM, noon, 2, 3, 4 and 5 PM, with who holds each.
2. **At my positions of need.** The day's entrants at the positions my needs map marks thin or a hole, counted by position with how many my staff has watched and how many it passed over. Under it, the men my staff's reads call fits, and the ones it has not seen yet.
3. **My targets.** The men on my portal board who are shopping, with the desk's own words for where I stand and the schools after him.

At the evening the top card says what the day came to: who I sat down with, who my staff took, who I let go, how many wait for tomorrow and how many decide tomorrow, and how much tape at my needs is still owed.

## Real life

A head coach cannot see thirty-six men in a day. The six hours are the limit, so who I see first is the decision. The order the talks are booked in is now what they mean to the team (it was whoever sat first on the roster). The AI's staffs run the day through the same functions: their men decide on their own day with no board.

Your staff's tape comes in through the afternoon, a quarter of the day's hours at 1 PM, 4 PM and 6 PM Eastern and the last quarter overnight, so the board fills as the day goes. Before this lane the whole day's tape ran overnight, and on the opening day the board showed no read at all.

Hidden numbers stay hidden: his lean and his bar never reach the board, only the staff's words (J1).

## Not built here

- The per-man letters stay (a talk's letter is the meeting's door), so the inbox still gets one for each man. The board is where to work, the letters are a record.
- The days after the first keep the memo and the meetings, with no board.
- A man's rivals before he enters (tampering rumors) are not modelled; the board shows rivals for my targets only.

## Picks for Cain (all seven agreed 2026-12-03)

1. The six hours are 11 AM, noon, 2, 3, 4 and 5 PM on my clock.
2. The board opens at the office hour (10 AM Eastern), not 7 AM on my clock like signing day.
3. A man you let go costs a hundredth of his trust.
4. The day's tape comes in three quarters through the afternoon (1, 4 and 6 PM Eastern), the last quarter overnight.
5. Talks are booked in the order of what they mean to the team, by public facts (role, stars), not by the staff's read.
6. Only the era windows have an opening day: not a coaching change's window and not the older rule books.
7. Holiday mode passes the day as it passes any non-huge moment: the six talks are handed to the position coaches at their hours.
