Rive scenes the game draws (`screens/rive.js`; how it works and how to add one: `docs/reference/how-it-works/rive.md`).

- `Atlas.riv` draws Ground's first-winter map and stadium opening. Editable source and checks are in `tools/ground/`.
- `vehicles.riv`: Rive's free example "vehicles" (https://cdn.rive.app/animations/vehicles.riv, the file Rive's own web examples use). The test scene on Home plays its "Jeep" artboard and "weather" state machine, whose `Raining` input the game sets from the weather. Swap it for a designed file by changing `RV_SCENES.sky.file` and its slots.
- `Formation.riv` is the exported AFM Depth Chart. The `Formation` artboard and `Field` state machine bind the athletes and camera. Keep `depth-line.png` beside it as the high-resolution replacement for its `Linemen` image. The other poses and stadium are embedded. The runtime colors the uniforms from the team in the depth response.
