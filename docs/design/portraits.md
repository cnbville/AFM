# OpenAI portraits of your own team

Optional photo-like portraits for the players on your own team, made once by OpenAI from each man's drawn head and shown on his player page. The idea and the first tests are Codex's (draft PR #1480); this is the plan Cain agreed to on 2026-12-24 after Claude's review ("agreed" to all four questions). All four steps are built.

## Agreed
- **Your own team only, and only when you switch it on.** The drawn head stays the picture everywhere else, and whenever a portrait is missing. Looking around, offers and commitments never pay for a picture; a man joining your roster does.
- **The model is Sunburst** (gpt-image-2.6-sunburst), chosen from the trial's pictures.
- **A paid trial first:** 24 invented players of mixed heritages, ages and hair on both of OpenAI's new models (about $2 to $3), with the real cost recorded. Cain judges the pictures. It starts after the free fixes and needs a new key from him.
- **A new portrait every 4 years** while he is on your team, on the day his team headshot is due, within the monthly limit.
- **High school careers keep the drawn heads only.**
- **The monthly limit starts at $10** and can be changed.

## Order
1. The free fixes to the drawn head and the words that go with it: built 2026-12-24 (`docs/game.md`, "Renderer 2"; `lane_faces::portrait_prompt`).
2. The paid trial: ran 2026-12-24 on 24 invented players (19 to 36 years old, every heritage the game has, 18 haircuts), one picture on each model at 896 x 1120, medium quality, JPEG. All 48 came back, none refused. Each cost 4.3 cents at OpenAI's listed prices from the tokens it returned (980 picture and about 200 word tokens in, 1,132 out), $2.06 in all, so 105 men cost about $4.50. gpt-image-2.6-sunburst took 22 seconds a picture and gpt-image-2.6-flare 6. A picture is about 130 KB. Both kept every man's heritage, skin and face; Sunburst's hair and beards look real, Flare often keeps the drawn head's hard hairline. Cain chose Sunburst the same day ("sunburst look good as hell"). What came from our side (a fringe drawn to a point, loose hairs under a bun, a grey beard the words left out) is fixed in renderer 3.
3. The portrait library, the worker and the spending limits, against a fake picture service: built 2026-12-24 with no paid call (`crates/afm-ai/src/portraits/`, `lane_portraits.rs`, `studio.rs`; how it works in `docs/reference/how-it-works/portraits.md`).
4. The screens: built 2026-12-24 (`app/ui/screens/portraits.js`, `faces.js`; how they work in `docs/reference/how-it-works/portraits.md`, "The screens").

## Step 4, picked by Claude (proposed, not confirmed)
- **The NFL camp.** A club holds 90 men until the final cuts and lets 37 go. Before that day only the men who would make the 53 get a portrait: your own cut plan first, your staff's ranking for the rest. After it the 53 and the reserve list do, and the practice squad, which changes every week, waits until a man makes the 53. From Black Monday on a man whose deal ends waits for a new one. A portrait he has already stays his.
- **Where it shows.** Everywhere he has a face, live talks too (Cain, 2026-12-25: "The new faces don't carry over to livetalk or certain screens"). Until then a live talk kept the drawn head, for its expression; the tell is still there in words. Your own photo of a man always comes first.
- **The price first.** The card names the men, the price and what this month's limit covers; a second question repeats the price before the first one is asked for. Another team asks again.
- **No key, no internet, no career, high school:** the drawn heads, as before, with one line on the card saying why.

## How it is to be built (proposed in the review Cain agreed to; sizes not confirmed)
- **The model is one setting.** gpt-image-2, which Codex tested, shuts down on 10 February 2027 (https://developers.openai.com/api/docs/deprecations); after the trial it is gpt-image-2.6-sunburst (Cain, 2026-12-24), at 896 x 1120, medium quality, JPEG. A finished picture never needs the service again.
- **Speed.** One request at a time, on a worker outside the game's own process, so a load that replaces the game (`docs/design/fresh-load.md`) can't lose a picture already paid for. Kept as a JPEG of about 130 KB and a list picture of about 12 KB. Lists only ever load the small one. No match or world result reads a portrait.
- **Saves.** One library outside the saves, each picture under the world's seed, the player's id and his looks, so an autosave, Save As, going back and deleting a save neither lose a picture nor buy it twice. The save format doesn't change. Someone else under the same id never gets his picture: the looks number comes from the seed and the id alone, so his name, birthday and heritage count as part of his looks. When a man leaves your team you see the drawn head in his new kit.
- **Money.** Its own key in the Keychain and its own spend book from the usage each answer returns. The player count and the price are shown before the first batch. Each request is written down before it is sent; one whose end is unclear counts as maybe paid and is never sent again by itself. A hard limit on the key at OpenAI backs it up. The half-price batch service doesn't take the 2.6 models, so the whole roster is at the full price. Claude's sizes, proposed, not confirmed: the monthly limit can go up to $100, a picture starts only with 5 cents of room left in the month (or the dearest one so far), and the worker stops after two requests in a row with an unclear end until you say go on.
- **Cost, measured in the trial:** 4.3 cents a picture, about $4.50 for 105 men, about 40 minutes for a whole roster one at a time.
