# Ground in the first winter

A July college head coach can inspect a staff report during the fall. The weekly planner, callbacks and school meetings belong to the coordinator until the first January 16. Staff offers remain on Your staff. Other career starts, assistants, regular recruiting and Ground zero keep their existing rules.

AFM owns the date and career flag. See `world/ground/mod.rs` and `lane_ground_winter.rs`. The first full visit on or after January 16 plays the signed scene, then opens the requested Ground screen. Leaving during playback preserves the opening. Skip and reduced motion count as having seen it. Saving and loading preserve that choice. A failed renderer falls back to a flat map before January 16 and lets players through after it.

The report counts distinct school coaches in program contact records since the career began. It shows the latest recorded contact per coach, excluding preseason relationships and contacts on or after January 16. Each area uses its last contact for the replay and pin. The school counts come from AFM’s cartographic table. Pins are schematic. They can shift away from the campus to keep the lock visible.

## Art and playback

The editable Rive source is in `Atlas/`. The standalone editor preview has sample outlines for South Carolina. The game uses `app/ui/scenes/Atlas.riv` with AFM's shared offline WebGL2 renderer. Turn on Settings → Look → Animated scenes to see the animated map and the opening. The switch is off by default. With it off or reduced motion enabled, the report uses the still map and January 16 opens directly. The current signed export includes the Rive splash.

The game reads its existing area outlines locally. The `AtlasData` view model receives `geometry` as a compact drawing string. Its first row is RGB, the campus point and the one-based home plate index. Subsequent rows are one pin position and closed polygons, separated by semicolons. The separator between rows is a vertical bar. No names, save files, ratings or team IDs enter the scene. The remaining inputs are numbers for the camera, selected area, contact progress, light theme and opening. In the game `studio` is zero.

## Local checks

From the AFM checkout, run the following checks.

```sh
node tools/ground/atlas-test.mjs
cargo test --locked --lib -p afm-game ground_winter
rive tools/ground/Atlas --verify
```

For a visual check, open a July college head coach career before any visits. Confirm the lock, school counts and absence of routes. Turn on Animated scenes. After the staff makes contact, try a pin, the range control, a second state and the arrow keys. On January 15 a direct school link must still show the report. On January 16 or later that same link should open the school after the animation. Check a second visit after saving and loading.
