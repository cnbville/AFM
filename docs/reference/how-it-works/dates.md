# Dates and hours as text: how it works today

Checked against main 9b1f810 plus sanity check lane O1-screens on 2026-12-02, before it merged (lane O1-engine merged 2026-12-01).

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/` or `app/`. The pick behind it is O1 in `docs/trials/sanity-check-seed402.md` ("one date-to-text helper in the engine ... one family of formats in the form the first playable's design already uses").

## Quick answers

- Where does a date become text? In the game, in one place, `calendar/text.rs`. Every screen's Rust side, mail, talk line, the world log and the tools call it; no other Rust file keeps month or weekday names (`calendar/text.rs`, `MONTHS`, `WEEKDAYS`). In the screens, in `app/ui/dates.js`, which writes the same forms ("The screens" below).
- Which comes first, the day or the month? The day: "Wed 4 Mar", "4 March", "15 April to 31 May". That holds for hand-written dates in lines too: the NIL desk's "pay on 1 July", the contact rules' "from 15 April to 31 May", a cap line's "after 1 June" (`world/front_office/college.rs`, `calendar/contact.rs`, `world/pro/market.rs`). The league's own term "post-June 1" keeps its name.
- Short or long names? Short on a screen's rows and cards ("Wed 4 Mar", "4 Mar", "Mar 2026"); whole names in what people say and in a page's title ("4 March", "March 2026") (`calendar/text.rs`).
- When does a date carry its year? Each form comes without and with it, and the caller picks where the year matters. `short_text_from` adds it only when the date is outside today's year, for rows that run across years (the Handbook, a recruit's pulls) (`calendar/text.rs`, `short_text_from`).
- How does a talk say when? Against today: "today", "yesterday", "tomorrow", "on Saturday" from 2 to 6 days either side, "last week" 7 to 13 days back, otherwise "on 3 March" (`calendar/text.rs`, `when_words`).
- How are hours written? One form: "7 PM" on the hour, "7:30 PM" off it, so a section's start and a moment inside it read alike ("5 AM to 7 AM") (`calendar/text.rs`, `clock`). The minute given is already on your local clock (`World::local`, `calendar/zone.rs`, `Zone::local`).
- When does an hour say "ET"? Only for a league rule's own hour, Eastern: "4 PM ET" for the new league year, the trade deadline and the tag deadline, "all day" for a moment with no hour (`calendar/text.rs`, `Moment::clock`; `world/nfl_year.rs`; `world/seat.rs`). The world log's NFL and college kickoffs read "7:30 PM ET" and high school's "7 PM local" (`world/pro/games.rs`, `world/college.rs`, `world/hs_year.rs`).
- What is the ISO form for? Data, never text for a person. `Date`'s `Display` and `iso` give "2026-03-04"; a screen that works with a day (a chart, a week, a day to pick, a sortable table) gets it and only `app/ui/dates.js` reads it (`isoParts`), and files and the world log keep it (`calendar/date.rs`; `calendar/text.rs`, `iso`). Five talk lines that showed it raw ("He'll let you know by 2026-03-04") now say "by 4 March" (`world/folk/persona/talk/mod.rs`), and the Data section's fourth downs, tries, challenges and "Charted through" say "4 Oct 2026", a player's game log and the next opponent's day "Sat 11 Oct 2026" as his team's game list does (`crates/afm-game/src/lane_data/situ.rs`, `deep.rs`). The stat finder's games and streaks keep ISO to sort by and show "4 Oct 2026" (`app/ui/screens/trends.js`).
- Why did the Ground report say "Invalid Date"? The engine sent "Wed 4 Mar 2026" where the screen's own helper handed it to the browser's `Date`. The report's verdict, date and start are ISO now (`crates/afm-game/src/lane_campaign.rs`, `report`), and the screen writes them with the one helper (`app/ui/screens/groundreport.js`). A screen handed anything but ISO shows what it got and says so in the console, never "Invalid Date" (`app/ui/dates.js`, `dateIn`).
- Do the old helper names still work? Yes, as re-exports of the one helper: `views::date_text` (`crates/afm-game/src/views.rs`), `sections::day_text` (`world/sections.rs`), `claims::words::{date_words, when_words}` (`world/folk/claims/words.rs`), `zone::clock` (`calendar/zone.rs`), the Ground phone's and scenes' `clock` (`world/ground/week/phone.rs`, `world/ground/scenes/mod.rs`). `Date::pretty` ("Sat Sep 5, 2026") is gone; the weekday's names are `Weekday::name` and `Weekday::short` (`calendar/text.rs`).
- How does a scene's hour get read back? A scene's place ends with its hour ("The team room, 7:30 PM"); `hour_in` reads it, and an older save's "7:30 p.m." too (`world/folk/scene.rs`, `hour_in`).
- What is not here? The game clock in a quarter ("12:45") is not a date. Numbers ("1,250", "$4.2M") have their own helper on the screens, `app/ui/numbers.js` ([numbers.md](numbers.md)), and the World Reader app keeps its own ISO dates (`GAPS.md`).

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

## The screens

`app/ui/dates.js` is the screens' one helper, loaded before every screen (`app/ui/index.html`). Its forms are the engine's, under JavaScript names:

| Function | Example | The engine's |
|---|---|---|
| `dayText(iso)` | "Wed 4 Mar" | `day_text` |
| `dateText(iso)` | "Wed 4 Mar 2026" | `date_text` |
| `shortText(iso)` | "4 Mar" | `short_text` |
| `shortTextYear(iso)` | "4 Mar 2026" | `short_text_year` |
| `shortTextFrom(iso, today)` | "4 Mar", "4 Mar 2025" | `short_text_from` |
| `monthText(iso)` | "Mar 2026" | `month_text` |
| `dateWords(iso)` | "4 March" | `date_words` |
| `dateWordsYear(iso)` | "4 March 2026" | `date_words_year` |
| `monthWords(iso)` | "March 2026" | `month_words` |
| `whenWords(iso, today)` | "on Saturday", "last week" | `when_words` |
| `clockText(minute)` | "7 PM", "7:30 PM" | `clock` |
| `weekdayName`, `weekdayShort` | "Wednesday", "Wed" | `Weekday::name`, `Weekday::short` |
| `monthName`, `monthShort` (of 1 to 12) | "March", "Mar" | `month_name`, `month_short` |
| `weekHeads()` | "Mon" to "Sun" | a week's columns, Monday first |

- Counting days: `isoParts` (year, month, day, weekday and a day number, or null for anything that isn't a real day), `dayNumber`, `isoAdd`, `isoDays`, `isoOf`, `isoOfDay` and `monthStarts` (a chart's month ticks). They count whole days in UTC, so no time zone or summer time moves a day, and no screen calls the browser's `Date` for a day of the game.
- The computer's own clock, for what happens outside the game: `savedText` ("Today, 11:42 AM", "Yesterday, 4:05 PM", "19 Oct, 4:05 PM", "19 Oct 2025, 4:05 PM") for a save, `clockOfTime` for the autosave's "Autosaved 2:32 PM", `builtText` ("21 Oct 2026") for a world file's or a published version's stamp (`app/ui/pregame.js`, `app/ui/app.js`, `app/ui/versions.js`).
- A screen never cuts the game's date text apart. Where it showed a shorter form, the game sends that form: a practice day's `short` ("4 Mar"), a story's `day` ("Sat 5 Sep"), the Getting started tasks' day, a free agent's `by` and the free agency page's `league_year_short`, the weight chart's month `tick`, the months a focus `hold` lands in ("Mar 2026"), the film's `iso` for the field's wear, and your children's ages from today's calendar year (`crates/afm-game/src/lane_training.rs`, `lane_training/craft.rs`, `lane_stories.rs`, `lane_handbook.rs`, `lane_frontoffice/nfl.rs`, `lane_squadboards/body.rs`, `lane_views/film.rs`, `lane_frontoffice/setup.rs`, `family_json`).
- The Load list and the opening card: a save carries its world's day as ISO, and its row shows it as "Wed 4 Mar 2026". An out-of-work save's row shows "Out of work", your last job and the last season you coached (`crates/afm-game/src/cards.rs`, `out_of_work`; `app/ui/pregame.js`, `saveOut`).
- The check: CI fails a screen that writes a date any other way: the browser's date words, its `Date`, a month or weekday table, a pattern that cuts the game's date text, a date written month first or an hour as "4 p.m." (`.github/scripts/one_date_helper.py`, tested in `test_one_date_helper.py`; run in the `ui` job of `.github/workflows/ci.yml`). The helper, the What's new text and the 3D view's library are left alone; comment lines are skipped.

## Where the knobs are

- `calendar/text.rs`: `MONTHS`, `WEEKDAYS` (the only month and weekday names in the Rust code).
- `app/ui/dates.js`: `MONTH_NAMES`, `WEEKDAY_NAMES` (the only ones in the screens).

## Related pages

- [clock.md](clock.md): the six-part day, your seat's time zone and `World::local`.
- [live-talks.md](live-talks.md): the talk lines that say a day.
