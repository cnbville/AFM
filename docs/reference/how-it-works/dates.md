# Dates and hours as text: how it works today

Checked against main a291c08 plus sanity check lane O1-engine on 2026-12-01, before it merged.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/` or `app/`. The pick behind it is O1 in `docs/trials/sanity-check-seed402.md` ("one date-to-text helper in the engine ... one family of formats in the form the first playable's design already uses").

## Quick answers

- Where does a date become text? In one place, `calendar/text.rs`. Every screen's Rust side, mail, talk line, the world log and the tools call it; no other Rust file keeps month or weekday names (`calendar/text.rs`, `MONTHS`, `WEEKDAYS`).
- Which comes first, the day or the month? The day: "Wed 4 Mar", "4 March", "15 April to 31 May". That holds for hand-written dates in lines too: the NIL desk's "pay on 1 July", the contact rules' "from 15 April to 31 May", a cap line's "after 1 June" (`world/front_office/college.rs`, `calendar/contact.rs`, `world/pro/market.rs`). The league's own term "post-June 1" keeps its name.
- Short or long names? Short on a screen's rows and cards ("Wed 4 Mar", "4 Mar", "Mar 2026"); whole names in what people say and in a page's title ("4 March", "March 2026") (`calendar/text.rs`).
- When does a date carry its year? Each form comes without and with it, and the caller picks where the year matters. `short_text_from` adds it only when the date is outside today's year, for rows that run across years (the Handbook, a recruit's pulls) (`calendar/text.rs`, `short_text_from`).
- How does a talk say when? Against today: "today", "yesterday", "tomorrow", "on Saturday" from 2 to 6 days either side, "last week" 7 to 13 days back, otherwise "on 3 March" (`calendar/text.rs`, `when_words`).
- How are hours written? One form: "7 PM" on the hour, "7:30 PM" off it, so a section's start and a moment inside it read alike ("5 AM to 7 AM") (`calendar/text.rs`, `clock`). The minute given is already on your local clock (`World::local`, `calendar/zone.rs`, `Zone::local`).
- When does an hour say "ET"? Only for a league rule's own hour, Eastern: "4 PM ET" for the new league year, the trade deadline and the tag deadline, "all day" for a moment with no hour (`calendar/text.rs`, `Moment::clock`; `world/nfl_year.rs`; `world/seat.rs`). The world log's NFL and college kickoffs read "7:30 PM ET" and high school's "7 PM local" (`world/pro/games.rs`, `world/college.rs`, `world/hs_year.rs`).
- What is the ISO form for? Data, never text for a person. `Date`'s `Display` and `iso` give "2026-03-04"; the screens parse it (`new Date(iso + "T12:00:00")`), and files and the world log keep it (`calendar/date.rs`; `calendar/text.rs`, `iso`). Five talk lines that showed it raw ("He'll let you know by 2026-03-04") now say "by 4 March" (`world/folk/persona/talk/mod.rs`).
- Why did the Ground report say "Invalid Date"? The engine sent "Wed 4 Mar 2026" where the screen parses ISO. The report's verdict, date and start are ISO now (`crates/afm-game/src/lane_campaign.rs`, `report`; `app/ui/screens/groundreport.js`, `grDate`).
- Do the old helper names still work? Yes, as re-exports of the one helper: `views::date_text` (`crates/afm-game/src/views.rs`), `sections::day_text` (`world/sections.rs`), `claims::words::{date_words, when_words}` (`world/folk/claims/words.rs`), `zone::clock` (`calendar/zone.rs`), the Ground phone's and scenes' `clock` (`world/ground/week/phone.rs`, `world/ground/scenes/mod.rs`). `Date::pretty` ("Sat Sep 5, 2026") is gone; the weekday's names are `Weekday::name` and `Weekday::short` (`calendar/text.rs`).
- How does a scene's hour get read back? A scene's place ends with its hour ("The team room, 7:30 PM"); `hour_in` reads it, and an older save's "7:30 p.m." too (`world/folk/scene.rs`, `hour_in`).
- What is not here? The game clock in a quarter ("12:45") is not a date. The screens' own date helpers in JavaScript are lane O1-screens (`GAPS.md`).

## The forms

| Function | Example | Used for |
|---|---|---|
| `day_text` | "Wed 4 Mar" | Rows, cards, stops, a day's line |
| `date_text` | "Wed 4 Mar 2026" | Page heads, a game's date, a story's day, wherever `Date::pretty` was |
| `short_text` | "4 Mar" | Charts, tables, Ground's beats and moments |
| `short_text_year` | "4 Mar 2026" | A person's memory, the logos tool |
| `short_text_from` | "4 Mar", "4 Mar 2025" | Rows that run across years |
| `month_text` | "Mar 2026" | Race charts, "not before" lines |
| `date_words` | "4 March" | Talk lines, deadlines in a sentence |
| `date_words_year` | "4 March 2026" | Birthdays, "on 4 March 2026" in a talk |
| `month_words` | "March 2026" | A month page's title, a person's moments and favors on his Ground card |
| `when_words` | "on Saturday", "last week" | A talk point's day against today |
| `clock` | "7 PM", "7:30 PM" | Every hour |
| `Moment::clock` | "4 PM ET", "all day" | A league rule's own hour |
| `iso` | "2026-03-04" | Data a screen parses (not text) |
| `month_name`, `month_short` | "March", "Mar" | A month alone ("The next window is in January") |

All are in `calendar/text.rs` and re-exported from `calendar` (`calendar/mod.rs`).

## Where the knobs are

- `calendar/text.rs`: `MONTHS`, `WEEKDAYS` (the only month and weekday names in the Rust code).

## Related pages

- [clock.md](clock.md): the six-part day, your seat's time zone and `World::local`.
- [live-talks.md](live-talks.md): the talk lines that say a day.
