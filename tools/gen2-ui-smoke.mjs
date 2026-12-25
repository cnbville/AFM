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
  dvScale: () => "", trStatus: () => "", trLoad: () => "", keep: (_, value) => value,
  stTable: (_, head, rows) => head + rows, playerLink: (_, name) => name, pmvMark: () => "",
  dvBodyProj: () => "body controls", dvSkillProj: () => "skill controls",
  table: (_, cols) => cols.find((c) => c.k === "focus").t,
};
runInNewContext([
  source("showtime.js", ["stPartAttrs", "stToggle", "stMenuEsc", "stMenu", "stMenuItems", "stEmpty"]),
  "const esc = stMenuEsc;",
  source("pregame.js", ["stepStyle", "startArgs"]),
  source("screens/training.js", ["dvPlan", "trRosterFocus", "dvPriorityGuide", "dvOwn", "dvYears", "dvIndividualWork", "dvNextCodes", "dvProjection", "playersTab", "trProjects", "dvProjects"]),
  source("app.js", ["rnum", "rpair"]),
].join("\n"), ui);

const st = { style: {}, bg: "coach", children: [] };
const control = /data-pg="development"[^>]+aria-pressed="(true|false)"/;
assert.equal(ui.stepStyle(st).match(control)?.[1], "false");
assert.equal(ui.startArgs(st).open_development, false);
assert.doesNotMatch(ui.stepStyle(st), /Older versions of AFM/);
st.openDevelopment = true;
assert.equal(ui.stepStyle(st).match(control)?.[1], "true");
assert.equal(ui.startArgs(st).open_development, true);
assert.match(ui.stepStyle(st), /Older versions of AFM cannot open its saves/);

const d = {
  may_plan: true, id: 8, pos: "EDGE", positions: ["EDGE"], habits: [], teacher: {},
  plan: { extra: {}, rest: 0, recovery: 2 }, practice: { status: "out" },
  craft: { minutes: { field: 0, film: 15 } }, mood: "Ready",
};
assert.doesNotMatch(ui.dvPlan(d), /data-f="recovery"|Individual work/);
assert.equal(ui.dvIndividualWork(d.plan, true), "");
assert.match(ui.playersTab({ players: [d] }), /bigger share.*[\s\S]*Main focus/);
const codes = (slot, code) => Array.from(ui.dvNextCodes(d, code, slot));
const pick = { kind: "rating", name: "Finesse rush", rating: "Finesse rush", code: 35, year_end: { gap: 0 } };
const projection = () => ui.dvProjection(d, pick, 0, "Coach");
d.craft.by = "you";
d.craft.points = [{ code: 44, name: "First <test>" }, { code: 56, name: "Play recognition" }];
d.craft.set = 2;
assert.deepEqual(codes("1", 35), [35, 44]); // standard insert and shift
assert.match(projection(), /Make it focus 1/);
d.craft.teacher = {};
d.projects = { may_plan: true, skill: {}, body: {} };
const rooms = { used: 0, slots: 2, body_used: 0, body_slots: 1, rooms: [
  { room: "DL", used: 0, slots: 2, body_used: 0, body_slots: 1, body_on: [], on: [] }
] };
assert.match(ui.dvProjects(d), /skill controls.*body controls/);
assert.match(ui.playersTab({ players: [d], projects: rooms }), /skill slots/);
assert.equal(ui.dvPriorityGuide(d, 56), "");
d.plan.open_development = true;
const focusRow = { id: 8, plan: {
  focus: "finesseRush", focus_tool: "Outside <swipe>", staff_focus: "Power rush",
  second_focus: { key: "playRecognition", label: "Play recognition" },
  options: [{ key: "finesseRush", label: "Finesse rush" }, { key: "playRecognition", label: "Play recognition" }]
} };
assert.doesNotMatch(ui.trRosterFocus(focusRow), /Focus 2|Keep only|Outside|disabled|data-open/);
focusRow.plan.open_development = true;
const shortcut = ui.trRosterFocus(focusRow);
assert.match(shortcut, /Keep only Play recognition/);
assert.match(shortcut, /value="playRecognition" disabled/);
assert.match(shortcut, /value="finesseRush" selected>Outside &lt;swipe&gt;/);
assert.match(shortcut, /Focus 2 · Play recognition/);
assert.doesNotMatch(shortcut, /Staff: Power rush/);
focusRow.plan.second_focus = null;
assert.match(ui.trRosterFocus(focusRow), /Staff: Power rush/);
assert.doesNotMatch(ui.trRosterFocus(focusRow), /Focus 2/);
const guide = ui.dvPriorityGuide(d, 56);
assert.match(guide, /data-act="tr-dvpick" data-code="44" aria-pressed="false">Focus 1 · First &lt;test&gt;/);
assert.match(guide, /data-code="56" aria-pressed="true">Focus 2 · Play recognition/);
assert.match(guide, /data-t="Plan">Injury plan/);
assert.doesNotMatch(ui.dvProjects(d), /skill controls/);
assert.match(ui.dvProjects(d), /Body projects.*body controls/);
assert.doesNotMatch(ui.playersTab({ players: [d], projects: rooms }), /skill slots/);
assert.match(ui.playersTab({ players: [d], projects: rooms }), /Body projects.*0 of 1 slots/);
assert.match(ui.playersTab({ players: [d] }), /split his individual time evenly[\s\S]*First focus/);
assert.doesNotMatch(ui.playersTab({ players: [d] }), /bigger share/);
assert.match(projection(), /Replace focus 1[\s\S]*Replace focus 2/);
assert.doesNotMatch(projection(), /close to where he can get/);
assert.deepEqual(codes("1", 35), [35, 56]);
assert.deepEqual(codes("1", 0), [0, 56]);
assert.deepEqual(codes("2", 35), [44, 35]);
assert.deepEqual(codes("1", 56), [44, 56]);
d.craft.points = [{ code: 35 }];
d.craft.set = 1;
assert.deepEqual(codes("2", 56), [35, 56]);
assert.match(projection(), /Add second focus/);
d.craft.by = "staff";
assert.doesNotMatch(ui.dvPriorityGuide(d, 35), /tr-dvpick/);
d.craft.set = 0;
assert.deepEqual(codes("1", 56), [56]);
assert.match(projection(), /Set first focus/);
assert.doesNotMatch(projection(), /Add second focus/);
assert.match(ui.dvIndividualWork(d.plan, true), /data-t="Focus"[\s\S]*data-t="Plan"/);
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
assert.match(ui.dvIndividualWork(d.plan, true), /Play recognition<\/dt><dd>30 min/);
// The current engine reports a combined total plus the subset reassigned.
d.plan.instruction.work = [
  { label: "Finesse rush", minutes: 0 },
  { label: "Play recognition", minutes: 30, reassigned: 15 },
  { label: "Upper Body Strength", minutes: 15, reassigned: 15 },
];
for (const html of [ui.dvPlan(d), ui.dvIndividualWork(d.plan, true)]) {
  assert.match(html, /Play recognition<\/dt><dd>30 min [^<]*<small[^>]*>· includes 15 min from missed practice/);
  assert.match(html, /Upper Body Strength<\/dt><dd>15 min [^<]*<small[^>]*>· from missed practice/);
  assert.equal(html.match(/Play recognition/g)?.length, 1);
  assert.doesNotMatch(html, /45 min/);
}
// His own hours: what he does, what it does for him, and why.
assert.equal(ui.dvOwn(d), "");
d.own = { hours: 6.6, typical: 5, learns: 15, why: [
  { h: 2.1, text: "He's driven: <film>." }, { h: -0.5, text: "His mood is down." },
] };
const own = ui.dvOwn(d);
assert.match(own, /6\.6 hours a week/);
assert.match(own, /do about 5\. He learns about 15% faster than a man who does 5\./);
assert.match(own, /\+2\.1 h<\/span><span>He's driven: &lt;film&gt;\.|\+2\.1 h<\/span><span>He&#39;s driven: &lt;film&gt;\./);
assert.match(own, /when amber">−0\.5 h/);
assert.match(own, /data-act="pptalkmenu" data-id="8"/);
d.own = { hours: 5, typical: 5, learns: 0, why: [] };
assert.match(ui.dvOwn(d), /learns at the usual pace/);
assert.doesNotMatch(ui.dvOwn(d), /class="items"/);
// A focus year by year takes the place of the one-year card.
assert.doesNotMatch(projection(), /by the end of/);
pick.years = [
  { without: [44, 48], with: [49, 53], gap: 5 }, { without: [45, 50], with: [54, 59], gap: 9 },
  { without: [46, 52], with: [59, 65], gap: 13 },
];
assert.match(projection(), /by the end of[\s\S]*This year[\s\S]*44-48[\s\S]*49-53[\s\S]*\+5[\s\S]*In 3 years[\s\S]*59-65[\s\S]*\+13/);
assert.doesNotMatch(projection(), /by the year's end/);
delete pick.years;
d.may_plan = false;
assert.match(ui.dvPlan(d), /data-f="recovery" disabled/);
assert.match(projection(), /data-act="tr-dvset"[^>]+disabled/);
console.log("Passed setup, save warning, legacy view, body projects, focus replacement, weekly log, injury menu and permission checks.");

// Test the exact setup path a one-year review world takes. The library uses
// the world header to label this row, regardless of the file name on disk.
const pg = readFileSync(new URL("../app/ui/pregame.js", import.meta.url), "utf8");
const review = {
  window: {}, PG: { onlineAsked: true, online: { worlds: [] } },
  setupPage: (_, content) => content,
  stTable: (_, head, rows) => head + rows, stSwitch: () => "",
};
const world = { name: "Gen 2 demo", path: "Gen 2 demo.afmworld", mb: 10,
  meta: { seed: 7, start_year: 2026, history_years: 1, world_date: "2026-02-09" } };
review.api = async (cmd) => {
  if (cmd === "library") return { worlds: [world] };
  if (cmd === "job") return null;
  assert.fail("Unexpected world setup request " + cmd);
};
runInNewContext([
  source("showtime.js", ["stPartAttrs", "stMenuEsc", "stEmpty"]), "const esc = stMenuEsc;",
  readFileSync(new URL("../app/ui/dates.js", import.meta.url), "utf8"),
  pg.slice(pg.indexOf("const size ="), pg.indexOf("function bar(")),
  "async " + source("pregame.js", ["stepWorld"]), source("pregame.js", ["startFor"]),
].join("\n"), review);
const state = {};
const initial = await review.stepWorld(state);
assert.equal(state.world, world.path);
assert.match(initial.body, /World 2026, 1 year of history/);
assert.match(initial.body, /seed 7/);
assert.match(initial.next, /Play on to 1 January/);
state.start = "feb9";
const instant = await review.stepWorld(state);
assert.match(instant.body, /data-v="feb9"[^>]+aria-pressed="true"[^>]*><b>9 February/);
assert.equal(instant.nextOk, true);
assert.equal(instant.next, "Next: You");
console.log("Passed demo world label, seed, default January play-on and 9 February immediate start.");
