# My Team Only · OpenAI player portraits

**AFM build handoff · 23 December 2026**

The agreed direction is an optional photo of each player who makes your team.
The [existing 3D head](faces.md) supplies the likeness and remains available
instantly. This file includes a tested selection rule and the recipe from the
ten-player trial. The desktop integration is still to build.

## What the manager sees

Add **My Team Only** to the existing face settings, off by default. Explain
that OpenAI receives a rendered fictional head and a short description, and
that each edit uses the manager's API credit. Show the eligible count before
starting the current roster. Offer **New arrivals only** to skip that first
batch. Use the existing Showtime settings controls.

For example, you can scout a quarterback, offer him and take his commitment
without paying for a picture. When he actually joins your roster, his normal
AFM face stays in place while the portrait is made. The finished photo follows
him through the career. If he transfers away and comes back, use that photo.
Opening his profile, advancing a season or getting a new media-day picture
costs nothing. A personal photo always takes priority.

## Where to build it

1. **Listen to the roster.** Compare authoritative roster membership before
   and after completed team changes. Include enrolled freshmen, walk-ons,
   incoming transfers and completed pro signings or trades. Exclude offers,
   commitments, pending moves and players on other teams. On enable or job
   change, establish the baseline for that team and confirm any initial batch.
   Persist the baseline so loading a save cannot turn the roster into arrivals.
2. **Prepare the reference.** Reuse the appearance and kit from
   [looks.rs](../../crates/afm-engine/src/world/looks.rs) and the
   `spec` and `prompt` helpers in [lane_faces.rs](../../crates/afm-game/src/lane_faces.rs).
   Render one clean, logo-free JPEG with `AFMHeads.draw`. Check the hair fits
   inside the frame. The visible-page queue in
   [faces.js](../../app/ui/screens/faces.js) drops offscreen work, so prepare
   the roster independently of page visits. Never upload an imported photo,
   name, save file or private team data.
3. **Run one background worker.** Keep the OpenAI key in its own entry via
   [Keychain](../../app/src-tauri/src/keychain.rs). Keep the request and key
   in native code, separate from Live Talks and its Anthropic spending ledger.
   Show a user-set request limit and remaining allowance. Recheck the switch,
   career, membership, personal photo, key and remaining allowance just before
   dispatch. Persist a reservation and debit the allowance together before
   sending. Pause on missing credentials, unreadable state or exhausted funds.
   A timeout may already have incurred a charge. Keep the reservation and
   offer a manual retry with a cost warning. Never retry a paid edit on reload.
4. **Save once.** Use a stable career identifier and player ID for paid work.
   The existing drawn key changes with the kit and media day. Keep a separate
   generated image in `<save>.faces/portraits/<player-id>.png`, using the
   existing unsaved, first-save, Save As, rename and delete hooks. Validate
   and atomically install the response before marking it ready. Keep a
   per-career receipt across older saves so a rollback cannot buy it again.
   Drop stale queued jobs. A late reply belongs only to its original career.
5. **Display.** Respect the existing photo controls. For a team headshot use
   the accepted portrait, then the local head or initials. Keep the original
   portrait if the jersey changes. Preserve [live expressions in talks](../../app/ui/screens/talk.js).
   Turning the switch off stops new work and retains finished images. Keep
   all network, storage and rendering work outside the simulation and its RNG.

## The image recipe

One multipart `POST /v1/images/edits` per player. Use `model=gpt-image-2`,
`quality=medium`, `size=896x1120`, `n=1`, one AFM reference and a prompt.
The quarterback in the trial used the following text.

> Create one photorealistic official college football media-day headshot from this player's 3D reference. Fictional adult college football quarterback, age 22, 76 inches and 226 lb, athletic build, skin tone #d59f7d, brown eyes, chin-length brown hair swept back in a flow, stubble, a small scar on the chin, light acne scarring on the cheeks, 3 small facial moles, and a slight smile. Keep his individual facial geometry and natural asymmetry, hair, complexion and expression. Front-facing, eye-level 85mm head-and-shoulders photo including all hair, small gap above head. Realistic eyes with catchlights, natural pores and beard detail, real fabric, no CGI or beauty filtering. Plain crimson red (#a71930) football jersey with off-white trim (#e9e9eb) over pads, no logos, numbers or text. Seamless charcoal gray background and soft light from camera left. Vertical 4:5.

For the first build, fill the player description and kit colors from AFM.
Keep the camera, crop, lighting and backdrop constant. Compare this direct
template with the trial before requiring a second provider for prompt writing.

**What we measured.** Ten fictional college players aged 19–22 used the same
ten AFM references in both sets. Claude Haiku 5.5 wrote the OpenAI prompts.
All ten OpenAI edits succeeded on the first attempt, taking 25.0–30.2 seconds
each, averaging 27.55 seconds with up to two running at once. At that mean,
105 portraits take about 48 minutes serially, before queue delays. The trial
did not return billed image dollars. Check actual usage before quoting a price.

**Why OpenAI.** The tight end's beard and smile looked natural and collars
and pads looked more consistent across the group. FLUX 3.1 Fast often held
the hairline closer. OpenAI gave the cornerback a fuller beard than requested.
FLUX used direct AFM descriptions, so the trial compared two workflows.
It cannot establish how much Claude helped or how often a full roster will
need corrections.

## Check the selection rule offline

From the repository root run `rustdoc --edition 2024 --test docs/design/my-team-portraits.md`.
This example runs without any dependency, key or network request. Pass it
only the manager's confirmed roster. A candidate is either a real arrival
or a player included in the explicitly approved first batch. Queued work
must pass the same checks against a fresh roster before sending.

```rust
use std::collections::BTreeSet;

#[derive(Default)]
struct Portraits {
    enabled: bool,
    has_key: bool,
    remaining: usize,
    roster: BTreeSet<u32>,
    personal: BTreeSet<u32>,
    // Both unresolved requests and completed images prevent another charge.
    reserved_or_ready: BTreeSet<u32>,
}

impl Portraits {
    fn reserve(&mut self, player: u32, arrival_or_approved: bool) -> bool {
        if !self.enabled || !self.has_key || self.remaining == 0
            || !arrival_or_approved || !self.roster.contains(&player)
            || self.personal.contains(&player)
            || !self.reserved_or_ready.insert(player)
        {
            return false;
        }
        self.remaining -= 1;
        true
    }
}

let mut team = Portraits {
    roster: [4, 7, 9].into(),
    personal: [7].into(),
    remaining: 2,
    ..Default::default()
};
assert!(!team.reserve(4, true));   // off
team.enabled = true;
assert!(!team.reserve(4, true));   // no key
team.has_key = true;
assert!(!team.reserve(4, false));  // existing player, arrivals only
assert!(!team.reserve(7, true));   // personal photo
assert!(!team.reserve(13, true));  // committed but still off the roster
assert!(team.reserve(4, true));    // approved first batch
team.roster.insert(13);
assert!(team.reserve(13, true));   // enrolled
assert_eq!(team.remaining, 0);
assert!(!team.reserve(9, true));   // budget exhausted
team.remaining = 1;
assert!(!team.reserve(13, true));  // second worker or repeat event
team.roster.remove(&13);
assert!(!team.reserve(13, true));
team.roster.insert(13);
assert!(!team.reserve(13, true));  // transfer back
team.roster.remove(&9);
assert!(!team.reserve(9, true));   // left while waiting
assert_eq!(team.remaining, 1);
```

**First integration check.** Use a fake image service and a fresh career.
Confirm a walk-on without opening his profile, restart during the request,
then replay the roster and transfer him out and back. Expect exactly one
submission. Verify personal-photo overrides, a team switch, a different
career with the same player ID, an older save, a timeout and a missing key.
Check the 26 px list and 132 px profile crops. Replay the same week with
portraits off and on and compare the football results. The example above
checks the in-memory decision only. Persistence, image handling and the
desktop checks belong to the integration build.
