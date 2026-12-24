# Portraits of your own team: how it works today

Checked against main at 386f038 on 2026-12-24 (step 3 of the plan, written before it merged).

Photo-like portraits, made once each by OpenAI from a man's drawn head. This is the part under the screens: the library, the worker, the money. The screens are step 4 (`docs/design/portraits.md`), so until then nothing in AFM turns portraits on.

Paths starting `portraits/` are in `crates/afm-ai/src/portraits/`; the game's side is `crates/afm-game/src/lane_portraits.rs`, the app's `crates/afm-game/src/studio.rs`.

## Quick answers

- Who gets one? A man on your college or NFL roster, once you have switched portraits on and said yes to the price for that team. A recruit, a commitment, a man in the portal and a man you cut do not (`lane_portraits.rs`, `wanted`). High school careers and the other leagues keep the drawn heads (`team`).
- When does he get a new one? With every new team headshot, which is one when he joins and one every 4 years. One portrait stands for any headshot with that team up to 3 years later, so a man who joins in January is not paid for again when the new season starts in February (`stand_in`).
- Which one shows? His newest with your team, while he is on it. An older one stays until the new one is made. On another team he shows his drawn head (`shown`).
- Can a save lose one, or buy it twice? No. The library is not in a save, and no save, load, autosave, rename or delete touches it. Test: `lane_portraits/tests.rs`, `no_way_of_saving_loses_a_portrait_or_buys_it_again`.
- What is a portrait kept under? The world's seed, then his id, looks number and a mark made from his name, birthday and heritage, then the headshot's key (`man_name`, `pic`). The looks number alone is not enough: it comes from the seed and the id (`world/looks.rs`, `Looks::new`), so two boys born after your start in two careers on one world can share both.
- What does one cost? 4.3 cents, measured in the trial of 24 December 2026 (`portraits/mod.rs`, `PRICE`). Each finished one is counted at what the answer says it used (`painter.rs`, `Used::cost`).
- Can a month go over its limit? A request starts only when the month has room for 5 cents, or for the dearest one so far if that was more (`RESERVE`, `worker.rs`, `step`). $10 to start, up to $100 (`LIMIT`, `LIMIT_MOST`).
- Is one ever sent twice? Not by itself. One that may have been paid for goes again only when you ask for it again, once per ask (`Job::after`, `worker.rs`, `step`).
- What is sent to OpenAI? His drawn head and the words `lane_faces.rs`, `portrait_prompt` writes. Never his name, your team's name or a logo.
- Does a match or the world read a portrait? No.

## The library

- Where? `portraits/` in the game folder: `settings.json`, `book.jsonl`, `state.json`, `queue/`, `pictures/<seed>/<man>/<headshot>.jpg` and `-small.jpg` (`library.rs`, `Folder`). The pretend service uses `portraits-fake/`, so the two never mix.
- How big? The picture as it came, 896 x 1120, about 130 KB, and a 224 x 280 copy for lists of about 12 KB. `portraits {ids}` reads only the small ones.
- Every file is written beside its place, put on the disk, then renamed (`library.rs`, `write`).
- The waiting list is a folder a man, in the order asked. Opening the status or the due list takes off everyone this career does not want any more, so a man who left before his turn is not paid for (`lane_portraits.rs`, `tidy`).

## The worker

- It is AFM's own program started again with `--portraits <game folder>`, a process beside the game's (`studio.rs`, `Studio::start`; `worker.rs`, `serve_stdin`). It starts the first time portraits are on, and one that died starts again with the next command.
- A load that replaces the game, a crash of the game and quitting AFM all leave it alone. When AFM closes, it finishes and keeps the picture on its way, then ends.
- Two copies of AFM can't both spend: the worker holds a lock on the folder, and a second one waits (`worker.rs`, `hold`).
- One picture at a time, about 22 seconds each, so about 40 minutes for 105 men.

## The money

- The book (`book.rs`) is a file of lines that only grows. A request is written, and on the disk, before it is sent; its end is a second line. A request with no end counts as maybe paid. A line that can't be read counts as one picture. A book that can't be opened stops everything.
- What a failure does (`painter.rs`, `Fault`):

| What happened | Counts as | Then |
| --- | --- | --- |
| It never left (no network) | nothing | waits 15 seconds, doubling up to 10 minutes, and goes again |
| Too many requests | nothing | waits at least as long as OpenAI asks, and goes again |
| The key is refused, the account is out of credit, or the request is wrong | nothing | stops until you say to go on, or a new key |
| OpenAI would not draw him | maybe paid | the next man; he goes again only if you ask |
| No clear answer, or an answer with no picture | maybe paid | the next man; two in a row stop the rest until you say to go on |

- Your yes is for a number. `portraits_on` is refused unless it carries the count you were shown, for each team once; another job asks again (`lane_portraits.rs`, `switch`).

## The key

- It lives in the Keychain, as its own item beside the live talks key (`app/src-tauri/src/keychain.rs`, `PORTRAITS`), and in the memory of the app and the worker. It never reaches the game's process, a file or a screen, which gets its last four characters (`studio.rs`).
- The Keychain is read once, and only while portraits are on.

## Working on it without paying

- `afm_play` always uses the pretend service, whatever key it is given: a plain picture in 1.5 seconds, billed in its own book like the trial's (`painter.rs`, `FakePainter::from_env`).
- `AFM_PORTRAITS_FAKE_MS` sets the time a picture takes. `AFM_PORTRAITS_FAKE_FAULT` makes every request end one way: `offline`, `busy`, `key`, `money`, `wrong`, `refused` or `unclear`.
- Tests: `cargo test -p afm-ai portraits`, `cargo test -p afm-game --lib lane_portraits`, `cargo test -p afm-game --test studio` (the real process).

## For the screens

- The page asks `portraits_due` for the next men, draws each head from its `spec` in the `frame` it gives, and sends it with `portraits_ask {id, data}`. The other commands are listed at the top of `lane_portraits.rs`.

## Where the knobs are

- `portraits/mod.rs`: `MODEL`, `SIZE`, `LIMIT`, `LIMIT_MOST`, `PRICE`, `RESERVE`. `worker.rs`: `UNCLEAR_STOP`, `FIRST_WAIT`, `LONGEST_WAIT`. `library.rs`: the small picture's size. `lane_portraits.rs`: `YEARS`.

## Related pages

- [saves.md](saves.md), [logos.md](logos.md)
