// The screens' number helper against the table the game's own text is held
// to (crates/afm-engine/data/number_forms.json; the Rust side is
// crates/afm-engine/src/numbers.rs), so a screen and a mail write the same
// figure the same way. moneySaid, moneyDeal and countSaid (as people say them in a
// talk) are the game's alone. Run from the repository: node .github/scripts/number_forms.js
"use strict";
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const root = path.join(__dirname, "..", "..");
const ctx = { Intl, Number, Math };
vm.createContext(ctx);
vm.runInContext(
  fs.readFileSync(path.join(root, "app/ui/numbers.js"), "utf8") + ";this.F = { numText, money, moneyFull, countShort };",
  ctx,
);
const F = ctx.F;
const table = JSON.parse(fs.readFileSync(path.join(root, "crates/afm-engine/data/number_forms.json"), "utf8"));
const forms = {
  numText: (c) => F.numText(c.value, c.digits ?? 0),
  money: (c) => F.money(c.value),
  moneySigned: (c) => F.money(c.value, { sign: true }),
  moneyFull: (c) => F.moneyFull(c.value, c.digits ?? 0),
  countShort: (c) => F.countShort(c.value),
};
let bad = 0;
let n = 0;
for (const c of table.cases) {
  if (["moneySaid", "moneyDeal", "countSaid"].includes(c.form)) continue;
  const f = forms[c.form];
  if (!f) {
    console.log(`unknown form ${c.form}`);
    bad++;
    continue;
  }
  const got = f(c);
  n++;
  if (got !== c.text) {
    console.log(`${c.form}(${c.value}${c.digits != null ? `, ${c.digits}` : ""}): "${got}", the table says "${c.text}"`);
    bad++;
  }
}
if (bad) {
  console.error(`\n${bad} case(s) differ: app/ui/numbers.js and crates/afm-engine/src/numbers.rs must write the same forms.`);
  process.exit(1);
}
console.log(`The screens write all ${n} cases as the game's own text does.`);
