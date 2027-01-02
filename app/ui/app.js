// AFM's shell (section 8 topic 5, section 10 topics 1-5 and 17): one page,
// a frosted sidebar, a top bar with the clickable path you took, search,
// the date and Continue, the pinned must-answer items under it, and the
// screen. Back and forward work like a browser (buttons, ⌘[ ⌘], the
// mouse's back button and a two-finger swipe); each screen keeps its tab,
// sort, filters and scroll when you come back to it.
//
// The shared components every screen uses (tables, rich text with links,
// hover cards, the page beside, right-click actions, page heads with their
// "Go to" line, tabs, the letter, charts, reveals) are in screens/core.js,
// documented at its top. This file is the frame and the router.
"use strict";

// ---------- talking to the game ----------
// Calls still waiting on the game: the drawn heads wait while any is (faces.js).
let apiBusy = 0;
// A big action asks first (sanity check lane A1): a cut, a release, a
// trade, a signing, a hire, an offer made or pulled. Without your yes the
// game answers with its consequence (what happens, to whom, what it costs,
// whether it can be taken back), this shows the one dialog, and the call
// goes again with your yes. No is quiet: the caller's catch gets an error
// whose toast never shows (`BIG_NO`).
const BIG_NO = "\u2063";
// The latest change to your own lists, for its toast's undo (lane A1).
let apiUndo = null;
// `opts.busy` puts up the busy box with those words while the game works,
// and takes it down while its question is open (a step of the clock that
// asks first, lane T5: "Finish the day"). The caller hides it after.
async function api(cmd, args = {}, opts = {}) {
  apiBusy++;
  actPaint();
  try {
    let r;
    try {
      if (opts.busy) showBusy(opts.busy);
      r = await apiCall(cmd, args);
    } catch (e) {
      const ask = bigAsk(e);
      if (!ask) throw e;
      // The dialog waits on you, not on the game.
      apiBusy--;
      actPaint();
      if (opts.busy) hideBusy();
      let yes = false;
      try { yes = await bigSure(ask); } finally { apiBusy++; actPaint(); }
      if (!yes) throw new Error(BIG_NO);
      if (opts.busy) showBusy(opts.busy);
      r = await apiCall(cmd, { ...args, confirmed: true });
    }
    // Your own lists: the screen's own toast carries the undo, or this one does.
    if (r && r.undo) {
      const u = (apiUndo = { ...r.undo, at: Date.now() });
      setTimeout(() => { if (apiUndo === u && !u.shown) toast(u.text); }, 400);
    }
    return r;
  } finally {
    apiBusy--;
    actPaint();
  }
}

// ---------- an action's own wait (UI lane L6) ----------
// A control you press whose action asks the game (a button, a chip, a row
// or a box with an action) says that it is working: once its action has run
// for LOADING_AFTER (250 ms, so a quick one never blinks) and while the game
// works on one of its calls, it carries Showtime's `.st-acting` (dimmed,
// with a soft line moving along its foot) and aria-busy. A second press of
// it does nothing until the action ends, so a slow action is never sent
// twice. A question the action asks you (a dialog, a big action's check)
// takes the sign down while it waits on you, since the game isn't working
// then, and so does the busy box of a Continue, a holiday or a save, which
// says it for the whole window. The sign goes with the action's end, or with
// the control itself when the page draws again.
//
// Every click handler runs its action through `acting` and awaits it, and
// every action awaits (or returns) the calls it makes, its redraw included:
// an action nobody waits on can't say it is busy. That is the cause the
// lane found: most handlers ran with nobody awaiting them.
const ACTING = new Map(); // the control -> { ev, runs, late }
function acting(el, ev, run) {
  const r0 = el ? ACTING.get(el) : null;
  // A second press while the first is still at work. The same click going
  // through a second handler is the same action.
  if (r0 && r0.ev !== ev) {
    if (ev) { ev.preventDefault(); ev.stopImmediatePropagation(); }
    return Promise.resolve(undefined);
  }
  if (!el) return Promise.resolve().then(run);
  const r = r0 || { ev, runs: 0, late: false };
  if (!r0) {
    ACTING.set(el, r);
    setTimeout(() => { r.late = true; actPaint(); }, LOADING_AFTER);
  }
  r.runs++;
  let p;
  try { p = Promise.resolve(run()); } catch (e) { p = Promise.reject(e); }
  return p.finally(() => {
    if (--r.runs > 0) return;
    ACTING.delete(el);
    actSign(el, false);
  });
}
function actSign(el, on) {
  if (el.classList.contains("st-acting") === on) return;
  el.classList.toggle("st-acting", on);
  if (on) el.setAttribute("aria-busy", "true"); else el.removeAttribute("aria-busy");
}
function actPaint() {
  if (!ACTING.size) return;
  const working = apiBusy > 0 && !document.getElementById("busy");
  for (const [el, r] of ACTING) actSign(el, working && r.late && el.isConnected);
}
// A menu's change (st-menu and the other `change` handlers that ask the game)
// has no handler anybody awaits, so it shows the sign for as long as the game
// works on a call that its handlers started: wait one tick for them to ask,
// then until no call is in flight.
document.addEventListener("change", (ev) => {
  const t = ev.target instanceof Element ? (ev.target.closest("st-menu") || ev.target) : null;
  if (!t) return;
  acting(t, ev, async () => {
    await new Promise((r) => setTimeout(r, 0));
    while (apiBusy > 0) await new Promise((r) => setTimeout(r, 50));
  });
}, true);
async function apiCall(cmd, args) {
  if (window.__TAURI__ && window.__TAURI__.core) {
    // The Mac app rejects with the game's message as a plain string.
    try { return await window.__TAURI__.core.invoke("call", { cmd, args }); } catch (e) {
      const m = e && e.message ? e.message : String(e);
      if (m.startsWith(GAME_STOPPED)) gameStopped(m);
      throw callError(m, "game");
    }
  }
  // The browser build: a server that stopped, or an answer that isn't the
  // game's, says so in words, not as the browser's "Failed to fetch".
  let j;
  try {
    const r = await fetch("/api/" + cmd, { method: "POST", body: JSON.stringify(args) });
    j = await r.json();
  } catch (e) {
    throw callError("The game isn't answering: the page lost its line to it (is afm_play still running?).", "link");
  }
  if (j.err !== undefined) throw callError(j.err, "game");
  return j.ok;
}
// The game ran in its own process and that process stopped on an error (the
// app starts a fresh one, with no world open): the window stays up, says so
// and goes to the start page, where your last save and your autosave wait on
// the Load page (fresh load, `host.rs`). Said once for a burst of calls.
const GAME_STOPPED = "The game stopped on an error.";
let gameStoppedAt = 0;
function gameStopped(m) {
  if (Date.now() - gameStoppedAt < 3000) return;
  gameStoppedAt = Date.now();
  S.status = null;
  S.back = []; S.fwd = [];
  if (typeof PG !== "undefined") PG.loaded = null;
  go("start", {}, { push: false, root: true });
  toast(plain(m));
}
// A failed call says where it failed (sanity check seed 402, K5): `from`
// "game" is the game's own answer, "link" the line to it. A screen's own
// bug carries neither, so a page that fails can say which it was
// (`pageFailed`), and an action nobody caught still says why (below).
function callError(m, from) {
  const e = new Error(plain(m));
  e.from = from;
  return e;
}
// An action whose call failed with nothing to catch it (a click handler
// without a catch) said nothing at all: the game's answer still shows, in a
// toast. A screen's own slip stays in the console.
window.addEventListener("unhandledrejection", (ev) => {
  const e = ev.reason;
  if (!e || !e.from) return;
  ev.preventDefault();
  toast(e.message);
});
// The game's question, when its answer is one (`big::refusal`).
function bigAsk(e) {
  const m = e && e.message;
  if (!m || m[0] !== "{" || !m.includes('"confirm"')) return null;
  try { return JSON.parse(m).confirm || null; } catch (_) { return null; }
}
function bigSure(c) {
  const line = (t) => (t ? `<small class="sub">${esc(t)}</small>` : "");
  // The promises it would break, each by name (custom promises PW1).
  const word = (c.word || []).map((t) => `<small class="sub word">${esc(t)}</small>`).join("");
  const { f, answer } = dialog(`<b>${esc(c.title)}</b>${line(c.what)}${line(c.cost)}${word}${line(c.back)}`, c.ok || "Go on", () => true);
  f.querySelector("[type=submit]").focus();
  return answer.then((v) => v === true);
}
// The system's file errors in plain words.
function plain(m) {
  return String(m)
    .replace(/No such file or directory \(os error 2\)/, "there is no file or folder at that path")
    .replace(/Permission denied \(os error 13\)/, "AFM isn't allowed to read it (check the file's permissions)")
    .replace(/No space left on device \(os error 28\)/, "the disk is full");
}

// ---------- small helpers ----------
const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
// A person's surname, past any Jr. or III: the one read every screen uses.
const surname = (name) => {
  const w = String(name || "").split(" ").filter(Boolean);
  while (w.length > 1 && /^(jr|sr|ii|iii|iv|v)\.?$/i.test(w[w.length - 1])) w.pop();
  return w.pop() || "";
};
// He, she or they for a person the game sends: the one read every screen
// uses, as the game's own words do (`pronoun::of`). A person's object
// carries `she` (a woman) or `they` (a family spoken of as one, his
// parents); a screen writes `${pronoun(p).he}` where it wrote "he".
const PRONOUN_HE = { he: "he", him: "him", his: "his", He: "He", His: "His", hes: "he's", Hes: "He's", man: "man", s: "s" };
const PRONOUN_SHE = { he: "she", him: "her", his: "her", He: "She", His: "Her", hes: "she's", Hes: "She's", man: "woman", s: "s" };
const PRONOUN_THEY = { he: "they", him: "them", his: "their", He: "They", His: "Their", hes: "they're", Hes: "They're", man: "people", s: "" };
const pronoun = (x) => (x && x.they ? PRONOUN_THEY : x && x.she ? PRONOUN_SHE : PRONOUN_HE);
// The most toasts on screen at once: the oldest goes first (4 is proposed,
// not confirmed).
const TOASTS_MAX = 4;
function toast(text, open) {
  // A big action you said no to leaves no word (lane A1).
  if (String(text ?? "").includes(BIG_NO)) return;
  // A name ending "Jr." closes its own sentence.
  const words = String(text).replace(/\b(Jr|Sr)\.\./g, "$1.");
  const box = $("#toasts");
  // The same words show once (sanity check seed 402: five presses of one
  // button stacked five copies). The newest takes the old one's place, with
  // its own time on screen, its own click and its own undo.
  for (const old of box.querySelectorAll(".st-toast")) if (old.dataset.words === words) old.remove();
  const t = document.createElement("div");
  t.className = "st-toast";
  t.dataset.words = words;
  t.textContent = words;
  // A stop for a decision opens its desk on a click (minor bug 69).
  if (open && open.go) {
    t.classList.add("click");
    t.title = "Open it";
    t.onclick = () => { t.remove(); go(open.go, open.args || {}); };
  }
  // The latest change to your own lists takes back on a click (lane A1):
  // nothing happened in the world, so it can be undone.
  const u = !(open && open.go) && apiUndo && !apiUndo.shown && Date.now() - apiUndo.at < 2000 ? apiUndo : null;
  if (u) {
    u.shown = true;
    t.classList.add("click");
    t.title = "Undo";
    t.textContent += " Undo";
    t.onclick = async () => {
      t.remove();
      try { toast((await api("undo", { token: u.token })).text); } catch (e) { toast(e.message); }
      if (typeof peekForget === "function") peekForget();
      refresh();
    };
  }
  box.appendChild(t);
  const all = box.querySelectorAll(".st-toast");
  for (let i = 0; i < all.length - TOASTS_MAX; i++) all[i].remove();
  // A long answer (a player's first word on your money, N1) stays long
  // enough to read.
  setTimeout(() => t.remove(), open && open.go ? 8000 : Math.min(12000, Math.max(4200, String(text).length * 55)));
}
function setColors(c) {
  if (!c) return;
  // A page drawn in the panel beside the screen never re-lights the screen.
  if (S.besideDrawing) return;
  document.documentElement.style.setProperty("--accent", c[0]);
  document.documentElement.style.setProperty("--accent-2", c[1] || c[0]);
}
function initials(name) {
  return String(name || "").split(/\s+/).filter((w) => /^[A-Z]/.test(w)).slice(0, 3).map((w) => w[0]).join("");
}
function mark(team, size) {
  // A logo from an installed pack takes the drawn mark's place (screens/logos.js).
  const lg = typeof logoFor === "function" ? logoFor(team) : null;
  if (lg) return logoMark(lg, team, size);
  const c = team && team.colors ? team.colors : ["#444", "#222"];
  return `<span class="st-mark" style="background:${c[0]};${size ? `--s:${size}px;` : ""}box-shadow:inset 0 0 0 2px ${c[1]}55">${esc(initials(team && team.name))}</span>`;
}
function teamLink(t, text) {
  if (!t) return "";
  return `<a class="link" data-go="team" data-kind="${t.ref.kind}" data-id="${t.ref.id}">${esc(text ?? t.name)}</a>`;
}
function playerLink(id, name, tab) {
  // Someone who left football and the world no longer keeps: his name only.
  if (id == null) return esc(name);
  return `<a class="link name" data-go="player" data-id="${id}"${tab ? ` data-tab="${esc(tab)}"` : ""}>${esc(name)}</a>`;
}
function coachLink(id, name) {
  return id == null ? esc(name) : `<a class="link name" data-go="coach" data-id="${id}">${esc(name)}</a>`;
}
// The rating colour: white low, red high (screens topic 4).
function rateColor(v) {
  const t = Math.max(0, Math.min(1, (v - 35) / 55));
  const a = [244, 239, 233], b = [200, 16, 46];
  const c = a.map((x, i) => Math.round(x + (b[i] - x) * t));
  return `rgb(${c[0]},${c[1]},${c[2]})`;
}
// One end of a read: ratings have no 99 wall under the hood, but screens
// keep 1-99 (Cain 2026-11-15): the game sends an end past 99 as 100,
// written "99+" (`reads::SHOWN_TOP`).
function rnum(v) {
  return v >= 100 ? "99+" : v;
}
function rpair(r) {
  return `${rnum(r[0])}-${rnum(r[1])}`;
}
// A staff read as a bar spanning low to high, with the numbers (topic 4).
// `who` names whose read it is for the hover. `ctx` says whose rating it
// is, so the range explains itself on hover against his level (update 2,
// RR1-RR3; screens/ratings.js): { p: player id, k: "ovr", "at:QB" or an
// attribute key } or { s: staff key, k: rating key }. `own: true` marks your
// own read (yourRange), which opens the same card titled "Your read".
function range(r, who, ctx) {
  const [ta, tv] = truthIn(ctx);
  if (!r) return `<span class="rg ns${tv ? " truth-on" : ""}" title="Nobody on your staff has seen this"${ta}><span class="t"></span><b>Not seen</b>${tv}</span>`;
  const [lo, hi] = r;
  const m = (lo + hi) / 2;
  const card = rrAttrs(ctx, lo, hi);
  const tip = `Your staff's read: ${rnum(lo)} to ${rnum(hi)}${who ? ` · ${who}` : ""}. A narrow bar is a sure read; a wide one says your staff isn't sure.`;
  return `<span class="rg${card ? " rr-on" : ""}${tv ? " truth-on" : ""}"${card || ` title="${esc(tip)}"`}${ta}><span class="t"><i style="left:${lo}%;width:${Math.max(2, hi - lo)}%;background:${rateColor(m)}"></i></span><b>${rpair(r)}</b>${tv}</span>`;
}
// Your own read beside your staff's (lane 7, SK23): your own looks only,
// or a first impression from what reached your desk until you have seen
// him yourself. `looks`: your own looks (0 a first impression; left out on
// a table, where the tip stays general).
function yourRange(r, looks, ctx) {
  const [ta, tv] = truthIn(ctx);
  if (!r) return `<span class="rg ns l7-yours${tv ? " truth-on" : ""}" title="You have no read of your own on him"${ta}><span class="t"></span><b>-</b>${tv}</span>`;
  const [lo, hi] = r;
  const [a, b] = [rnum(lo), rnum(hi)];
  const tip = looks == null ? `Your own read: ${a} to ${b}, from your own looks or your first impression.` : looks ? `Your own read: ${a} to ${b}, from ${looks} look${looks === 1 ? "" : "s"} of your own.` : `Your first impression: ${a} to ${b}. You haven't seen him yourself yet, so it can be well off.`;
  const card = rrAttrs(ctx && { ...ctx, own: true }, lo, hi);
  return `<span class="rg l7-yours${looks === 0 ? " l7-first" : ""}${card ? " rr-on" : ""}${tv ? " truth-on" : ""}"${card || ` title="${esc(tip)}"`}${ta}><span class="t"><i style="left:${lo}%;width:${Math.max(2, hi - lo)}%"></i></span><b>${rpair(r)}</b>${tv}</span>`;
}
// Own potential (Cain 2026-11-13): a potential word is your own read from
// your first own look of him, your staff's before; your staff's line
// stays beside yours. `pot` is the game's potential words (whose, yours,
// staff), or a list row's read (whose, staff_role, staff_sure).
function potMine(pot) {
  return !!(pot && pot.whose === "yours");
}
function potStaffText(pot) {
  if (!potMine(pot)) return "";
  if (pot.staff) return `Your staff: ${pot.staff.tier}, ${pot.staff.sure}`;
  if (pot.staff_role) return `Your staff: ${pot.staff_role}${pot.staff_sure ? `, ${pot.staff_sure}` : ""}`;
  return "Your staff has no read of their own";
}
function potTag(pot) {
  return potMine(pot) ? ` <span class="pot-yours" title="${esc(potStaffText(pot))}">yours</span>` : "";
}
// His level rating where it stands (sanity check O3): "89 among seniors",
// "73 among FBS players". It is his place on his group's 1-99 scale, not
// his rating, so it never shows without its words: every screen draws the
// game's `level_rating` ({ n, words }) here. `id` puts the hover on it (H3,
// help_level: what it is, and that lists show the same read as a range);
// leave it out on a kept season's, since the hover reads today's. `big`:
// the read card's large number with its words under it; else `tag` and
// `cls` wrap "89 among seniors" in one line.
function standing(lv, id, o = {}) {
  if (!lv) return "";
  const h3 = id != null ? ` data-h3="${id}" tabindex="0"` : "";
  if (o.big) return `<div class="lvl"${h3}><b>${Number(lv.n)}</b><small>${esc(lv.words)}</small></div>`;
  const tag = o.tag || "span";
  return `<${tag}${o.cls ? ` class="${o.cls}"` : ""}${h3}>${Number(lv.n)} ${esc(lv.words)}</${tag}>`;
}
// The hover card's address on a range: whose rating, which one, the range.
function rrAttrs(ctx, lo, hi) {
  if (!ctx || (ctx.p == null && ctx.s == null) || ctx.card === false) return "";
  const w = ctx.p != null ? `p:${ctx.p}` : `s:${ctx.s}`;
  return ` data-rr="${esc(w)}" data-rrk="${esc(ctx.k || "ovr")}" data-lo="${lo}" data-hi="${hi}"${ctx.own ? ' data-own="1"' : ""} tabindex="0"`;
}
// ---------- the truth switch (sandbox) ----------
// Cain, 2026-12-13: one switch turns every read of a player into the truth
// and its confirmed limits, and back, with no lag. While the sandbox's
// truth switch is lifted (S.status.truth_switch), every range that knows whose it
// is (ctx {p, k}) carries the truth beside the read: drawn at once when the
// day's truth of him is kept here, else filled in a moment after the screen
// draws (truthFill, one `sandbox_truth` call for every player on screen).
// The Truth switch (truthToggle) only flips the class `truth` on the body,
// so nothing is asked again: `truth-only` shows only in truth, and a range or
// a swap (`truthSwap`) with its truth (`truth-on`) shows the truth in place
// of the read. Whether it shows is kept on this computer (truthShown).
const TRUTH = { day: null, of: new Map(), asking: new Set() };
const truthOn = () => !!(S.status && S.status.truth_switch);
let truthShown = (() => { try { return localStorage.getItem("afm.truth") === "1"; } catch { return false; } })();
function truthPaint() {
  if (document.body) document.body.classList.toggle("truth", truthOn() && truthShown);
  for (const el of document.querySelectorAll(".truth-flip")) el.setAttribute("aria-pressed", String(truthOn() && truthShown));
}
// The kept truths are the day's: ratings grow day by day.
function truthFresh() {
  const d = S.status ? `${S.status.today}|${S.status.clock}` : null;
  if (d !== TRUTH.day) { TRUTH.day = d; TRUTH.of.clear(); }
}
// What a key reads of his truth: "ovr" his overall now and his potential,
// "at:QB" the same at a position, "pot" his potential alone, "tend:3" a
// tendency, else an attribute now, its ceiling and its limit. `whole`: an
// overall, whose ceiling is his potential.
function truthOf(t, k) {
  if (!t) return null;
  if (k === "ovr") return { now: t.ovr, ceil: t.pot, whole: true };
  if (k === "pot") return { pot: t.pot };
  if (k.startsWith("at:")) { const x = t.at[k.slice(3)]; return x ? { now: x[0], ceil: x[1], whole: true } : null; }
  if (k.startsWith("tend:")) { const x = t.tend[k.slice(5)]; return x == null ? null : { now: x }; }
  const a = t.a[k];
  return a ? { now: a[0], ceil: a[1], lim: a[2] } : null;
}
// The truth's own bar and number, in place of a read's: a mark where he is,
// a faint run to his ceiling and a tick at his limit. `mode`: "rg" a
// range's bar and number, "bar" the bar alone (the Attributes tab's track),
// "num" the number alone.
function truthHtml(v, mode) {
  const n = (x) => rnum(Math.round(x));
  if (v.pot != null) return `<b class="truth-v truth-only" title="His potential: his overall at his position if every skill reached its ceiling (sandbox)">Potential ${n(v.pot)}</b>`;
  const pc = (x) => Math.max(0, Math.min(100, x));
  const up = v.ceil != null && v.ceil > v.now + 0.5;
  const lim = v.lim != null && v.lim > (v.ceil ?? v.now) + 0.5;
  // Each number in plain words (Cain 2026-12-14: what the ceiling is).
  const tip = `True (sandbox): ${n(v.now)} today.${v.ceil != null ? (v.whole ? ` Potential ${n(v.ceil)}: his overall if every skill reached its ceiling.` : ` Ceiling ${n(v.ceil)}: the most it can grow to as things stand.`) : ""}${v.lim != null ? ` Limit ${n(v.lim)}: the most his body and makeup could ever allow; coaching, a project or a breakout raises the ceiling toward it.` : ""}`;
  // The Attributes tab's track draws its own marks (attrs.css, at-t*).
  const c = mode === "bar" ? "at-t" : "truth-";
  const marks = `${up ? `<i class="${c}c truth-only" style="left:${pc(v.now)}%;width:${pc(v.ceil) - pc(v.now)}%"></i>` : ""}<i class="${c}n truth-only" style="left:${Math.max(0, pc(v.now) - 1)}%;background:${rateColor(v.now)}"></i>${lim ? `<i class="${c}l truth-only" style="left:${pc(v.lim)}%"></i>` : ""}`;
  if (mode === "bar") return `<i class="at-tf truth-only" style="width:${pc(v.now)}%"></i>${marks}`;
  const num = `<b class="truth-v truth-only" title="${esc(tip)}">${n(v.now)}${up ? `<small>→${n(v.ceil)}</small>` : ""}${lim ? `<small class="truth-lim">|${n(v.lim)}</small>` : ""}</b>`;
  return mode === "rg" ? `<span class="t truth-only">${marks}</span>${num}` : num;
}
// A range's truth: its attributes, and its truth when the day's is kept.
function truthIn(ctx) {
  if (!ctx || ctx.p == null || ctx.s != null || !truthOn()) return ["", ""];
  truthFresh();
  const k = ctx.k || "ovr";
  const t = TRUTH.of.get(Number(ctx.p));
  const a = ` data-tp="${esc(ctx.p)}" data-tk="${esc(k)}"`;
  const m = ctx.mode ? ` data-tm="${ctx.mode}"` : "";
  if (t === undefined) return [a + m, ""];
  const v = truthOf(t, k);
  return [`${a}${m} data-tf="1"`, v ? truthHtml(v, ctx.mode || "rg") : ""];
}
// Words of a read (his potential, his size) that the truth replaces: the
// read in its place, swapped for his truth under `k` once it is kept.
function truthSwap(html, id, k) {
  const [a, tv] = truthIn({ p: id, k, mode: "num" });
  return a ? `<span class="truth-swap${tv ? " truth-on" : ""}"${a}><span class="truth-read">${html}</span>${tv}</span>` : html;
}
// Every range on screen still without its truth: the players not kept yet
// in one call, then each range filled.
async function truthFill() {
  if (!truthOn()) return;
  truthFresh();
  const open = () => [...document.querySelectorAll("[data-tp]:not([data-tf])")];
  const need = [...new Set(open().map((e) => Number(e.dataset.tp)))].filter((id) => !TRUTH.of.has(id) && !TRUTH.asking.has(id));
  if (need.length) {
    need.forEach((id) => TRUTH.asking.add(id));
    const day = TRUTH.day;
    try {
      const r = await apiCall("sandbox_truth", { ids: need });
      if (day === TRUTH.day) for (const id of need) TRUTH.of.set(id, (r && r[id]) || null);
    } catch (e) {
      console.error(e);
    } finally {
      need.forEach((id) => TRUTH.asking.delete(id));
    }
  }
  for (const el of open()) {
    const id = Number(el.dataset.tp);
    if (!TRUTH.of.has(id)) continue;
    el.dataset.tf = "1";
    const v = truthOf(TRUTH.of.get(id), el.dataset.tk);
    if (!v) continue;
    el.classList.add("truth-on");
    el.insertAdjacentHTML("beforeend", truthHtml(v, el.dataset.tm || "rg"));
  }
}
// A screen drawn, or part of one: its ranges get their truth.
let truthQueued = false;
function truthSoon() {
  if (truthQueued || !truthOn()) return;
  truthQueued = true;
  requestAnimationFrame(() => { truthQueued = false; truthFill(); });
}
new MutationObserver(truthSoon).observe(document.documentElement, { childList: true, subtree: true });
// What the truth shows beside exact ratings, short and in full: in an open
// career the forecast, since what coaches teach has no ceiling there and no
// knack or aptitude counts.
const truthMeans = () => (S.status && S.status.open_development ? [" and his forecast", "his forecast, his bloom and grown size"] : [", ceilings and limits", "his ceilings and limits, his knacks, aptitude, bloom and grown size"]);
// The Truth switch, on the player page and beside the sidebar's Sandbox
// badge. The first time, with the sandbox's switch down, it asks, lifts it
// (marking the career as a sandbox career) and draws the page again; after
// that a click only flips what shows.
function truthToggle(cls) {
  const on = truthOn() && truthShown;
  return stToggle(`class="truth-flip ${cls || ""}" data-act="truthflip" title="Show every player as he really is: true ratings${truthMeans()[0]} (sandbox)"`, on, "Truth");
}
async function truthFlip() {
  if (!truthOn()) {
    if (!(await sure("See the truth?", `Every read of a player shows the truth: exact ratings, ${truthMeans()[1]}. It lifts the sandbox's See the truth switch, so this career is marked as a sandbox career, on its saves too, even after you turn it off. The world and the AI never see it.`, "Show the truth"))) return;
    try {
      const r = await api("sandbox_switch", { key: "truth", on: true });
      if (S.status) { S.status.sandbox = r.on; S.status.truth_switch = r.truth_switch; }
    } catch (e) { toast(e.message); return; }
    truthShown = true;
  } else truthShown = !truthShown;
  try { localStorage.setItem("afm.truth", truthShown ? "1" : "0"); } catch {}
  truthPaint();
  // Lifted just now: the screen draws again with the truth beside its reads.
  if (truthShown && !document.querySelector("[data-tp]")) render();
}
// "minorInjury" -> "minor injury"
const words = (s) => String(s).replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase();
const mid = (r) => (r ? (r[0] + r[1]) / 2 : -1);
// 6'4 5/8" -> 76.625, for sorting by height.
function inches(t) {
  const m = String(t || "").match(/(\d+)'\s*(\d+)?(?:\s+(\d+)\/(\d+))?/);
  return m ? Number(m[1]) * 12 + Number(m[2] || 0) + (m[3] ? Number(m[3]) / Number(m[4]) : 0) : null;
}
// His class as a row shows it, in red once he has no college eligibility
// left (`spent` from the game; Cain 2026-12-12). `text` stands in for the
// row's own class words ("Redshirt senior" on a card).
function clsOf(r, text) {
  const t = esc(text ?? r.class ?? r.cls ?? "");
  return r && r.spent ? `<span class="spent" title="No eligibility left">${t}</span>` : t;
}
// Fr < So < Jr < Sr (a redshirt half a year on); Rookie < 1 yrs < 2 yrs.
function classRank(c) {
  const t = String(c || "");
  const k = { Fr: 1, So: 2, Jr: 3, Sr: 4 }[t.replace("RS ", "")];
  if (k) return k + (t.startsWith("RS ") ? 0.5 : 0);
  if (t === "Rookie") return 0;
  const y = t.match(/^(\d+) yrs?$/);
  return y ? Number(y[1]) : null;
}
// A number for a table cell: whole numbers as they are, shares of a tackle
// or a sack to one decimal.
const num = (v) => (typeof v === "number" && !Number.isInteger(v) ? v.toFixed(1) : v);

// ---------- per-viewer settings (topic 15): kept in this browser ----------
const prefs = (() => {
  let p = {};
  try { p = JSON.parse(localStorage.getItem("afm.prefs") || "{}") || {}; } catch (e) { p = {}; }
  return p;
})();
function savePrefs() {
  try { localStorage.setItem("afm.prefs", JSON.stringify(prefs)); } catch (e) { /* private window: kept for this session */ }
}
function applyPrefs() {
  const h = document.documentElement;
  h.dataset.theme = prefs.theme === "light" ? "light" : "";
  const z = Math.max(0.9, Math.min(1.3, Number(prefs.textSize) || 1));
  h.style.setProperty("--zoom", String(z));
  document.body && (document.body.style.zoom = z === 1 ? "" : String(z));
  const reduce = prefs.motion === "reduce" || (prefs.motion !== "full" && window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches);
  h.classList.toggle("calm", !!reduce);
}

// ---------- state ----------
const S = {
  status: null,
  route: { screen: "start", args: {} },
  back: [],
  fwd: [],
  keep: {}, // per-screen sort, filters, tabs
  busy: false,
  notesOpen: false,
  // The game day of your last save or load this session (null: never saved).
  savedOn: null,
  // Each render's number: a slow screen that finishes after a newer one
  // never draws over it.
  drawn: 0,
  // The route whose page is on screen, drawn whole (null after a failure):
  // a render of another route is a page you opened, which shows it is
  // loading; a render of this one draws the page you are on again (K5).
  shown: null,
  // What the screen being drawn calls itself, for the path (L7).
  title: null,
  // The page shown beside the screen (L6): {screen, args} or null.
  beside: null,
  besideDrawing: false,
};
const keep = (k, d) => (S.keep[k] ??= d);

// The opening, load and new-career pages sit outside a career: back and forward move
// between the career's screens only, so they never lead out of it.
const outside = (r) => r.screen === "start" || r.screen === "setup" || r.screen === "load" || r.screen === "whatsnew";
// The NFL desk's cap sheet holds every contract by year, so at the NFL a
// link to the old Contracts table (a calendar line, search, an older
// screen) opens the cap sheet instead.
// At the NFL the head coach's Contracts is his Cap sheet; an assistant
// keeps the read-only Contracts table, whichever link he followed.
// Out of work your Home is the job market, so a link to the job market
// opens Home, the sidebar's first line (lane N5).
function screenFor(screen) {
  if (screen === "market" && seatKind() === "out" && S.status && S.status.you) return "home";
  if (seatKind() !== "nfl" || !screens.fo_cap) return screen;
  const head = typeof foIsHead !== "function" || foIsHead();
  if (screen === "contracts" && head) return "fo_cap";
  if (screen === "fo_cap" && !head) return "contracts";
  return screen;
}
// go(screen, args, push) keeps its old third argument (false: don't add to
// history); an object can say {root: true} for a sidebar click, which
// starts a new path in the breadcrumb.
function go(screen, args = {}, opt = true) {
  screen = screenFor(screen);
  const o = typeof opt === "object" ? opt : { push: opt };
  const push = o.push !== false;
  if (push && !(outside(S.route) && !outside({ screen }))) {
    S.back.push({ ...S.route, scroll: $(".view") ? $(".view").scrollTop : 0 });
    if (S.back.length > 120) S.back.shift();
    S.fwd = [];
  }
  S.route = { screen, args, root: !!o.root };
  // A click in the sidebar (or a career opened) starts it short again.
  if (o.root) navRoot();
  render();
}
// Into a career (taken, loaded or resumed): its history starts here.
function enterCareer() {
  S.back = [];
  S.fwd = [];
  // Another career's stop card is not this one's (screens/daystop.js).
  S.stopCard = null;
  S.lastStop = null;
  go("home", {}, { push: false, root: true });
  // This world's logos from an installed pack; the screen is drawn again
  // with them once they are known.
  if (typeof logosLoad === "function") logosLoad().then((on) => { if (on) render(); });
  // "Previously" (storylines): where your stories stood when a saved
  // career opens, once a world day.
  if (S.savedOn && typeof slPrevious === "function") slPrevious();
}
function goBack() {
  if (!S.back.length) return;
  S.fwd.push({ ...S.route, scroll: $(".view") ? $(".view").scrollTop : 0 });
  S.route = S.back.pop();
  render(S.route.scroll);
}
function goFwd() {
  if (!S.fwd.length) return;
  S.back.push({ ...S.route, scroll: $(".view") ? $(".view").scrollTop : 0 });
  S.route = S.fwd.pop();
  render(S.route.scroll);
}
// Back several steps at once (a breadcrumb click).
function goBackTo(n) {
  if (n <= 0) return;
  let r = S.route;
  for (let i = 0; i < n && S.back.length; i++) {
    S.fwd.push({ ...r, scroll: i === 0 && $(".view") ? $(".view").scrollTop : r.scroll });
    r = S.back.pop();
  }
  S.route = r;
  render(r.scroll);
}
// A screen that hands its page to another screen (an old key, a seat's own
// screen, a host's tab): redirect(from, to, args) draws `to` and moves the
// route being drawn (the page beside's while it draws) from `from` to it,
// in place, so a sidebar click stays the start of the path and back leads
// where it did. A screen drawn inside another one leaves the route be.
// Every hand-over goes through here: two screens that built a new route
// lost the sidebar click, and the path read "The hunt › Squad · Draft"
// after a click on Draft outlook (sanity check seed 402, N4).
function moveRoute(from, to, args = {}) {
  const r = S.besideDrawing ? S.beside : S.route;
  if (r && r.screen === from) { r.screen = to; r.args = args; }
}
function redirect(from, to, args = {}) {
  moveRoute(from, to, args);
  return screens[to](args);
}
// A screen names itself for the path: title("Jalen Carter", "Development").
// A part that repeats the name adds nothing ("The meeting at the map", not
// "The meeting at the map · The meeting at the map", N4).
function title(t, sub) {
  const same = String(sub ?? "").trim().toLowerCase() === String(t ?? "").trim().toLowerCase();
  S.title = sub && !same ? `${t} · ${sub}` : t;
}

// ---------- icons ----------
const I = {
  home: '<path d="M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1z"/>',
  inbox: '<path d="M3 13l3-8h12l3 8v6a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z M3 13h5l1 3h6l1-3h5"/>',
  cal: '<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>',
  squad: '<circle cx="9" cy="8" r="3.5"/><path d="M2.5 20c.8-4 3.4-6 6.5-6s5.7 2 6.5 6"/><circle cx="17" cy="9" r="2.6"/><path d="M16 14c2.8 0 4.8 1.6 5.5 5"/>',
  depth: '<path d="M4 6h16M4 12h11M4 18h7"/>',
  sched: '<path d="M4 4h16v16H4z M4 9h16 M9 4v16"/>',
  table: '<path d="M4 5h16M4 10h16M4 15h16M4 20h16"/>',
  staff: '<circle cx="12" cy="7" r="3.5"/><path d="M5 21c.8-4.5 3.6-7 7-7s6.2 2.5 7 7"/>',
  game: '<ellipse cx="12" cy="12" rx="9" ry="5.5" transform="rotate(-35 12 12)"/><path d="M9.5 14.5l5-5M10.5 11l2.5 2.5"/>',
  news: '<path d="M4 5h13v14H5a1 1 0 0 1-1-1z M17 8h3v10a1 1 0 0 1-1 1h-2 M7 9h7M7 13h7M7 16h4"/>',
  you: '<circle cx="12" cy="8" r="4"/><path d="M4 21c1-5 4.2-7.5 8-7.5s7 2.5 8 7.5"/>',
  save: '<path d="M5 3h11l3 3v15H5z M8 3v6h8V3 M8 21v-7h8v7"/>',
  bug: '<rect x="7" y="7" width="10" height="13" rx="5"/><path d="M12 7V4M9 4.5l1.5 2.5M15 4.5L13.5 7M4 12h3M17 12h3M4 18l3-1.5M20 18l-3-1.5"/>',
  back: '<path d="M15 5l-7 7 7 7"/>',
  fwd: '<path d="M9 5l7 7-7 7"/>',
  ffwd: '<path d="M4 6l6 6-6 6M12 6l6 6-6 6"/>',
  stop: '<rect x="6" y="6" width="12" height="12" rx="1.5"/>',
  team: '<path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7z"/>',
  recruit: '<path d="M4 20V6l8-3 8 3v14M9 20v-6h6v6M8 9h.01M16 9h.01"/>',
  money: '<rect x="3" y="6" width="18" height="12" rx="2"/><circle cx="12" cy="12" r="2.5"/><path d="M6 9v6M18 9v6"/>',
  train: '<path d="M3 10v4M6 7v10M18 7v10M21 10v4M6 12h12"/>',
  menu: '<path d="M4 6h16M4 12h16M4 18h16"/>',
  theme: '<circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 0 0 16z" fill="currentColor"/>',
  star: '<path d="M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.7-5.2 2.7 1-5.8-4.3-4.1 5.9-.9z"/>',
  list: '<path d="M8 6h12M8 12h12M8 18h12"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/>',
  trophy: '<path d="M8 4h8v5a4 4 0 0 1-8 0z M8 6H5a3 3 0 0 0 3 4 M16 6h3a3 3 0 0 1-3 4 M12 13v4 M8 20h8 M9 17h6"/>',
  history: '<path d="M4 12a8 8 0 1 0 2.4-5.7"/><path d="M4 4v4h4M12 8v4l3 2"/>',
  gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2.5v3M12 18.5v3M4.2 5.6l2.1 2.1M17.7 16.3l2.1 2.1M2.5 12h3M18.5 12h3M4.2 18.4l2.1-2.1M17.7 7.7l2.1-2.1"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>',
  note: '<path d="M5 3h10l4 4v14H5z M15 3v4h4 M8 11h8M8 15h8M8 19h5"/>',
  notebook: '<path d="M6 3h11a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6z M6 3v18 M10 8h6M10 12h6"/>',
  leader: '<path d="M4 20V10M10 20V4M16 20v-8M22 20H2"/>',
  bracket: '<path d="M3 5h5v4h4 M3 13h5V9 M3 15h5v4h4 M3 23h5v-4 M12 7v14 M12 14h9"/>',
  fold: '<path d="M8 10l4 4 4-4"/>',
};
const icon = (k) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${I[k] || ""}</svg>`;
// The same icon drawn solid, for a switch that is on (the star on "On my players").
const iconOn = (k) => `<svg viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${I[k] || ""}</svg>`;

// ---------- your seat ----------
// The kind of team you coach: "college", "nfl", "hs" or "other" (a club in
// another league), or "out": out of work, with no team (and before a
// career opens). Out of work is a seat of its own (lane N5): the sidebar
// (nav.js) and the tabs over a page (hosts.js) show each seat its own.
function seatKind() {
  const me = S.status && S.status.mine;
  return me ? me.ref.kind : "out";
}
// The level you coach at, with a team or without one: "college", "nfl",
// "hs" or "other". Out of work it is the level you are looking for work
// at; the Data pages open on it.
function seatLevel() {
  const st = S.status;
  return (st && st.mine && st.mine.ref.kind) || (st && st.seat && st.seat.level) || "college";
}

// ---------- the frame ----------
function frame(content, crumb) {
  const st = S.status || {};
  const me = st.mine;
  const next = st.next && st.next[0];
  return `<div class="frame">
    <aside class="side">
      <div class="brand">${me ? mark(me) : '<span class="st-mark">AFM</span>'}<div><b>${esc(me ? me.name : "AFM")}</b><small>${esc(st.you ? "Coach " + st.you : "American Football Manager")}</small>${st.sandbox ? '<button class="st-pill gold sbx-badge" data-nav="settings" title="Sandbox mode is on: your own limits are lifted (Settings)">Sandbox</button>' : ""}${st.editor ? '<button class="st-pill gold sbx-badge" data-nav="settings" title="The in-game editor is on: players have an Editor tab (Settings)">Editor</button>' : ""}${st.truth_switch ? truthToggle("side") : ""}</div></div>
      <nav class="navs">${navHtml()}</nav>
      <div class="autosave" id="autosave" aria-live="polite">${autosaveHtml()}</div>
      <div class="foot">
        <button class="nav save" data-act="save" title="${esc(st.save_name ? `Save "${st.save_name}" (⌘S). Save as a new save: ⇧⌘S or Shift-click` : "Save game (⌘S)")}">${icon("save")}<span>Save</span></button>
        <button class="nav ico" data-act="holiday" title="Holiday" aria-label="Holiday">${icon("sun")}</button>
        <button class="nav ico" data-nav="settings" title="Settings" aria-label="Settings" aria-current="${S.route.screen === "settings"}">${icon("gear")}</button>
        <button class="nav ico" data-act="bug" title="Report a bug" aria-label="Report a bug">${icon("bug")}</button>
        <button class="nav ico" data-act="menu" title="Main menu" aria-label="Main menu">${icon("menu")}</button>
      </div>
    </aside>
    <section class="main">
      <header class="topbar">
        <button class="st-icon-btn" data-act="back" title="Back (⌘[)" ${S.back.length ? "" : "disabled"}>${icon("back")}</button>
        <button class="st-icon-btn" data-act="fwd" title="Forward (⌘])" ${S.fwd.length ? "" : "disabled"}>${icon("fwd")}</button>
        <nav class="crumb" aria-label="Where you are">${crumb || ""}</nav>
        <div class="search"><span class="sicon">${icon("search")}</span><input id="q" placeholder="Search anything" title="Search anything (⌘K)" aria-label="Search anything" autocomplete="off" spellcheck="false"><kbd>⌘K</kbd></div>
        <button class="st-icon-btn nb-toggle" data-act="notebook" title="Notebook: your own notes, in categories, beside any screen" aria-label="Notebook" aria-pressed="${typeof NOTEBOOK !== "undefined" && NOTEBOOK.open}">${icon("notebook")}</button>
        <div class="datebox" data-act="stopcard" title="This stop's card">${S.going ? goingHtml() : `<b>${esc(st.clock || st.today || "")}</b><small>${next ? esc(`${next.text.slice(0, 60)}${next.text.length > 60 ? "…" : ""} · ${next.in === 0 ? "today" : next.in === 1 ? "tomorrow" : "in " + next.in + " d"}`) : ""}</small>`}</div>
        <button class="st-btn primary continue ${S.busy ? "busy" : ""}" data-act="continue" title="Continue to the next stop (space)">${S.busy ? "Playing…" : "Continue"}</button>
        ${S.going ? stopHtml() : `<button class="st-btn glass for-you ${S.busy ? "busy" : ""}" data-act="foryou" title="${esc(forYouTitle(st))}" aria-label="Next for you">${icon("ffwd")}<span>Next for you</span></button>`}
        ${S.busy ? '<div class="progress"><i></i></div>' : ""}
      </header>
      ${pinnedHtml(st)}
      <div class="view">${content}</div>
    </section>
  </div>`;
}

// Next for you, Continue's second gear (lane T2): its hover names the next
// thing that is yours as far as the game knows it now. Something new that
// is yours (a call, a decision, an answer) stops it sooner.
function forYouTitle(st) {
  const n = st && st.for_you;
  const to = n ? `, ${n.when}: ${n.what}` : "";
  return `Next for you: play on to the next thing that is yours${to}. Anything new of yours stops it sooner (Shift+Space).`;
}

// A long press of Next for you under way (`S.going`, set by `contRun`): the
// top bar shows the day it is on and the stops it played, and the button
// ends it at the stop it has reached (Shift+Space again does too).
function goingHtml() {
  const g = S.going;
  return `<b>${esc(g.clock)}</b><small>${g.passed} quiet stop${g.passed === 1 ? "" : "s"} played</small>`;
}
function stopHtml() {
  const on = !S.going.stop;
  return `<button class="st-btn glass for-you ${on ? "" : "busy"}" data-act="gearstop" title="Stop at the stop it has reached (Shift+Space)" aria-label="Stop here">${icon("stop")}<span>${on ? "Stop here" : "Stopping…"}</span></button>`;
}
function goingPaint() {
  const d = $(".topbar .datebox");
  if (d) d.innerHTML = goingHtml();
  const b = $(".topbar .for-you");
  if (b && (b.dataset.act !== "gearstop" || S.going.stop)) b.outerHTML = stopHtml();
}
// Plays a press of Next for you a slice at a time: the game answers `going`
// with the clock until something is yours, or you stop it.
async function contRun(args) {
  let r = await api("continue", { ...args, run: "start" });
  S.going = null;
  try {
    while (r.going) {
      S.going = { clock: r.clock, passed: r.passed, stop: !!(S.going && S.going.stop) };
      goingPaint();
      r = await api("continue", { until: "yours", run: S.going.stop ? "stop" : "on" });
    }
  } finally { S.going = null; }
  return r;
}
function gearStop() {
  if (!S.going || S.going.stop) return;
  S.going.stop = true;
  goingPaint();
}

// What needs you sits under Continue (topic 1; the open-decisions list,
// lane T1): what holds the clock, then by the day each lapses, each with
// what happens if you leave it. Each opens its decision; the rest wait in
// the inbox's "Needs you".
function needOpen(p) {
  return p.mail != null ? `data-act="openmail" data-id="${p.mail}"` : p.go ? `data-go="${esc(p.go)}"${p.id != null ? ` data-id="${p.id}"` : ""}${p.args ? ` data-args='${esc(JSON.stringify(p.args))}'` : ""}` : "";
}
function needWhen(p) {
  if (p.holds) return "Waiting now";
  if (!p.by) return p.date || "";
  return `By ${p.in === 0 ? "today" : p.by}${p.at ? ", " + p.at : ""}`;
}
// The × on a row of what needs you (Cain, 2026-12-16: "i want a ability to
// remove markers"; "i want to be able to dismiss every meeting"): a meeting
// is handed on, anything else leaves the list and lapses as its row says.
function needX(p) {
  if (!p.key) return "";
  const meeting = p.key.startsWith("meeting:");
  const title = meeting ? "Hand it on: your staff takes it" : "Dismiss: it leaves the list";
  return `<span class="need-x" role="button" tabindex="0" data-act="needdismiss" data-key="${esc(p.key)}" data-text="${esc(p.text)}" data-note="${esc(p.if_not || "")}" title="${title}" aria-label="${title}">×</span>`;
}
async function needDismiss(d, el) {
  if (d.key.startsWith("meeting:") && !(await sure(`Hand on "${d.text}"?`, d.note || "Your staff takes it.", "Hand it on"))) return;
  try {
    const r = await api("needs_dismiss", { key: d.key });
    S.status = await api("status");
    await refresh(el);
    toast(r.text);
  } catch (e) { toast(e.message || String(e)); }
}
// One row, never a stack (Cain, 2026-12-16: four full rows took too much of
// a MacBook's screen): the first item (what holds the clock, else the one
// that lapses soonest) opens its decision, and a count beside it opens the
// rest in the inbox's "Needs you", their names on its hover.
function pinnedHtml(st) {
  const all = st.pinned || [];
  const p = all[0];
  if (!p) return "";
  const more = Math.max(st.needs || all.length, all.length) - 1;
  const rest = all.slice(1, 8).map((q) => q.text).join("\n") + (more > 7 ? "\n…" : "");
  const count = more > 0 ? `<button class="pin-more" data-go="inbox" data-args='{"show":"need"}' title="${esc(rest)}">+${more} more ${more === 1 ? "waits" : "wait"} on you</button>` : "";
  return `<div class="pinned"><button class="pin" ${needOpen(p)}><span class="pdot"></span><span class="ptxt"><b>${esc(p.text)}</b><small>${esc(p.rule || "Needs your answer")}</small></span><span class="when">${esc(needWhen(p))}</span>${needX(p)}</button>${count}</div>`;
}

// The path you took since your last sidebar click, each step a link (L7).
// A sidebar click makes the page you land on the start of a new path, so
// the old steps drop at once (Cain, 2026-11-13: the old path stayed after
// a click). Only the steps after it, opened from it, add to the path.
// `now` names the page you are on before it has drawn (loading, or failed).
function crumbHtml(now) {
  const path = [];
  for (let i = S.back.length - 1; i >= 0 && !S.route.root; i--) {
    const r = S.back[i];
    if (outside(r)) break;
    path.unshift({ r, n: S.back.length - i });
    if (r.root) break;
  }
  path.push({ r: { ...S.route, title: now || S.title }, n: 0 });
  const label = (r) => r.title || CRUMBS[r.screen] || r.screen;
  // A page shows once, by what the step says (a film room reopened with
  // other arguments still reads "Jalen Carter · Film room"). Opening a page
  // already on the path cuts the path back to that step: whatever came after
  // it drops, and the step stands for the newest visit (Cain, 2026-11-12:
  // the film room stacked on every watch).
  // A screen that gave no name of its own reads the same for every page it
  // shows, so its arguments tell its pages apart.
  const key = (r) => r.screen + "\u0000" + label(r) + (r.title && r.title !== (CRUMBS[r.screen] || r.screen) ? "" : "\u0000" + JSON.stringify(r.args || {}));
  const trail = [];
  for (const t of path) {
    const at = trail.findIndex((u) => key(u.r) === key(t.r));
    if (at >= 0) trail.length = at;
    trail.push(t);
  }
  const cur = trail.pop();
  const steps = trail.slice(-5).map((t) => `<a class="link" data-act="crumb" data-n="${t.n}">${esc(label(t.r))}</a>`);
  // The steps behind sit in one box, so a narrow bar cuts them and keeps
  // the page's own name whole (core.css).
  const sep = '<span class="sep">›</span>';
  const name = esc(label(cur.r));
  return `${steps.length ? `<span class="steps">${steps.join(sep)}</span>${sep}` : ""}<b title="${name}">${name}</b>`;
}

// ---------- screens ----------
const screens = {};
const CRUMBS = { home: "Home", inbox: "Inbox", news: "News", calendar: "Calendar", roster: "Squad", depth: "Depth chart", training: "Training", recruiting: "Recruiting", contracts: "Contracts", player: "Player", schedule: "Schedule", games: "Game pages", game: "Game", standings: "Standings", staff: "Staff", coach: "Coach", team: "Team", search: "Search", you: "Your profile", myplayers: "My players", leaders: "Leaderboards", history: "History", settings: "Settings", compare: "Compare", studio: "Live", signingday: "Signing day", portalday: "Portal opening day" };

// ---------- your team's screens (section 8; Lanes 10, 11 and 2 deepen them) ----------
const CLASSES = ["Fr", "So", "Jr", "Sr"];
const STATE_NAMES = { AL: "Alabama", AK: "Alaska", AZ: "Arizona", AR: "Arkansas", CA: "California", CO: "Colorado", CT: "Connecticut", DE: "Delaware", DC: "District of Columbia", FL: "Florida", GA: "Georgia", HI: "Hawaii", ID: "Idaho", IL: "Illinois", IN: "Indiana", IA: "Iowa", KS: "Kansas", KY: "Kentucky", LA: "Louisiana", ME: "Maine", MD: "Maryland", MA: "Massachusetts", MI: "Michigan", MN: "Minnesota", MS: "Mississippi", MO: "Missouri", MT: "Montana", NE: "Nebraska", NV: "Nevada", NH: "New Hampshire", NJ: "New Jersey", NM: "New Mexico", NY: "New York", NC: "North Carolina", ND: "North Dakota", OH: "Ohio", OK: "Oklahoma", OR: "Oregon", PA: "Pennsylvania", RI: "Rhode Island", SC: "South Carolina", SD: "South Dakota", TN: "Tennessee", TX: "Texas", UT: "Utah", VT: "Vermont", VA: "Virginia", WA: "Washington", WV: "West Virginia", WI: "Wisconsin", WY: "Wyoming" };
screens.roster = async (a) => {
  const x = await qfGet("roster", a.kind ? { kind: a.kind, id: a.id } : {});
  setColors(x.team.colors);
  const f = keep("roster:" + (a.kind ? a.kind + a.id : "mine"), { unit: "ALL", cls: "ALL", injured: false });
  const count = (fn) => x.rows.filter(fn).length;
  const pro = x.team.ref.kind === "nfl";
  // NFL players by years in the league: rookies, young, prime, veterans.
  const band = (r) => (pro ? ((y) => (y === 0 ? "R" : y <= 3 ? "1-3" : y <= 6 ? "4-6" : "7+"))(classRank(r.class) || 0) : r.class.replace("RS ", ""));
  const bands = pro ? [["R", "Rookies"], ["1-3", "1-3 yrs"], ["4-6", "4-6 yrs"], ["7+", "7+ yrs"]] : CLASSES.map((c) => [c, c]);
  const base = x.rows.filter((r) => (f.unit === "ALL" || r.group === f.unit) && (f.cls === "ALL" || band(r) === f.cls) && (!f.injured || /Injur/.test(r.status)));
  // The quick filter (Cain, 2026-11-04): search, any attribute or stat, positions.
  const scope = qfScope(a), qs = qfState(scope), qfields = qfFields(x.qf);
  const rows = qfApply(base, qs, qfields);
  const cols = [
    { k: "name", t: "Name", l: true, f: (r) => `${playerLink(r.id, r.name)}${r.notes ? ' <span class="st-pill" title="Your notes">✎ ' + r.notes + "</span>" : ""}` },
    { k: "pos", t: "Pos", l: true },
    { k: "class", t: "Class", l: true, v: (r) => classRank(r.class) },
    { k: "age", t: "Age" },
    { k: "ht", t: "Ht", div: true, v: (r) => inches(r.ht) },
    { k: "wt", t: "Wt" },
    { k: "home", t: "Hometown", l: true, wrap: true },
    { k: "stars", t: "★", tip: "Recruiting stars", f: (r) => (r.stars ? "★".repeat(r.stars) : '<span class="muted">-</span>') },
    { k: "ovr", t: "Rating", div: true, tip: "Your staff's read of his play now, as a range", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "yours", t: "Yours", tip: "Your own read: what you have seen of him yourself", v: (r) => mid(r.yours), f: (r) => yourRange(r.yours, undefined, { p: r.id, k: "ovr" }) },
    myStarsCol(true),
    { k: "mood", t: "Mood", l: true },
    { k: "status", t: "Status", l: true, f: (r) => (r.status ? `<span class="dot ${/Injur|Susp|ineligible/.test(r.status) ? "bad" : "warn"}"></span>${esc(r.status)}` : '<span class="muted">Available</span>') },
  ];
  const allCols = qfCols(cols, qs, qfields, "roster");
  const seg = (k, opts) => stSwitch(`aria-label="${k === "unit" ? "Unit" : "Class"}"`, opts.map(([v, t, n]) => [v, t, { badge: n }]), f[k], { act: "rf", f: k });
  return `<div class="film"><div class="pad">
    <div style="display:flex;align-items:center;gap:14px">${mark(x.team, 48)}<div><div class="h1">${esc(x.team.name)}</div><div class="sub">${x.rows.length} players · ${x.mine ? "your staff reads them every day" : "only what is public: measurables and stars"}</div></div></div>
    <div class="filters">
      ${seg("unit", [["ALL", "All", x.rows.length], ["OFF", "Offense", count((r) => r.group === "OFF")], ["DEF", "Defense", count((r) => r.group === "DEF")], ["ST", "Special teams", count((r) => r.group === "ST")]])}
      ${seg("cls", [["ALL", pro ? "Everyone" : "All classes"], ...bands.map(([v, t]) => [v, t, count((r) => band(r) === v)])])}
      ${stToggle('data-act="rinj"', f.injured, "Injured only")}
    </div>
    ${qfBar(scope, x.qf, base, rows.length, x.ask)}
    ${table("roster", allCols, rows, {
      groupBy: (r) => r.pos,
      // The quick filter's columns sit in the Player group, after his class.
      groups: [{ t: "Player", span: 4 + allCols.length - cols.length }, { t: "Body · measured", span: 4, div: true }, { t: "Opinion", who: x.mine ? "your position coaches" : "public", span: 4, div: true }],
      empty: qfOn(qs, qfields) ? qfEmpty(base, qs, qfields) : undefined,
      none: !base.length && x.rows.length ? stFiltered("roster", "Nobody on this squad matches.", [f.unit !== "ALL" && { OFF: "Offense", DEF: "Defense", ST: "Special teams" }[f.unit], f.cls !== "ALL" && esc((bands.find((b) => b[0] === f.cls) || [f.cls, f.cls])[1]), f.injured && "Injured only"], () => Object.assign(f, { unit: "ALL", cls: "ALL", injured: false })) : null,
    })}
  </div></div>`;
};

screens.training = async () => {
  const x = await api("training");
  setColors(x.team.colors);
  const set = x.rows.filter((r) => r.focus).length;
  const cols = [
    { k: "name", t: "Name", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "class", t: "Class", l: true, v: (r) => classRank(r.class) },
    { k: "age", t: "Age" },
    { k: "ovr", t: "Rating", div: true, v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "focus", t: "Main focus", l: true, div: true, v: (r) => r.focus || "", f: (r) => stMenu(`class="focus small" data-act="focus" data-id="${r.id}" ${r.may_plan === false ? `disabled title="${esc(S.status && S.status.seat && S.status.seat.boss ? S.status.seat.boss.name : "The head coach")} plans him: your job covers ${esc(S.status && S.status.seat ? S.status.seat.controls : "")}"` : ""}`, [["", "Balanced (the staff's plan)"], ...r.options.map((o) => [o.key, o.label])], r.focus) },
  ];
  return `<div class="film"><div class="pad"><div class="h1">Training</div>
    <p class="sub">Each player's plan for the year. A main focus gets the bigger share of his individual periods: it grows up to half as fast again, and his other skills of the same kind a little slower. How much sticks depends on how coachable he is. Growth lands when his year's development does. <span id="focuscount">${set} of ${x.rows.length} players have a focus.</span></p>
    ${table("training", cols, x.rows, { groupBy: (r) => r.pos })}</div></div>`;
};

screens.recruiting = async () => {
  const x = await api("recruiting");
  setColors(x.team.colors);
  const college = x.level === "college";
  const cols = [
    { k: "name", t: "Name", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "class", t: "Class", l: true, v: (r) => classRank(r.class) },
    { k: "stars", t: "★", f: (r) => (r.stars ? "★".repeat(r.stars) : "-") },
    { k: "ht", t: "Ht", div: true, v: (r) => inches(r.ht) },
    { k: "wt", t: "Wt" },
    { k: college ? "school" : "home", t: college ? "High school" : "Hometown", l: true, f: (r) => esc(college ? `${r.school} · ${r.home}` : r.home) },
    { k: "rank", t: "Where it stands", l: true, div: true, v: (r) => -r.rank, f: (r) => (r.rank <= 1 ? `<b>${esc(r.recruit)}</b>` : esc(r.recruit)) },
    { k: "offers", t: "Offers" },
    ...(college ? [{ k: "elsewhere", t: "Committed elsewhere", l: true, f: (r) => esc(r.elsewhere || "") }] : [{ k: "offer_list", t: "Who offered", l: true, wrap: true, f: (r) => esc((r.offer_list || []).join(", ")) }]),
  ];
  const signed = x.rows.filter((r) => r.rank <= 1).length;
  const sub = college
    ? `Every high schooler your program has offered, visited, or who committed to you. Your recruiting staff runs the board for now; ${signed} committed or signed.`
    : `Your players with college interest: who offered, and where they stand. ${signed} committed or signed.`;
  return `<div class="film"><div class="pad"><div class="h1">Recruiting</div><p class="sub">${sub}</p>${table("recruiting", cols, x.rows, { sort: "rank", empty: "Nobody yet." })}</div></div>`;
};

// The read-only contracts table. At the NFL every link to it opens the cap
// sheet (screenFor), where you run the books yourself.
screens.contracts = async () => {
  const x = await api("contracts");
  setColors(x.team.colors);
  const cols = [
    { k: "name", t: "Name", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "cap_hit", t: `${x.year} cap hit`, div: true, f: (r) => money(r.cap_hit) },
    { k: "apy", t: "A year", f: (r) => money(r.apy) },
    { k: "total", t: "Total", f: (r) => money(r.total) },
    { k: "guaranteed", t: "Guaranteed", f: (r) => money(r.guaranteed) },
    { k: "through", t: "Through", f: (r) => (r.ending ? `${r.through} <span class="st-pill gold" title="His deal ran out with last season: a free agent when the new league year opens, unless he signs again">Free agent soon</span>` : esc(r.through)) },
  ];
  const counted = x.top51 ? `the top 51 ${money(x.committed)} (all ${x.rows.length}: ${money(x.all)})` : money(x.committed);
  return `<div class="film"><div class="pad"><div class="h1">Contracts</div>
    <p class="sub">Cap ${money(x.cap)}${x.carryover ? ` + ${money(x.carryover)} carried over` : ""} · contracts ${counted} · dead money ${money(x.dead)} · <b>room ${money(x.room)}</b>${x.top51 ? ". Until the first game only a team's 51 biggest cap hits count." : ""}</p>
    ${table("contracts", cols, x.rows, { sort: "cap_hit" })}</div></div>`;
};

screens.depth = async () => {
  const x = await api("depth");
  setColors(x.team.colors);
  const pos = keep("depthpos", { p: "QB" });
  const cur = x.positions.find((p) => p.pos === pos.p) || x.positions[0];
  // An assistant sets only his own job's positions (lane 10); the rest are the head coach's.
  const ctl = cur.controls !== false;
  const seat = S.status && S.status.seat;
  const boss = seat && seat.boss ? seat.boss.name : "the head coach";
  const rows = cur.players.map((r, i) => {
    // The first rows name spots (LT, RT; LG, C, RG; SAM, MIKE, WILL...): the
    // engine plays the man in that row there.
    const spot = cur.slots && cur.slots[i] ? ` <small class="muted" title="The man in this row plays ${esc(cur.slots[i])}">${esc(cur.slots[i])}</small>` : "";
    const n = (i < cur.starters ? `<b>${i + 1}</b>` : `<span class="muted">${i + 1}</span>`) + spot;
    const where = r.here ? esc(r.pos) : `<span class="st-pill gold" title="Listed at ${esc(r.pos)}: the staff plays him here too">${esc(r.pos)}</span>`;
    const deep = i >= cur.listed ? ' class="deep"' : "";
    return `<tr${deep}><td class="l">${n}</td><td class="l">${playerLink(r.id, r.name, "Development")}${pmvMark(r.id)}</td><td class="l">${where}</td><td class="l">${esc(r.class)}</td><td>${range(r.ovr, null, { p: r.id, k: "ovr" })}</td><td class="l">${esc(r.status)}</td>
      <td><button class="st-btn small glass" data-act="dmove" data-i="${i}" data-d="-1" ${i === 0 || !ctl ? "disabled" : ""}>Up</button> <button class="st-btn small glass" data-act="dmove" data-i="${i}" data-d="1" ${i === cur.players.length - 1 || !ctl ? "disabled" : ""}>Down</button></td></tr>`;
  }).join("");
  return `<div class="film"><div class="pad">
    <div class="h1">Depth chart</div><p class="sub">The order your team plays on game day, as the staff will dress it: a player listed at another spot shows where they would use him too, as small schools play their best athletes both ways. Where you set an order, the engine plays yours. Where a row names a spot (LT, MIKE, FS), the man in that row plays it. Players in grey after the line aren't in the game-day list.</p>
    ${stTabs('aria-label="Positions"', x.positions.map((p) => [p.pos, `${p.pos}${p.set_by_you ? " ●" : ""}`, p.controls === false ? { attrs: 'style="opacity:.5"', tip: `${boss}'s call` } : {}]), cur.pos, (v) => `data-act="dpos" data-p="${esc(v)}"`)}
    <div class="panel warm"><h2>${esc(cur.pos)} <small>${cur.starters} start · ${cur.set_by_you ? "your order" : !ctl ? `${esc(boss)}'s call: your job covers ${esc(seat.controls)}` : seat && !seat.head ? `the staff's order · you propose it, ${esc(boss)} has the last word` : "the staff's order"}</small></h2>
    ${stTable('data-key="depth"', '<tr><th class="l">#</th><th class="l">Name</th><th class="l">Listed at</th><th class="l">Class</th><th>Rating</th><th class="l">Status</th><th>Move</th></tr>', rows, { pin: 2, sort: false, empty: stEmpty("", `Nobody on the roster plays ${esc(cur.pos)}. On game day the staff gives the job to the best fit they have.`) })}
    <div style="display:flex;gap:10px">${cur.set_by_you ? '<button class="st-btn small glass" data-act="dreset">Give it back to the staff</button>' : ""}</div></div>
  </div></div>`;
};

// A schedule row's betting line (C8), from this team's side, and the crowd.
function schedLine(l) {
  if (!l) return "";
  const parts = [];
  if (l.spread) parts.push(`<b>${esc(l.spread)}</b> <span class="muted">O/U ${esc(l.total)}</span>`);
  if (l.against) parts.push(`<small class="muted">${esc(l.against)}</small>`);
  if (l.crowd) parts.push(`<small class="muted" title="Attendance">${numText(l.crowd)}</small>`);
  return parts.join(" · ");
}
screens.schedule = async (a) => {
  const x = await api("schedule", a.kind ? { kind: a.kind, id: a.id } : {});
  setColors(x.team.colors);
  const games = x.games.map((g) => `<tr><td class="l">${esc(g.week ? "Wk " + g.week : "")} ${esc(g.date || "")}</td><td class="l">${esc(g.at)} ${teamLink(g.opp)}${g.name ? ` <span class="st-pill gold">${esc(g.name)}</span>` : ""}${g.conf ? ' <span class="muted">conf</span>' : ""}</td><td class="l muted">${esc((g.why || []).join(", "))}</td><td class="l">${schedLine(g.line)}</td><td>${g.result ? `<b>${esc(g.result)}</b>` : '<span class="muted">' + esc(g.kick || "") + "</span>"}</td></tr>`).join("");
  const kept = x.box_scores.map((g) => `<div class="item"><span class="when">${esc(g.date)}</span><span><a class="link" data-go="game" data-index="${g.index}">${esc(g.line)}</a></span></div>`).join("");
  return `<div class="film"><div class="pad"><div class="h1">${esc(x.team.name)} schedule</div>
    ${stTable('class="warm"', '<tr><th class="l">Date</th><th class="l">Opponent</th><th class="l">Why it matters</th><th class="l" title="Your side of the betting line, the total, and how the game went against it">Line</th><th>Result</th></tr>', games, { pin: 2, noun: ["game", "games"], empty: stEmpty("", "The schedule comes out with the season.") })}
    ${kept ? `<div class="panel"><h2>Game pages <small>box score and every play</small></h2><div class="items">${kept}</div></div>` : ""}</div></div>`;
};

screens.games = async () => {
  const x = await api("games");
  return `<div class="pad"><div class="h1">Game pages</div><div class="panel"><div class="items">${x.games.map((g) => `<div class="item"><span class="when">${esc(g.date)}</span><span><a class="link" data-go="game" data-index="${g.index}">${esc(g.line)}</a></span></div>`).join("") || stEmpty("", "Your games show here once the season starts.", "", { label: "See the schedule", screen: "schedule" })}</div></div></div>`;
};

screens.game = async (a) => {
  const g = await api("game", { index: a.index });
  const tab = keep("gtab", { t: "Box score" });
  const [h, w] = g.sides;
  const qs = (g.quarters || []).map((q, i) => `<th>${i < 4 ? "Q" + (i + 1) : "OT"}</th>`).join("");
  const line = (k) => (g.quarters || []).map((q) => `<td>${q[k]}</td>`).join("");
  const stat = (t, f) => `<tr><td class="l">${t}</td><td>${f(w.totals)}</td><td>${f(h.totals)}</td></tr>`;
  let body;
  if (tab.t === "Box score") {
    const side = (s) => `<div class="panel warm"><h2>${esc(s.name)}</h2>
      ${tbl(["Passing", "C/A", "Yds", "TD", "Int", "Sk"], s.passing.map((r) => [playerLink(r.id, r.name), `${r.cmp}/${r.att}`, r.yds, r.td, r.int, r.sk]))}
      ${tbl(["Rushing", "Car", "Yds", "TD", "Long"], s.rushing.map((r) => [playerLink(r.id, r.name), r.car, r.yds, r.td, r.long]))}
      ${tbl(["Receiving", "Rec", "Tgt", "Yds", "TD"], s.receiving.map((r) => [playerLink(r.id, r.name), r.rec, r.tgt, r.yds, r.td]))}
      ${tbl(["Defense", "Tkl", "TFL", "Sk", "Int", "PD"], s.defense.map((r) => [playerLink(r.id, r.name), r.tkl, r.tfl, r.sk, r.int, r.pd]))}</div>`;
    body = `<div class="panel warm">${stTable("", `<tr><th class="l">Team</th><th>${esc(w.name)}</th><th>${esc(h.name)}</th></tr>`,
      `${stat("Total yards", (t) => t.yards)}${stat("Passing", (t) => t.pass)}${stat("Rushing", (t) => t.rush)}${stat("First downs", (t) => t.first_downs)}${stat("Third downs", (t) => t.third)}${stat("Turnovers", (t) => t.turnovers)}${stat("Penalties", (t) => `${t.penalties}-${t.pen_yds}`)}${stat("Possession", (t) => t.top)}${stat("Plays", (t) => t.plays)}`)}</div><div class="grid2">${side(w)}${side(h)}</div>`;
  } else {
    let lastQ = 0;
    body = `<div class="panel warm">${stTable('class="pbp" data-key="gamepbp"', '<tr><th class="l">Q</th><th class="l">Clock</th><th class="l">Ball</th><th class="l">Down</th><th class="l">Play</th><th class="l">The call and why</th></tr>', g.plays
      .map((p) => {
        const sep = p.q !== lastQ ? `<tr class="group"><td colspan="6">${p.q <= 4 ? "Quarter " + p.q : "Overtime"} · ${esc(w.name)} ${p.score[1]}, ${esc(h.name)} ${p.score[0]}</td></tr>` : "";
        lastQ = p.q;
        return `${sep}<tr><td class="l q">${p.q}</td><td class="l q">${esc(p.clock)}</td><td class="l q">${esc(p.off)}</td><td class="l q">${p.down ? `${p.down}&amp;${p.togo} ${esc(p.spot)}` : ""}</td><td class="l wrap">${esc(p.text)}</td><td class="l wrap why">${esc(p.call)}${p.why ? " · " + esc(p.why) : ""}</td></tr>`;
      })
      .join(""), { pin: 2, sort: false, noun: ["play", "plays"] })}</div>`;
  }
  return `<div class="st-room" style="padding:30px 26px;border-radius:0 0 28px 28px"><i></i><i></i><i></i>
    <div class="st-label">${esc(g.date)}${g.overtime ? " · overtime" : ""}</div>
    <div class="score" style="margin-top:10px"><span class="side-name">${esc(w.name)}</span><span class="pts">${w.score}</span><span class="sub">at</span><span class="pts">${h.score}</span><span class="side-name">${esc(h.name)}</span></div>
    ${stTable('style="max-width:520px;margin-top:14px"', `<tr><th class="l"></th>${qs}<th>T</th></tr>`, `<tr><td class="l">${esc(w.name)}</td>${line(1)}<td><b>${w.score}</b></td></tr><tr><td class="l">${esc(h.name)}</td>${line(0)}<td><b>${h.score}</b></td></tr>`)}</div>
    <div class="pad">${stTabs("", ["Box score", "Play by play"], tab.t, (t) => `data-act="gtab" data-t="${t}"`)}${body}</div>`;
};
// A box score's table: names on the left, numbers after them.
function tbl(head, rows) {
  if (!rows.length) return "";
  return stTable("", `<tr>${head.map((h, i) => `<th class="${i ? "" : "l"}">${esc(h)}</th>`).join("")}</tr>`, rows.map((r) => `<tr>${r.map((c, i) => `<td class="${i ? "" : "l"}">${i ? esc(num(c)) : c}</td>`).join("")}</tr>`).join(""));
}

screens.staff = async (a) => {
  const x = await api("staff", a.kind ? { kind: a.kind, id: a.id } : {});
  // Your own staff is your read of each of them (update 2, board 17).
  if (x.team.mine && screens.people_staff) return screens.people_staff(a);
  setColors(x.team.colors);
  const cols = [
    { k: "role", t: "Role", l: true },
    { k: "name", t: "Name", l: true, f: (r) => (r.id == null ? `<b>${esc(r.name)}</b>` : `<a class="link name" data-go="coach" data-id="${r.id}">${esc(r.name)}</a>`) + (r.you ? ' <span class="st-pill gold">You</span>' : "") },
    { k: "age", t: "Age" },
    { k: "reputation", t: "Reputation", l: true },
    { k: "came_up", t: x.rows.some((r) => r.pay) ? "Came up as, or day job" : "Came up as", l: true },
    ...(x.rows.some((r) => r.calls) ? [{ k: "calls", t: "Calls plays", l: true, f: (r) => esc(r.calls || "") }] : []),
    ...(x.rows.some((r) => r.pay) ? [{ k: "pay", t: "Stipend", f: (r) => (r.pay ? money(r.pay) : "") }] : []),
    { k: "record", t: "Record here", l: true },
    { k: "since", t: "Since" },
  ];
  return `<div class="film"><div class="pad"><div class="h1">${esc(x.team.name)} staff</div><p class="sub">You see what their work and their name say. Your read of a coach's ability comes with having him on your own staff.</p>${table("staff", cols, x.rows)}</div></div>`;
};

// ---------- render ----------
// A page shows that it is loading once it takes longer than a blink, and a
// page that fails says so in its own place, with why and the ways on
// (sanity check seed 402, K5). Before, the old screen stayed with no sign
// until the data was back (Trends took 7 to 39 seconds a visit), and a
// failure was a toast over the screen you had left. The 250 ms is proposed,
// not confirmed.
const LOADING_AFTER = 250;
async function render(scroll) {
  const r = S.route;
  const app = $("#app");
  const n = ++S.drawn;
  // The same page drawn again keeps each of its own boxes where you scrolled
  // it. Read now: a slow page draws its loading page over them.
  const same = S.shown && S.shown.screen === r.screen && JSON.stringify(S.shown.args) === JSON.stringify(r.args);
  const boxes = same ? [...app.querySelectorAll(".view [data-keep]")].map((el) => [el.dataset.keep, el.scrollTop]) : [];
  const wait = setTimeout(() => { if (n === S.drawn) pageLoading(r); }, LOADING_AFTER);
  try {
    if (outside(r)) {
      // These pages lay themselves out to the window (pregame.css) and
      // scroll inside; drawn again (a row picked), each box keeps its place.
      const html = await screens[r.screen](r.args);
      if (n !== S.drawn) return;
      const page = r.screen + (r.screen === "setup" && S.keep.setup ? S.keep.setup.step : "");
      const kept = app.dataset.page === page ? [...app.querySelectorAll("[data-keep]")].map((el) => [el.dataset.keep, el.scrollTop]) : [];
      app.innerHTML = html;
      app.dataset.page = page;
      for (const [k, t] of kept) { const el = app.querySelector(`[data-keep="${k}"]`); if (el) el.scrollTop = t; }
      S.shown = r;
      return;
    }
    if (!S.status) S.status = await api("status");
    // A screen this seat doesn't have opens Home in its place.
    if (!screens[r.screen]) { r.screen = "home"; r.args = {}; return render(); }
    S.title = null;
    if (r.screen === "groundstaff" && S.status.ground_winter === "locked" && S.status.ground_retention) {
      moveRoute("groundstaff", "people_staff", r.args);
    }
    const winter = S.status.ground_winter && groundWinter.handles(r.screen) ? await groundWinter.page(r) : null;
    const html = winter ? winter.html : await screens[r.screen](r.args);
    // A newer screen was asked for while this one loaded: it draws instead.
    if (n !== S.drawn) return;
    r.title = S.title || CRUMBS[r.screen] || r.screen;
    const keepY = scroll ?? null;
    drawFrame(html, crumbHtml());
    S.shown = r;
    if (winter) winter.mount();
    // The page beside stays where you scrolled it while the screen draws again.
    if (S.beside) drawBeside();
    if (typeof afterRender === "function") afterRender();
    truthPaint();
    fitBoxes();
    if (S.stopCard && typeof dsDraw === "function") dsDraw();
    // A coach's text message that waits for your Yes or No (errands.js).
    if (typeof erPop === "function") erPop();
    if (keepY) $(".view").scrollTop = keepY;
    for (const [k, top] of boxes) { const el = app.querySelector(`[data-keep="${k}"]`); if (el) el.scrollTop = top; }
  } catch (e) {
    // A newer page was asked for meanwhile: it draws instead.
    if (n !== S.drawn) return;
    console.error(e);
    pageFailed(r, e);
  } finally {
    clearTimeout(wait);
  }
}
// The frame drawn again around a page. The menu on the left keeps where
// you scrolled it: every click draws the frame again, and it used to jump
// back to its top (Cain, 2026-11-02 and 11-03).
function drawFrame(html, crumb) {
  const app = $("#app");
  const navs = $(".side .navs");
  const navY = navs ? navs.scrollTop : 0;
  app.innerHTML = frame(html, crumb);
  app.dataset.page = "";
  keepNav(navY);
}
// A page's name before it has drawn: the name it gave the path last time,
// its line in the sidebar, or the path's own word for it.
const OUTSIDE_NAMES = { start: "AFM", load: "Load game", setup: "New career", whatsnew: "What's new" };
function pageName(r) {
  if (r.title && r.title !== r.screen) return r.title;
  if (outside(r)) return OUTSIDE_NAMES[r.screen] || "";
  // Its line as this seat's sidebar shows it (nav.js), once the career's
  // state is known.
  const line = S.status ? navVisible().flatMap((s) => s.items).find((n) => n.go === r.screen) : null;
  return (line && navLabel(line)) || CRUMBS[r.screen] || "";
}
// A page still loading after LOADING_AFTER. One you opened shows it in its
// own place: what is loading, and the seconds once it runs long. The page
// you are on, drawn again (a tab, a sort, after Continue), keeps what it
// shows, dimmed under the top bar's moving line, so its place is never lost.
function pageLoading(r) {
  const app = $("#app");
  if (r === S.shown) {
    const v = outside(r) ? app.querySelector(".pg-main") : $(".view");
    if (v) v.setAttribute("aria-busy", "true");
    const top = $(".topbar");
    if (top && !top.querySelector(".progress")) top.insertAdjacentHTML("beforeend", '<div class="progress"><i></i></div>');
    return;
  }
  // Before the career's state is known there is no frame to draw yet.
  if (!outside(r) && !S.status) return;
  const name = pageName(r);
  // A page before a career names itself in its band (pgPage).
  if (outside(r)) {
    const part = loadingPart("");
    app.innerHTML = typeof pgPage === "function" ? pgPage({ kicker: "", title: name, body: `<div class="pg-body">${part}</div>`, foot: "" }) : part;
    app.dataset.page = "";
  } else drawFrame(`<div class="pad">${loadingPart(name)}</div>`, crumbHtml(name || "Loading"));
  loadingClock(app, Date.now() - LOADING_AFTER);
}
// A page that failed, in its own place: what didn't open, why, and the
// ways on (try again, back, report it), in place of a toast over the
// screen you had left. Why reads where it failed: the game's own answer,
// the line to the game, or a bug in the page itself (`callError`).
function pageFailed(r, e) {
  S.shown = null;
  const app = $("#app");
  const name = pageName(r);
  const out = outside(r);
  const ways = [
    '<button class="st-btn small primary" data-act="pageretry">Try again</button>',
    out ? (r.screen !== "start" ? '<button class="st-btn small glass" data-pg="home">Main menu</button>' : "")
      : S.back.length ? '<button class="st-btn small glass" data-act="back">Back</button>' : "",
    out ? "" : '<button class="st-btn small glass" data-act="bug">Report the bug</button>',
  ].join("");
  if (out) {
    const part = failedPart("", failedWhy(e), ways);
    app.innerHTML = typeof pgPage === "function" ? pgPage({ kicker: "", title: name, body: `<div class="pg-body">${part}</div>`, foot: "" }) : part;
    app.dataset.page = "";
  } else drawFrame(`<div class="pad">${failedPart(name, failedWhy(e), ways)}</div>`, crumbHtml(name || "Didn't open"));
}
// Showtime's loading and error parts (ui/showtime/README.md, "Loading and
// errors"), for the screen and the page beside alike. `label` names the
// page; `ways` are the buttons on.
function loadingPart(label) {
  return `<div class="st-loading" role="status">${label ? `<span class="st-label">${esc(label)}</span>` : ""}<b>Loading</b><div class="st-bar"><i></i></div></div>`;
}
// The seconds on a loading part under `root` once it runs long, counted
// from `t0`; it stops when the part is gone.
function loadingClock(root, t0) {
  const word = root.querySelector(".st-loading b");
  if (!word) return;
  const tick = setInterval(() => {
    if (!word.isConnected) return clearInterval(tick);
    const s = Math.floor((Date.now() - t0) / 1000);
    if (s >= 2) word.textContent = `Loading · ${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  }, 500);
}
function failedPart(label, why, ways) {
  return stError("", label, "This page didn't open", why, ways);
}
// A panel, a tab or a card whose call failed (lane L6): the same error part,
// small, in its own place, with why (`failedWhy`) and Try again, which draws
// the screen again (or the page beside, when the panel is there). The rest
// of the page stays. A failed call is never drawn as an empty place: the
// game answers a state with nothing to show (not your seat, not yet) as
// `none` with its reason, and the screen draws that with stEmpty.
function panelFailed(e, label) {
  console.error(e);
  return stError("small", label || "", "This didn't load", failedWhy(e), '<button class="st-btn small glass" data-act="panelretry">Try again</button>');
}
// Why a page failed, by where it failed (`callError`): the game's own
// words, the line to it, or a bug in the page.
function failedWhy(e) {
  const msg = String((e && e.message) || e || "");
  if (msg.includes(BIG_NO)) return "You said no, so nothing changed.";
  if (e && e.from) return msg.charAt(0).toUpperCase() + msg.slice(1);
  return `A bug in this page stopped it: ${msg}`;
}
// The menu drawn again at the scroll it had. Only when a link took you to
// another screen whose item is out of view is it nudged just enough to
// show it; a click within the screen never moves it.
let navScreen = null;
function keepNav(y) {
  const navs = $(".side .navs");
  if (!navs) return;
  navs.scrollTop = y;
  const moved = navScreen !== S.route.screen;
  navScreen = S.route.screen;
  const on = moved && navs.querySelector(".nav[aria-current=true]");
  if (!on) return;
  const box = navs.getBoundingClientRect(), it = on.getBoundingClientRect();
  // The list fades out over its last 22 px (app.css), so an item there
  // counts as hidden.
  if (it.top < box.top) navs.scrollTop -= box.top - it.top + 4;
  else if (it.bottom > box.bottom - 22) navs.scrollTop += it.bottom - (box.bottom - 22) + 4;
}
// Draws the screen again where it is (a tab, a filter): a control inside
// the page beside redraws that page only. A tab or segment you click stays
// where it was on screen (anchorOf, keepAnchor).
function refresh(el) {
  if (el && el.closest && el.closest(".beside")) return drawBeside(false, el);
  const v = $(".view");
  const a = anchorOf(el, v);
  return render(v ? v.scrollTop : 0).then(() => keepAnchor($(".view"), a));
}
// A tab or a segment button you clicked, and where it sat in its scrolling
// box. After the page draws again the box scrolls so the same button sits
// in the same place, and a short tab gets room below it, so picking a tab
// never throws you back up the page (Cain, 2026-11-02: the page beside
// jumped up on each tab).
function anchorOf(el, box) {
  // In a box that keeps its own scroll (data-keep) the page stays put.
  if (!el || !el.dataset || !box || !el.closest || !el.closest(".st-tabs, .st-switch, .st-toggle") || el.closest("[data-keep]")) return null;
  const d = el.dataset;
  const sel = ["act", "key", "t", "v", "host", "on"].filter((k) => d[k] != null).map((k) => `[data-${k}="${CSS.escape(d[k])}"]`).join("");
  return sel ? { sel, y: el.getBoundingClientRect().top - box.getBoundingClientRect().top } : null;
}
function keepAnchor(box, a) {
  if (!box || !a) return;
  const el = box.querySelector(a.sel);
  if (!el) return;
  const want = Math.max(0, Math.round(box.scrollTop + el.getBoundingClientRect().top - box.getBoundingClientRect().top - a.y));
  const short = want + box.clientHeight - box.scrollHeight;
  if (short > 0) box.insertAdjacentHTML("beforeend", `<div class="anchor-room" style="height:${Math.ceil(short)}px" aria-hidden="true"></div>`);
  box.scrollTop = want;
}

// A long table scrolls in its own box that ends at the window's bottom
// edge, so its column names and its names stay in view and a table wider
// than the window shows its sideways scrollbar without scrolling the page
// first. Every table on the screen (Showtime's --st-table-fit); a short one
// never reaches it.
function fitBoxes() {
  const v = $(".view");
  if (!v) return;
  const vr = v.getBoundingClientRect();
  for (const t of document.querySelectorAll(".view st-table")) {
    const b = t.querySelector(":scope > .st-table-box");
    if (!b) continue;
    const top = b.getBoundingClientRect().top - vr.top + v.scrollTop;
    const h = top < v.clientHeight - 300 ? v.clientHeight - top - 20 : v.clientHeight - 40;
    t.style.setProperty("--st-table-fit", `${Math.max(260, Math.round(h))}px`);
    // A table drawn again finds its scroll once its box has a height.
    if (typeof stTableFitted === "function") stTableFitted(t);
  }
}
window.addEventListener("resize", fitBoxes);

// ---------- autosave ----------
// Once an hour of play the game saves itself in the background (the
// game's autosave.rs: a copy of the process writes the file, so nothing
// here waits). The screen only asks every 30 seconds whether it is time and
// shows one quiet line over the Save button: "Saving in the background",
// then "Autosaved 2:32 PM" (this computer's clock, in the game's hour form,
// dates.js). It is never a box and never takes focus. A failed one says
// there why and what to do, with Save now beside it (K5).
// Save by hand is written the same way ("Saving your career"), and says so
// in a toast once its file is whole. While one runs `AUTO.hand` is its
// promise, which answers the save's name, throws why it failed, or answers
// nothing once a newer save took its place (`turn`).
const AUTO = { state: "idle", at: null, note: "", todo: "", byHand: false, days: false, hand: null, turn: 0, ticking: false, poll: 0 };
function autosaveHtml() {
  if (AUTO.state === "saving") return `<i class="pulse"></i><span>${AUTO.byHand ? "Saving your career" : "Saving in the background"}</span>`;
  const t = AUTO.at ? clockOfTime(AUTO.at) : "";
  if (AUTO.state === "saved") return `<span>${AUTO.byHand ? "Saved" : "Autosaved"} ${esc(t)}</span>`;
  // You played on as it began: it gave way and tries again (autosave.rs).
  if (AUTO.state === "put_off") return "<span>Autosave put off, trying again soon</span>";
  // A failed one says why and what to do, with the save a click away (sanity
  // check seed 402, K5: it was one red line, its reason only on hover).
  if (AUTO.state === "failed") return `<div class="as-failed"><b class="bad">${AUTO.byHand ? "Save" : "Autosave"} failed ${esc(t)}</b><small>${esc(AUTO.note)} ${esc(AUTO.todo)}${AUTO.byHand ? "" : " It tries again by itself in a few minutes."}</small><button class="st-btn small glass" data-act="save">Save now</button></div>`;
  return "";
}
function autosaveSee(r) {
  AUTO.state = r && r.state ? r.state : "idle";
  if (r && r.age != null) AUTO.at = Date.now() - r.age * 1000;
  AUTO.note = (r && r.note) || "";
  AUTO.todo = (r && r.todo) || "";
  AUTO.byHand = !!(r && r.hand);
  AUTO.days = !!(r && r.days);
  const el = $("#autosave");
  if (el) el.innerHTML = autosaveHtml();
  // While it writes, look again soon so the line clears when it is done.
  clearTimeout(AUTO.poll);
  if (AUTO.state === "saving") AUTO.poll = setTimeout(autosaveTick, AUTO.days ? 4000 : 1000);
}
async function autosaveTick() {
  // Not between two slices of a long Next for you: the days would wait for
  // the file. The next tick after it asks again.
  if (AUTO.ticking || S.busy || !(S.status && (S.status.mine || S.status.you)) || outside(S.route)) return;
  AUTO.ticking = true;
  try { autosaveSee(await api("autosave_tick")); } catch (e) { /* the next tick tries again */ } finally { AUTO.ticking = false; }
}
setInterval(autosaveTick, 30000);

// ---------- Continue ----------
// `args.staff` hands every meeting that waits to your staff first (the
// dialog when several wait). `args.until: "yours"` is Continue's second
// gear, Next for you (lane T2): it plays the sections through to the next
// thing that is yours, and its card says what stopped it.
async function cont(args = {}) {
  if (S.busy) return;
  S.busy = true;
  // Only the buttons and the bar change while the days play: drawing the
  // whole screen again would fetch it again and could land after the next one.
  const b = $(".continue");
  const f = $(".for-you");
  // Days wait a few seconds for a save by hand that has just begun
  // (autosave.rs).
  const playing = AUTO.state === "saving" && AUTO.byHand && !AUTO.days ? "Saving first…" : "Playing…";
  if (b) { b.classList.add("busy"); if (!args.until) b.textContent = playing; }
  if (f) { f.classList.add("busy"); const t = f.querySelector("span"); if (args.until && t) t.textContent = playing; }
  const top = $(".topbar");
  if (top && !top.querySelector(".progress")) top.insertAdjacentHTML("beforeend", '<div class="progress"><i></i></div>');
  document.documentElement.classList.add("running");
  const from = S.route;
  try {
    const r = args.until ? await contRun(args) : await api("continue", args);
    S.status = r.status;
    S.busy = false;
    document.documentElement.classList.remove("running");
    // A meeting waits for you: the days did not play. Hold it, or hand it
    // to your staff from its page.
    if (r.blocked) {
      const b = r.blocked;
      // A coach's text waits: it pops up again, also when you put it away.
      if (b.message) { await render(); erPop(true); return; }
      // Several wait (a new year's meetings, a morning of calls), or any of
      // today's are routine: all of them at once, each with who takes it,
      // and one button for the routine ones.
      if ((b.list && b.list.length > 1) || (b.routine && b.routine.length)) { contWaiting(b.list || [], args, b.routine || []); return; }
      toast(`${b.text} is waiting. Hold it or hand it to your staff first${b.more ? ` (${b.more} more after it)` : ""}.`);
      if (screens.people_scene && !(S.route.screen === "people_scene" && S.route.args && S.route.args.id === b.meeting)) go("people_scene", { id: b.meeting }); else render();
      return;
    }
    if (typeof peekForget === "function") peekForget();
    // A screen picked while the days played: you stay there.
    const moved = S.route !== from;
    // The six-part day: the stop's card drops in over the screen you are
    // on (screens/daystop.js).
    if (r.card) S.stopCard = r.card;
    if (r.game) {
      if (moved) render();
      else go("game", { index: r.game.index });
    } else {
      // A live day (signing day, the draft, cutdown day) opens its room.
      // A room with its own screen (the war room) opens that screen.
      if (r.studio && !moved && (screens[r.studio.screen] || screens.studio)) go(screens[r.studio.screen] ? r.studio.screen : "studio", r.studio);
      // A meeting this morning opens its room (people).
      else if (r.meeting != null && screens.people_scene && !moved) go("people_scene", { id: r.meeting });
      // A story meeting (storylines) shows over Home.
      else if (r.story != null && typeof slStop === "function" && !moved) {
        if (S.route.screen === "home") render(); else go("home", {}, { root: true });
        slStop(r.story);
      }
      // The morning after your game opens its page.
      else if (r.after && !moved) go("gameday", { tab: r.after.tab });
      else render();
    }
    if (typeof showReveals === "function") showReveals(r.status && r.status.reveals);
  } catch (e) {
    S.busy = false;
    document.documentElement.classList.remove("running");
    toast(e.message);
    render();
  }
}

// Every meeting that holds Continue: open one to hold it, or hand them
// on and play on (in the gear you pressed: `args`). Today's routine
// meetings (a recruit's family calling, a parent's call, the takeover's
// briefings; the seed 402 sanity check, item 26) come first under one
// button, "Hand today's routine meetings to my staff", each with what its
// man will do; the rest are yours, and the days stop for them still.
async function contWaiting(list, args = {}, routine = []) {
  const row = (m) => `<button type="button" class="pin" data-meet="${m.id}"><span class="pdot"></span><span class="ptxt"><b>${esc(m.text)}</b><small>${esc(m.if_not)}</small></span><span class="when">${esc(m.holds ? m.kind : (m.hour || m.kind))}</span></button>`;
  const mine = list.filter((m) => !m.routine);
  const rows = routine.length
    ? `<small class="need-head">Routine: your staff takes these</small>${routine.map(row).join("")}${mine.length ? `<small class="need-head">Yours</small>${mine.map(row).join("")}` : ""}`
    : list.map(row).join("");
  const n = routine.length;
  const title = list.length > 1 ? `${list.length} meetings are waiting` : list.length ? "A meeting is waiting" : "Today's routine meetings";
  const sub = !n
    ? "The days play on once each is held or handed on. Open one to hold it yourself, or hand them all on: each goes as its line says."
    : mine.length
      ? "Your staff takes the routine ones as each line says, the ones later today too. The days stop again for the ones that are yours: open one to hold it."
      : "Each goes to the man its line names, the ones later today too. A call that comes in later still rings. Open one to hold it yourself.";
  const ok = n ? `Hand today's ${n === 1 ? "routine meeting" : `${n} routine meetings`} to my staff` : `Hand all ${list.length} on and continue`;
  const { f, answer } = dialog(`<b>${title}</b><small class="sub">${sub}</small><div class="need-dlg">${rows}</div>`, ok, () => (n ? "routine" : true));
  // With routine ones and yours, handing them all on stays one press away.
  if (n && mine.length) f.querySelector(".ask-actions [type=submit]").insertAdjacentHTML("beforebegin", `<button type="button" class="st-btn glass" data-dlg="all">Hand all ${list.length} waiting on</button>`);
  let opened = false;
  f.addEventListener("click", (ev) => {
    if (ev.target.closest("[data-dlg=all]")) {
      opened = true;
      f.querySelector("[data-dlg=no]").click();
      cont({ ...args, staff: true });
      return;
    }
    const r = ev.target.closest("[data-meet]");
    if (!r) return;
    opened = true;
    f.querySelector("[data-dlg=no]").click();
    go("people_scene", { id: Number(r.dataset.meet) });
  });
  const a = await answer;
  if (a) cont({ ...args, staff: a });
  else if (!opened) render();
}

// ---------- events ----------
// A link's arguments: data-kind, data-id, data-index, data-tab, and any
// data-args JSON.
function linkArgs(d) {
  const args = {};
  if (d.args) { try { Object.assign(args, JSON.parse(d.args)); } catch (e) { /* plain link */ } }
  if (d.kind) args.kind = d.kind;
  if (d.id !== undefined && d.id !== "") args.id = Number(d.id);
  if (d.index !== undefined) args.index = Number(d.index);
  if (d.tab) args.tab = d.tab;
  return args;
}
document.addEventListener("click", async (ev) => {
  let el = ev.target.closest("[data-go],[data-act],[data-sort],[data-nav],button,input,st-menu,textarea,label");
  // A click anywhere on a table row opens its first link, as in FM.
  if (!el) { const tr = ev.target.closest("st-table tbody tr"); el = tr && !tr.classList.contains("group") && tr.querySelector("[data-go]"); }
  if (!el || !el.dataset || (!el.dataset.go && !el.dataset.act && !el.dataset.sort && !el.dataset.nav)) return;
  const d = el.dataset;
  if (d.nav) {
    if (typeof closeBeside === "function") closeBeside();
    go(d.nav, d.args ? JSON.parse(d.args) : {}, { root: true });
    return;
  }
  if (d.sort) {
    const [key, k] = d.sort.split("|");
    const s = keep("sort:" + key, { k: null, dir: -1 });
    if (ev.shiftKey && s.k && s.k !== k) {
      // Shift-click: a second sort, inside the first.
      if (s.k2 !== k) { s.k2 = k; s.dir2 = -1; } else if (s.dir2 < 0) s.dir2 = 1; else s.k2 = null;
    } else if (s.k !== k) { s.k = k; s.dir = -1; s.k2 = null; } else if (s.dir < 0) s.dir = 1; else { s.k = null; s.k2 = null; }
    refresh(el);
    return;
  }
  if (d.go) {
    ev.preventDefault();
    const args = linkArgs(d);
    if (d.go === "player") S.notesOpen = false;
    // Shift-click: the page beside this one (L6); ⌘-click: its own window.
    if (ev.shiftKey && typeof openBeside === "function") { openBeside(screenFor(d.go), args); return; }
    if ((ev.metaKey || ev.ctrlKey) && typeof openWindow === "function") { openWindow(screenFor(d.go), args); return; }
    if (el.closest(".beside") && typeof closeBeside === "function") closeBeside();
    if (typeof peekHide === "function") peekHide();
    go(d.go, args);
    return;
  }
  // The action runs through `acting`: its control says it is busy while the
  // game works on it, and a second press waits for it.
  await acting(el, ev, () => appAct(d, el, ev));
});
async function appAct(d, el, ev) {
  if (typeof coreAct === "function" && (await coreAct(d.act, el, ev))) return;
  switch (d.act) {
    case "back": goBack(); break;
    case "fwd": goFwd(); break;
    case "crumb": goBackTo(Number(d.n)); break;
    // A page that didn't open, asked for again (pageFailed).
    case "pageretry": render(); break;
    // A panel that didn't load, asked for again (panelFailed).
    case "panelretry": refresh(el); break;
    case "continue": cont(); break;
    case "needdismiss": await needDismiss(d, el); break;
    case "foryou": cont({ until: "yours" }); break;
    case "gearstop": gearStop(); break;
    case "theme": prefs.theme = prefs.theme === "light" ? "" : "light"; savePrefs(); applyPrefs(); break;
    case "navsec": navToggle(d.sec); break;
    case "save": {
      if (S.busy) break;
      // Save writes the career's own save, as Football Manager's does; the
      // autosave keeps a file of its own and is never written by hand
      // (career_save.rs). Save as (⇧⌘S or Shift-click) asks for a new name,
      // which is the career's own save from then on. A career with no save
      // of its own yet (one from before 2026-12-13, opened from its
      // autosave) names one first.
      const as = ev.shiftKey || d.as === "1";
      el.dataset.as = "";
      try {
        // You play on while it is written; then its name as the Load page
        // lists it, not the file's path.
        const name = await saveCareer(as, true);
        if (name) AUTO.hand.then((n) => n && toast(`Saved "${n}".`), (e) => toast(e.message));
      } catch (e) { toast(e.message); }
      break;
    }
    case "menu": go("start"); break;
    case "resume": enterCareer(); break;
    case "bug": {
      const note = await ask("What looks wrong?", { placeholder: "One line is enough: what you did and what you saw.", ok: "Save the bug report", long: true, note: "The report keeps this screen and the game as it is now, so it can be played back." });
      if (!note) break;
      showBusy("Saving the bug report…");
      try { const r = await api("bug", { note, screen: S.route }); hideBusy(); toast("Bug report saved in " + r.folder); } catch (e) { hideBusy(); toast(e.message); }
      break;
    }
    case "rf": { const f = S.keep["roster:" + routeKey()]; f[d.f] = d.v; refresh(el); break; }
    case "rinj": { const f = S.keep["roster:" + routeKey()]; f.injured = !f.injured; refresh(el); break; }
    case "gtab": S.keep.gtab.t = d.t; S.route.args.tab = d.t; refresh(el); break;
    case "newsmine": S.keep.news.mine = d.v === "1"; refresh(el); break;
    case "dpos": S.keep.depthpos.p = d.p; S.route.args.pos = d.p; refresh(el); break;
    case "dmove":
    case "dreset": {
      const x = await api("depth");
      const cur = x.positions.find((p) => p.pos === S.keep.depthpos.p) || x.positions[0];
      let ids = cur.players.map((p) => p.id);
      if (d.act === "dmove") {
        const i = Number(d.i), j = i + Number(d.d);
        [ids[i], ids[j]] = [ids[j], ids[i]];
      } else ids = [];
      // An assistant's order is a proposal: the head coach's answer, if any.
      const r = await api("set_depth", { pos: cur.pos, ids });
      if (r && r.note) toast(r.note);
      refresh(el);
      break;
    }
  }
}
function routeKey() {
  const a = S.route.args;
  return a.kind ? a.kind + a.id : "mine";
}
document.addEventListener("change", (ev) => {
  if (ev.target.dataset.act === "conf") go("standings", { ...S.route.args, conference: ev.target.value }, false);
  if (ev.target.dataset.act === "focus") {
    api("set_focus", { id: Number(ev.target.dataset.id), key: ev.target.value })
      .then(() => {
        toast("Plan saved.");
        const n = document.querySelectorAll("st-menu.focus").length;
        const set = [...document.querySelectorAll("st-menu.focus")].filter((x) => x.value).length;
        const c = $("#focuscount");
        if (c) c.textContent = `${set} of ${n} players have a focus.`;
      })
      .catch((e) => toast(e.message));
  }
});
document.addEventListener("keydown", (ev) => {
  const typing = ev.target.closest && ev.target.closest("input, textarea, st-menu, [contenteditable]");
  // A career with no job yet still runs its days (lane 10).
  const inCareer = S.status && (S.status.mine || S.status.you) && !outside(S.route);
  if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "k") { ev.preventDefault(); if (typeof openFind === "function") openFind(); else { const q = $("#q"); if (q) q.focus(); } return; }
  // ⌘[ and ⌘] go back and forward (topic 15).
  if ((ev.metaKey || ev.ctrlKey) && ev.key === "[" && inCareer) { ev.preventDefault(); goBack(); return; }
  if ((ev.metaKey || ev.ctrlKey) && ev.key === "]" && inCareer) { ev.preventDefault(); goFwd(); return; }
  // ⌘S saves, as the sidebar's Save game does; ⇧⌘S saves as a new save.
  if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "s" && inCareer) { ev.preventDefault(); const b = $('[data-act="save"]'); if (b) { b.dataset.as = ev.shiftKey ? "1" : ""; b.click(); } return; }
  // Space is Continue; Shift+Space is its second gear, Next for you.
  if (ev.key === " " && ev.target === document.body && inCareer && !document.querySelector(".overlay, .letter-room, .st-moment.fixed")) { ev.preventDefault(); if (ev.shiftKey && S.going) gearStop(); else cont(ev.shiftKey ? { until: "yours" } : {}); return; }
  // Option+arrows move by a word inside a text field on a Mac.
  if (ev.altKey && !typing && ev.key === "ArrowLeft" && inCareer) goBack();
  if (ev.altKey && !typing && ev.key === "ArrowRight" && inCareer) goFwd();
});
// The mouse's back and forward buttons.
window.addEventListener("mouseup", (ev) => {
  if (!(S.status && (S.status.mine || S.status.you)) || outside(S.route)) return;
  if (ev.button === 3) { ev.preventDefault(); goBack(); }
  if (ev.button === 4) { ev.preventDefault(); goFwd(); }
});
// A two-finger swipe left or right on the trackpad goes back or forward,
// as in Safari, unless what is under the pointer scrolls sideways.
(() => {
  let acc = 0, t0 = 0, fired = 0;
  const scrollsX = (el) => {
    for (let e = el; e && e !== document.body; e = e.parentElement) {
      if (e.scrollWidth > e.clientWidth + 2) {
        const o = getComputedStyle(e).overflowX;
        if (o === "auto" || o === "scroll") return true;
      }
    }
    return false;
  };
  window.addEventListener("wheel", (ev) => {
    if (!(S.status && (S.status.mine || S.status.you)) || outside(S.route)) return;
    if (Math.abs(ev.deltaX) < Math.abs(ev.deltaY) * 1.6 || ev.ctrlKey) return;
    if (scrollsX(ev.target)) return;
    const now = performance.now();
    if (now - t0 > 260) acc = 0;
    t0 = now;
    acc += ev.deltaX;
    if (now - fired < 700) return;
    const hint = $("#swipehint") || document.body.appendChild(Object.assign(document.createElement("div"), { id: "swipehint", className: "swipehint" }));
    hint.className = "swipehint " + (acc < 0 ? "l" : "r");
    hint.style.opacity = String(Math.min(1, Math.abs(acc) / 160));
    clearTimeout(hint._t);
    hint._t = setTimeout(() => (hint.style.opacity = "0"), 220);
    if (Math.abs(acc) > 160) {
      fired = now;
      const dir = acc;
      acc = 0;
      hint.style.opacity = "0";
      if (dir < 0) goBack(); else goFwd();
    }
  }, { passive: true });
})();

// One busy box at a time: a second call changes its words. It counts the
// seconds, and after five minutes says what to do if nothing comes back.
let busyTimer = null;
function showBusy(text) {
  if (document.activeElement && document.activeElement !== document.body) document.activeElement.blur();
  let o = $("#busy");
  if (!o) {
    o = document.createElement("div");
    o.className = "overlay";
    o.id = "busy";
    document.body.appendChild(o);
  }
  const t0 = Date.now();
  o.innerHTML = `<div class="box"><b>${esc(text)}</b><div class="st-bar" style="width:100%"><i style="width:30%;animation:st-scan 1.1s ease-in-out infinite alternate"></i></div><small class="busy-time"></small></div>`;
  clearInterval(busyTimer);
  busyTimer = setInterval(() => {
    const el = o.querySelector(".busy-time");
    if (!el || !o.isConnected) return clearInterval(busyTimer);
    const s = Math.round((Date.now() - t0) / 1000);
    el.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}` + (s > 300 ? " · This is taking much longer than it should. If nothing changes in a few minutes, quit AFM (⌘Q), open it again and report the bug." : "");
  }, 1000);
}
function hideBusy() { clearInterval(busyTimer); document.querySelectorAll("#busy").forEach((o) => o.remove()); }

// The game's own question boxes. The Mac app's window has no browser
// pop-ups (prompt and confirm return nothing there), so every question is
// asked in the page. `ask` gives the text typed, or null; `sure` true or false.
function dialog(html, ok, onOk) {
  const o = document.createElement("div");
  o.className = "overlay" + (outside(S.route) ? " pg-dlg" : "");
  o.innerHTML = `<form class="box ask">${html}<div class="ask-actions"><button type="button" class="st-btn glass" data-dlg="no">Cancel</button><button type="submit" class="st-btn primary">${esc(ok)}</button></div></form>`;
  document.body.appendChild(o);
  const f = o.querySelector("form");
  const answer = new Promise((done) => {
    const keys = (ev) => { if (ev.key === "Escape") { ev.preventDefault(); end(null); } };
    const end = (v) => { o.remove(); document.removeEventListener("keydown", keys, true); done(v); };
    document.addEventListener("keydown", keys, true);
    f.addEventListener("submit", (ev) => { ev.preventDefault(); end(onOk(f)); });
    o.querySelector("[data-dlg=no]").addEventListener("click", () => end(null));
    o.addEventListener("mousedown", (ev) => { if (ev.target === o) end(null); });
  });
  return { f, answer };
}
function ask(title, { value = "", placeholder = "", ok = "OK", note = "", long = false } = {}) {
  const field = long
    ? `<textarea name="v" rows="4" placeholder="${esc(placeholder)}">${esc(value)}</textarea>`
    : `<input name="v" value="${esc(value)}" placeholder="${esc(placeholder)}" autocomplete="off">`;
  const { f, answer } = dialog(`<b>${esc(title)}</b>${note ? `<small class="sub">${esc(note)}</small>` : ""}${field}`, ok, (f) => f.elements.v.value.trim() || null);
  f.elements.v.focus();
  f.elements.v.select();
  return answer;
}
function sure(title, note, ok = "Go on") {
  const { f, answer } = dialog(`<b>${esc(title)}</b>${note ? `<small class="sub">${esc(note)}</small>` : ""}`, ok, () => true);
  f.querySelector("[type=submit]").focus();
  return answer.then((v) => v === true);
}
// Save the open career: its own save, or a name you give (`as`, or a career
// with no save of its own yet). Answers the name written, null if you backed
// out of naming it or of replacing another save, and throws with the reason
// if it couldn't be written. `aside`: written beside the game (`AUTO.hand`),
// the answer is only that it has begun.
async function saveCareer(as, aside = false) {
  const own = S.status && S.status.save_name;
  let name = null;
  if (as || !own) {
    const mine = S.status && S.status.mine ? S.status.mine.name : (S.status && S.status.you) || "career";
    name = await ask(own ? "Save as a new save" : "Save your career", {
      value: own || `${S.status && S.status.you ? S.status.you + " - " : ""}${mine} ${S.status ? S.status.season : ""}`.trim(),
      ok: "Save",
      note: own
        ? `Save writes "${own}". A new name keeps this career in a save of that name from now on; "${own}" stays on the Load page. The autosave is kept apart.`
        : "Save writes this save from now on. The autosave is kept apart.",
    });
    if (!name) return null;
  }
  try {
    // It asks first when another save is in the way (career_save.rs, `taken`).
    if (aside) {
      const r = await api("save", { ...(name ? { name } : {}), background: true });
      const on = S.status && S.status.today;
      // Where it can't be written beside the game it is whole already.
      if (r.saved) handSaved(r.name, on);
      AUTO.hand = r.saved ? Promise.resolve(r.name) : handWritten(r.name, on);
      AUTO.hand.catch(() => {});
      return r.name;
    }
    const r = await api("save", name ? { name } : {}, { busy: `Saving "${name || own}"… a full world takes about 20 seconds.` });
    handSaved(r.name, S.status && S.status.today);
    // A failed autosave's word is answered by this save.
    if (AUTO.state === "failed") api("autosave_status").then(autosaveSee, () => {});
    return r.name;
  } catch (e) {
    if (e.message === BIG_NO) return null;
    throw e;
  } finally { hideBusy(); }
}

function handSaved(name, on) {
  S.savedOn = on;
  if (S.status) S.status.save_name = name;
}
// A save being written beside the game: its name once the file is whole.
// It asks with the quiet line's own calls, so that line follows it too.
async function handWritten(name, on) {
  const turn = ++AUTO.turn;
  for (;;) {
    let r;
    // `autosave_tick` waits while days play; this only asks.
    try { r = await api("autosave_status"); } catch (e) { r = null; }
    if (turn !== AUTO.turn) return null;
    if (r) {
      autosaveSee(r);
      if (r.state === "failed") throw new Error(`Could not save "${name}". ${r.note} ${r.todo}`);
      if (r.state !== "saving") { handSaved(name, on); return name; }
    }
    await new Promise((done) => setTimeout(done, 1000));
  }
}

// Before anything that closes the career you have open: one question, and
// true only when it may close. A save that fails keeps it open and says why.
// `opening` is the save about to be loaded over it.
let leaving = false;
async function leaveCareer(opening = null) {
  if (!(S.status && S.status.you)) return true;
  // Already asking (⌘Q over a load's question): that answer comes first.
  if (leaving) return false;
  leaving = true;
  try {
    let failed = "";
    // A save still being written is finished first.
    if (AUTO.state === "saving" && AUTO.byHand) {
      AUTO.turn++;
      try { autosaveSee(await api("save_finish", {}, { busy: "Finishing your save…" })); } catch (e) { failed = e.message; } finally { hideBusy(); }
    }
    for (;;) {
      // When the files were written, read from disk. A game too busy to say
      // must not hold up the question, or quitting.
      const at = await Promise.race([
        api("career_saves", opening ? { opening } : {}).catch(() => null),
        new Promise((done) => setTimeout(() => done(null), 4000)),
      ]);
      const pick = await closeQuestion(at, failed);
      if (pick === "drop") return true;
      if (pick !== "save") return false;
      try {
        if (await saveCareer(false)) return true;
        failed = "";
      } catch (e) { failed = e.message; }
    }
  } finally { leaving = false; }
}
// "save", "drop" or null (Cancel).
async function closeQuestion(at, failed) {
  const when = (f) => `${savedText(f.modified)}${f.date ? ` (${dateText(f.date)} in the game)` : ""}`;
  const lines = [];
  if (!at) lines.push("AFM couldn't check when you last saved.");
  else {
    lines.push(at.save ? `Last save: ${when(at.save)}.` : "You haven't saved this career yet.");
    // Only an autosave newer than your save has anything your save hasn't.
    if (at.autosave && !(at.save && at.save.modified >= at.autosave.modified)) lines.push(`Last autosave: ${when(at.autosave)}. It stays on the Load page.`);
  }
  // Loading your own save: saving first would write over the file you want.
  const over = !!(at && at.reloading);
  if (over) lines.push("You are loading your own save, so saving first would write over it.");
  const said = failed ? `<small class="sub word">Not saved, so your career is still open. ${esc(failed)}</small>` : "";
  const { f, answer } = dialog(`<b>Close your career?</b>${said}${lines.map((l) => `<small class="sub">${esc(l)}</small>`).join("")}`, over ? "Close without saving" : "Save and close", () => "save");
  let dropped = false;
  if (over) f.querySelector("[data-dlg=no]").focus();
  else {
    f.querySelector("[type=submit]").insertAdjacentHTML("beforebegin", '<button type="button" class="st-btn glass" data-dlg="drop">Close without saving</button>');
    f.querySelector("[data-dlg=drop]").addEventListener("click", () => { dropped = true; f.querySelector("[data-dlg=no]").click(); });
    f.querySelector("[type=submit]").focus();
  }
  const a = await answer;
  if (dropped) return "drop";
  return a && over ? "drop" : a;
}
// Before anything that ends the app: quitting, closing its window, or
// restarting it for an update. True when it may go.
async function mayQuit() {
  // While the game is working it can't save: ask without waiting for it.
  if (S.busy || $("#busy")) {
    if (!(S.status && S.status.you)) return true;
    return sure("AFM is still working. Quit anyway?", "Anything since your last save or autosave is lost.", "Quit anyway");
  }
  if (!(await leaveCareer())) return false;
  const j = await Promise.race([api("job").catch(() => null), new Promise((done) => setTimeout(() => done(null), 4000))]);
  return !(j && !j.finished) || sure(`Quit while ${j.kind === "build" ? "building" : "downloading"} ${j.name}?`, "Quitting stops it, and it starts again from the beginning next time.", "Quit anyway");
}
// The ways macOS ends the app: the window's close button and ⌘Q (the Mac
// menu's Quit closes the window, app/src-tauri/src/main.rs), and Quit from the
// Dock, logging out and shutting down, which wait for `quit_answer`
// (app/src-tauri/src/quit.rs). One question at a time: a second way out while
// it is open changes nothing.
let quitAsking = false;
async function quitAsked() {
  if (quitAsking) return false;
  quitAsking = true;
  // A fault here must not leave an app that can't be closed.
  try { return await mayQuit(); } catch (e) { console.warn("close", e); return true; } finally { quitAsking = false; }
}
if (window.__TAURI__ && window.__TAURI__.window) {
  window.__TAURI__.window.getCurrentWindow().onCloseRequested(async (ev) => { if (!(await quitAsked())) ev.preventDefault(); });
  window.__TAURI__.event.listen("quit-asked", async () => window.__TAURI__.core.invoke("quit_answer", { go: await quitAsked() }))
    .then(() => window.__TAURI__.core.invoke("quit_ready"));
}

// ---------- updates ----------
// The desktop app updates itself: at start, and every few hours while it runs,
// it asks the public downloads page for a newer build, downloads it in the
// background and installs it. With no career open it restarts on its own;
// with one open it asks first, so nothing unsaved is lost. An installed update
// waits for the restart, but the checks go on: a newer build found meanwhile
// replaces it, so one restart lands on the latest.
let updating = false;
let pendingVer = null; // the version installed on disk and waiting for a restart
function updateBar(html) {
  let b = $("#updatebar");
  if (!b) {
    b = document.createElement("div");
    b.id = "updatebar";
    b.className = "updatebar";
    document.body.appendChild(b);
  }
  b.innerHTML = html;
}
// `manual` is the Check for updates button and "Go back to the latest": it says
// so when updates are paused (versions.js), where the automatic check just waits.
async function checkUpdate(manual) {
  const T = window.__TAURI__;
  if (!T || !T.updater || updating) return;
  // Updates are paused while you stay on a build you went back to (Settings,
  // Other versions): the page stays on it until you go back to the latest.
  if (typeof verPin === "function" && (await verPin())) return manual ? "paused" : null;
  let up = null;
  try { up = await T.updater.check(); } catch (e) { console.warn("update check", e); return false; }
  if (!up) return pendingVer ? "pending" : null;
  // The running copy is still the old one, so the check keeps offering what is
  // already installed: leave that alone, only a different version goes on top.
  if (up.version === pendingVer) return "pending";
  updating = true;
  updateBar(`<b>Updating AFM to version ${esc(up.version)}…</b><small id="upmb"></small>`);
  // The app downloads it in pieces over eight connections (`install_update`
  // in app/src-tauri), not the updater's own one-connection download, which
  // took two minutes on a 700 Mbit line; it checks the signature, then installs.
  const stop = await T.event.listen("update-progress", (ev) => {
    const el = $("#upmb"), t = updateSize(ev.payload);
    if (el && t) el.textContent = t;
  }).catch(() => () => {});
  let ver;
  try {
    ver = await T.core.invoke("install_update");
  } catch (e) {
    updating = false;
    if (pendingVer) { await showPending(); return; }
    updateBar(`<b>The update didn't install.</b><small>${esc(e && e.message ? e.message : String(e))}. AFM tries again next time it starts.</small><button class="st-btn small glass" data-act="updclose">Close</button>`);
    return;
  } finally {
    stop();
  }
  updating = false;
  pendingVer = ver || up.version;
  // A career open, or a world being built or downloaded: never cut off.
  if (!(await updateBusy()).busy) return T.process.relaunch();
  await showPending();
}
// The update bar's size: "41 of 122 MB", or, when only the changes come down
// (a patch from this build, a few MB; `fetch_install` in app/src-tauri),
// "2.4 of 3.7 MB, only the changes".
function updateSize(p) {
  const { got, total, patch } = p || {};
  if (!total) return "";
  const mb = (n) => (total < 20e6 ? (n / 1e6).toFixed(1) : Math.round(n / 1e6));
  return `${mb(got)} of ${mb(total)} MB${patch ? ", only the changes" : ""}`;
}
async function updateBusy() {
  const working = await api("job").then((j) => !!(j && !j.finished), () => false);
  return { working, busy: !!((S.status && S.status.you) || working) };
}
// The prompt for the version waiting on disk.
async function showPending() {
  const { working } = await updateBusy();
  updateBar(`<b>Version ${esc(pendingVer)} is installed.</b><small>${working ? "Restart once the world you're building or downloading is ready." : "Restart to use it."}</small><button class="st-btn small primary" data-act="updrestart">Restart now</button>`);
}
document.addEventListener("click", async (ev) => {
  const a = ev.target.closest("[data-act=updrestart],[data-act=updclose]");
  if (!a) return;
  if (a.dataset.act === "updrestart") { if (await mayQuit()) window.__TAURI__.process.relaunch(); }
  else { const b = $("#updatebar"); if (b) b.remove(); }
});
setTimeout(checkUpdate, 3000);
setInterval(checkUpdate, 3 * 3600 * 1000);
// With a restart pending, look more often: a newer build replaces the waiting one.
setInterval(() => { if (pendingVer) checkUpdate(); }, 20 * 60 * 1000);

// ---------- start ----------
// A page opened in its own window (⌘-click) carries its route in the
// address: #player?id=12&tab=Stats.
function routeFromHash() {
  const h = decodeURIComponent(location.hash.slice(1));
  if (!h) return null;
  const [screen, q] = h.split("?");
  const args = {};
  for (const kv of (q || "").split("&").filter(Boolean)) {
    const [k, v] = kv.split("=");
    args[k] = /^-?\d+$/.test(v) ? Number(v) : v;
  }
  return { screen, args };
}
(async () => {
  applyPrefs();
  try {
    const h = await api("hello");
    if (h.loaded) {
      S.status = await api("status");
      const r = routeFromHash();
      const inCareer = S.status.mine || S.status.you;
      if (inCareer && r && r.screen) { S.route = { screen: screenFor(r.screen), args: r.args, root: true }; render(); return; }
      go(inCareer ? "home" : "start", {}, { push: false, root: true });
    } else go("start", {}, false);
  } catch (e) {
    $("#app").innerHTML = `<div class="setup"><div class="h1">AFM can't reach the game</div><p class="sub">${esc(e.message || e)}</p></div>`;
  }
})();
