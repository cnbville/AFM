# OpenAI portraits of your own team

Optional photo-like portraits for the players on your own team, made once by OpenAI from each man's drawn head and shown on his player page. The idea and the first tests are Codex's (draft PR #1480); this is the plan Cain agreed to on 2026-12-24 after Claude's review ("agreed" to all four questions). Not built, except step 1.

## Agreed
- **Your own team only, and only when you switch it on.** The drawn head stays the picture everywhere else, and whenever a portrait is missing. Looking around, offers and commitments never pay for a picture; a man joining your roster does.
- **A paid trial first:** 24 invented players of mixed heritages, ages and hair on both of OpenAI's new models (about $2 to $3), with the real cost recorded. Cain judges the pictures. It starts after the free fixes and needs a new key from him.
- **A new portrait every 4 years** while he is on your team, on the day his team headshot is due, within the monthly limit.
- **High school careers keep the drawn heads only.**
- **The monthly limit starts at $10** and can be changed.

## Order
1. The free fixes to the drawn head and the words that go with it: built 2026-12-24 (`docs/game.md`, "Renderer 2"; `lane_faces::portrait_prompt`).
2. The paid trial.
3. The portrait library and the spending limits, against a fake picture service.
4. The screens.

## How it is to be built (proposed in the review Cain agreed to; sizes not confirmed)
- **The model is one setting.** gpt-image-2, which Codex tested, shuts down on 10 February 2027 (https://developers.openai.com/api/docs/deprecations); the trial is on gpt-image-2.6-sunburst and gpt-image-2.6-flare. A finished picture never needs the service again.
- **Speed.** One request at a time, on a worker outside the game's own process, so a load that replaces the game (`docs/design/fresh-load.md`) can't lose a picture already paid for. Kept as a JPEG of about 100 KB and a list picture of about 12 KB. Lists only ever load the small one. No match or world result reads a portrait.
- **Saves.** One library outside the saves, each picture under the world's seed, the player's id and his looks number, so an autosave, Save As, going back and deleting a save neither lose a picture nor buy it twice. The save format doesn't change. Someone else under the same id never gets his picture. When a man leaves your team you see the drawn head in his new kit.
- **Money.** Its own key in the Keychain and its own spend book from the usage each answer returns. The player count and the price are shown before the first batch. Each request is written down before it is sent; one whose end is unclear counts as maybe paid and is never sent again by itself. A hard limit on the key at OpenAI backs it up. The whole first roster can go through the half-price batch service (up to 24 hours).
- **Cost, an estimate until the trial:** 4 to 5 cents a picture, about $5 for 105 men.
