# Rive scenes: how it works today

AFM supplies the data and handles the decisions. The local Rive runtime draws the Depth Chart formation and the Home weather example when animated scenes are enabled.

## Quick answers

- Is it on? No. Settings, Look, "Animated scenes" is off until you turn it on (`app/ui/screens/core.js`, `screens.settings`; `prefs.rive`, kept in this browser like the other Look settings). Off, nothing loads: no runtime, no file, no game call (`app/ui/screens/rive.js`, `rvOn`).
- Where is the runtime? Rive's open-source web runtime `@rive-app/webgl2` 2.61.0 (MIT), copied unchanged into `app/ui/vendor/rive/` (`rive.js`, `rive.wasm`), so it works offline and ships with the app's updates (`vendor/rive/README.md`).
- When does it load? The first time a screen draws a scene's host with the switch on: the script, then the 2.9 MB wasm, then the scene's file (`rvLib`, `rvOpen`). The loader is pointed at the local wasm and has no fallback, so it never reaches for a CDN (`RuntimeLoader.setWasmUrl`, `setWasmFallbackUrl(null)`).
- One WebGL context or many? One for every scene: each runs with `useOffscreenRenderer` (`rvOpen`).
- What is the test scene? Home, under the hero: Rive's free example "vehicles" (`app/ui/scenes/vehicles.riv`), its "Jeep" artboard and "weather" state machine, with the sky behind it set by your hour and the weather in words beside it (`RV_SCENES.sky`, `rvPanel`; `app/ui/screens/rive.css`).
- What does it show from the game? Your local date and hour and the weather over your seat's town, from the game command `sky`: the same `weather_in` the games and the practice week draw from, at your clock's hour. The Jeep's `Raining` input is set from the rain; the sky colour comes from the hour (night before 5 and from 9 PM, dawn to 8, day to 5 PM, dusk after) (`crates/afm-game/src/lane_core/sky.rs`, `sky`; `rvFeed`).
- Does the scene decide anything? No. It reads, it draws. A call-back from the file can only do what the scene's `out` table lists, and that is a screen opening (`rvOut`).
- When does it draw? The scene pauses while its host is out of view or the window is hidden (`rvGate`). Redrawing the same page reuses the canvas. Removing the host releases the scene (`rvAfter`, `rvAttach`, `rvStop`), unless the scene asks to be parked: the Depth Chart does (`park`, 10 minutes), so leaving its screen only pauses it and keeps the loaded file and last picture, and coming back shows it at once (`rvPark`, `rvStart`). The runtime and some allocated memory may remain in the page.
- Reduced motion? With Settings' Motion on Reduced (or the system's), a scene draws for 1.5 seconds after each change, then rests (`rvPush`, `rvGate`).
- What does it cost? The Home example on `6a2c498` added about 85 MB on first use in headless Chromium with software rendering. About 3 MB was JavaScript heap. Memory stayed elevated after switching it off. This benchmark covers the Home example only. Measure each scene on the target hardware, including the first load and repeated openings.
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

## Depth Chart

Turn on **Settings → Look → Animated scenes**, then open **Squad → Depth Chart**. Broadcast and Overhead use the same Formation scene. Board opens the existing flat editor. The original stadium remains available while the file loads, if the renderer fails, when the switch is off or when a formation has no matching layout.

- `screens/depth-field.js` projects AFM's ordered slots into the 1922 × 818 field and draws native labels and three-deep rows. Repeated positions are identified by their slot index. A new package needs matching anchors before it can use this field.
- `screens/depth-rive.js` registers `RV_SCENES.depth`. The `Formation` artboard runs `Field`. Its `overhead` flag and twelve Athlete instances expose 169 bindings. Eleven places carry the lineup. The extra `sub` carries a departing player during a single substitution. Movement follows AFM player IDs across redraws.
- `sb_depth` supplies staff ranges, controls, health, classes, roster order, and height and weight at the precision of the existing size label. A planned slot also has `plan_change.status` and an optional departing starter in `plan_change.leaving`. AFM still owns eligibility, recruiting, injuries, moves, and private plans. No save format changes.
- Selection, staff cards and pointer drops use the existing squadboard handlers. Their HTML targets follow the same positions as the Rive artwork. The file has no outbound commands. The bridge's optional `assets`, `present`, `visibility` and `dispose` hooks handle local textures, synchronized frames, pause and cleanup on navigation. It renders the field at 2× for small stances.
- The first visit with the switch on loads `scenes/Formation.riv` and `scenes/depth-line.png` from the app. The page reuses the same 6.37 MiB of source bytes and three decoded images across visits. Recoloring runs on a separate copy. A kit change replaces the two uniform textures and keeps the stadium. The cache holds no player or career data.
- Run `node tools/seat-ui/depth-field.mjs` with a coaching career open in `afm_play`. Set `AFM_URL` if the server uses a different port. This reads each available package and private fall and checks the projection in both cameras. In the actual screen, `rvStats("depth")` should report a bound view model and an empty missing list. Check a class filter, a player change, a formation switch and reduced motion. Switching to Board or another screen should park the scene (`rvStats("depth").parked` true, `ms.back` the milliseconds to its picture on the last return); it is released after 10 minutes away. `rvStats` also reads `ms.load` and `ms.shown` for the first visit.

### Depth Chart binding contract

The `Formation` artboard runs the `Field` state machine. Its root view model is `Lineup`. Each nested `Athlete` runs `Assignment`. All 169 inputs are view model properties. The scene exposes **no outbound events or triggers**. Use the existing HTML controls for selection, dragging, promotions and planning. Names, jersey numbers, scouting ranges, availability and eligibility stay in AFM.

| Root path | Type | Meaning |
|---|---|---|
| `overhead` | boolean | True selects the overhead camera. False selects broadcast. |

The following names are case-sensitive. They identify drawing positions in the file. The game supplies its ordered formation slots, so a defender can occupy a position whose artwork was originally named for an offensive player. The anchors locate the player's feet on a 1922 × 818 artboard with the origin at top left.

| Index | Athlete path | Anchor X | Anchor Y |
|---|---|---:|---:|
| 0 | `quarterback` | 894 | 667 |
| 1 | `back` | 894 | 807 |
| 2 | `split` | 127 | 534 |
| 3 | `flanker` | 1795 | 587 |
| 4 | `slot` | 1573 | 667 |
| 5 | `tight` | 1410 | 537 |
| 6 | `leftTackle` | 481 | 524 |
| 7 | `leftGuard` | 690 | 524 |
| 8 | `center` | 894 | 524 |
| 9 | `rightGuard` | 1082 | 524 |
| 10 | `rightTackle` | 1244 | 524 |
| 11 | `sub` | 894 | 957 |

Append each of the 14 suffixes below to each of the 12 paths. For example, `quarterback/dx`, `leftGuard/team` and `sub/visibility` are complete bindings. Unused positions are invisible and unselected. The exported `sub` preset may only supply visibility, so the adapter binds a complete default Athlete before validation.

| Athlete suffix | Type | Meaning |
|---|---|---|
| `dx` | number | Horizontal offset from the anchor in artboard units, positive to the right. |
| `dy` | number | Vertical offset from the anchor in artboard units, positive down. |
| `widthScale` | number | Horizontal multiplier on the 144-unit pose cell, adjusted for build. |
| `heightScale` | number | Vertical multiplier on the pose cell, adjusted for stance and height. |
| `visibility` | number | Overall opacity from 0 to 1. Class filtering dims players outside the selected group. |
| `marker` | number | Overhead marker opacity from 0 to 1. |
| `team` | color | Opaque ARGB primary color from the current team. |
| `figure` | number | Broadcast figure opacity, equal to 1 minus marker opacity. |
| `direction` | number | Pose facing, either 1 or −1 for a mirrored stance. |
| `block` | number | 1 for the blocking stance, otherwise 0. |
| `pass` | number | 1 for the passing stance, otherwise 0. |
| `run` | number | 1 for the running stance, otherwise 0. |
| `wide` | number | 1 for the wide stance, otherwise 0. |
| `selected` | boolean | Show the selection ring for the occupied spot being inspected. |

The bridge owns loading, the shared WebGL renderer and the visibility gate. The optional scene hook `visibility` stops the first-paint check and the HTML transition when the window is hidden or the field leaves the viewport. Returning to the field shows the latest AFM order. Reduced motion skips interpolation and rests the renderer after drawing. Switching to Board or leaving Depth Chart parks the scene for 10 minutes (paused, its canvas kept with the last frame, the old page let go); returning with the same kit shows it again at once and draws the latest order, and a different kit or 10 minutes away loads it afresh. The first visit of a session still pays the load and the first frames.

## Checking a scene

- Serve `app/ui` (`afm_play` serves it with `application/wasm` for the wasm, `crates/afm-game/src/bin/afm_play.rs`; any static server works, the runtime falls back to reading the wasm whole if the type is wrong), turn the switch on, open Home.
- In the page's console, `rvStats("sky")` says whether it is running, whether the file had a view model, which slots it lacked and the canvas size. `RIVE.live.sky.rive` is the runtime's own object: `.on(rive.EventType.Advance, fn)` counts frames.
- A scene that must stop drawing off screen is checked by scrolling its box away: `rvStats` reads `running: false`.

## Where the knobs are

- `app/ui/screens/rive.js`, `RV_SCENES`: each scene's file, slots and call-backs.
- `app/ui/screens/rive.js`, `rvGate`: when a scene draws (visible, window showing, reduced motion's 1.5 seconds).
- `app/ui/screens/rive.js`, `rvOpen` and `rvSize` set the layout (`Fit.Cover`), shared renderer and pixel ratio capped at 2. Hidden scenes resize on return.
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
