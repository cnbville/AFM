// Showtime's parts that need a script (ui/showtime/README.md, "Menu", "Tabs
// and switches" and "Table").
// Load it before a page's own scripts. The game (app/ui) and the World Reader
// (reader/ui) keep exact copies of this file; CI fails when a copy differs.
//
// The menu, <st-menu>: Showtime's dropdown, in place of the browser's own
// <select> (sanity check seed 402, K1). Every screen builds one with
//
//   stMenu(attrs, items, value)
//
//   attrs  the menu's own attributes, as written on a tag:
//          `class="small" data-act="year" aria-label="Season"`. Escape what
//          goes in them, as on any tag.
//   items  the choices in order, each one of
//            [value, text]                a choice
//            [value, text, { off, tip }]  off: shown but can't be picked;
//                                         tip: its hover text
//            "text" or a number           value and text the same
//            { group: "Label", items }    a labelled group of choices
//   value  the value picked now, compared as text, or a test (v) => true.
//          When nothing matches, the first choice that can be picked shows.
//
// A menu already on the page takes new choices with
//
//   menu.innerHTML = stMenuItems(items, value)
//
// It works as a <select> does: .value, .selectedIndex, .options, .disabled
// and .name, the disabled attribute, and "input" and "change" events that
// bubble when you pick another choice (none when you pick the same one). It
// sizes itself to its longest choice. It opens on a click, Space, Enter or an
// arrow key; a letter jumps to the first choice that starts with it; a list of
// more than 12 opens with a search box; Escape or a click outside closes it.
// The list is drawn over the whole page (.st-menu-list on <body>), so a table,
// a card or a dialog never clips it. Its look is the page's: Showtime's
// showtime.css for the game, reader.css for the World Reader.
"use strict";

// A list with more choices than this opens with a search box.
const ST_MENU_SEARCH = 12;

function stMenuEsc(s) {
  return String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

// The markup of one menu (see the top of this file).
function stMenu(attrs, items, value) {
  return `<st-menu ${attrs || ""}>${stMenuItems(items, value)}</st-menu>`;
}

// The choices inside a menu, for a menu already on the page.
function stMenuItems(items, value) {
  const test = typeof value === "function" ? value : value == null ? () => false : (v) => String(v) === String(value);
  let marked = false;
  const one = (it) => {
    if (it && typeof it === "object" && !Array.isArray(it)) {
      return `<optgroup label="${stMenuEsc(it.group)}">${(it.items || []).map(one).join("")}</optgroup>`;
    }
    const [v, t, o] = Array.isArray(it) ? it : [it, it];
    const how = o || {};
    const on = !marked && test(v);
    if (on) marked = true;
    return `<option value="${stMenuEsc(v)}"${on ? " selected" : ""}${how.off ? " disabled" : ""}${how.tip ? ` title="${stMenuEsc(how.tip)}"` : ""}>${stMenuEsc(t ?? v)}</option>`;
  };
  return (items || []).map(one).join("");
}

// The face's own layout. Its colours, size and shape are the page's
// (st-menu in showtime.css), so this sheet names no colour.
const ST_MENU_FACE = `
.lab{position:relative;display:grid;flex:1 1 auto;min-width:0;overflow:hidden;text-align:start}
.lab>span{grid-area:1/1;white-space:pre;visibility:hidden}
.lab>.now{position:absolute;inset:0;visibility:visible;overflow:hidden;text-overflow:ellipsis}
svg{flex:none;width:.8em;height:.8em;margin-inline-start:.4em;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round;opacity:.62}`;
let stMenuSheet = null;

class StMenu extends HTMLElement {
  static formAssociated = true;
  static observedAttributes = ["disabled"];

  constructor() {
    super();
    const sh = this.attachShadow({ mode: "open" });
    sh.innerHTML = `<span class="lab" part="label"></span><svg viewBox="0 0 12 12" aria-hidden="true" part="chevron"><path d="M3 4.6 6 7.6 9 4.6"/></svg>`;
    if (sh.adoptedStyleSheets !== undefined && typeof CSSStyleSheet === "function" && "replaceSync" in CSSStyleSheet.prototype) {
      if (!stMenuSheet) { stMenuSheet = new CSSStyleSheet(); stMenuSheet.replaceSync(ST_MENU_FACE); }
      sh.adoptedStyleSheets = [stMenuSheet];
    } else {
      const st = document.createElement("style");
      st.textContent = ST_MENU_FACE;
      sh.prepend(st);
    }
    this._lab = sh.querySelector(".lab");
    this._sizes = null;
    this._int = typeof this.attachInternals === "function" ? this.attachInternals() : null;
    this._formOff = false;
    this._seen = new MutationObserver(() => this._draw());
    this.addEventListener("mousedown", (ev) => this._press(ev));
    this.addEventListener("keydown", (ev) => this._key(ev));
    // A focus ring only while you use the keys: data-mouse hides it after a
    // click, as a click on a <select> shows none.
    this.addEventListener("focusout", () => { if (!(stMenuNow && stMenuNow.menu === this)) this.removeAttribute("data-mouse"); });
  }

  connectedCallback() {
    if (!this.hasAttribute("role")) this.setAttribute("role", "combobox");
    this.setAttribute("aria-haspopup", "listbox");
    this.setAttribute("aria-expanded", "false");
    this._seen.observe(this, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["selected", "value", "label", "disabled"] });
    this._off();
    this._draw();
  }
  disconnectedCallback() {
    this._seen.disconnect();
    if (stMenuNow && stMenuNow.menu === this) stMenuClose(false);
  }
  attributeChangedCallback() { if (this.isConnected) this._off(); }
  formDisabledCallback(off) { this._formOff = off; this._off(); }

  // As a <select>.
  get options() { return [...this.querySelectorAll("option")]; }
  get length() { return this.querySelectorAll("option").length; }
  item(i) { return this.options[i] || null; }
  get type() { return "select-one"; }
  get value() { const o = this._picked(); return o ? o.value : ""; }
  set value(v) { this._set(this.options.find((o) => o.value === String(v)) || null); }
  get selectedIndex() { const o = this._picked(); return o ? this.options.indexOf(o) : -1; }
  set selectedIndex(i) { this._set(this.options[i] || null); }
  get selectedOptions() { const o = this._picked(); return o ? [o] : []; }
  get disabled() { return this.hasAttribute("disabled"); }
  set disabled(b) { this.toggleAttribute("disabled", !!b); }
  get name() { return this.getAttribute("name") || ""; }
  set name(n) { this.setAttribute("name", n); }
  get form() { return this._int ? this._int.form : this.closest("form"); }
  // The picked choice's text, as the face shows it.
  get text() { const o = this._picked(); return o ? o.label : ""; }

  // The choice showing: the last one marked selected, as in a <select>, else
  // the first that can be picked.
  _picked() {
    const all = this.options;
    let cur = null;
    for (const o of all) if (o.hasAttribute("selected")) cur = o;
    return cur || all.find((o) => !o.disabled) || null;
  }
  // Pick one choice with no event, as setting a <select>'s value does.
  _set(o) {
    for (const x of this.options) if (x !== o && x.hasAttribute("selected")) x.removeAttribute("selected");
    if (o && !o.hasAttribute("selected")) o.setAttribute("selected", "");
    this._draw();
  }
  _isOff() { return this.hasAttribute("disabled") || this._formOff; }
  _off() {
    const off = this._isOff();
    if (off) this.removeAttribute("tabindex");
    else this.setAttribute("tabindex", "0");
    if (off) this.setAttribute("aria-disabled", "true");
    else this.removeAttribute("aria-disabled");
    if (off && stMenuNow && stMenuNow.menu === this) stMenuClose(false);
  }
  // The face: the picked choice's text over every choice's, so the menu is
  // as wide as its longest choice and keeps its width when the pick changes.
  _draw() {
    const all = this.options;
    const labels = [...new Set(all.map((o) => o.label))];
    const key = labels.join("\u0000");
    if (key !== this._sizes) {
      this._sizes = key;
      this._lab.innerHTML = labels.map((t) => `<span aria-hidden="true">${stMenuEsc(t)}</span>`).join("") + '<span class="now"></span>';
    }
    this._lab.lastChild.textContent = this.text;
    if (this._int && typeof this._int.setFormValue === "function") this._int.setFormValue(this.value);
  }
  // A press opens the list, or closes it when it is open.
  _press(ev) {
    if (ev.button !== 0) return;
    ev.preventDefault();
    if (this._isOff()) return;
    this.setAttribute("data-mouse", "");
    if (stMenuNow && stMenuNow.menu === this) { stMenuClose(true); return; }
    this.focus({ preventScroll: true });
    stMenuOpen(this, "");
  }
  _key(ev) {
    this.removeAttribute("data-mouse");
    if ((stMenuNow && stMenuNow.menu === this) || this._isOff()) return;
    const k = ev.key;
    if (k === "ArrowDown" || k === "ArrowUp" || k === "Enter" || k === " " || k === "F4") {
      ev.preventDefault();
      ev.stopPropagation();
      stMenuOpen(this);
    } else if (k.length === 1 && !ev.metaKey && !ev.ctrlKey && !ev.altKey) {
      ev.preventDefault();
      ev.stopPropagation();
      stMenuOpen(this, k);
    }
  }
}
customElements.define("st-menu", StMenu);

// ---------- the open list ----------
// One list is open at a time, drawn on <body> under (or over) its menu.
let stMenuNow = null;

function stMenuNorm(s) {
  return String(s).toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "");
}

function stMenuOpen(menu, typed) {
  stMenuClose(false);
  const opts = menu.options;
  const cur = menu._picked();
  const search = opts.length > ST_MENU_SEARCH;
  const list = document.createElement("div");
  list.className = "st-menu-list";
  list.id = "st-menu-list";
  list.setAttribute("role", "listbox");
  const name = menu.getAttribute("aria-label");
  if (name) list.setAttribute("aria-label", name);
  const row = (o, g) => {
    const i = opts.indexOf(o);
    return `<div class="st-menu-item" role="option" id="st-menu-o${i}" data-i="${i}"${g >= 0 ? ` data-g="${g}"` : ""} aria-selected="${o === cur}"${o.disabled ? ' aria-disabled="true"' : ""}${o.title ? ` title="${stMenuEsc(o.title)}"` : ""}>${stMenuEsc(o.label)}</div>`;
  };
  let html = "";
  let g = 0;
  for (const node of menu.children) {
    if (node.tagName === "OPTION") html += row(node, -1);
    else if (node.tagName === "OPTGROUP") {
      html += `<div class="st-menu-group" role="presentation" data-gh="${g}">${stMenuEsc(node.label)}</div>`;
      for (const o of node.querySelectorAll("option")) html += row(o, g);
      g++;
    }
  }
  list.innerHTML = `${search ? '<input class="st-menu-search" type="text" placeholder="Search" aria-label="Search the choices" autocomplete="off" spellcheck="false">' : ""}<div class="st-menu-opts">${html}<div class="st-menu-none" hidden>Nothing matches</div></div>`;
  list.style.visibility = "hidden";
  document.body.appendChild(list);
  const m = {
    menu, list, opts,
    items: [...list.querySelectorAll(".st-menu-item")],
    box: list.querySelector(".st-menu-opts"),
    search: list.querySelector(".st-menu-search"),
    active: -1, buf: "", bufAt: 0,
  };
  stMenuNow = m;
  menu.setAttribute("aria-expanded", "true");
  menu.setAttribute("aria-controls", list.id);
  stMenuPlace(m);
  list.style.visibility = "";
  const at = opts.indexOf(cur);
  if (stMenuUsable(m.items[at])) stMenuActive(at, "middle");
  else stMenuStep(m, 1);

  // The list keeps its own clicks: nothing under it hears them, as with the
  // browser's own menu (a popover or a table row would take them for its own).
  const own = (ev) => ev.stopPropagation();
  for (const t of ["click", "dblclick", "pointerdown", "pointerup", "mouseup", "wheel", "input", "change", "keyup", "keypress", "focusin", "focusout"]) list.addEventListener(t, own);
  list.addEventListener("contextmenu", (ev) => { ev.preventDefault(); ev.stopPropagation(); });
  list.addEventListener("mousedown", (ev) => {
    ev.stopPropagation();
    menu.setAttribute("data-mouse", "");
    if (ev.target !== m.search) ev.preventDefault();
  });
  // A choice is picked on release, so a press on the menu dragged down to a
  // choice picks it too, as on a Mac. The click that follows belongs to
  // nothing on the page: the list is gone by then, and a browser hands such a
  // click to <body>, where a popover or a side panel would read it as a click
  // outside and close.
  list.addEventListener("mouseup", (ev) => {
    if (ev.button !== 0) return;
    const it = ev.target.closest(".st-menu-item");
    if (!it || it.getAttribute("aria-disabled") === "true") return;
    stMenuEatClick();
    stMenuPick(Number(it.dataset.i));
  });
  list.addEventListener("mousemove", (ev) => {
    const it = ev.target.closest(".st-menu-item");
    if (it && it.getAttribute("aria-disabled") !== "true" && Number(it.dataset.i) !== m.active) stMenuActive(Number(it.dataset.i));
  });
  if (m.search) m.search.addEventListener("input", () => stMenuFilter(m));

  m.away = (ev) => { if (!list.contains(ev.target) && ev.target !== menu) stMenuClose(false); };
  m.moved = (ev) => {
    if (list.contains(ev.target)) return;
    const r = menu.getBoundingClientRect();
    if (r.bottom < 0 || r.top > window.innerHeight || !menu.isConnected) stMenuClose(false);
    else stMenuPlace(m);
  };
  m.shut = () => stMenuClose(false);
  m.focus = (ev) => { if (ev.target !== menu && !list.contains(ev.target)) stMenuClose(false); };
  window.addEventListener("keydown", stMenuKey, true);
  window.addEventListener("pointerdown", m.away, true);
  window.addEventListener("scroll", m.moved, true);
  window.addEventListener("resize", m.shut);
  window.addEventListener("blur", m.shut);
  document.addEventListener("focusin", m.focus, true);

  if (m.search) {
    m.search.focus({ preventScroll: true });
    if (typed) { m.search.value = typed; stMenuFilter(m); }
  } else {
    menu.focus({ preventScroll: true });
    if (typed) stMenuType(m, typed);
  }
}

// Under its menu, or over it when there is more room above; never off screen.
function stMenuPlace(m) {
  const { menu, list } = m;
  const r = menu.getBoundingClientRect();
  const size = parseFloat(getComputedStyle(menu).fontSize) || 13;
  list.style.fontSize = Math.min(14, Math.max(12.5, size)) + "px";
  list.style.minWidth = Math.ceil(r.width) + "px";
  list.style.maxHeight = "none";
  list.style.left = "0px";
  list.style.top = "0px";
  const gap = 4, edge = 8;
  const tall = list.offsetHeight;
  const below = window.innerHeight - r.bottom - gap - edge;
  const above = r.top - gap - edge;
  const down = tall <= below || below >= above;
  const room = Math.max(120, Math.min(down ? below : above, 480));
  const h = Math.min(tall, room);
  list.style.maxHeight = h + "px";
  list.style.top = (down ? r.bottom + gap : r.top - gap - h) + "px";
  list.style.left = Math.max(edge, Math.min(window.innerWidth - list.offsetWidth - edge, r.left)) + "px";
}

function stMenuClose(refocus) {
  const m = stMenuNow;
  if (!m) return;
  stMenuNow = null;
  window.removeEventListener("keydown", stMenuKey, true);
  window.removeEventListener("pointerdown", m.away, true);
  window.removeEventListener("scroll", m.moved, true);
  window.removeEventListener("resize", m.shut);
  window.removeEventListener("blur", m.shut);
  document.removeEventListener("focusin", m.focus, true);
  m.list.remove();
  m.menu.setAttribute("aria-expanded", "false");
  m.menu.removeAttribute("aria-controls");
  m.menu.removeAttribute("aria-activedescendant");
  if (refocus && m.menu.isConnected) m.menu.focus({ preventScroll: true });
}

function stMenuEatClick() {
  const eat = (ev) => { ev.stopPropagation(); ev.preventDefault(); done(); };
  const done = () => window.removeEventListener("click", eat, true);
  window.addEventListener("click", eat, true);
  setTimeout(done, 0);
}

// Pick choice i: the menu shows it and says so, as a <select> does.
function stMenuPick(i) {
  const m = stMenuNow;
  if (!m) return;
  const o = m.opts[i];
  if (!o || o.disabled) return;
  const menu = m.menu;
  const was = menu._picked();
  stMenuClose(true);
  if (o === was) return;
  menu._set(o);
  menu.dispatchEvent(new Event("input", { bubbles: true, composed: true }));
  menu.dispatchEvent(new Event("change", { bubbles: true }));
}

function stMenuUsable(it) { return it && !it.hidden && it.getAttribute("aria-disabled") !== "true"; }

function stMenuActive(i, scroll) {
  const m = stMenuNow;
  if (!m) return;
  if (m.items[m.active]) m.items[m.active].classList.remove("on");
  m.active = i;
  const it = m.items[i];
  const owner = m.search || m.menu;
  if (!it) { owner.removeAttribute("aria-activedescendant"); return; }
  it.classList.add("on");
  owner.setAttribute("aria-activedescendant", it.id);
  if (!scroll) return;
  const b = m.box;
  const top = it.offsetTop, bottom = top + it.offsetHeight;
  if (scroll === "middle" && (top < b.scrollTop || bottom > b.scrollTop + b.clientHeight)) b.scrollTop = Math.max(0, top - (b.clientHeight - it.offsetHeight) / 2);
  else if (top < b.scrollTop) b.scrollTop = top - 4;
  else if (bottom > b.scrollTop + b.clientHeight) b.scrollTop = bottom - b.clientHeight + 4;
}

// Move the highlight by d choices that can be picked (d of ±Infinity: to the end).
function stMenuStep(m, d) {
  const n = m.items.length;
  const dir = d > 0 ? 1 : -1;
  let i = m.active, last = stMenuUsable(m.items[i]) ? i : -1;
  let left = Math.abs(d);
  for (i += dir; i >= 0 && i < n && left > 0; i += dir) {
    if (stMenuUsable(m.items[i])) { last = i; left--; }
  }
  if (last < 0) {
    for (i = dir > 0 ? 0 : n - 1; i >= 0 && i < n; i += dir) if (stMenuUsable(m.items[i])) { last = i; break; }
  }
  if (last >= 0) stMenuActive(last, true);
}

// Letters typed with no search box: the next choice that starts with them.
function stMenuType(m, ch) {
  const now = Date.now();
  m.buf = (now - m.bufAt < 800 ? m.buf : "") + stMenuNorm(ch);
  m.bufAt = now;
  const n = m.items.length;
  const from = m.buf.length === 1 ? m.active + 1 : Math.max(0, m.active);
  for (let k = 0; k < n; k++) {
    const i = (from + k) % n;
    if (stMenuUsable(m.items[i]) && stMenuNorm(m.items[i].textContent).trimStart().startsWith(m.buf)) { stMenuActive(i, true); return; }
  }
}

// The search box: every word typed must be in a choice's text.
function stMenuFilter(m) {
  const words = stMenuNorm(m.search.value).split(/\s+/).filter(Boolean);
  const seen = new Set();
  let first = -1;
  m.items.forEach((it, i) => {
    const t = stMenuNorm(it.textContent);
    const ok = words.every((w) => t.includes(w));
    it.hidden = !ok;
    if (!ok) return;
    if (it.dataset.g) seen.add(it.dataset.g);
    if (first < 0 && stMenuUsable(it)) first = i;
  });
  for (const h of m.list.querySelectorAll(".st-menu-group")) h.hidden = !seen.has(h.dataset.gh);
  m.list.querySelector(".st-menu-none").hidden = m.items.some((it) => !it.hidden);
  if (!stMenuUsable(m.items[m.active])) stMenuActive(first, true);
  else stMenuActive(m.active, true);
}

function stMenuKey(ev) {
  const m = stMenuNow;
  if (!m) return;
  m.menu.removeAttribute("data-mouse");
  const k = ev.key;
  const take = () => { ev.preventDefault(); ev.stopImmediatePropagation(); };
  if (k === "Escape") { take(); stMenuClose(true); return; }
  // Tab closes the list and moves on from the menu, as from any field.
  if (k === "Tab") { ev.stopImmediatePropagation(); stMenuClose(true); return; }
  if (k === "ArrowDown" || k === "ArrowUp") { take(); stMenuStep(m, (k === "ArrowDown" ? 1 : -1) * (ev.altKey || ev.metaKey ? Infinity : 1)); return; }
  if (k === "PageDown" || k === "PageUp") { take(); stMenuStep(m, k === "PageDown" ? 8 : -8); return; }
  if ((k === "Home" || k === "End") && !m.search) { take(); stMenuStep(m, k === "End" ? Infinity : -Infinity); return; }
  if (k === "Enter" || (k === " " && !m.search)) {
    take();
    if (stMenuUsable(m.items[m.active])) stMenuPick(m.active);
    else stMenuClose(true);
    return;
  }
  if (ev.metaKey || ev.ctrlKey) { stMenuClose(true); return; }
  if (!m.search && k.length === 1 && !ev.altKey) { take(); stMenuType(m, k); return; }
  // Typing in the search box goes on as typing; nothing else on the page hears it.
  if (m.search) ev.stopImmediatePropagation();
}

// ---------- tabs and switches ----------
// Showtime's tabs and switches (ui/showtime/README.md, "Tabs and switches";
// sanity check seed 402, K2). The screens had 161 rows of tabs and switches
// under 27 class names, each drawn and dressed by its own screen. Every screen
// now builds them here, so one helper decides their markup:
//
//   stTabs(attrs, items, value, each)    a page's sections: one row of tabs
//   stSwitch(attrs, items, value, each)  one of a few choices
//   stToggle(attrs, on, html)            one thing on or off
//
//   attrs  the row's own attributes, as written on a tag: `class="sub"`
//          (the classes join the part's own), `aria-label="Unit"`. Escape
//          what goes in them, as on any tag.
//   items  the choices in order, each one of
//            [value, html]           a choice; html is its words as markup:
//                                    escape the game's text in it
//            [value, html, how]      how: { badge, off, tip, attrs, href }:
//                                    badge, a count after the words; off,
//                                    shown but can't be picked; tip, its
//                                    hover text; attrs, more attributes for
//                                    its button; href, a tab that is a link
//            a string or a number    its value and its words the same
//   value  the value picked now, compared as text, or a test (v) => true.
//   each   what every choice's button carries for the page's own click
//          handler: an object of data attributes, { act: "set", k: "pace" }
//          (each button gets those and data-v="its value"), or a function
//          (value, i) => attributes as written on a tag.
//
// A tab is a <button role="tab"> with aria-selected; a switch's choice is a
// <button> with aria-pressed; an on/off is one <button> with aria-pressed and
// a knob. The arrow keys move along a row of tabs or a switch; Enter or Space
// picks, as on any button.
function stPartEach(each, v, i) {
  if (typeof each === "function") return each(v, i) || "";
  if (!each) return "";
  const data = Object.entries(each).map(([k, x]) => ` data-${k}="${stMenuEsc(x)}"`).join("");
  return `${data} data-v="${stMenuEsc(v)}"`.trim();
}
// The part's own class joined to the classes in attrs.
function stPartAttrs(part, attrs) {
  let cls = part;
  const rest = String(attrs || "").replace(/\bclass="([^"]*)"/, (_, c) => {
    if (c.trim()) cls += ` ${c.trim()}`;
    return "";
  });
  return `class="${cls}"${rest.trim() ? ` ${rest.trim()}` : ""}`;
}
function stPartItems(items, value, each, one) {
  const test = typeof value === "function" ? value : value == null ? () => false : (v) => String(v) === String(value);
  let marked = false;
  return (items || []).map((it, i) => {
    const [v, html, how] = Array.isArray(it) ? it : [it, stMenuEsc(it)];
    const o = how || {};
    const on = !marked && test(v);
    if (on) marked = true;
    const attrs = [stPartEach(each, v, i), o.attrs || "", o.tip ? `title="${stMenuEsc(o.tip)}"` : ""].filter(Boolean).join(" ");
    const words = `${html ?? stMenuEsc(v)}${o.badge != null && o.badge !== "" ? ` <small>${stMenuEsc(o.badge)}</small>` : ""}`;
    return one(on, attrs, words, o);
  }).join("");
}

// One row of tabs (see the top of this section). `class="sub"` is the second
// row, a section's own tabs as pills under the first; `class="large"` the
// row over a page (a sidebar entry's pages).
function stTabs(attrs, items, value, each) {
  const tabs = stPartItems(items, value, each, (on, a, words, o) => o.href != null
    ? `<a role="tab" aria-selected="${on}" href="${stMenuEsc(o.href)}"${o.off ? ' aria-disabled="true"' : ""}${a ? ` ${a}` : ""}>${words}</a>`
    : `<button type="button" role="tab" aria-selected="${on}"${o.off ? " disabled" : ""}${a ? ` ${a}` : ""}>${words}</button>`);
  return `<div ${stPartAttrs("st-tabs", attrs)} role="tablist">${tabs}</div>`;
}

// One of a few choices: a switch (see the top of this section). `class="small"`
// for a table or a toolbar.
function stSwitch(attrs, items, value, each) {
  const choices = stPartItems(items, value, each, (on, a, words, o) => `<button type="button" aria-pressed="${on}"${o.off ? " disabled" : ""}${a ? ` ${a}` : ""}>${words}</button>`);
  return `<div ${stPartAttrs("st-switch", attrs)} role="group">${choices}</div>`;
}

// One thing on or off: a knob, with its words beside it. attrs carries what a
// click does (a click always flips it: write the value it turns to). on is
// its state now. `class="row"` is a full-width line in a list of them.
function stToggle(attrs, on, html) {
  return `<button type="button" ${stPartAttrs("st-toggle", attrs)} aria-pressed="${!!on}"><i aria-hidden="true"></i>${html ? `<span>${html}</span>` : ""}</button>`;
}

// A place with nothing in it yet (sanity check seed 402, K4): three slots.
// `what` says what is empty, in words (markup, so escape what is the game's);
// `when` says when it fills; `go` is the way to the place that fills it: an
// object `{ label, screen, args }` for a link to a screen, `{ label, act, data }`
// for a button (data: attributes without the `data-` prefix), or markup
// already built. `attrs` are the part's own, as written on a tag; its classes
// join the part's (`small` for a card's corner or a table's cell). The last
// two slots are left out when there is nothing true to say in them.
function stEmpty(attrs, what, when, go) {
  let way = "";
  // A desk that is the head coach's is no way on for an assistant (nav.js).
  if (go && typeof go === "object" && go.screen != null && typeof navShut === "function" && navShut(go.screen)) go = null;
  if (go && typeof go === "object") {
    const a = Object.entries(go.data || {}).map(([k, v]) => ` data-${k}="${stMenuEsc(v)}"`).join("");
    way = go.screen != null
      ? `<a class="st-btn small glass" data-go="${stMenuEsc(go.screen)}"${go.args ? ` data-args='${stMenuEsc(JSON.stringify(go.args))}'` : ""}${a}>${stMenuEsc(go.label)}</a>`
      : `<button type="button" class="st-btn small glass" data-act="${stMenuEsc(go.act)}"${a}>${stMenuEsc(go.label)}</button>`;
  } else if (go) way = String(go);
  return `<div ${stPartAttrs("st-none", attrs)} role="note"><b>${what ?? ""}</b>${when ? `<p>${when}</p>` : ""}${way ? `<div class="st-actions">${way}</div>` : ""}</div>`;
}

// A place whose call failed (lane L6): never an empty place, which says
// there is nothing; this says the call didn't answer. A thin `live` rule
// down its side, `label` (what didn't load) above, `what` as the bold line
// (markup), `why` in plain words (text) and `ways` on (markup, Try again
// first). `attrs` as stEmpty's: `small` for a panel, a card or a tab.
function stError(attrs, label, what, why, ways) {
  return `<div ${stPartAttrs("st-error", attrs)} role="alert">${label ? `<span class="st-label">${stMenuEsc(label)}</span>` : ""}<b>${what ?? ""}</b>${why ? `<p>${stMenuEsc(why)}</p>` : ""}${ways ? `<div class="st-actions">${ways}</div>` : ""}</div>`;
}

// The arrow keys move along a row of tabs or a switch (focus only; Enter or
// Space picks). Home and End go to its ends.
document.addEventListener("keydown", (ev) => {
  const k = ev.key;
  if (k !== "ArrowLeft" && k !== "ArrowRight" && k !== "Home" && k !== "End") return;
  if (ev.altKey || ev.ctrlKey || ev.metaKey || ev.shiftKey) return;
  const at = ev.target;
  const row = at && at.parentElement;
  if (!row || !row.classList || !(row.classList.contains("st-tabs") || row.classList.contains("st-switch"))) return;
  const all = [...row.children].filter((b) => !b.disabled && b.getAttribute("aria-disabled") !== "true");
  const i = all.indexOf(at);
  if (i < 0 || all.length < 2) return;
  const next = k === "Home" ? 0 : k === "End" ? all.length - 1 : (i + (k === "ArrowRight" ? 1 : -1) + all.length) % all.length;
  ev.preventDefault();
  ev.stopImmediatePropagation();
  all[next].focus();
});

// ---------- the table ----------
// Showtime's table, <st-table> (ui/showtime/README.md, "Table"; sanity check
// seed 402, K3). The game had 151 tables, each drawn and dressed by its own
// screen: the shared one scrolled sideways and took the names with it, 11
// were wider than the window, and long lists ran 10,000 px down the page or
// were cut without a word. Every screen builds one here:
//
//   stTable(attrs, head, body, how)
//
//   attrs  the table's own attributes, as written on a tag. Its classes join
//          the part's: "plain" for a few rows of words in a card, "big" for a
//          table whose rows come in as it scrolls, "dense" for heavy data.
//          data-key names it: its hidden columns and its search are kept by
//          that name (by its column names when it has none).
//   head   the head's rows as markup, <tr><th>..</th></tr>. A first row of
//          cells that span columns names their groups. "" for none.
//   body   the body's rows as markup, <tr><td>..</td></tr>. A row with
//          class="group" names the rows under it; class="sub" goes with the
//          row above it (a second line of the same thing).
//   how    { pin, text, foot, total, noun, find, cols, tools, end, empty,
//          hidden }
//            pin     the columns from the left that stay in view when the
//                    table scrolls sideways: 1 (the name) unless said, 0 to 3
//            text    a table of words: its cells sit left and their words
//                    wrap, and a column of numbers says class="num"
//            foot    the foot's rows as markup (a total)
//            total   how many rows there are when the screen shows fewer:
//                    the count says "400 of 15,307"
//            noun    what a row is, [one, many]: ["player", "players"]
//            find    the search over the rows, true or false; on by itself
//                    past 15 rows
//            cols    the column picker, true or false; on by itself from 8
//                    columns. A right click on a column's name opens it too.
//            tools   the screen's own controls, at the start of the bar
//            end     the screen's own controls, at the end of the bar
//            empty   markup for the body when it has no rows
//            sort    false for a table whose rows keep the order the screen
//                    gives them (a depth chart). Every other table sorts by
//                    a click on a column's name, by itself (see "The sort"
//                    below), unless its screen sorts it (data-sort).
//            hidden  the columns hidden now, when the screen keeps them
//                    itself (in a saved view): the table tells it with an
//                    "st-columns" event, { key, hidden }. Otherwise the table
//                    keeps them in this browser.
//
// A cell or a head reads numbers from the right and words from the left with
// class="l" (in a plain table or a table of words, words sit left and
// class="num" sits right).
// More cell classes: "wrap" lets its words wrap, "div" draws a hairline
// before it, "tick" is a narrow column of ticks, "sort2" marks a second sort.
// A head whose screen sorts carries data-sort and aria-sort; any other head
// sorts by itself (data-v on a cell says what it sorts by when its words
// don't). data-col names a column for the picker. Row classes: "mine" (your own), "on" (the one
// picked), "kbd" (the keyboard's). A screen colours a row with --st-row, a
// cell with --st-cell, draws in a cell with --st-fill (an image), marks a
// row's left edge with --st-mark and sets the table's colours with the
// --st-table-* tokens (showtime.css). Its look is Showtime's.
const ST_TABLE_FIND = 15;
const ST_TABLE_COLS = 8;

// The body's rows, less its group rows and its second lines.
function stTableRows(body) {
  let n = 0;
  for (const m of String(body || "").matchAll(/<tr\b([^>]*)>/g)) {
    const c = /\bclass\s*=\s*["']([^"']*)["']/.exec(m[1]);
    if (!c || !/(^|\s)(group|sub|st-empty)(\s|$)/.test(c[1])) n++;
  }
  return n;
}

// The columns under the head's last row, spans counted.
function stTableWidth(head) {
  const rows = String(head || "").split(/<tr\b/);
  let n = 0;
  for (const m of (rows[rows.length - 1] || "").matchAll(/<t[hd]\b([^>]*)>/g)) {
    const s = /\bcolspan\s*=\s*["']?(\d+)/.exec(m[1]);
    n += s ? Number(s[1]) : 1;
  }
  return n;
}

// The markup of one table (see the top of this section).
function stTable(attrs, head, body, how) {
  const o = how || {};
  const rows = stTableRows(body);
  const cols = stTableWidth(head);
  const find = o.find != null ? !!o.find : rows > ST_TABLE_FIND;
  const pick = o.cols != null ? !!o.cols : cols >= ST_TABLE_COLS;
  const count = find || (o.total != null && o.total > rows);
  const pin = Math.max(0, Math.min(3, o.pin != null ? Number(o.pin) || 0 : 1));
  let data = ` data-pin="${pin}"`;
  if (o.total != null) data += ` data-total="${Number(o.total) || 0}"`;
  if (o.noun) data += ` data-noun="${stMenuEsc([].concat(o.noun).join("|"))}"`;
  if (o.sort === false) data += " data-nosort";
  if (o.hidden) data += ` data-hidden="${stMenuEsc(JSON.stringify(o.hidden))}"`;
  // A wide table also gets two arrows that scroll it sideways (shown only
  // while it overflows), for a mouse with no sideways wheel.
  const pan = cols >= ST_TABLE_COLS;
  const bar = o.tools || o.end || count || pick || pan
    ? `<div class="st-table-bar">${o.tools || ""}<span class="st-table-gap"></span>${pan ? '<span class="st-table-pan" hidden><button type="button" class="st-table-panb" data-pan="-1" aria-label="Scroll the table left" title="Scroll the table left">\u2039</button><button type="button" class="st-table-panb" data-pan="1" aria-label="Scroll the table right" title="Scroll the table right">\u203a</button></span>' : ""}${count ? '<span class="st-table-count" aria-live="polite"></span>' : ""}${find ? '<input class="st-table-find" type="search" placeholder="Search" aria-label="Search the table" autocomplete="off" spellcheck="false">' : ""}${pick ? '<button type="button" class="st-table-pick" aria-haspopup="true" aria-expanded="false">Columns</button>' : ""}${o.end || ""}</div>`
    : "";
  const rowsHtml = rows || !o.empty ? String(body || "") : `<tr class="st-empty"><td colspan="${Math.max(1, cols)}">${o.empty}</td></tr>`;
  return `<st-table ${stPartAttrs(o.text ? "st-table st-table-text" : "st-table", attrs)}${data}>${bar}<div class="st-table-box"><table>${head ? `<thead>${head}</thead>` : ""}<tbody>${rowsHtml}</tbody>${o.foot ? `<tfoot>${o.foot}</tfoot>` : ""}</table>${find ? '<p class="st-table-none" hidden>Nothing matches this search.</p>' : ""}</div></st-table>`;
}

// Kept while the page is open: each table's search by its name, and the
// scroll of a table the page draws again in the same step (a tick, a filter).
const stTableFinds = new Map();
const stTableScrolls = new Map();

class StTable extends HTMLElement {
  connectedCallback() { stTableWire(this); }
  disconnectedCallback() { stTableUnwire(this); }
}
customElements.define("st-table", StTable);

function stTableWire(t) {
  const box = t.querySelector(":scope > .st-table-box");
  const table = box && box.querySelector(":scope > table");
  if (!table) return;
  t._box = box;
  t._table = table;
  t._key = t.dataset.key || stTableName(t);
  stTableHide(t, stTableKept(t));
  const find = t.querySelector(":scope > .st-table-bar > .st-table-find");
  const q = stTableFinds.get(t._key);
  if (find && q) find.value = q;
  stTableFilter(t);
  stTablePins(t);
  // Its scroll back, now and again once the page has fitted its box to the
  // window (`stTableFitted`): until then a box with no height of its own
  // can't scroll, so the scroll fell back to the top (Cain, 2026-12-13).
  const was = stTableScrolls.get(t._key);
  t._was = was || null;
  if (was) {
    box.scrollTop = was.top;
    box.scrollLeft = was.left;
    if (Math.abs(box.scrollTop - was.top) < 1 && Math.abs(box.scrollLeft - was.left) < 1) t._was = null;
  }
  stTableScrolled(t);
  if (!t._heard) {
    t._heard = true;
    box.addEventListener("scroll", () => { t._was = null; stTableScrolled(t); }, { passive: true });
  }
  // Rows the page puts in later (a table whose rows come in as it scrolls)
  // take the hidden columns and the search too.
  t._watch = new MutationObserver(() => {
    stTableHide(t, t._hidden || []);
    stTableFilter(t);
    if (t._sort) stTableSortApply(t);
  });
  for (const b of table.tBodies) t._watch.observe(b, { childList: true });
  stTableSortWire(t);
  if (typeof ResizeObserver === "function") {
    t._size = new ResizeObserver(() => stTablePins(t));
    t._size.observe(table);
    t._size.observe(box);
  }
}

function stTableUnwire(t) {
  if (t._watch) t._watch.disconnect();
  if (t._size) t._size.disconnect();
  if (stTablePickNow && stTablePickNow.t === t) stTablePickClose();
  if (!t._box || !t._key) return;
  // Only a table drawn again in the same step finds its place again. The
  // place is kept as it scrolls (`stTableScrolled`): here the box is out of
  // the page already and reads 0, and the new table has wired first.
  queueMicrotask(() => stTableScrolls.delete(t._key));
}

// The page has fitted the table's box to the window (`fitBoxes` in the
// game's app.js): a table drawn again finds the scroll it had.
function stTableFitted(t) {
  const was = t._was;
  t._was = null;
  if (!was || !t._box) return;
  t._box.scrollTop = was.top;
  t._box.scrollLeft = was.left;
  stTableScrolled(t);
}

// Ticks set in place. The screen keeps which rows are ticked; this sets the
// table's boxes (and with `mark`, each row's "on") to them, so a tick never
// draws the page again (Cain, 2026-12-13: each tick went to the game and
// drew the whole page, so a long table jumped to its top, a short one moved
// and every tick took a second or two).
//   picked  the ticked rows' ids (a box's data-id)
//   how     { row, all, allOn, mark }: the rows' boxes' selector, the head's
//           box that ticks them all and whether it is ticked, and whether a
//           ticked row is marked "on"
function stTableTicks(t, picked, how) {
  const o = how || {};
  const set = new Set([].concat(picked || []).map(String));
  for (const b of t.querySelectorAll(`tbody ${o.row || 'input[type="checkbox"][data-id]'}`)) {
    const on = set.has(String(b.dataset.id));
    b.checked = on;
    if (o.mark) {
      const tr = b.closest("tr");
      if (tr) tr.classList.toggle("on", on);
    }
  }
  if (o.all) {
    const all = t.querySelector(`thead ${o.all}`);
    if (all) all.checked = !!o.allOn;
  }
}

// A table with no data-key is named by its columns.
function stTableName(t) {
  return "cols:" + stTableColumns(t).map((c) => c.name).join("|").slice(0, 300);
}

// The columns hidden now: the screen's, or the ones this browser keeps.
function stTableKept(t) {
  try {
    if (t.dataset.hidden != null) return JSON.parse(t.dataset.hidden) || [];
    return JSON.parse(localStorage.getItem("st-table:" + t._key) || "[]") || [];
  } catch (e) {
    return [];
  }
}

// The table's columns, from the head's last row: what the picker calls each
// (with its group's name when the head has two rows), its key and where it
// starts.
function stTableColumns(t) {
  const head = t._table && t._table.tHead;
  if (!head || !head.rows.length) return [];
  const row = head.rows[head.rows.length - 1];
  const groups = [];
  if (head.rows.length > 1) {
    let at = 0;
    for (const c of head.rows[0].cells) {
      const span = Number(c.dataset.stSpan || c.colSpan) || 1;
      const name = stTableWords(c);
      for (let k = 0; k < span; k++) groups[at + k] = name;
      at += span;
    }
  }
  const out = [];
  const seen = {};
  let at = 0;
  for (const c of row.cells) {
    const span = Number(c.dataset.stSpan || c.colSpan) || 1;
    const words = stTableWords(c) || c.title || c.getAttribute("aria-label") || "";
    const name = groups[at] && words ? `${groups[at]} · ${words}` : words;
    let key = c.dataset.col || name;
    if (key) {
      seen[key] = (seen[key] || 0) + 1;
      if (seen[key] > 1) key += " " + seen[key];
    }
    out.push({ name, key, at, span });
    at += span;
  }
  return out;
}

function stTableWords(c) {
  return String(c.textContent || "").replace(/\s+/g, " ").trim();
}

// Hides the columns named in hidden (never a pinned one): their cells go,
// and a cell that spans them spans fewer.
function stTableHide(t, hidden) {
  const table = t._table;
  if (!table) return;
  t._hidden = (hidden || []).slice();
  const pin = Number(t.dataset.pin || 0);
  const off = new Set();
  stTableColumns(t).forEach((c, i) => {
    if (i >= pin && c.key && t._hidden.includes(c.key)) for (let k = 0; k < c.span; k++) off.add(c.at + k);
  });
  if (!off.size && !table.querySelector("[data-st-span], .st-off")) return;
  for (const tr of table.rows) {
    let at = 0;
    for (const c of tr.cells) {
      const span = Number(c.dataset.stSpan || c.colSpan) || 1;
      let shown = 0;
      for (let k = 0; k < span; k++) if (!off.has(at + k)) shown++;
      c.classList.toggle("st-off", shown === 0);
      if (span > 1) {
        if (!c.dataset.stSpan) c.dataset.stSpan = span;
        c.colSpan = Math.max(1, shown);
      }
      at += span;
    }
  }
}

// The search: a row stays when it has every word typed (in any order, any
// case, accents or not); a group's name stays while a row under it does,
// and a second line stays with its row.
function stTableFilter(t) {
  const table = t._table;
  if (!table) return;
  const input = t.querySelector(":scope > .st-table-bar > .st-table-find");
  const words = input ? stMenuNorm(input.value).split(/\s+/).filter(Boolean) : [];
  let all = 0;
  let shown = 0;
  for (const body of table.tBodies) {
    let group = null;
    let groupOn = false;
    let rowOn = true;
    const close = () => { if (group) group.classList.toggle("st-out", words.length > 0 && !groupOn); };
    for (const tr of body.rows) {
      const cls = tr.classList;
      if (cls.contains("st-empty") || cls.contains("spacer")) continue;
      if (cls.contains("group")) {
        close();
        group = tr;
        groupOn = false;
        continue;
      }
      if (cls.contains("sub")) {
        cls.toggle("st-out", !rowOn);
        continue;
      }
      all++;
      rowOn = !words.length || stTableHas(tr, words);
      cls.toggle("st-out", !rowOn);
      if (rowOn) {
        shown++;
        groupOn = true;
      }
    }
    close();
  }
  const none = t._box.querySelector(":scope > .st-table-none");
  if (none) none.hidden = !(words.length && all && !shown);
  const count = t.querySelector(":scope > .st-table-bar > .st-table-count");
  if (count) count.textContent = stTableCountText(t, all, shown, words.length > 0);
}

function stTableHas(tr, words) {
  if (tr._stText == null) {
    let text = tr.textContent || "";
    for (let n = tr.nextElementSibling; n && n.classList.contains("sub"); n = n.nextElementSibling) text += " " + n.textContent;
    tr._stText = stMenuNorm(text);
  }
  return words.every((w) => tr._stText.includes(w));
}

// "24 rows", "6 of 24 rows"; for a list the screen cut, "400 of 15,307
// players" and "6 of the 400 shown".
function stTableCountText(t, all, shown, searching) {
  const noun = (t.dataset.noun || "row|rows").split("|");
  const word = (k) => (k === 1 ? noun[0] : noun[1] || noun[0]);
  const n = (k) => Number(k).toLocaleString("en-US");
  // A table that draws its rows in steps as it scrolls (data-held: every row
  // the screen holds; data-found: the rows that match a search, among them
  // all): the count is the screen's, not the rows drawn so far.
  if (t.dataset.held != null) {
    const held = Number(t.dataset.held);
    return t.dataset.found != null ? `${n(Number(t.dataset.found))} of ${n(held)} ${word(held)}` : `${n(held)} ${word(held)}`;
  }
  const total = t.dataset.total != null ? Number(t.dataset.total) : null;
  const cut = total != null && total > all;
  if (searching) return cut ? `${n(shown)} of the ${n(all)} shown` : `${n(shown)} of ${n(all)} ${word(all)}`;
  return cut ? `${n(all)} of ${n(total)} ${word(total)}` : `${n(all)} ${word(all)}`;
}

// Where the second and third pinned columns start, and where a two-row
// head's second row sticks.
function stTablePins(t) {
  const table = t._table;
  if (!table) return;
  const head = table.tHead;
  if (head && head.rows.length > 1) t.style.setProperty("--st-head1", head.rows[0].offsetHeight + "px");
  const panel = t.querySelector(":scope > .st-table-bar > .st-table-pan");
  if (panel) panel.hidden = !(t._box.scrollWidth > t._box.clientWidth + 2);
  const pin = Number(t.dataset.pin || 0);
  if (pin < 2) return;
  const row = [...table.rows].find((r) => r.cells.length >= pin && ![...r.cells].some((c) => c.colSpan > 1 || c.dataset.stSpan));
  if (!row) return;
  const first = row.cells[0].offsetWidth;
  t.style.setProperty("--st-pin1", first + "px");
  if (pin > 2) t.style.setProperty("--st-pin2", first + row.cells[1].offsetWidth + "px");
}

// Scrolled sideways, the pinned columns take a solid fill; scrolled down,
// the head does.
function stTableScrolled(t) {
  const b = t._box;
  t.toggleAttribute("data-sx", b.scrollLeft > 0);
  t.toggleAttribute("data-sy", b.scrollTop > 0);
  if (t._key && t.isConnected && !t._was && (b.scrollTop > 0 || b.scrollLeft > 0)) stTableScrolls.set(t._key, { top: b.scrollTop, left: b.scrollLeft });
}

// Hidden columns changed by the picker: the table keeps them (or tells the
// screen that keeps them).
function stTableSetHidden(t, hidden) {
  stTableHide(t, hidden);
  if (t.dataset.hidden != null) t.dataset.hidden = JSON.stringify(hidden);
  else {
    try {
      if (hidden.length) localStorage.setItem("st-table:" + t._key, JSON.stringify(hidden));
      else localStorage.removeItem("st-table:" + t._key);
    } catch (e) { /* a browser that keeps nothing still hides them now */ }
  }
  stTablePins(t);
  t.dispatchEvent(new CustomEvent("st-columns", { bubbles: true, detail: { key: t._key, hidden: hidden.slice() } }));
}

// ---------- the sort ----------
// A click on a column's name sorts the table by it (Cain, 2026-12-20: columns
// couldn't be sorted). Numbers sort high to low first and words A to Z; a
// second click turns it round and a third puts the rows back as the screen
// drew them. Empty cells ("—") stay at the bottom either way. A group's rows
// sort inside the group and a second line stays with its row. A cell sorts by
// its data-v when it has one, else by its words. A table whose screen sorts
// (a head with data-sort or data-pg), a table that is cut or comes in as it
// scrolls ("big") and a table drawn with `sort: false` are left alone. The
// sort is kept by the table's name while the page is open, so a table drawn
// again (a tick, a new week) comes back sorted.
const stTableSorts = new Map();
const ST_SORT_COLLATOR = typeof Intl === "object" ? new Intl.Collator(undefined, { numeric: true, sensitivity: "base" }) : null;

function stTableIsRow(tr) {
  const c = tr.classList;
  return !(c.contains("group") || c.contains("sub") || c.contains("st-empty") || c.contains("spacer"));
}

function stTableSortable(t) {
  if (t.hasAttribute("data-nosort") || t.classList.contains("big")) return false;
  const head = t._table.tHead;
  if (!head || !head.rows.length) return false;
  if (head.querySelector("[data-sort],[data-pg],[data-act],[data-go]")) return false;
  let rows = 0;
  for (const b of t._table.tBodies) for (const tr of b.rows) if (stTableIsRow(tr)) rows++;
  if (rows < 2) return false;
  if (t.dataset.total != null && Number(t.dataset.total) > rows) return false;
  return true;
}

function stTableSortWire(t) {
  t._sortCols = null;
  t._sort = null;
  if (!stTableSortable(t)) return;
  const row = t._table.tHead.rows[t._table.tHead.rows.length - 1];
  const cols = stTableColumns(t);
  let any = false;
  [...row.cells].forEach((th, i) => {
    const c = cols[i];
    if (!c || !c.name || c.span > 1 || th.classList.contains("tick") || th.querySelector("input,button,select,textarea")) return;
    c.sort = true;
    any = true;
    th.setAttribute("data-st-sort", "");
    th.tabIndex = 0;
    if (!th.title) th.title = "Click to sort";
  });
  if (!any) return;
  t._sortCols = cols;
  const was = stTableSorts.get(t._key);
  const c = was && cols.find((x) => x.sort && x.key === was.key);
  if (c) {
    t._sort = { key: c.key, step: was.step };
    stTableSortApply(t);
  }
}

// The number a cell's words are, or null: "1,240", "$2.4M", "+3.5", "62%",
// "−4", "#7".
function stTableNumber(s) {
  const m = /^([-+]?(?:\d+\.?\d*|\.\d+))(%|[kKmMbB])?$/.exec(s.replace(/[,\s$#]/g, "").replace(/[\u2212\u2013]/g, "-"));
  if (!m) return null;
  const mul = { k: 1e3, m: 1e6, b: 1e9 }[(m[2] || "").toLowerCase()] || 1;
  return Number(m[1]) * mul;
}

function stTableCellAt(tr, at) {
  let x = 0;
  for (const c of tr.cells) {
    const span = Number(c.dataset.stSpan || c.colSpan) || 1;
    if (at < x + span) return c;
    x += span;
  }
  return null;
}

// What a row sorts by in a column: { n, s } with n a number or null, or null
// for an empty cell.
function stTableSortKey(tr, at) {
  const c = stTableCellAt(tr, at);
  if (!c) return null;
  const s = String(c.dataset.v != null ? c.dataset.v : stTableWords(c)).replace(/\s+/g, " ").trim();
  if (!s || /^(?:[-\u2013\u2014\u2212\u00b7?]+|n\/a|none)$/i.test(s)) return null;
  return { n: stTableNumber(s), s };
}

// Sorts (or, with no sort set, restores) every body's rows.
function stTableSortApply(t) {
  const sort = t._sort;
  const col = sort && t._sortCols.find((c) => c.key === sort.key);
  if (col) stTableColNum(t, col);
  for (const th of t._table.tHead.rows[t._table.tHead.rows.length - 1].cells) th.removeAttribute("aria-sort");
  for (const body of t._table.tBodies) {
    // Runs of plain rows between the group rows (and the rows that stay put),
    // each row with the second lines under it.
    const units = [];
    let at = 0;
    const order = [];
    for (const tr of body.rows) {
      if (tr._stI == null) tr._stI = at++;
      if (tr.classList.contains("sub") && units.length && units[units.length - 1].tr) units[units.length - 1].subs.push(tr);
      else if (stTableIsRow(tr)) units.push({ tr, subs: [] });
      else units.push({ fixed: tr });
    }
    const runs = [];
    let run = [];
    for (const u of units) {
      if (u.fixed) { if (run.length) runs.push(run); run = []; runs.push(u); }
      else run.push(u);
    }
    if (run.length) runs.push(run);
    for (const r of runs) {
      if (r.fixed) { order.push(r.fixed); continue; }
      if (col) stTableSortRun(r, col, sort.step);
      else r.sort((a, b) => a.tr._stI - b.tr._stI);
      for (const u of r) order.push(u.tr, ...u.subs);
    }
    body.append(...order);
  }
  if (col) {
    const th = t._table.tHead.rows[t._table.tHead.rows.length - 1].cells[t._sortCols.indexOf(col)];
    if (th) th.setAttribute("aria-sort", (col.num ? sort.step === 1 : sort.step === 2) ? "descending" : "ascending");
  }
  if (t._watch) t._watch.takeRecords();
}

function stTableSortRun(run, col, step) {
  const at = col.at;
  const keys = run.map((u) => stTableSortKey(u.tr, at));
  const rows = run.map((u, i) => ({ u, k: keys[i] }));
  // A column of numbers goes high to low first, a column of words A to Z.
  const sign = (col.num ? -1 : 1) * (step === 2 ? -1 : 1);
  rows.sort((a, b) => {
    const x = a.k && (!col.num || a.k.n != null) ? a.k : null;
    const y = b.k && (!col.num || b.k.n != null) ? b.k : null;
    if (!x || !y) return x ? -1 : y ? 1 : a.u.tr._stI - b.u.tr._stI;
    const d = col.num ? x.n - y.n : ST_SORT_COLLATOR ? ST_SORT_COLLATOR.compare(x.s, y.s) : x.s < y.s ? -1 : x.s > y.s ? 1 : 0;
    return d ? sign * (d < 0 ? -1 : 1) : a.u.tr._stI - b.u.tr._stI;
  });
  run.splice(0, run.length, ...rows.map((r) => r.u));
}

// Whether a column is numbers: half or more of its filled cells are.
function stTableColNum(t, c) {
  if (c.num != null) return c.num;
  let nn = 0;
  let all = 0;
  for (const b of t._table.tBodies) {
    for (const tr of b.rows) {
      if (!stTableIsRow(tr)) continue;
      const k = stTableSortKey(tr, c.at);
      if (k) {
        all++;
        if (k.n != null) nn++;
      }
    }
  }
  c.num = all > 0 && nn * 2 >= all;
  return c.num;
}

function stTableSortClick(t, th) {
  const i = [...th.parentElement.cells].indexOf(th);
  const c = t._sortCols && t._sortCols[i];
  if (!c || !c.sort) return;
  const now = t._sort && t._sort.key === c.key ? t._sort.step : 0;
  const step = now === 0 ? 1 : now === 1 ? 2 : 0;
  t._sort = step ? { key: c.key, step } : null;
  if (step) stTableSorts.set(t._key, { key: c.key, step });
  else stTableSorts.delete(t._key);
  stTableSortApply(t);
  t.dispatchEvent(new CustomEvent("st-sort", { bubbles: true, detail: { key: t._key, column: c.key, step } }));
}

document.addEventListener("click", (ev) => {
  const th = ev.target.closest && ev.target.closest("th[data-st-sort]");
  const t = th && th.closest("st-table");
  if (t && t._sortCols) stTableSortClick(t, th);
});

document.addEventListener("keydown", (ev) => {
  if (ev.key !== "Enter" && ev.key !== " ") return;
  const th = ev.target && ev.target.matches && ev.target.matches("th[data-st-sort]") ? ev.target : null;
  const t = th && th.closest("st-table");
  if (!t || !t._sortCols) return;
  ev.preventDefault();
  stTableSortClick(t, th);
});

// ---------- the column picker ----------
// One open at a time, drawn on <body> under its button (or where the right
// click was), in the menu's look.
let stTablePickNow = null;

function stTablePickOpen(t, at) {
  stTablePickClose();
  const cols = stTableColumns(t);
  const pin = Number(t.dataset.pin || 0);
  const hidden = t._hidden || [];
  const items = cols.map((c, i) => (c.key ? `<button type="button" class="st-menu-item" data-k="${stMenuEsc(c.key)}" aria-pressed="${!hidden.includes(c.key)}"${i < pin ? ' aria-disabled="true" title="Always shown"' : ""}>${stMenuEsc(c.name)}</button>` : "")).join("");
  const list = document.createElement("div");
  list.className = "st-menu-list st-table-cols";
  list.setAttribute("role", "group");
  list.setAttribute("aria-label", "Columns");
  list.innerHTML = `<div class="st-menu-group">Columns</div><div class="st-menu-opts">${items}</div><button type="button" class="st-menu-item st-table-all"${hidden.length ? "" : " hidden"}>Show every column</button>`;
  list.style.visibility = "hidden";
  document.body.appendChild(list);
  const button = at && at.nodeType === 1 ? at : null;
  const p = { t, list, button };
  stTablePickNow = p;
  if (button) button.setAttribute("aria-expanded", "true");
  stTablePickPlace(p, at);
  list.style.visibility = "";
  const own = (ev) => ev.stopPropagation();
  for (const k of ["click", "pointerdown", "mousedown", "mouseup", "wheel", "keyup", "contextmenu"]) list.addEventListener(k, own);
  list.addEventListener("click", (ev) => {
    const b = ev.target.closest(".st-menu-item");
    if (!b || b.getAttribute("aria-disabled") === "true") return;
    const now = (t._hidden || []).slice();
    let next;
    if (b.classList.contains("st-table-all")) next = [];
    else {
      const k = b.dataset.k;
      next = now.includes(k) ? now.filter((x) => x !== k) : [...now, k];
    }
    stTableSetHidden(t, next);
    for (const it of list.querySelectorAll(".st-menu-item[data-k]")) it.setAttribute("aria-pressed", String(!next.includes(it.dataset.k)));
    list.querySelector(".st-table-all").hidden = !next.length;
  });
  p.away = (ev) => { if (!list.contains(ev.target) && ev.target !== button) stTablePickClose(); };
  p.key = (ev) => {
    if (ev.key === "Escape") {
      ev.preventDefault();
      ev.stopImmediatePropagation();
      stTablePickClose(true);
    }
  };
  p.moved = (ev) => { if (!list.contains(ev.target)) stTablePickClose(); };
  window.addEventListener("pointerdown", p.away, true);
  window.addEventListener("keydown", p.key, true);
  window.addEventListener("scroll", p.moved, true);
  window.addEventListener("resize", stTablePickShut);
  window.addEventListener("blur", stTablePickShut);
  const first = list.querySelector(".st-menu-item:not([aria-disabled])");
  if (first) first.focus({ preventScroll: true });
}

function stTablePickShut() { stTablePickClose(); }

// Under its button, or at the right click; never off screen.
function stTablePickPlace(p, at) {
  const { list } = p;
  const r = at && at.nodeType === 1 ? at.getBoundingClientRect() : { left: at.x, right: at.x, top: at.y, bottom: at.y };
  const edge = 8;
  const room = Math.max(160, Math.min(480, window.innerHeight - r.bottom - 4 - edge));
  list.style.maxHeight = room + "px";
  list.style.top = Math.max(edge, Math.min(window.innerHeight - list.offsetHeight - edge, r.bottom + 4)) + "px";
  list.style.left = Math.max(edge, Math.min(window.innerWidth - list.offsetWidth - edge, at && at.nodeType === 1 ? r.right - list.offsetWidth : r.left)) + "px";
}

function stTablePickClose(refocus) {
  const p = stTablePickNow;
  if (!p) return;
  stTablePickNow = null;
  window.removeEventListener("pointerdown", p.away, true);
  window.removeEventListener("keydown", p.key, true);
  window.removeEventListener("scroll", p.moved, true);
  window.removeEventListener("resize", stTablePickShut);
  window.removeEventListener("blur", stTablePickShut);
  p.list.remove();
  if (p.button) {
    p.button.setAttribute("aria-expanded", "false");
    if (refocus) p.button.focus({ preventScroll: true });
  }
}

document.addEventListener("click", (ev) => {
  const b = ev.target.closest && ev.target.closest(".st-table-pick");
  if (!b) return;
  const t = b.closest("st-table");
  if (!t || !t._table) return;
  ev.preventDefault();
  if (stTablePickNow && stTablePickNow.t === t) stTablePickClose();
  else stTablePickOpen(t, b);
});

// The arrows beside a wide table's tools scroll it sideways by most of its width.
document.addEventListener("click", (ev) => {
  const b = ev.target.closest && ev.target.closest(".st-table-panb");
  if (!b) return;
  const t = b.closest("st-table");
  if (!t || !t._box) return;
  ev.preventDefault();
  t._box.scrollBy({ left: Number(b.dataset.pan) * Math.max(120, t._box.clientWidth * 0.7), behavior: "smooth" });
});

// A right click on a column's name opens the picker there.
document.addEventListener("contextmenu", (ev) => {
  const th = ev.target.closest && ev.target.closest("st-table > .st-table-box > table > thead th");
  if (!th) return;
  const t = th.closest("st-table");
  if (!t || !t._table || stTableColumns(t).length < 3) return;
  ev.preventDefault();
  stTablePickOpen(t, { x: ev.clientX, y: ev.clientY });
});

document.addEventListener("input", (ev) => {
  const f = ev.target;
  if (!f.classList || !f.classList.contains("st-table-find")) return;
  const t = f.closest("st-table");
  if (!t || !t._table) return;
  if (f.value) stTableFinds.set(t._key, f.value);
  else stTableFinds.delete(t._key);
  stTableFilter(t);
});

// Escape in a search with words in it clears it.
document.addEventListener("keydown", (ev) => {
  const f = ev.target;
  if (ev.key !== "Escape" || !f.classList || !f.classList.contains("st-table-find") || !f.value) return;
  ev.preventDefault();
  ev.stopImmediatePropagation();
  f.value = "";
  f.dispatchEvent(new Event("input", { bubbles: true }));
}, true);
