// Exercise the actual browser projection and all shipped area outlines,
// including islands and the cut seams in SC. Run with node atlas-test.mjs.
import assert from "node:assert/strict";
import {readFileSync, readdirSync} from "node:fs";
import {runInNewContext} from "node:vm";

const root = new URL("../../", import.meta.url);
const read = file => readFileSync(new URL(file, root), "utf8");
const env = { I:{}, CRUMBS:{}, screens:{}, CORE_MORE:{}, afterRender(){}, document:{addEventListener(){}} };
const {groundAtlas, groundWinter} = runInNewContext(
  ["ground", "groundatlas", "groundwinter"].map(s => read("app/ui/screens/" + s + ".js")).join("\n") +
  "\n;({groundAtlas, groundWinter})", env
);
const scene = groundAtlas.scene;
const rml = read("tools/ground/Atlas/scene.rml");
const contract = read("docs/reference/how-it-works/rive.md").split("## Ground\n")[1].split("\n## ")[0];
assert(rml.includes('name="' + scene.artboard + '"'));
assert(rml.includes('<StateMachine name="' + scene.stateMachine + '"'));
assert(rml.includes('<ViewModel name="AtlasData"'));
const properties = [...rml.matchAll(/<ViewModelProperty(\w+) name="([^"]+)"/g)]
  .map(([,type,key]) => [key, type.toLowerCase()]).sort();
assert.deepEqual(Array.from(scene.slots, ([key,type]) => [key,type]).sort(), properties);
for (const [key,type] of properties) assert(contract.includes("| `" + key + "` | " + type + " |"), key);
assert.deepEqual(Object.keys(scene.out), []);
assert.equal(scene.file, "scenes/Atlas.riv");
assert.equal(readFileSync(new URL("app/ui/" + scene.file, root)).subarray(0,4).toString(), "RIVE");

for (const name of ["ground", "groundschool", "groundweek", "groundstaff", "groundperson", "groundrival", "groundleads", "groundreport"]) {
  assert(groundWinter.handles(name), name);
}
for (const name of ["groundzero", "people_staff", "recruiting", "home"]) assert(!groundWinter.handles(name), name);

const {areas} = JSON.parse(read("data/real-world/ground_areas.json"));
const dir = "app/ui/art/ground/";
const files = readdirSync(new URL(dir, root)).filter(f => f.endsWith(".json"));
let total = 0;
for (const file of files) {
  const art = JSON.parse(read(dir + file));
  const rows = areas.filter(a => a.state === art.state).map(a => ({
    code:a.state+"-"+a.key, label:a.label, contacts:[]
  }));
  assert(rows.length, file);
  total += rows.length;
  for (const home of [true,false]) {
    const report = {color:"#73000a", campus:home ? rows[0].label : [34,-81]};
    const sheet = groundAtlas.layout(art, {home,areas:rows}, report);
    assert.equal(sheet.sites.length, rows.length+1);
    assert(sheet.home >= 1 && sheet.home <= rows.length);
    assert.match(sheet.geometry, /^115,0,10,[\d.,;|\-]+$/, file);
    for (const [i, row] of rows.entries()) {
      if (["SC-mid","SC-up"].includes(row.code)) assert.equal(sheet.plates[i].length,1,row.code);
      assert(sheet.plates[i].length, row.code);
      for (const polygon of sheet.plates[i]) {
        assert(polygon.length >= 6 && polygon.length%2 === 0 && polygon.every(Number.isFinite),row.code);
      }
      const point = groundAtlas.project({yaw:0,pitch:0},sheet.sites[i+1],0);
      assert(point.every(Number.isFinite),row.code);
      row.contacts = [{name:"Test coach",place:row.label}];
    }
  }
}
assert.equal(total,areas.length);
console.log("Passed", files.length, "maps and", total, "areas, with and without contacts");
