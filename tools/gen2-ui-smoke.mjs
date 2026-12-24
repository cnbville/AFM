// Run with node tools/gen2-ui-smoke.mjs. Render the production setup and
// Development templates with small fixtures and the real Showtime helpers.
// The game command and save boundary have a separate Rust test.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

function source(path, names) {
  const file = readFileSync(new URL("../app/ui/" + path, import.meta.url), "utf8");
  return names.map((name) => {
    const start = file.indexOf("function " + name + "(");
    assert.ok(start >= 0, name);
    const end = file.indexOf("\n}", start);
    assert.ok(end > start);
    return file.slice(start, end + 2);
  }).join("\n");
}
const ui = {
  PG: { opts: { backgrounds: [{ key: "coach" }] } },
  MANNERS: [["", "Coach", "Plain"]], CALLS: [["both", "Both sides", "Calls"]],
  STYLE_SETS: [], STYLE_VALUES: [], callsOf: () => "both", pressLabel: () => "Coach",
  fullName: () => "Test Coach", ageOn: () => 41, rdPick: () => "", coachRecord: () => ({}),
  setupPage: (_, content) => content.body, trDot: () => "", trCap: String,
};
runInNewContext([
  source("showtime.js", ["stPartAttrs", "stToggle", "stMenuEsc", "stMenu", "stMenuItems", "stEmpty"]),
  "const esc = stMenuEsc;",
  source("pregame.js", ["stepStyle", "startArgs"]),
  source("screens/training.js", ["dvPlan"]),
].join("\n"), ui);

const st = { style: {}, bg: "coach", children: [] };
const control = /data-pg="development"[^>]+aria-pressed="(true|false)"/;
assert.equal(ui.stepStyle(st).match(control)?.[1], "false");
assert.equal(ui.startArgs(st).open_development, false);
st.openDevelopment = true;
assert.equal(ui.stepStyle(st).match(control)?.[1], "true");
assert.equal(ui.startArgs(st).open_development, true);

const d = {
  may_plan: true, id: 8, pos: "EDGE", positions: ["EDGE"], habits: [], teacher: {},
  plan: { extra: {}, rest: 0, recovery: 2 }, practice: { status: "out" },
  craft: { minutes: { field: 0, film: 15 } }, mood: "Ready",
};
assert.doesNotMatch(ui.dvPlan(d), /data-f="recovery"|Individual work/);
d.plan.open_development = true;
assert.match(ui.dvPlan(d), /data-f="recovery"[^>]*>.*value="2" selected/);
assert.match(ui.dvPlan(d), /staff will log/);
assert.match(ui.dvPlan(d), /Film \+ unaffected strength/);
d.plan.weekly_strength = false;
assert.match(ui.dvPlan(d), /Film only this year/);
d.plan.recovery = 1;
assert.match(ui.dvPlan(d), /Strength is updated once a year/);
assert.doesNotMatch(ui.dvPlan(d), /Film \+ unaffected strength|Film only this year/);
d.plan.weekly_strength = true;
d.plan.recovery = 2;
d.plan.instruction = {
  date: "7 Sep", work: [
    { label: "Finesse rush", minutes: 0 },
    { label: "Play recognition", minutes: 15 },
    { label: "Play recognition", minutes: 15 },
    { label: "Strength <test>", minutes: 15 },
  ],
};
const receipt = ui.dvPlan(d);
assert.match(receipt, /Finesse rush<\/dt><dd>0 min/);
assert.match(receipt, /Play recognition<\/dt><dd>30 min/);
assert.equal(receipt.match(/Play recognition/g)?.length, 1);
assert.match(receipt, /Strength &lt;test&gt;<\/dt><dd>15 min/);
assert.doesNotMatch(receipt, /<test>/);
d.may_plan = false;
assert.match(ui.dvPlan(d), /data-f="recovery" disabled/);
console.log("Passed setup, start payload, legacy view, recovery menu, receipt, escaping and permission checks.");
