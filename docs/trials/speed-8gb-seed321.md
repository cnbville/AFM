# Why the game is slow on an 8 GB Mac

Speed lane, measure only (thread "Measure why the game is slow on 8 GB", 2026-12-01/02; Cain agreed to the lane on 2026-12-01). Nothing in the game changed. It answers W1 to W3 of `sanity-check-seed402.md`, "The full-size pass on the iMac". The proposals at the end are proposed, not confirmed.

## In short

- Holiday weeks take as long here as on the iMac: a season week 90 to 127 s (iMac 127 s), an off-season week 17 to 57 s (iMac 52 s). That is the game's own work.
- Everything else is 20 or more times slower on the iMac: opening a world 270 s (13 s here), loading a save 460 s (15 s), Home after a load 34 s (0.3 s), Continue 8 to 127 s (0.4 to 4 s). That is the Mac's memory.
- The game holds 4.9 to 5.6 GB, and 6.2 to 6.4 GB just after a season holiday week. With macOS and the app's page beside it, that doesn't fit in 8 GB, so the Mac pushes part of the world out to compressed memory and swap (2.8 GB of swap in the iMac pass).
- Nearly every click and every day reads the whole people list: 1.17 million people, 1.85 GB. Home and Inbox read 1.7 GB each time, a Continue 2.4 to 3.5 GB, a holiday week 3.3 to 4.8 GB. So every click brings back whatever the Mac pushed out since the last one.
- The fixes, in order: give memory back after holidays and saves, stop the whole-people passes on clicks and days, do the holiday weeks' repeated sums once a day (results stay the same), then hold less.

## How it was measured

- Here: a cloud machine with 4 cores (Xeon, 2.1 GHz), 15 GB and Linux. The iMac: iMac19,2, 6 cores, 8 GB, Fusion Drive, macOS 15.7.9.
- The iMac pass's world: seed 321 on 1 January 2026 (a 2.4 GB file and 2.2 GB of tallies). Main at `6390c74`, release build with frame pointers (a build with debug info ran out of memory here).
- `afm_play` driven over its API as the app calls it: open the world, take the Louisville job, save, Continue and Home in turn, holiday weeks from January to 28 September (43 minutes of play here), a save in season, a load of it. Each step: wall and CPU time, resident memory, the memory it read (pages used, from Linux's page reference bits), swap in and out. `perf` for where the time goes; `memory_season` (`crates/afm-game/src/bin`) weighed each store.
- The same steps again with the game held to 4.5 GB and to 3 GB of RAM (a memory cgroup, disk swap), to see what squeezing does.
- What it can't show is the Mac's own memory: its compressor, its swap on the Fusion Drive, WebKit and other apps. Item 11 measures that.

## Time

| Step | iMac | Here | Here, held to 4.5 GB | Here, held to 3 GB | Memory read |
| --- | --- | --- | --- | --- | --- |
| Open the world | 270 s | 13.4 s | 32.9 s | 38.4 s | 4.9 GB, all of it |
| Take the job | 138 s | 4.2 s | 7.2 s | 22.6 s | 3.2 GB |
| Home or Inbox | 34 s after a load | 0.2 to 0.3 s | 0.3 s | 0.3 to 1.1 s | 1.7 GB |
| Continue at a day part | 8 to 127 s | 0.4 to 4 s (36 s on 8 to 9 February) | 0.4 to 3.3 s | 0.4 to 5.4 s | 2.4 to 3.5 GB |
| Holiday dialog | 51.6 s | 10.1 s | | | 2.0 GB |
| Holiday week, off season | 52 s | 17 to 57 s, median 46 s (418 s for 6 to 13 April) | | | 2.7 to 4.7 GB |
| Holiday week, in season | 127 s | 90 to 127 s | 124 s (a week later) | 217 s (a week later) | 4.8 GB |
| Save | 65 s and 26 s | 14 s | 29 to 33 s | 36 to 49 s | 5.0 GB |
| Load a save | 460 s | 15 s | 33 s | 58.5 s | 4.8 GB |

Held to 3 GB, a load brought back 5.46 GB from swap and a season week 10.65 GB, yet clicks stayed fast. Linux keeps the much-read people list in memory, and its swap here is a fast disk. The first Continue after the load brought back 0.24 GB in 4.7 s. On a disk that reads scattered pages at a few MB a second, that is a minute or more (an estimate).

## Memory

| When | Here | iMac |
| --- | --- | --- |
| After opening the world | 4.88 GB | |
| Day one in the job | 5.13 GB | 4.9 GB |
| During a save | 0.5 GB more (5.71 and 5.96 GB at the top) | |
| In season, after a Continue | 5.47 GB | |
| Just after a season holiday week | 6.21 to 6.25 GB (6.36 at the top) | 5.87 GB at the top, 2.8 GB of swap |
| After loading the 28 September save | 4.97 GB | |

At that load the heap is 4.85 GB:

| Store | GB |
| --- | --- |
| People, in all | 2.75 (57%) |
| ... the list and each person's own parts | 2.15 (the list alone 1.85: 1,166,613 people at 1,584 bytes each, 1,032 of them the player) |
| ... season records | 0.37 |
| ... notes | 0.12 |
| ... high school lines | 0.09 |
| ... pro careers | 0.02 |
| Stat book | 0.29 |
| This season's college and high school games | 0.28 |
| Coaches | 0.22 |
| Alumni | 0.19 |
| High schools | 0.07 |
| NFL book, recruiting log, programs | 0.10 |
| Everything else | 0.94 (by share of the save: `tallies` 0.30, `results` 0.26, `folk` 0.13, `times` 0.06, `marks` 0.06) |

Most people are high schoolers (986,000 of 1.16 million on seed 181, the memory diet's count), and each carries the same 1,584 bytes as a pro.

## Where the memory reads come from

- **Home and Inbox, 1.7 GB.** Home draws the inbox and the news. Each builds a `Linker` (`crates/afm-game/src/views.rs:1387`) that walks every person to find the few its mails name: 45% and 43% of Home's time. `folk::person` (`world/folk/mod.rs:729`) already finds a person by id with a binary search.
- **Continue, 2.4 to 3.5 GB.** After every Continue `people_mail` (`lane_core/mail.rs:1060`) walks every person for mail-worthy changes. For your team's games `plans::leak` walks every person for who knows your plan (`knowers`, `world/plans.rs:1705`; 14.5% of the Continues profiled). The day's own work is the rest.
- **The Holiday dialog, 2.0 GB.** `nil_medians` (`world/recruiting.rs:10378`) walks and sorts every person's NIL money for every meeting the dialog previews: 95% of its time. It is reached from the talk facts (`claims::player::points`, then the college money split, `usual_deals` and `collective_deals`), so talks pay it too.
- **Trends 1.96 GB, Rivals on your ground 1.78, Coaches (Data) 2.02, the NIL desk 2.1, the cap board 1.85.** Each reads the people list's size, so each walks it at least once; not traced one by one. Your numbers reads 0.10 GB and answers in 0.4 s here, so its 5 to 16 s on the iMac is the Mac bringing back what other screens pushed out. Every screen's answer is small (5 to 55 KB), so drawing it is not the cost.
- In all, about 70 places in the screens' code and 175 in the world's walk every person. Not all of them run on a click or a day.

## Where the time goes

Own time from `perf`:

- **Opening:** about 70% decoding the world file, 10% zstd, on all 4 cores. The file is named MessagePack, so every field's name is stored and read again for every person.
- **Saving:** 78% zstd. It compresses in small streamed pieces, its slow path. Writing the field names is much of the rest.
- **Taking the job:** the year's development 46%, new athletes 16%, the scouting department's hand-over 15%.
- **Off-season holiday weeks** (January to September): recruiting and NIL 42%, Ground news 12.5%, the match engine 10%, the allocator 7%. The recruiting race works out a program's class plan, paid line, share bars and told list again for every recruit it weighs and every rival offer (`world/recruiting.rs`: `pays_recruit` 11458, `usual_nil_parts` 11487, `recruit_bid` 11514, `class_plan` 2907). Ground news works out a person's standing again for every news item (`ground/news.rs:477`, `ground/standing.rs:145`): 76% of the 418 s week of 6 to 13 April.
- **Season holiday weeks:** the match engine 48%, the allocator and copies 16%, recruiting and NIL 12%, math 8%, with about 3 of the 4 cores busy. That is the game's real work.

## Root causes

1. **The game holds more than an 8 GB Mac has room for.** 4.9 to 5.6 GB, and 6.4 GB after a season holiday week, while macOS and the app's page need roughly 2.5 to 3.5 GB of the 8 (an estimate). The people list is 57% of it.
2. **Nearly every click and every day reads the whole people list.** So a click is as heavy for memory as a third of the world or more, and whatever the Mac pushed out comes back click after click. How bad that gets depends on the Mac's compressor and swap disk.
3. **Off-season holiday weeks repeat sums.** The recruiting race and Ground news work the same thing out again for each recruit, rival offer and news item.
4. **A load frees the old world first, and freeing walks every person.** On a squeezed Mac the old world comes back from swap only to be thrown away. Held to 3 GB, a load brought back 5.46 GB against 1.79 GB for an open.
5. **Holidays and saves don't hand freed memory back.** Continue, open and load do (`memory::hand_back`). After a season holiday week 0.8 GB stays held until the next Continue (6.25 to 5.47 GB).

## Proposals (agreed 2026-12-02)

Cain: "agreed on all", read as yes to the picks below: 1 to 9 and 11 yes, 10 no for now. The lanes and their briefs are in `speed-8gb-plan.md`. The sizes and gains are estimates until each lane measures them.

One aspect each. Items 1 to 7 change no result: screens and memory only, or the same sums done once, proved by playing the same weeks before and after and comparing the saved worlds.

1. **Hand memory back after a holiday and after a save**, as Continue does: 0.8 GB back as a holiday week ends. My pick: yes.
2. **Home and Inbox find their people by id** with the binary search instead of walking 1.17 million, so they read megabytes, not 1.7 GB. My pick: yes.
3. **Continue stops walking every person.** `people_mail` and `plans::knowers` keep the short lists they look for as the world changes, or look people up by id. My pick: yes.
4. **The five slow screens stop walking every person** (Trends, Rivals on your ground, Coaches (Data), the NIL desk, the cap board), each fixed where it starts. My pick: yes.
5. **The recruiting race works out a program's class plan and paid line once a day**, and again only when its class changes: 42% of an off-season week here. My pick: yes.
6. **Ground news works out a person's standing once a day**: 12.5% of January to September, 76% of the 418 s April week. My pick: yes.
7. **The NIL medians are worked out once a day.** The Holiday dialog would open in under a second here (10.1 s now) and talks stop paying for them. My pick: yes.
8. **A load starts the game fresh.** The app runs the game inside its own process (`app/src-tauri/src/main.rs`), so a load can't drop the old world without walking it. The game would run in a second process that the app starts again on a load, so macOS throws the old world away unread. A design change with its own small spec. My pick: yes, after 1 to 7.
9. **A design round on holding less**, high schoolers first: what a high schooler's 1,584 bytes hold and which of them his years use. Memory diet M3 is agreed but small (0.13 GB); 2-byte ratings stay out (Cain's no to the memory diet's item 12). My pick: yes, once item 11 shows what 1 to 4 bought.
10. **Faster world files:** fields by position instead of by name, and each part compressed in one go. Opening and saving would take about half the work here (an estimate), but on the iMac they wait on memory, not work, and the World Reader and old saves need the new shape. My pick: no for now.
11. **Measure on the iMac:** the same script through Remote Control on Cain's full-size saves, with the Mac's swap and compression read at each step, once 1 to 4 are in. About an hour of the iMac, unused meanwhile (an open is about 5 minutes and a load about 8). My pick: yes.

## What only the Mac can show

- How fast the iMac brings memory back: its compressor first, then swap on the Fusion Drive. If swap sits on the hard disk part, scattered reads run at a few MB a second at best.
- What else holds memory there: macOS, the app's page (WebKit) and any other app open.
- The autosave: every 10 minutes a copy of the game writes the whole world (`crates/afm-game/src/autosave.rs`), reading all of it, and a Continue pressed meanwhile waits up to 90 s. It may be part of the 8 to 127 s Continues.
- Handing over the live game (139 s on the iMac) was not measured here.

## Tools and data

In the project folder at `afm/speed-8gb/`: `tools/` (the driver `drive.py`, the runs `run1.py` and `run2.py`, `capped.sh` that holds the game to a RAM size with disk swap, `rep.sh` for flat profiles, `restsizes.py` for the save's shares), `runs/` (every step's numbers as JSON lines, the January to September log, both capped runs, the screens, the store weigh) and `profiles/` (the top of each profile).
