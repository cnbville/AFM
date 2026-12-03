# Fresh load: the game in its own process (speed lane SP8)

Design only, 2026-12-02. Item 8 of `docs/trials/speed-8gb-seed321.md`; its lane is SP8 in `docs/trials/speed-8gb-plan.md`. Cain agreed to the item on 2026-12-02 ("agreed on all") and to the design and all four questions the same day ("agree on all"). The build waits for SP1 to SP7 to merge.

## What it does

- **A load takes about as long as an open.** Loading a save while a career is open no longer makes the Mac read the old world back from disk just to throw it away. On the iMac a load took 460 s against 270 s for opening a world. After this, a load should come close to the open's time (an estimate; SP11 measures it).
- **The first clicks after a load are quick.** The new world starts in clean memory, so nothing of the old one is pushed out to swap in its place.
- **A crash no longer means "restart AFM".** If the game stops on an error, the window stays up, says what happened and goes back to the start page, where your last save and your autosave wait on the Load page.
- **The autosave copies only the game.** Today it forks the whole app, window and all. After this it forks the game alone.
- **Nothing in the game plays differently.** Every command, every result and every save file stays the same.

## Why

A load first frees the old world, and freeing walks every person: 1.17 million people, about 4.8 GB in all. On a full Mac most of that world sits in compressed memory or swap, so the walk reads it all back, page by page, only to free it.

- Held to 3 GB of RAM, a load brought back 5.46 GB from swap. An open, with no old world to free, brought back 1.79 GB.
- Held to 3 GB, a load took 58.5 s and an open 38.4 s. Unsqueezed they take 15 s and 13.4 s.

The game runs inside the app's own process (`app/src-tauri/src/main.rs`), so the only way to drop the world is to free it piece by piece. A process that ends is different: the system throws all its memory away at once, swap and compressed pages included, without reading any of it. So the game moves into a process of its own, and the app starts it again when a world is replaced.

## The shape

- **Two processes.** The app keeps the window, the page, the menus, the updater and the Keychain. The game runs in a second process: `Game` and everything under it.
- **One app file.** The game process is the app's own program started again with `--game`. Started that way it never opens a window; it reads commands and answers them. So nothing new is bundled, signed or joined for the two Mac chips, and `mac-app.yml` stays as it is.
- **One game at a time.** There is one game process. A fresh one replaces the old one; they never both hold a world.

## What moves out of `main.rs`

| Stays in the app | Moves to the game process |
| --- | --- |
| The window, the updater, `install_version`, the dialog and process plugins | `Game` (created in `main` today) |
| The Keychain: reading the key at start, saving and clearing it | Every command the page sends through `call` |
| `slow_call`, the slow-calls log (it needs only the game folder) | The autosave's fork |
| A new `Host`: starts, talks to and replaces the game process | |

The game side of the work lives in `afm-game` (a new `host` module), so the browser build and the tests use the same code as the Mac app:

- `host::serve`: the game process's loop. Read a command, run `Game::call`, write the answer.
- `host::Host`: the app's side. Start the process, send a command, read the answer, start a fresh one.

## How the page's calls reach the game

- **The page does not change.** It still calls `invoke("call", { cmd, args })`, and the app's `call` hands the command on.
- **Pipes.** The app writes commands to the game's standard input and reads answers from a pipe of their own. Each message is a kind byte (command, answer, error), a 4-byte length and the JSON. The game moves its standard output onto standard error at start, so a stray print can never break an answer.
- **No parse in the middle.** The app passes the game's JSON to the page as it came (`tauri::ipc::Response`), so a big screen costs one copy, not a second parse.
- **One command at a time, as today.** The app's lock goes round the pipe instead of round `Game`. The slow-calls log still names how long a call waited for the game and how long it took.
- **The live talks key.** At start the app reads the key from the Keychain and hands it to the game as its first command, over the pipe, never on the command line or in the environment. The app keeps the key in memory so a fresh game gets it too, including a key the Keychain would not take (that one still lasts until you quit). After `ai_key_set` or `ai_key_clear` the app follows the Keychain as today, with the game unlocked, then asks the game for its status with where the key is kept (a new internal command in place of `keychain_status`).

## When the game starts fresh

Before a command that replaces the world, the app asks the game whether a fresh process would help (a new internal command). The game says yes when all of these hold:

- the command replaces the world: `open_world`, `load`, `play_on` or `build_world`;
- the game holds a world, or a played-on world kept for an open (`jobs::HANDOFF`) that isn't the file being opened;
- no world is being built or downloaded beside the game (`jobs`).

Otherwise the command runs in the process as it is, the way it runs today. So:

- The first open after AFM starts runs in place: there is nothing to free.
- Opening the world a play-on just wrote runs in place, so it keeps its world in memory and skips the minute-long read.
- A load while a world downloads or builds frees the old world in place, so the job is never killed. That is today's speed, in a case that is rare.

## A load, step by step

1. The page has already asked you to close the open career (`leaveCareer`), as today.
2. The app starts a fresh game process and checks that it answers with this app's version. It holds no world yet.
3. The app tells the old game to quit. It stops a running autosave (the old autosave file stays as it was), then ends with `std::process::exit`, which frees nothing piece by piece: the system throws its memory away. The app waits for it to be gone, up to 10 s, then kills it.
4. The app hands the load to the fresh game and from then on talks only to it.
5. If the file can't be read, the fresh game holds no world, and the page shows the start page, as today.

The old game must be gone before step 4, because opening a world clears the live log and tallies folders (`logs/live.afmlog`, `world_log::on_open`, `tallies::on_open`) that the old one wrote in.

If the fresh process won't start, or answers with another version, the app keeps the old one and the load runs in place. That happens when an update is installed and waits for its restart: the app file on disk is already the new version, and a game from it must not answer the old page.

## The autosave

The fork moves into the game process unchanged (`autosave.rs`). Its copy now holds the game alone, not the window and its threads. A load ends a running autosave the same way it does today (`Autosave::reset`, then `cancel`). Nothing else changes; SP11 says whether the autosave is part of the slow Continues.

## Errors and a crash

- **An error the game returns** comes to the page as today.
- **A panic or a crash.** The game process writes the panic's message to `logs/crash.log` in the game folder and ends. The app sees its pipe close, answers that call with a plain note ("The game stopped on an error. Your last save and your autosave are on the Load page."), starts a fresh empty game, and the page goes to the start page. Today a panic poisons the lock, and every later call says "restart AFM".
- **A game that stops answering.** No time limit: a holiday week takes minutes on a full world. The page keeps its present "This is taking much longer than it should" note.
- **A crash after an update is installed.** The fresh game would be the new version, so the app asks you to restart AFM instead, with the update's existing restart button.

## Quitting

- Quitting AFM closes the pipe. The game process sees it and ends at once with `std::process::exit`, even in the middle of a command, so a quit never waits on a Continue and nothing is freed piece by piece.
- An autosave copy already writing finishes on its own and leaves, as today. A save by hand cut short leaves the old file, as today.
- If the app itself crashes, the game sees the pipe close and ends too.

## What a fresh process changes besides memory

- The game's kept screens and caches (about 46 statics in `afm-game`, such as `reads::CACHE`, `lane_views::FILM` and `lane_find::staff::CACHE`) start empty. A load already clears what each world uses; a fresh process also takes any the open misses, so no screen can show the last world's cached rows. The build lists each static and says whether an open clears it today.
- Live talk calls in flight end with the old game. A load closes the career first, so none is waiting. The month's spend book is on disk and written whole each time (`afm-ai`, `spend.rs`), so it carries over.
- Nothing else lives only in the process: the save path, the undo, the autosave clock and the per-world statics are already reset by every open.

## The browser build and the tests

- `afm_play` gets the same `--game` mode, and `AFM_FRESH_LOAD=1` makes it serve through `Host`, so the cloud machine measures the same path as the Mac. Without it, `afm_play` keeps the game in its own process, as today.
- Tests (in `afm-game`, Linux, the quick check):
  - The same commands through `Host` and straight to `Game` give byte-for-byte the same answers on a small world, a load included.
  - A load replaces the process when a world is held, and not on the first open, on the play-on's own world or while a job runs.
  - A panic in the game comes back as the plain note, and the next `hello` answers from a fresh game with no world.
  - A quit mid-command ends the game within a second.
  - Every static in the list above is empty after a fresh start.
- The app compiles on Linux in the quick check, as today.

## Done when

- On the cloud machine held to 3 GB (the SP lanes' capped run), a load after a played season brings back about what an open does (1.79 GB, not 5.46) and takes about the open's time (38 s, not 58.5).
- Unsqueezed, a load costs no more than today (15 s) plus the fresh start, which is measured and named.
- Every answer is the same as through `Game`, so no world result changes. The store fingerprints after the same played days match.
- SP11 or the next iMac pass reads a load against an open on the iMac.

## Build size

L, about 7 to 8 hours: `host.rs` and its tests, `main.rs` split, `afm_play`'s mode, the measure, `docs/game.md` and `docs/reference/how-it-works/saves.md` (who holds the world and what a load does).

## Gaps noticed

- Logic, medium: the page's status calls (`job`, `autosave_tick`, `ai_poll`) wait behind a long Continue, because one lock covers every call. With the game in its own process the app could answer them without it. Not in this lane.
- UI, low: a crash has no page of its own today; the note and the start page are the whole of it. A bug pack from the crash log would help reports.

## Questions for Cain

All four agreed by Cain on 2026-12-02 ("agree on all").


1. The game runs in its own process, the app's own program started again, and a fresh one replaces it whenever a world is replaced. My pick: yes.
2. When the game crashes, the window stays up, says the game stopped, and goes to the start page with your saves, instead of "restart AFM". My pick: yes.
3. While a world downloads or builds, a load frees the old world the slow way, so the job keeps going. My pick: yes.
4. With an update installed and waiting for its restart, a load runs the slow way rather than restarting AFM first. My pick: yes.
