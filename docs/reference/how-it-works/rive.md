# Rive scenes: how it works today

Checked against main at 6a2c498 on 2026-12-18 (Rive lane R1, built on that commit before it merged).

A scene is a Rive file (`.riv`) a screen draws, fed by the game. The rule: the game decides, Rive only draws what the game says. Built so far: the runtime, the bridge, and one test scene on Home behind a Settings switch. No engine code changed; the one new game command is a read.

## Quick answers

- Is it on? No. Settings, Look, "Animated scenes" is off until you turn it on (`app/ui/screens/core.js`, `screens.settings`; `prefs.rive`, kept in this browser like the other Look settings). Off, nothing loads: no runtime, no file, no game call (`app/ui/screens/rive.js`, `rvOn`).
- Where is the runtime? Rive's open-source web runtime `@rive-app/webgl2` 2.61.0 (MIT), copied unchanged into `app/ui/vendor/rive/` (`rive.js`, `rive.wasm`), so it works offline and ships with the app's updates (`vendor/rive/README.md`).
- When does it load? The first time a screen draws a scene's host with the switch on: the script, then the 2.9 MB wasm, then the scene's file (`rvLib`, `rvOpen`). The loader is pointed at the local wasm and has no fallback, so it never reaches for a CDN (`RuntimeLoader.setWasmUrl`, `setWasmFallbackUrl(null)`).
- One WebGL context or many? One for every scene: each runs with `useOffscreenRenderer` (`rvOpen`).
- What is the test scene? Home, under the hero: Rive's free example "vehicles" (`app/ui/scenes/vehicles.riv`), its "Jeep" artboard and "weather" state machine, with the sky behind it set by your hour and the weather in words beside it (`RV_SCENES.sky`, `rvPanel`; `app/ui/screens/rive.css`).
- What does it show from the game? Your local date and hour and the weather over your seat's town, from the game command `sky`: the same `weather_in` the games and the practice week draw from, at your clock's hour. The Jeep's `Raining` input is set from the rain; the sky colour comes from the hour (night before 5 and from 9 PM, dawn to 8, day to 5 PM, dusk after) (`crates/afm-game/src/lane_core/sky.rs`, `sky`; `rvFeed`).
- Does the scene decide anything? No. It reads, it draws. A call-back from the file can only do what the scene's `out` table lists, and that is a screen opening (`rvOut`).
- When does it draw? Only while its box is on screen (an IntersectionObserver) and the window is showing (`visibilitychange`); otherwise it is paused and costs nothing (`rvGate`). It is cleaned up the moment a screen draws without its box, and a page drawn again keeps the running scene and moves its canvas (`rvAfter`, `rvAttach`, `rvStop`).
- Reduced motion? With Settings' Motion on Reduced (or the system's), a scene draws for 1.5 seconds after each change, then rests (`rvPush`, `rvGate`).
- What does it cost? Measured in headless Chromium on a software renderer (no GPU, so a ceiling, not an M1's number), main at 6a2c498: with the scene on, the browser's memory rose by about 85 MB the first time (the runtime, its WebGL context and the software renderer; JavaScript heap +3 MB), and it did not fall when the scene was turned off, because wasm memory cannot be given back until the app restarts. Off screen, hidden and reduced, 0 frames in 3 seconds; on screen, 50 to 58 frames in 3 seconds on that software renderer (the page alone drew 60 a second). The M1 numbers are in the thread that built it.
- Does a scene need a Rive account or the editor? No to run one. A designed scene is made in Rive's editor (or by its agent) and dropped in `app/ui/scenes/`.

## The contract

A scene is one entry in `RV_SCENES` (`app/ui/screens/rive.js`):

- `file`, `artboard`, `stateMachine`: what to play. `viewModel: true` binds the file's default view model instance (`autoBind`).
- `slots`: `[name, type, reader(feed), via]`. The game fills each from the feed on every draw of the page. `type` is `number`, `string`, `boolean`, `enum`, `color` or `trigger`; `via` is `"vm"` (a view model property, the default) or `"input"` (a state machine input, for older files like the free example). A value that did not change is not written again. A slot the file does not have is noted once in `rvStats(name).missing` and skipped; a file with no view model takes its `input` slots only.
- `out`: `{ name: handler }`. The file calls back by firing a Rive event, or a view model trigger property, with that name. Only a name in this table does anything, and a handler is a screen's own function (`go("calendar")`); a file never opens a link by itself (`automaticallyHandleEvents: false`) and a name like `toString` finds nothing (`rvOut`).

The `sky` scene's slots, for whoever designs its real file (a view model with these names, or a state machine input of the same name; any may be left out):

| Slot | Type | What it holds |
|---|---|---|
| `hour` | number | 0 to 24, your local clock, minutes as a fraction |
| `month`, `day` | number | today's date |
| `temp` | number | degrees Fahrenheit, the town's weather at that hour |
| `wind` | number | miles an hour |
| `rain`, `snow`, `lightning`, `severe` | boolean | what the weather is; `severe` is a hurricane or blizzard |
| `place` | string | the town |
| `when` | string | the top bar's clock text, "Fri 18 Dec, 8 PM" |
| `Raining` | boolean, state machine input | `rain`, for the free example |
| `openCalendar` | out | opens the Calendar |

A seat with no town (a league the weather table doesn't cover) sends no weather: the weather slots are skipped and the caption says so (`sky.rs`, `town`).

## The game command

`sky` (`crates/afm-game/src/lane_core.rs`, `lane_core/sky.rs`): `{ month, day, hour, minute, weekday, season, weather }` for your seat; `weather` is `{ place, temp, wind, rain, snow, lightning, severe }` or null. It reads `w.local_now()` and `calendar::weather::weather_in` for the seat's town (a college program's city, a high school's town, an NFL club's city) and writes nothing. It is in the `screens_twice` list (`crates/afm-game/tests/screens_twice.rs`).

## Checking a scene

- Serve `app/ui` (`afm_play` serves it with `application/wasm` for the wasm, `crates/afm-game/src/bin/afm_play.rs`; any static server works, the runtime falls back to reading the wasm whole if the type is wrong), turn the switch on, open Home.
- In the page's console, `rvStats("sky")` says whether it is running, whether the file had a view model, which slots it lacked and the canvas size. `RIVE.live.sky.rive` is the runtime's own object: `.on(rive.EventType.Advance, fn)` counts frames.
- A scene that must stop drawing off screen is checked by scrolling its box away: `rvStats` reads `running: false`.

## Where the knobs are

- `app/ui/screens/rive.js`, `RV_SCENES`: each scene's file, slots and call-backs.
- `app/ui/screens/rive.js`, `rvGate`: when a scene draws (visible, window showing, reduced motion's 1.5 seconds).
- `app/ui/screens/rive.js`, `rvOpen`: the layout (`Fit.Cover`), the renderer, the device pixel ratio cap of 2 in the resize observer.
- `app/ui/screens/rive.css`: the box's size (200 px tall) and the sky colours by hour.

## Ground

`RV_SCENES.ground` loads `app/ui/scenes/Atlas.riv` on demand. The artboard is `Atlas`, the state machine is `Ground` and the default view model is `AtlasData`. AFM supplies the following properties through the map host's feed.

| Property | Type | Drawing input |
|---|---|---|
| `geometry` | string | Team RGB, campus point and home area index, then the pin and outlines for each area. See [the map format](../../../tools/ground/README.md). |
| `studio` | number | Always 0 in AFM. The editor uses 1 for its sample drawing. |
| `visits` | number | Route progress in drawing order. The fractional part traces the current route. |
| `opening` | number | Stadium opening progress from 0 to 1. |
| `yaw` | number | Map rotation in radians. |
| `pitch` | number | Offset to the camera's vertical projection. |
| `pick` | number | Selected area, numbered from 1, or 0 for no selection. |
| `lift` | number | Elevation of the selected area from 0 to 1. |
| `zoom` | number | Inspection progress from 0 to 1. |
| `light` | number | 1 for the light theme, 0 for dark. |

There are no outgoing triggers or events. AFM decides eligibility and timing, draws the labels and records completion through `ground_revealed`. A hidden or offscreen map pauses the playhead. Leaving during playback keeps the opening available. Turning off Animated scenes or requesting reduced motion shows the still report and opens Ground directly when eligible.

Check `rvStats("ground")` while the map is mounted. A loaded map has a view model and no missing properties. It also stops drawing when idle. Replay or drag the map to resume drawing.

## Related pages

- [sidebar.md](sidebar.md), [clock.md](clock.md) (the clock the hour is read from), [saves.md](saves.md) (`prefs` are the browser's, not the save's).
