# Capitals in joined text: how it works today

Checked against main ab2c1eb plus sanity check lane O5 on 2026-12-09, before it merged.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/`. The pick behind it is O5 in `docs/trials/sanity-check-seed402.md` ("one helper that joins text and knows which pieces are names, so a marked name never loses its capital").

## Quick answers

- Where does a piece of text change its capitals to stand somewhere else? In one place, `text.rs`: `upper_first` to start a line, `lower_first` for a phrase that runs on inside a line, `lower` for one of the game's own labels inside a line, and `line` to join pieces with the names marked. The game, the World Reader app and the tools call it; no other file keeps a helper of its own (`text.rs`; `tests/text_case.rs`, `capitals_change_only_through_the_one_helper`).
- How is text written to begin with? As it reads at the start of a line ("Win nine games", "Hamstring strain", "Alabama's head coach will be gone in a year."). Putting it at a line's start is always safe; putting it inside a line is where a name could lose its capital (`text.rs`).
- What counts as a name? A word in initials or with a capital inside ("NFL", "QB", "JV", "FBS", "AP", "McCoy", "DeAndre"); a single letter other than "A" (a receiver's "X"); "I" and its contractions; one of the proper names the game's own words carry: months and weekdays, languages, holidays, the Super Bowl, the Pro Bowl, the Heisman, the Hall of Fame, the West Coast offense, conference names, "All-American" (`text.rs`, `PROPER`). A short month or weekday ("Sat", "Mar") and "May" are names only beside a number, so "Sat 4 Oct" keeps them and "sat out" doesn't (`BY_A_NUMBER`).
- What else does `lower_first` keep? A possessive at the front ("Alabama's coach", not "Today's"), and a person's name: a common first name with a capitalized word after it ("Will Smith", not "Will he") (`text.rs`, `possessive_name`, `run_of_names`; the first names are the SSA list's, `world/names.rs`, `is_common_first`).
- What can't it tell on its own? A phrase that opens with a single-word name of the world ("Alabama is close to home", "Ohio State won"). Those are marked: `line(&[Name(school), Words("'s coach told us "), Name(claim)])` keeps every name as written, and a producer whose text can open with a name gives an inside-the-line form of its own (a story's question, `world/storylines/tell.rs`, `question_inside`) (`text.rs`, `Bit`, `line`).
- Does `lower` lower a whole line? No. It is for the game's own fixed labels (injuries, roles, groups, lists, positions, rule kinds, fit words), each word on its own, a hyphenated word part by part ("pre-snap", "all-American" stays "All-American"); a name in it keeps its capitals (`text.rs`, `lower`).
- What about `.to_lowercase()`? It stays where text is matched, searched or used as a key (search boxes, the ear reading your typed words, logo files, Debug names as keys). It never lowers text a person reads: the check fails on a `format!` line that lowers text, unless the line says `// text:` why (`tests/text_case.rs`).
- What did this fix on screen? "lost in the super bowl" on a season page (`world/season_page.rs`); a rival's claim read "Georgia's coach told us alabama's head coach will be gone" (`world/ground/race.rs`); a portal reason read "three straight losses: alabama, lsu and georgia" (`crates/afm-game/src/lane_core/mail.rs`); "qb", "jv", "fbs starter", "acl tear", "english" and "ap poll" in lines; a day's meeting with a man named in its title lost his capitals in the day's list (`crates/afm-game/src/views.rs`); "Coached together at Ohio State" read "ohio state" in a hire's why (`world/front_office/market.rs`); and a story's question that opens with a name ("It comes to a head this week: alabama ...") (`world/storylines/tell.rs`).

## The helpers

| Function | Example | Used for |
|---|---|---|
| `upper_first` | "win nine games" to "Win nine games" | A line's start: every sentence the game builds from parts |
| `lower_first` | "Will he stay?" to "will he stay?"; "Alabama's coach" kept | A phrase that runs on after a colon or inside a sentence: a goal, a reason, a question, a scene's title, how you know a coach |
| `lower` | "Defensive Coordinator" to "defensive coordinator"; "ACL tear" kept | One of the game's own labels inside a sentence |
| `line` | `[Name("Georgia"), Words("'s coach told us "), Name(claim)]` | Joining pieces when a name can stand where a capital would be lowered |

All take a `&str`.

## Where the knobs are

- `text.rs`, `PROPER`: the proper names the game's own words carry. A label with a new proper name in it adds the name here.
- `text.rs`, `BY_A_NUMBER`: the short month and weekday names, and May, that are names only beside a number.
- `tests/text_case.rs`: what the check fails on (a first letter changed outside `text.rs`, a `format!` line that lowers its text).

## Related pages

- [dates.md](dates.md): dates and hours as text, the calendar's one helper.
