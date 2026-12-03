// Showtime's parts that need a script (ui/showtime/README.md, "Menu" and
// "Tabs and switches").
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
