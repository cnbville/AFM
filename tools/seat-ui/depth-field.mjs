// Run against afm_play with a coaching career already open. Read-only.
// AFM_URL=http://127.0.0.1:7700 node tools/seat-ui/depth-field.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const base = process.env.AFM_URL || "http://127.0.0.1:7700";
const parts = ["depth-field", "depth-rive"].map((file) =>
  readFileSync(new URL("../../app/ui/screens/" + file + ".js", import.meta.url), "utf8"));
const { layout, scene } = runInNewContext(parts.join("\n") +
  "\n;({layout:sbDepthField.layout,scene:RV_SCENES.depth})", { RV_SCENES: {} });
assert.equal(scene.slots.length, 1 + 12 * 14);
assert.equal(new Set(scene.slots.map((s) => s[0])).size, scene.slots.length);
// Keep the names in the handoff contract and the feed in lockstep. Each
// Athlete path expands into the same set of typed leaf properties.
const doc = readFileSync(new URL("../../docs/reference/how-it-works/rive.md", import.meta.url), "utf8");
const contract = doc.split("### Depth Chart binding contract")[1]?.split("\n## ")[0];
assert.ok(contract, "Depth Chart contract is missing");
const paths = Array.from(contract.matchAll(/^\| (\d+) \| `(\w+)` \| (\d+) \| (\d+) \|$/gm));
const properties = Array.from(contract.matchAll(/^\| `(\w+)` \| (boolean|color|number) \|/gm));
assert.equal(paths.length, 12);
assert.equal(properties.length, 15);
const bindings = new Map(scene.slots.map(([key, type, read]) => [key, { type, read }]));
const [root, ...fields] = properties;
assert.equal(root[1], "overhead");
assert.equal(bindings.get(root[1]).type, root[2]);
assert.equal(bindings.get(root[1]).read({ depth: { overhead: true } }), true);
const players = paths.map(([, i]) => Object.fromEntries(fields.map(([, k]) => [k, i + "/" + k])));
for (const [, index, name] of paths) {
  for (const [, suffix, type] of fields) {
    const key = name + "/" + suffix;
    const binding = bindings.get(key);
    assert.equal(binding?.type, type, key);
    assert.equal(binding.read({ depth: { players } }), index + "/" + suffix, key);
  }
}
assert.deepEqual(Object.keys(scene.out), []);

// Changing boards recreates the scene. The same kit should reuse decoded
// images, and a late callback must never touch a discarded scene.
{
  const live = {}, requests = [];
  let decoded = 0;
  const depth = runInNewContext(parts[1] + "\n;RV_SCENES.depth", {
    RV_SCENES: {}, RIVE: { live },
    fetch: async (url) => {
      requests.push(url);
      return { ok: true, arrayBuffer: async () => Uint8Array.of(42).buffer };
    },
    window: { rive: { decodeImage: async (data) => ({ id: ++decoded, first: data[0] }) } },
  });
  async function mount(discard) {
    const active = live.depth = { name: "depth", def: depth, host: { dataset: { kit: "#73000a" } } };
    const assets = await depth.assets(active);
    const images = {};
    for (const name of ["Stadium", "Linemen", "Skill positions"]) {
      const target = { name, isImage: true, setRenderImage: (img) => { images[name] = img; } };
      assert.equal(assets.loader(target, Uint8Array.of(7)), true);
    }
    if (discard) delete live.depth;
    await assets.ready();
    return images;
  }
  assert.deepEqual(await mount(true), {});
  const first = await mount(false);
  assert.equal(first.Linemen.first, 42);
  assert.equal(first.Stadium.first, 7);
  assert.deepEqual(await mount(false), first);
  assert.equal(decoded, 3);
  assert.deepEqual(requests, [depth.file, "scenes/depth-line.png"]);
}

async function get(form, offset = 0) {
  const response = await fetch(base + "/api/sb_depth", { method: "POST",
    headers: { "Content-Type": "application/json" }, body: JSON.stringify({ form, offset }) });
  const result = await response.json();
  assert.ok(result.ok, result.err || "Start a coaching career first");
  return result.ok;
}
let boards = 0;
function check(board) {
  for (const over of [false, true]) {
    const rows = layout(board, over);
    assert.ok(rows, "Missing or out-of-date layout for " + board.form);
    assert.ok(rows.length <= 11);
    for (const [i, row] of rows.entries()) {
      const spot = board.slots[i];
      assert.equal(row.slot, spot.slot);
      assert.equal(spot.k, i);
      assert.equal(spot.picks.length, 3);
      assert.equal(!!spot.plan_change, !!board.plan);
      assert.ok(row.x >= row.size / 2 && row.x <= 100 - row.size / 2, row.slot);
      assert.ok(row.y > row.size * 1922 / 818 && row.y <= 100, row.slot);
      if (over) assert.equal(row.size, 6.9);
      if (!over && row.slot === "QB") {
        assert.ok(row.size > 8.8);
        const center = rows.find((r) => r.slot === "C");
        assert.ok(center.y + row.size * 1922 / 818 < row.y, "QB too close to the center");
      }
    }
  }
  boards++;
}
const opening = await get("offense");
for (const tab of opening.tabs) {
  for (const { key } of tab.forms) {
    const board = key === opening.form ? opening : await get(key);
    check(board);
    for (let offset = 1; offset < (board.plan_falls?.length || 0); offset++) {
      const plan = await get(key, offset);
      assert.equal(plan.plan.offset, offset);
      check(plan);
    }
  }
}
assert.equal(layout({ ...opening, form: "unknown" }, false), null);
assert.equal(layout({ ...opening, slots: opening.slots.slice(1) }, false), null);
console.log(`${boards} live and planned boards, both cameras, ${scene.slots.length} unique bindings.`);
