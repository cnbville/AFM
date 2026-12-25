// Tests for check.js: npm test --prefix tools/undeclared-names
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const { checkPage } = require("./check.js");

/** A page of these scripts, all listed in its index.html. */
const page = (files, later) => checkPage(files, Object.keys(files).filter((f) => !(later || []).includes(f)).map((f) => `<script src="${f}"></script>`).join("\n"), later);

test("the slip that closed every film is found with its place", () => {
  const files = { "app.js": "function surname(n) { return n; }", "views.js": "const one = (name) => ({\n  last: Stringsurname(name) });" };
  assert.deepStrictEqual(page(files), ["views.js:2: Stringsurname is declared nowhere"]);
  files["views.js"] = files["views.js"].replace("Stringsurname", "surname");
  assert.deepStrictEqual(page(files), []);
});

test("a name another function keeps to itself doesn't count", () => {
  assert.deepStrictEqual(page({ "a.js": "function f(x) { return g(x.y); }\nfunction g(p) { return x.forum + p; }" }), ["a.js:2: x is declared nowhere"]);
});

test("a use inside a template's text is read", () => {
  assert.deepStrictEqual(page({ "a.js": "const h = (lo) => `<b>${fm(lo)}</b>`;" }), ["a.js:1: fm is declared nowhere"]);
});

test("scripts of a page share their top level, whatever the order", () => {
  assert.deepStrictEqual(page({ "a.js": "const go = () => later();", "b.js": "function later() {}\nclass P {}", "c.js": "go(new P());" }), []);
});

test("a name kept inside a script's own function isn't shared", () => {
  assert.deepStrictEqual(page({ "a.js": "(() => { const mine = 1; return mine; })();", "b.js": "mine();" }), ["b.js:1: mine is declared nowhere"]);
});

test("a name set on the window is there for everyone", () => {
  assert.deepStrictEqual(page({ "a.js": "(() => { window.Faces = {}; })();", "b.js": "if (window.Faces) Faces.dot();" }), []);
});

test("a window name nobody sets, or that is a const, is found", () => {
  assert.deepStrictEqual(page({ "a.js": "const k = 1; function f() {}", "b.js": "window.f(); window.faceFor(); window.k;" }), [
    "b.js:1: window.faceFor is set nowhere",
    "b.js:1: window.k is never there: a top-level const, let or class isn't on the window, use the bare name",
  ]);
});

test("a typeof guard covers what it guards and nothing else", () => {
  assert.deepStrictEqual(page({ "a.js": 'if (typeof shut === "function" && shut(1)) shut(2);' }), []);
  assert.deepStrictEqual(page({ "a.js": 'const a = typeof shut === "undefined" ? 0 : shut(1);' }), []);
  assert.deepStrictEqual(page({ "a.js": 'const a = typeof shut === "undefined" || shut(1);' }), []);
  assert.deepStrictEqual(page({ "a.js": 'if (typeof shut !== "undefined") {\n} else shut(1);\nshut(2);' }), [
    "a.js:2: shut is declared nowhere",
    "a.js:3: shut is declared nowhere",
  ]);
});

test("a browser value nobody meant to use is found", () => {
  assert.deepStrictEqual(page({ "a.js": "const f = () => name + event.type;" }), ["a.js:1: name is declared nowhere", "a.js:1: event is declared nowhere"]);
  assert.deepStrictEqual(page({ "a.js": "const f = () => process.env;" }), ["a.js:1: process is declared nowhere"]);
});

test("writing a name nobody declares is found", () => {
  assert.deepStrictEqual(page({ "a.js": "function f() { total = 1; }" }), ["a.js:1: total is declared nowhere"]);
});

test("every script is loaded, and every script loaded is there", () => {
  assert.match(checkPage({ "a.js": "", "b.js": "" }, '<script src="a.js"></script>')[0], /^b\.js: nothing loads/);
  assert.match(checkPage({}, '<script src="a.js"></script>')[0], /^a\.js: the page loads it/);
  assert.deepStrictEqual(page({ "a.js": "", "late.js": "" }, ["late.js"]), []);
});
