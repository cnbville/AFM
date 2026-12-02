/* Capital's shared frame (lane CS1; docs/design/capital.md CP37, CP39): the
 * helpers the six Capital screens share. Each screen has its line in the
 * sidebar's table (nav.js, section "capital"), and that section is how you
 * move between them: the pages no longer draw the same five names again
 * as a row of their own (sanity check seed 402, N3). Screens:
 * capitalcampus, capitaldonors, capitaldrive, capitalproject,
 * capitalpecking, capitalseat. Every class is cap- (the shared frame) so the
 * app's global names never restyle it. No dollar figures anywhere (CP39). */
"use strict";

// Pips for a level out of 5: ivory for what stands, gold for what a building
// or a renovation adds.
function capPips(level, target) {
  const t = Math.max(level, target || 0);
  return `<span class="cap-pips" role="img" aria-label="${level} of 5${t > level ? `, ${t} when it opens` : ""}">${Array.from({ length: 5 }, (_, i) => `<i class="${i < level ? "on" : i < t ? "up" : ""}"></i>`).join("")}</span>`;
}

const capCap = (s) => (s ? s.charAt(0).toUpperCase() + s.slice(1) : s);
const capDate = (iso, opt) => (iso ? new Date(iso + "T12:00:00").toLocaleDateString("en-US", opt) : "");
