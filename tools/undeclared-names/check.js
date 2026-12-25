#!/usr/bin/env node
// Every name a screen's script uses is declared somewhere. `node --check`
// reads only whether a script parses, so on 2026-12-25 a search and replace
// left `Stringsurname(name)` in views.js and no film opened until it was
// fixed: a name nobody declares stops the screen the moment it is reached.
//
// A page's scripts share one scope, so they are read together: the ones
// index.html lists and the ones a screen loads later (LATER). It reports:
//   - a name no script of the page declares, unless a `typeof` guards it;
//   - `window.name` that no script sets, or that names a top-level const,
//     let or class (those are never on the window);
//   - a browser name missing from BROWSER below. A forgotten `name`, `event`
//     or `status` is a real browser value, so only the ones the screens mean
//     to use are allowed: add a new one there on purpose;
//   - a script in the page's folder that nothing loads.
//
//   npm ci --prefix tools/undeclared-names
//   node tools/undeclared-names/check.js
"use strict";
const fs = require("fs");
const path = require("path");
const { execFileSync } = require("child_process");
const espree = require("espree");
const eslintScope = require("eslint-scope");

const PAGES = ["app/ui", "reader/ui"];

// Scripts a screen loads itself (loadScript), so index.html doesn't list them.
const LATER = {
  "app/ui": [
    "screens/heads/heads.js",
    "screens/views/three.min.js",
    "screens/views/views3d.js",
    "vendor/rive/rive.js",
  ],
};
// Other people's libraries: not read, only the name each one sets.
const LIBRARIES = { "screens/views/three.min.js": "THREE", "vendor/rive/rive.js": "rive" };

// What the browser (and the app around it) gives the screens.
const BROWSER = new Set(`
  window document navigator location localStorage console performance CSS __TAURI__
  addEventListener removeEventListener matchMedia getComputedStyle open prompt
  innerWidth innerHeight devicePixelRatio
  setTimeout clearTimeout setInterval clearInterval queueMicrotask structuredClone
  requestAnimationFrame cancelAnimationFrame requestIdleCallback
  fetch atob btoa createImageBitmap customElements
  Blob CSSStyleSheet CustomEvent DOMParser Element Event FileReader HTMLElement Image
  IntersectionObserver MouseEvent MutationObserver NodeFilter ResizeObserver URL
  URLSearchParams XMLSerializer
`.trim().split(/\s+/));
// What the language itself gives every script: Node's own list, without
// Node's additions (process, Buffer, ...), which a page doesn't have.
const LANGUAGE = new Set([...Object.getOwnPropertyNames(require("vm").runInNewContext("globalThis")), "undefined", "arguments"]);
LANGUAGE.delete("console");
const WINDOW = new Set(["window", "globalThis", "self"]);

/** Every node under `node` with its parent. */
function walk(node, parent, visit) {
  visit(node, parent);
  for (const key of Object.keys(node)) {
    const child = node[key];
    if (Array.isArray(child)) {
      for (const c of child) if (c && typeof c.type === "string") walk(c, node, visit);
    } else if (child && typeof child.type === "string") walk(child, node, visit);
  }
}

/** Names a test proves are there when it comes out `yes` (true or false). */
function proven(test, yes) {
  if (test.type === "UnaryExpression" && test.operator === "!") return proven(test.argument, !yes);
  if (test.type === "LogicalExpression" && test.operator === (yes ? "&&" : "||")) {
    return [...proven(test.left, yes), ...proven(test.right, yes)];
  }
  if (test.type !== "BinaryExpression") return [];
  const kind = [test.left, test.right].find((x) => x.type === "UnaryExpression" && x.operator === "typeof" && x.argument.type === "Identifier");
  const said = [test.left, test.right].find((x) => x.type === "Literal");
  if (!kind || !said) return [];
  const same = test.operator === "===" || test.operator === "==";
  if (!same && test.operator !== "!==" && test.operator !== "!=") return [];
  return (same === yes) === (said.value !== "undefined") ? [kind.argument.name] : [];
}

/** One script: what it declares, what it uses from outside, its window names. */
function read(file, src) {
  const ast = espree.parse(src, { ecmaVersion: "latest", sourceType: "script", range: true, loc: true });
  const top = eslintScope.analyze(ast, { ecmaVersion: 2024, sourceType: "script" }).globalScope;
  const out = { declared: new Set(), onWindow: new Set(), uses: [], windowUses: [] };
  for (const v of top.variables) {
    out.declared.add(v.name);
    if (v.defs.some((d) => d.type === "FunctionName" || (d.type === "Variable" && d.parent.kind === "var"))) out.onWindow.add(v.name);
  }
  const outside = new Set(top.through.map((r) => r.identifier));
  const typeofs = new Set();
  const guards = [];
  const guard = (names, node) => {
    if (node) for (const name of names) guards.push({ name, from: node.range[0], to: node.range[1] });
  };
  walk(ast, null, (n, parent) => {
    if (n.type === "UnaryExpression" && n.operator === "typeof") typeofs.add(n.argument);
    if (n.type === "LogicalExpression" && n.operator !== "??") guard(proven(n.left, n.operator === "&&"), n.right);
    if (n.type === "IfStatement" || n.type === "ConditionalExpression") {
      guard(proven(n.test, true), n.consequent);
      guard(proven(n.test, false), n.alternate);
    }
    if (n.type !== "MemberExpression" || !outside.has(n.object) || !WINDOW.has(n.object.name)) return;
    const name = !n.computed ? n.property.name : n.property.type === "Literal" ? String(n.property.value) : null;
    if (name === null) return;
    if (parent.type === "AssignmentExpression" && parent.left === n) out.onWindow.add(name);
    else out.windowUses.push({ name, file, line: n.loc.start.line });
  });
  for (const { identifier: id } of top.through) {
    if (typeofs.has(id)) continue;
    if (guards.some((g) => g.name === id.name && g.from <= id.range[0] && id.range[1] <= g.to)) continue;
    out.uses.push({ name: id.name, file, line: id.loc.start.line });
  }
  return out;
}

/**
 * One page. `files` maps each script's path in the page's folder to its text,
 * `html` is its index.html, `later` the scripts a screen loads itself.
 * Returns a line of text for each thing wrong.
 */
function checkPage(files, html, later = []) {
  const listed = [...html.matchAll(/<script\b[^>]*\bsrc="([^"]+)"/g)].map((m) => m[1]);
  const loaded = new Set([...listed, ...later]);
  const bad = [];
  for (const f of loaded) if (!(f in files)) bad.push(`${f}: the page loads it and there is no such script`);
  const declared = new Set();
  const onWindow = new Set();
  const uses = [];
  const windowUses = [];
  for (const [file, src] of Object.entries(files)) {
    if (!loaded.has(file)) {
      bad.push(`${file}: nothing loads this script. List it in index.html, or in LATER if a screen loads it itself`);
      continue;
    }
    if (LIBRARIES[file]) {
      onWindow.add(LIBRARIES[file]);
      continue;
    }
    const r = read(file, src);
    for (const n of r.declared) declared.add(n);
    for (const n of r.onWindow) onWindow.add(n);
    uses.push(...r.uses);
    windowUses.push(...r.windowUses);
  }
  const given = (n) => onWindow.has(n) || BROWSER.has(n) || LANGUAGE.has(n);
  for (const u of uses) {
    if (!declared.has(u.name) && !given(u.name)) bad.push(`${u.file}:${u.line}: ${u.name} is declared nowhere`);
  }
  for (const u of windowUses) {
    if (given(u.name)) continue;
    bad.push(`${u.file}:${u.line}: window.${u.name} ${declared.has(u.name) ? "is never there: a top-level const, let or class isn't on the window, use the bare name" : "is set nowhere"}`);
  }
  return bad;
}

function main() {
  const root = path.join(__dirname, "..", "..");
  let bad = 0;
  for (const page of PAGES) {
    const names = execFileSync("git", ["ls-files", "-z", `${page}/*.js`], { cwd: root, encoding: "utf8" }).split("\0").filter(Boolean);
    const files = {};
    for (const n of names) files[n.slice(page.length + 1)] = fs.readFileSync(path.join(root, n), "utf8");
    const html = fs.readFileSync(path.join(root, page, "index.html"), "utf8");
    const found = checkPage(files, html, LATER[page]);
    for (const line of found) console.log(`${page}/${line}`);
    console.log(`${page}: ${names.length} scripts, ${found.length} problems`);
    bad += found.length;
  }
  if (bad) {
    console.log("A name nobody declares stops the screen that reaches it. Fix the name; a browser name used on purpose goes in BROWSER in tools/undeclared-names/check.js.");
    process.exit(1);
  }
}

module.exports = { checkPage };
if (require.main === module) main();
