// Lane screens: core (docs/final-build/plan.md). Registers screens.<name>.
"use strict";
/* Lane 9 · the screens' core (final build): the shared components every
 * screen uses, and the core screens (Home, Inbox, the player page, News,
 * Calendar, Standings, the team, coach and career pages, My players,
 * Leaderboards and the player finder, History, Settings, Compare).
 *
 * Components (other lanes call these; all are globals):
 *
 *   rich(text)                  The game's link markup to HTML. [[p:12|Name]]
 *                               a player, [[c:7|Name]] a coach,
 *                               [[t:college:45|Iowa]] a team (nfl, college,
 *                               hs), [[g:3|text]] one of your kept games,
 *                               [[d:2026-03-14|text]] a calendar day,
 *                               [[s:screen?k=v|text]] any screen. Everything
 *                               else is escaped. Use it for every line the
 *                               engine wrote (L1). api("linked", {texts})
 *                               links plain lines the same way.
 *   linkTo(screen, args, html)  One link by hand (data-go with arguments).
 *   teamA(team) / teamChip(team) A team link / a team link with its mark.
 *   pageHead({kicker, title, sub, actions, goto})
 *                               A screen's title block; goto is the "Go to"
 *                               line from gotoFor(screen, args) (L2).
 *   GOTO[screen](args, data)    The topic 17 map of where each screen leads;
 *                               other lanes add theirs: GOTO.myscreen = ...
 *   tabs(key, list, current)    A tab bar; tabOf(key, list, args) reads the
 *                               current one (kept in the route, so back
 *                               returns to it, L4). tabRow(items) draws any
 *                               row; pageTabs(row) marks a page's own row,
 *                               which a host lifts into its bar (N3).
 *   table(key, cols, rows, opts) The sortable table (S8) on Showtime's
 *                               table (stTable, K3: the pinned name, the
 *                               column picker, the count and the search):
 *                               click a column to sort, shift-click for a
 *                               second sort, saved views, the filter
 *                               builder, chips ("On my list", "Has my
 *                               note"), compare up to five, CSV, arrow keys
 *                               and Enter. cols: {k, t, l (left), f (cell
 *                               HTML), v (sort value), tip, hide (off by
 *                               default), stat (a leaderboard key: the cell
 *                               opens that leaderboard)}. opts: {sort,
 *                               groupBy, empty, groups, select(row) -> id
 *                               (compare), tools: false, mineChip, noun,
 *                               total (the rows the game has when it sent
 *                               fewer)}.
 *   bigTable(cfg)               The engine-paged table for tens of thousands
 *                               of rows (leaders, the finder): it asks the
 *                               game for the rows it draws as you scroll.
 *   hover cards                 Any data-go link to a player, coach, team or
 *                               game shows its card after a short hover (L5).
 *   openBeside(screen, args)    The page beside the screen (shift-click, L6);
 *   openWindow(screen, args)    its own window (⌘-click).
 *   ctxMenu(ev, items)          A right-click menu; names get one by
 *                               themselves (S10).
 *   openFind(q)                 The search palette (⌘K, S6).
 *   showLetter(id)              The inbox's full-screen letter (10c).
 *   spark(values) / bars(rows)  Small charts.
 *   posterScene(kind, colors)   The drawn scene on a storyline poster (9c).
 *   face(p, size)               The face slot: a silhouette with initials; `man` (a player's
 *                               id) puts his picture in it (faces.js);
 *                               the player page's gets his picture from
 *                               screens/faces.js.
 *   showReveals(n)              The big moments (topic 9), from the game.
 *   PLAYER_TAB_GROUPS           The player page's tabs, every one in one
 *                               table: the groups on the top row, each with
 *                               its own row of tabs. A lane draws its tab
 *                               with playerTab(name, {show(p), draw(p)});
 *                               the name must be in the table.
 *   noteBox(about, page)        "Add a note" anywhere: about {kind, id, name}.
 */

// ---------- links (L1) ----------
// To a desk that is the head coach's (nav.js, `navShut`) an assistant gets
// the words alone; a button, a chip or a signpost ("Cap sheet ›") goes.
function linkTo(screen, args, html, cls = "link") {
  if (navShut(screen)) return cls !== "link" || /›\s*$/.test(html) ? "" : html;
  return `<a class="${cls}" data-go="${esc(screen)}" data-args='${esc(JSON.stringify(args || {}))}'>${html}</a>`;
}
function rich(text) {
  const s = String(text ?? "");
  let out = "";
  let i = 0;
  while (i < s.length) {
    const a = s.indexOf("[[", i);
    if (a < 0) { out += esc(s.slice(i)); break; }
    const b = s.indexOf("]]", a);
    const bar = s.indexOf("|", a);
    if (b < 0 || bar < 0 || bar > b) { out += esc(s.slice(i, a + 2)); i = a + 2; continue; }
    out += esc(s.slice(i, a));
    const target = s.slice(a + 2, bar);
    const label = esc(s.slice(bar + 1, b));
    const k = target.slice(0, target.indexOf(":"));
    const v = target.slice(target.indexOf(":") + 1);
    switch (k) {
      case "p": out += `<a class="link name" data-go="player" data-id="${esc(v)}">${label}</a>`; break;
      case "c": out += `<a class="link name" data-go="coach" data-id="${esc(v)}">${label}</a>`; break;
      case "t": { const [kind, id] = v.split(":"); out += `<a class="link team" data-go="team" data-kind="${esc(kind)}" data-id="${esc(id)}">${label}</a>`; break; }
      case "g": out += `<a class="link" data-go="game" data-index="${esc(v)}">${label}</a>`; break;
      case "d": out += `<a class="link" data-go="calendar" data-args='${esc(JSON.stringify({ day: v }))}'>${label}</a>`; break;
      case "s": {
        const [scr, q] = v.split("?");
        const args = {};
        for (const kv of (q || "").split("&").filter(Boolean)) { const [x, y] = kv.split("="); args[x] = /^-?\d+$/.test(y) ? Number(y) : decodeURIComponent(y || ""); }
        out += linkTo(scr, args, label);
        break;
      }
      default: out += label;
    }
    i = b + 2;
  }
  return out;
}
const plainText = (t) => String(t ?? "").replace(/\[\[[^|\]]*\|([^\]]*)\]\]/g, "$1");
function teamA(t, text) {
  if (!t || !t.ref) return esc(text ?? (t && t.name) ?? "");
  return `<a class="link team" data-go="team" data-kind="${t.ref.kind}" data-id="${t.ref.id}">${esc(text ?? t.name)}</a>`;
}
function teamChip(t, size = 20) {
  if (!t) return "";
  return `<span class="teamcell">${mark(t, size)} ${teamA(t)}</span>`;
}
const stars = (n) => (n ? `<span class="stars" title="${n}-star recruit">${"★".repeat(n)}<i>${"★".repeat(Math.max(0, 5 - n))}</i></span>` : "");

// ---------- page heads and the "Go to" line (L2) ----------
const GOTO = {};
// Each chip asks the sidebar's table whether your seat has its screen
// (nav.js, navChip): a chip to a screen you don't have goes.
function gotoLine(items) {
  const list = (items || []).map(navChip).filter(Boolean);
  if (!list.length) return "";
  return `<nav class="goto" aria-label="Go to"><span class="st-label">Go to</span>${list.map(([label, scr, args]) => linkTo(scr, args || {}, esc(label), "gochip")).join("")}</nav>`;
}
function gotoFor(screen, args, data) {
  try { return GOTO[screen] ? gotoLine(GOTO[screen](args || {}, data || {})) : ""; } catch (e) { return ""; }
}
// The Go to lines in a page a host draws, without the chips its row already
// shows: a plain chip to one of the host's tabs goes, and a line left with
// none goes (hosts.js, N3). Career story's line named Office and Your
// profile under those very tabs. Reads gotoLine's own markup.
function gotoWithout(html, keys) {
  return html.replace(/<nav class="goto" aria-label="Go to">([\s\S]*?)<\/nav>/g, (line, inner) => {
    const kept = inner.replace(/<a class="gochip" data-go="([^"]*)" data-args='\{\}'>[\s\S]*?<\/a>/g, (chip, go) => (keys.includes(go) ? "" : chip));
    return kept.includes('class="gochip"') ? `<nav class="goto" aria-label="Go to">${kept}</nav>` : "";
  });
}
function pageHead({ kicker = "", title: t = "", sub = "", actions = "", goto = "" }) {
  return `<header class="phead"><div class="phead-copy">${kicker ? `<div class="st-label">${kicker}</div>` : ""}<div class="h1">${t}</div>${sub ? `<p class="sub">${sub}</p>` : ""}</div>${actions ? `<div class="phead-act">${actions}</div>` : ""}</header>${goto}`;
}
const teamArgs = (a) => (a && a.kind ? { kind: a.kind, id: a.id } : {});
// Another league's club has no training week in the game (minor bug B42).
const goTraining = () => (seatKind() === "other" ? null : ["Training", "training"]);
GOTO.roster = (a) => [["Depth chart", "depth"], goTraining(), ["Schedule", "schedule", teamArgs(a)], ["Staff", "staff", teamArgs(a)], ["Team page", "team", teamArgs(a)], ["Leaderboards", "leaders"]];
GOTO.depth = () => [["Squad", "roster"], goTraining(), ["Schedule", "schedule"]];
GOTO.training = () => [["Squad", "roster"], ["Depth chart", "depth"], ["Staff", "staff"]];
GOTO.recruiting = () => [["My players", "myplayers"], ["Player finder", "finder"], ["Recruiting mail", "inbox", { key: "Recruiting" }]];
GOTO.contracts = () => [["Squad", "roster"], ["Money mail", "inbox", { key: "Money" }]];
// The schedule page's own line (update 2, lane 6, B4): Standings, Calendar
// and the next opponent (your game day hub, or that team's page).
GOTO.schedule = (a, x) => {
  const opp = x && x.next_opp;
  const next = opp ? (x.mine ? [`Next opponent: ${opp.name}`, "gameday"] : [`Next opponent: ${opp.name}`, "team", { kind: opp.ref.kind, id: opp.ref.id }]) : null;
  return [["Standings", "standings"], ["Calendar", "calendar"], next, x && x.mine && x.level !== undefined && seatKind() !== "other" ? ["The year", "year"] : null];
};
GOTO.games = () => [["Schedule", "schedule"], ["Standings", "standings"], ["Leaderboards", "leaders"]];
GOTO.staff = (a) => [["Team page", "team", teamArgs(a)], ["Your profile", "you"]];
GOTO.game = () => [["Game pages", "games"], ["Schedule", "schedule"], ["Standings", "standings"]];
// The first playable's team screens draw their own heads; their Go-to line
// is added under the first heading after they draw.
const GOTO_AFTER = ["roster", "depth", "training", "recruiting", "contracts", "schedule", "games", "staff", "game"];

// ---------- tabs (L4) ----------
// One row of tabs: tabs() and the hosts' rows (hosts.js), on Showtime's tabs
// (stTabs, showtime.js; sanity check seed 402, K2).
// items: {name, on, data, badge}, where data holds the button's data-*
// attributes ({act: "tab", key: "ytab"}); cls the row's classes ("large",
// "inline" in a head that draws its own line).
function tabRow(items, cls = "") {
  const data = (d) => Object.entries(d || {}).map(([k, v]) => `data-${k}="${esc(v)}"`).join(" ");
  return stTabs(cls ? `class="${cls}"` : "", items.map((t, i) => [i, esc(t.name), { badge: t.badge || null, attrs: data(t.data) }]), (i) => !!items[i].on);
}
function tabs(key, list, cur, cls = "") {
  return tabRow(list.map((t) => {
    const name = typeof t === "string" ? t : t.name;
    return { name, on: name === cur, badge: typeof t === "string" ? "" : t.badge, data: { act: "tab", key, t: name } };
  }), cls);
}
// A page's own tab row: pageTabs(tabs(key, list, cur)). Drawn on its own,
// the page shows the row where it stands; drawn by a host as one of its
// tabs, the host lifts the row into its bar as the second row under its
// own (hosts.js, hostTabs), so a page shows one row of tabs, not two
// (sanity check seed 402, N3).
const PAGE_TABS = ["<!--page-tabs-->", "<!--/page-tabs-->"];
const pageTabs = (row) => (row ? PAGE_TABS[0] + row + PAGE_TABS[1] : "");
function tabOf(key, list, args) {
  const k = keep(key, { t: list[0] });
  if (args && args.tab && list.includes(args.tab)) k.t = args.tab;
  if (!list.includes(k.t)) k.t = list[0];
  return k.t;
}

// ---------- the table (S8) ----------
// Per-table settings live in S.keep (this session) and saved views in
// prefs (this browser): columns shown, filters, chips, picked rows.
const TBL = {};
function tableState(key, cols) {
  const t = keep("tbl:" + key, { hidden: null, filters: [], chips: {}, picked: [] });
  if (!t.hidden) t.hidden = cols.filter((c) => c.hide).map((c) => c.k);
  return t;
}
const cellValue = (c, r) => (c.v || ((x) => x[c.k]))(r);
function applyFilters(rows, cols, st) {
  let list = rows;
  for (const f of st.filters) {
    const c = cols.find((c) => c.k === f.k);
    if (!c) continue;
    list = list.filter((r) => {
      const v = cellValue(c, r);
      if (f.op === "has") return plainText(typeof v === "object" && v ? v.name : v ?? "").toLowerCase().includes(String(f.v).toLowerCase());
      const n = Number(v), m = Number(f.v);
      if (Number.isNaN(n) || Number.isNaN(m)) return String(v) === String(f.v);
      return f.op === ">=" ? n >= m : f.op === "<=" ? n <= m : n === m;
    });
  }
  if (st.chips.listed) list = list.filter((r) => r.listed);
  if (st.chips.noted) list = list.filter((r) => r.noted);
  if (st.chips.mine) list = list.filter((r) => r.mine);
  return list;
}
// A list a remembered filter has emptied says which filters, and takes them
// all off with one button. `on` holds each filter's name as markup (a false
// one is off), `clear` puts the list back. With nothing on: null, so the
// list says its own words.
const UNFILTER = {};
function stFiltered(key, what, on, clear) {
  const names = on.filter(Boolean);
  if (!names.length) return null;
  UNFILTER[key] = clear;
  return stEmpty("", esc(what), `Filtered to ${names.map((n) => `<b>${n}</b>`).join(" · ")}.`, { label: "Clear filters", act: "unfilter", data: { key } });
}
function sortRows(list, cols, s) {
  const cmp = (k, dir) => {
    const c = cols.find((c) => c.k === k);
    if (!c) return () => 0;
    return (a, b) => {
      const x = cellValue(c, a), y = cellValue(c, b);
      if (typeof x === "string" || typeof y === "string") return String(x ?? "").localeCompare(String(y ?? "")) * -dir;
      return ((x ?? -1e9) - (y ?? -1e9)) * dir;
    };
  };
  if (!s.k) return list;
  const one = cmp(s.k, s.dir), two = s.k2 ? cmp(s.k2, s.dir2 || -1) : () => 0;
  return list.slice().sort((a, b) => one(a, b) || two(a, b));
}
// A table of players, found by its name cell's link to a player or his
// scouting file: the id of each row's player, or null for another table.
// A recruit's name opens his recruit file and a transfer's his portal file:
// both are players all the same.
const PLAYER_PAGES = ["player", "scout", "recruit_file", "portal_file"];
const PLAYER_CELL = new RegExp(`data-go="(?:${PLAYER_PAGES.join("|")})"[^>]*?data-id="(\\d+)"`);
function playerIdOf(cols, rows) {
  if (!rows.length) return null;
  const c = cols.find((x) => x.f && PLAYER_CELL.test(String(x.f(rows[0]) || "")));
  if (!c) return null;
  return (r) => { const m = PLAYER_CELL.exec(String(c.f(r) || "")); return m ? Number(m[1]) : null; };
}
// Long lists, drawn in steps. A table of more than LAZY_FROM rows draws
// LAZY_ROWS of them and the next LAZY_ROWS each time its box scrolls near the
// end; its search runs over every row it holds (by each row's own text), so
// a man far down the list is found and the count says the whole list's size.
// Its text is what the row's cells say, run together as the table's own
// search reads a row (`textContent`), so a row found here stays in view.
const LAZY_FROM = 600;
const LAZY_ROWS = 300;
const LAZY = {};
function lazyWords(q) {
  return stMenuNorm(q || "").split(/\s+/).filter(Boolean);
}
// The rows that have every word (any order, any case, accents or not).
function lazyFind(L, words) {
  if (!L.text) {
    const plain = { "&amp;": "&", "&lt;": "<", "&gt;": ">", "&quot;": '"', "&#39;": "'" };
    L.text = L.list.map((r) => stMenuNorm(L.build([r], null).html.replace(/<[^>]*>/g, "").replace(/&(?:amp|lt|gt|quot|#39);/g, (m) => plain[m])));
  }
  L.view = L.list.filter((_, i) => words.every((w) => L.text[i].includes(w)));
  L.found = L.view.length;
}
// Draws the view's rows from the top up to `to` (the first draw), or on.
function lazyDraw(L, to) {
  const end = Math.min(L.view.length, to);
  const made = L.build(L.view.slice(0, end), null);
  L.drawn = end;
  L.group = made.group;
  L.html = L.view.length ? made.html : L.found != null ? `<tr class="st-empty"><td colspan="${L.span}">${stEmpty("", "Nothing matches this search.")}</td></tr>` : "";
}
function lazyMore(t) {
  const L = LAZY[t.dataset.lazy];
  if (!L || L.drawn >= L.view.length || !t._box || !t._table) return;
  const box = t._box;
  if (box.scrollHeight - box.scrollTop - box.clientHeight > 900) return;
  const to = Math.min(L.view.length, L.drawn + LAZY_ROWS);
  const made = L.build(L.view.slice(L.drawn, to), L.group);
  L.drawn = to;
  L.group = made.group;
  t._table.tBodies[0].insertAdjacentHTML("beforeend", made.html);
}
// The scroll does not bubble: listen on the way down.
document.addEventListener("scroll", (ev) => {
  const box = ev.target;
  if (!box || !box.classList || !box.classList.contains("st-table-box")) return;
  const t = box.parentElement;
  if (t && t.dataset && t.dataset.lazy != null) lazyMore(t);
}, true);
// A search in a long list: draw the rows that match, from the top.
document.addEventListener("input", (ev) => {
  const f = ev.target;
  if (!f.classList || !f.classList.contains("st-table-find")) return;
  const t = f.closest("st-table");
  if (!t || !t._table || t.dataset.lazy == null) return;
  const L = LAZY[t.dataset.lazy];
  if (!L) return;
  const words = lazyWords(f.value);
  if (!words.length) {
    if (L.found == null) return;
    L.view = L.list;
    L.found = null;
    delete t.dataset.found;
  } else {
    lazyFind(L, words);
    t.dataset.found = String(L.found);
  }
  lazyDraw(L, LAZY_ROWS);
  t._table.tBodies[0].innerHTML = L.html;
  if (t._box) t._box.scrollTop = 0;
});
function table(key, cols, rows, opts = {}) {
  // Every player table gets a ⋯ on each row (SC4) and ticks for the move
  // bar (SC5), unless it says otherwise.
  const pidOf = opts.moves === false ? null : playerIdOf(cols, rows);
  if (pidOf) {
    opts = { ...opts, select: opts.select || pidOf, movebar: true };
    if (!cols.some((c) => c.k === "_more")) cols = [...cols, { k: "_more", t: "", tip: "Moves", v: () => 0, f: (r) => { const id = pidOf(r); return id == null ? "" : rowMore(id, plainText(r.name || "")); } }];
  }
  TBL[key] = { cols, rows, opts };
  const s = keep("sort:" + key, { k: opts.sort || null, dir: -1 });
  const st = tableState(key, cols);
  const list = sortRows(applyFilters(rows, cols, st), cols, s);
  const span = cols.length + (opts.select ? 1 : 0);
  // Every column is drawn; the table hides the ones you hid (Showtime's
  // column picker) and narrows a group over them.
  const groups = opts.groups
    ? `<tr>${opts.select ? "<th></th>" : ""}${opts.groups.map((g) => `<th colspan="${g.span}" class="${g.div ? "div" : ""}">${esc(g.t)}${g.who ? ` <small>· ${esc(g.who)}</small>` : ""}</th>`).join("")}</tr>`
    : "";
  const text = (c) => typeof cellValue(c, rows[0] || {}) === "string";
  const sorted = (c) => (s.k === c.k ? ` aria-sort="${(text(c) ? s.dir > 0 : s.dir < 0) ? "descending" : "ascending"}"` : "");
  // A table with the move bar ticks every row it shows at once (the header's box).
  const ids = opts.movebar ? shownIds(list, opts) : [];
  const all = ids.length > 0 && ids.every((id) => st.picked.includes(id));
  const pick = opts.select
    ? opts.movebar
      ? `<th class="tick" title="Tick every row shown, or untick them"><input type="checkbox" data-act="pickall" data-key="${esc(key)}" ${all ? "checked" : ""} aria-label="Tick every row shown"></th>`
      : `<th class="tick" title="Pick up to five to compare"></th>`
    : "";
  // A column that names a stat (h8) explains itself on hover (help.js).
  const head = pick + cols.map((c) => `<th data-sort="${key}|${c.k}" data-col="${esc(c.k)}" class="${c.l ? "l" : ""} ${c.div ? "div" : ""} ${s.k !== c.k && s.k2 === c.k ? "sort2" : ""}"${sorted(c)} ${c.h8 ? `data-h8="${esc(c.h8)}"` : `title="${esc((c.tip || c.t) + " · click to sort, shift-click for a second sort")}"`}>${esc(c.t)}</th>`).join("");
  // A long list is drawn in steps (LAZY_ROWS at a time, more as the table
  // scrolls) and its search runs over every row the screen holds, so a list
  // of thousands neither stops at a cut nor fills the page's memory.
  const lazy = list.length > LAZY_FROM;
  const build = (items, prev) => {
    let html = "";
    let lastGroup = prev;
    for (const r of items) {
      if (opts.groupBy && !s.k) {
        const g = opts.groupBy(r);
        if (g !== lastGroup) {
          html += `<tr class="group"><td colspan="${span}">${esc(g)}</td></tr>`;
          lastGroup = g;
        }
      }
      const pid = opts.select ? opts.select(r) : null;
      const pickCell = opts.select ? `<td class="tick"><input type="checkbox" data-act="pick" data-key="${esc(key)}" data-id="${pid}" ${st.picked.includes(pid) ? "checked" : ""} aria-label="Pick to compare"></td>` : "";
      const chips = (r.listed ? '<i class="chipdot listed" title="On my list"></i>' : "") + (r.noted ? '<i class="chipdot noted" title="Has my note"></i>' : "");
      html += `<tr class="${r.mine ? "mine" : ""} ${r.cls || ""}">${pickCell}${cols.map((c, i) => {
        const inner = c.f ? c.f(r) : esc(num(r[c.k]));
        const stat = c.stat ? ` data-stat="${esc(c.stat)}"` : "";
        return `<td class="${c.l ? "l" : ""} ${c.div ? "div" : ""} ${c.wrap ? "wrap" : ""} ${c.stat ? "statcell" : ""}"${stat}>${inner}${i === 0 && chips ? " " + chips : ""}</td>`;
      }).join("")}</tr>`;
    }
    return { html, group: lastGroup };
  };
  let body = "";
  let lazyAttrs = "";
  if (lazy) {
    const L = { list, view: list, build, drawn: 0, group: null, text: null, found: null, span };
    // A table drawn again in the same step (a tick, an offer) keeps its place
    // and its search: draw far enough down to hold the scroll it had.
    const was = typeof stTableScrolls !== "undefined" ? stTableScrolls.get(key) : null;
    const words = lazyWords(typeof stTableFinds !== "undefined" ? stTableFinds.get(key) : "");
    if (words.length) lazyFind(L, words);
    const need = was ? Math.ceil((was.top + 2400) / 30 / LAZY_ROWS) * LAZY_ROWS : 0;
    lazyDraw(L, Math.max(LAZY_ROWS, need));
    body = L.html;
    LAZY[key] = L;
    lazyAttrs = ` data-lazy="${esc(key)}" data-held="${list.length}"${L.found != null ? ` data-found="${L.found}"` : ""}`;
  } else {
    delete LAZY[key];
    body = build(list, null).html;
  }
  const on = [st.chips.listed && "On my list", st.chips.noted && "Has my note", st.chips.mine && "Mine", ...st.filters.map((f) => `${esc(colName(cols.find((c) => c.k === f.k) || {}) || f.k)} ${esc(FILTER_OPS[f.op] || f.op)} ${esc(f.v)}`)];
  const empty = (rows.length && stFiltered("tbl:" + key, "Nothing matches these filters.", on, () => { st.filters = []; st.chips = {}; }))
    || (!rows.length && opts.none)
    || stEmpty("", esc(rows.length ? "Nothing matches these filters." : opts.empty || "Nothing here yet."));
  const tools = opts.tools === false ? {} : tableTools(key, cols, st, rows, opts);
  return `${stTable(`class="warm" data-key="${esc(key)}"${lazyAttrs}`, `${groups}<tr>${head}</tr>`, body, {
    pin: (opts.pin || 1) + (opts.select ? 1 : 0), hidden: st.hidden, empty: lazy ? undefined : empty, find: lazy ? true : undefined, noun: opts.noun, total: opts.total,
    cols: opts.tools === false ? undefined : true, tools: tools.start, end: tools.end,
  })}${pidOf ? moveBar(key, st.picked) : ""}`;
}
// The columns you hide with Showtime's picker are this table's own: saved
// views keep them and the CSV leaves them out.
document.addEventListener("st-columns", (ev) => {
  const T = TBL[ev.detail.key];
  if (T) tableState(ev.detail.key, T.cols).hidden = ev.detail.hidden;
});
// The move bar under a table with ticked players (SC5): Compare and Add to
// my players everywhere, the desk's own bulk moves (the cut to 53), and
// the moves every ticked player shares.
const MOVEBAR_DESK = {
  fo_cut: [["53", "keep", "Keep on the 53"], ["Squad", "squad", "Cut and try for the practice squad"], ["Cut", "release", "Release"]],
};
// A screen's own buttons on its table's move bar (the recruiting board's
// pulls): a function of the ticked ids, its clicks the screen's.
const MOVEBAR_EXTRA = {};
const BULK = ["board", "unboard", "offer", "pull", "squad", "predraft", "block", "keep"];
// The most rows a table keeps ticked.
const PICK_MAX = 300;
// The ids of the rows a table shows, in its order, as many as can be ticked.
function shownIds(list, opts) {
  return list.map((r) => opts.select(r)).filter((id) => id != null).slice(0, PICK_MAX);
}
function moveBar(key, picked) {
  if (!picked.length) return "";
  const desk = (MOVEBAR_DESK[key] || []).map(([, cut, t]) => `<button class="st-btn small glass" data-act="mbplan" data-key="${esc(key)}" data-cut="${cut}">${esc(t)}</button>`).join("") + (MOVEBAR_EXTRA[key] ? MOVEBAR_EXTRA[key](picked) : "");
  return `<div class="movebar" data-key="${esc(key)}"><b>${picked.length} ticked</b>${picked.length >= 2 ? `<button class="st-btn small primary" data-act="compare" data-key="${esc(key)}">Compare${picked.length > 5 ? " the first five" : ""}</button>` : ""}<button class="st-btn small glass" data-act="mblist" data-key="${esc(key)}">Add to my players</button>${desk}<button class="st-btn small glass" data-act="mbmore" data-key="${esc(key)}">More moves ▾</button><span class="tspace"></span><button class="st-btn small glass" data-act="mbclear" data-key="${esc(key)}">Clear</button></div>`;
}
// A tick, a tick-all or Clear sets the table's boxes and its move bar in
// place: the ticks are the screen's own, so nothing goes to the game and the
// page isn't drawn again (Cain, 2026-12-13: each tick drew the whole page,
// so a long table jumped to its top, a short one moved and every tick took a
// second or two).
function ticksDrawn(key, el) {
  const T = TBL[key];
  const t = el.closest(".movebar") ? el.closest(".movebar").previousElementSibling : el.closest("st-table");
  // A table without the move bar counts its picks in its own tools: drawn again.
  if (!T || !T.opts.movebar || !t || t.tagName !== "ST-TABLE") return refresh(el);
  const st = tableState(key, T.cols);
  const list = sortRows(applyFilters(T.rows, T.cols, st), T.cols, keep("sort:" + key, { k: T.opts.sort || null, dir: -1 }));
  const ids = shownIds(list, T.opts);
  stTableTicks(t, st.picked, { row: 'input[data-act="pick"]', all: 'input[data-act="pickall"]', allOn: ids.length > 0 && ids.every((id) => st.picked.includes(id)) });
  const bar = moveBar(key, st.picked);
  const was = t.nextElementSibling && t.nextElementSibling.classList.contains("movebar") ? t.nextElementSibling : null;
  if (was && bar) was.outerHTML = bar;
  else if (was) was.remove();
  else if (bar) t.insertAdjacentHTML("afterend", bar);
}
async function moveBarAct(act, el) {
  const key = el.dataset.key;
  const T = TBL[key];
  if (!T) return false;
  const st = tableState(key, T.cols);
  const ids = st.picked.slice();
  const each = async (cmd, argsOf, done) => {
    let ok = 0, last = "";
    for (const id of ids) {
      try { await api(cmd, argsOf(id)); ok++; } catch (e) { last = e.message || String(e); }
    }
    toast(`${done(ok)}${last && ok < ids.length ? ` ${ids.length - ok} not: ${last}` : ""}`);
    peekForget();
    S.status = null;
    refresh(el);
  };
  switch (act) {
    case "mbclear": st.picked = []; ticksDrawn(key, el); return true;
    case "mblist": await each("list_add", (id) => ({ id }), (n) => `${n} on your list.`); return true;
    case "mbplan": {
      // One call for the ticked players: one question for the cut, and one
      // answer with when it lands (lane L6).
      try { toast((await api("fo_plan", { ids, cut: el.dataset.cut })).text); } catch (e) { toast(e.message || String(e)); }
      peekForget();
      S.status = null;
      refresh(el);
      return true;
    }
    case "mbmore": {
      let lists = [];
      try { lists = await Promise.all(ids.map((id) => api("moves", { id }))); } catch (e) { toast(e.message); return true; }
      const sig = (m) => `${m.k}|${m.squad || ""}|${m.list ?? ""}|${m.on ?? ""}`;
      // One press for all of them: only what every one is open to today.
      lists = lists.map((l) => (l || []).filter((m) => !m.why));
      const common = (lists[0] || []).filter((m) => BULK.includes(m.k) && lists.every((l) => l.some((x) => sig(x) === sig(m))));
      const r = el.getBoundingClientRect();
      const cmd = { board: "recruit_add", unboard: "recruit_remove", offer: "recruit_offer", squad: "set_squad", predraft: "board_list", block: "fo_block", keep: "keep_talk" };
      const pullAll = async () => {
        // The game asks first, with what the pulls cost (lane A1).
        try { toast((await api("recruit_pull_many", { ids })).text); } catch (e) { toast(e.message || String(e)); }
        peekForget();
        S.status = null;
        refresh(el);
      };
      // Pulls go out in one call, with one answer: the old staff's offers in
      // your fresh start cost nothing, and a mix says which did.
      const pullMove = (l) => l.find((x) => x.k === "pull");
      const pulls = lists.every(pullMove) ? [{ label: `Pull ${ids.length === 1 ? "the offer" : `the ${ids.length} offers`}`, run: pullAll }] : [];
      // Offers go out in one call with one confirm, and the board's removals
      // in one call with one undo (lane A1).
      const many = (c) => async () => {
        try { toast((await api(c, { ids })).text); } catch (e) { toast(e.message || String(e)); }
        peekForget();
        S.status = null;
        refresh(el);
      };
      const items = [...pulls, ...common.filter((m) => m.k !== "pull").map((m) => ({ label: m.t, run: m.k === "offer" ? many("recruit_offer_many") : m.k === "unboard" ? many("recruit_remove_many") : () => each(cmd[m.k], (id) => ({ id, squad: m.squad, list: m.list, on: m.on }), (n) => `${m.t}: ${n} done.`) }))];
      ctxMenu({ preventDefault() {}, clientX: r.left, clientY: r.top - 8 - 32 * Math.max(1, items.length) }, items.length ? items : [{ label: "No other move fits every ticked player", run: () => {} }]);
      return true;
    }
  }
  return false;
}
// The table's own controls on its bar: chips and filters at the start;
// compare, saved views and CSV at the end (the columns, the count and the
// search are Showtime's).
function tableTools(key, cols, st, rows, opts) {
  const has = (k) => rows.some((r) => r[k]);
  const chip = (k, label) => `<button class="tchip" data-act="tchip" data-key="${esc(key)}" data-k="${k}" aria-pressed="${!!st.chips[k]}">${label}</button>`;
  const chips = [has("listed") || st.chips.listed ? chip("listed", '<i class="chipdot listed"></i>On my list') : "", has("noted") || st.chips.noted ? chip("noted", '<i class="chipdot noted"></i>Has my note') : "", opts.mineChip ? chip("mine", "Mine") : ""].join("");
  const filters = st.filters.map((f, i) => `<span class="tfilter">${esc(colName(cols.find((c) => c.k === f.k) || {}) || f.k)} ${esc(FILTER_OPS[f.op] || f.op)} <b>${esc(f.v)}</b><button data-act="tfdel" data-key="${esc(key)}" data-i="${i}" aria-label="Remove filter">×</button></span>`).join("");
  const views = (prefs.views && prefs.views[key]) || [];
  const compare = opts.movebar ? "" : opts.select && st.picked.length >= 2 ? `<button class="st-btn small primary" data-act="compare" data-key="${esc(key)}">Compare ${st.picked.length}</button>` : opts.select && st.picked.length ? `<span class="muted small">${st.picked.length} picked · up to five</span>` : "";
  return {
    start: `${chips}${filters}<button class="tbtn" data-act="tfilter" data-key="${esc(key)}">+ Filter</button>`,
    end: `${compare}${views.length ? stMenu(`class="small" data-act="tview" data-key="${esc(key)}" aria-label="Saved views"`, [["", "Saved views"], ...views.map((v, i) => [i, v.name])], "") : ""}<button class="tbtn" data-act="tsave" data-key="${esc(key)}" title="Keep these columns, filters and sort as a view">Save view</button>${opts.csv !== false ? `<button class="tbtn" data-act="tcsv" data-key="${esc(key)}" title="Save the table as a CSV file">CSV</button>` : ""}`,
  };
}

function menuAt(el, html, onClick) {
  closeMenu();
  const r = el.getBoundingClientRect();
  const m = document.createElement("div");
  m.className = "popmenu";
  m.innerHTML = html;
  document.body.appendChild(m);
  m.style.left = Math.max(12, Math.min(window.innerWidth - m.offsetWidth - 12, r.left)) + "px";
  m.style.top = Math.max(12, Math.min(window.innerHeight - m.offsetHeight - 12, r.bottom + 6)) + "px";
  // A pick that asks the game is the control's action: it says it is busy
  // while the game works on it (`acting`).
  m.addEventListener("click", (ev) => { ev.stopPropagation(); if (onClick) acting(el instanceof Element ? el : null, ev, () => onClick(ev)); });
  setTimeout(() => document.addEventListener("click", (e) => { if (!m.contains(e.target)) closeMenu(); }, { once: true }), 0);
  return m;
}
function closeMenu() { document.querySelectorAll(".popmenu").forEach((m) => m.remove()); }
// A column's short name for menus and filter chips: its title when it has
// words, else the head of its tip ("#" with "Your order: ..." reads "Your
// order"). The tip stays on the option as its hover text.
function colName(c) {
  const t = String(c.t || "").trim();
  if (/\p{L}/u.test(t)) return t;
  if (t === "★") return "Stars";
  const head = String(c.tip || "").split(/[:(]/)[0].trim();
  return head.length && head.length <= 24 ? head : t === "#" ? "Rank" : t;
}
const FILTER_OPS = { ">=": "at least", "<=": "at most", "=": "is", has: "contains" };
// The add-a-filter form both filter menus share: the field on its own line,
// then how, the value and Add on one line, sized to fit with no scrolling.
function filterForm(ids, fields, ops) {
  return `<div class="st-label">Add a filter</div><div class="fbuild">${stMenu(`id="${ids[0]}" aria-label="Field"`, fields.map(([v, t, tip]) => [v, t, { tip }]))}<div class="frow">${stMenu(`id="${ids[1]}" aria-label="How"`, ops.map((o) => [o, FILTER_OPS[o]]))}<input id="${ids[2]}" placeholder="Value" aria-label="Value" autocomplete="off"><button class="fadd" data-x="add">Add</button></div></div>`;
}

async function tableAct(act, el) {
  const key = el.dataset.key;
  const T = TBL[key];
  if (!T) return false;
  const st = tableState(key, T.cols);
  switch (act) {
    case "tchip": st.chips[el.dataset.k] = !st.chips[el.dataset.k]; refresh(el); return true;
    case "tfdel": st.filters.splice(Number(el.dataset.i), 1); refresh(el); return true;
    case "tfilter": {
      const fields = T.cols.filter((c) => colName(c)).map((c) => [c.k, colName(c), c.tip]);
      const m = menuAt(el, filterForm(["fk", "fop", "fv"], fields, [">=", "<=", "=", "has"]), (ev) => {
        if (!ev.target.closest('[data-x="add"]')) return;
        const v = m.querySelector("#fv").value.trim();
        if (!v) return;
        st.filters.push({ k: m.querySelector("#fk").value, op: m.querySelector("#fop").value, v });
        closeMenu();
        refresh();
      });
      const inp = m.querySelector("#fv");
      inp.focus();
      inp.addEventListener("keydown", (e) => { if (e.key === "Enter") m.querySelector('[data-x="add"]').click(); });
      return true;
    }
    case "tsave": {
      const name = await ask("Save this view", { placeholder: "A name, like \"Senior corners\"", ok: "Save view", note: "Keeps the columns, filters and sort of this table, in this browser." });
      if (!name) return true;
      prefs.views = prefs.views || {};
      (prefs.views[key] = prefs.views[key] || []).push({ name, hidden: st.hidden, filters: st.filters, chips: st.chips, sort: S.keep["sort:" + key] });
      savePrefs();
      toast(`View saved: ${name}`);
      refresh();
      return true;
    }
    case "tcsv": {
      const cols = T.cols.filter((c) => !st.hidden.includes(c.k));
      const list = sortRows(applyFilters(T.rows, T.cols, st), T.cols, keep("sort:" + key, { k: null, dir: -1 }));
      const cell = (c, r) => {
        const v = c.csv ? c.csv(r) : r[c.k];
        const s = plainText(typeof v === "object" && v ? v.name ?? (Array.isArray(v) ? v.join("-") : "") : v ?? "");
        return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
      };
      const text = [cols.map((c) => c.tip || c.t).join(","), ...list.map((r) => cols.map((c) => cell(c, r)).join(","))].join("\n");
      try { const r = await api("export_text", { name: key, text }); toast("Saved " + r.path); } catch (e) { toast(e.message); }
      return true;
    }
    case "pick": {
      const id = Number(el.dataset.id);
      st.picked = el.checked ? [...st.picked.filter((x) => x !== id), id].slice(-PICK_MAX) : st.picked.filter((x) => x !== id);
      ticksDrawn(key, el);
      return true;
    }
    case "pickall": {
      // Every row the table shows now, after its filters, in its order (the
      // first PICK_MAX of a longer table).
      const list = sortRows(applyFilters(T.rows, T.cols, st), T.cols, keep("sort:" + key, { k: T.opts.sort || null, dir: -1 }));
      const all = list.map((r) => T.opts.select(r)).filter((id) => id != null);
      const shown = shownIds(list, T.opts);
      if (el.checked) {
        const rest = st.picked.filter((x) => !all.includes(x));
        st.picked = [...rest.slice(-(PICK_MAX - shown.length)), ...shown];
        if (all.length > shown.length) toast(`Ticked the first ${shown.length} of ${all.length}.`);
      } else st.picked = st.picked.filter((x) => !all.includes(x));
      ticksDrawn(key, el);
      return true;
    }
    case "compare": go("compare", { ids: st.picked.slice(0, 5) }); return true;
  }
  return false;
}
document.addEventListener("change", (ev) => {
  const t = ev.target;
  if (!t.dataset) return;
  if (t.dataset.act === "tview" && t.value !== "") {
    const key = t.dataset.key;
    const v = prefs.views[key][Number(t.value)];
    const st = tableState(key, TBL[key].cols);
    Object.assign(st, { hidden: v.hidden || [], filters: v.filters || [], chips: v.chips || {} });
    if (v.sort) S.keep["sort:" + key] = { ...v.sort };
    refresh(t);
  }
});
// Arrow keys move through a table's rows; Enter opens the row (S8).
document.addEventListener("keydown", (ev) => {
  if (!["ArrowDown", "ArrowUp", "Enter"].includes(ev.key) || ev.metaKey || ev.altKey) return;
  if (ev.target.closest && ev.target.closest("input, textarea, st-menu, button")) return;
  if (document.querySelector(".letter-room, .find-room, .overlay, .st-moment.fixed")) return;
  const rows = [...document.querySelectorAll(".view st-table tbody tr:not(.group):not(.sub):not(.spacer):not(.st-out):not(.st-empty)")];
  if (!rows.length) return;
  let i = rows.findIndex((r) => r.classList.contains("kbd"));
  if (ev.key === "Enter") {
    if (i < 0) return;
    const a = rows[i].querySelector("[data-go]");
    if (a) { ev.preventDefault(); a.click(); }
    return;
  }
  ev.preventDefault();
  if (i >= 0) rows[i].classList.remove("kbd");
  i = ev.key === "ArrowDown" ? Math.min(rows.length - 1, i + 1) : Math.max(0, i < 0 ? 0 : i - 1);
  rows[i].classList.add("kbd");
  rows[i].scrollIntoView({ block: "nearest" });
});

// ---------- the engine-paged table (S8, S9) ----------
// cfg: {key, cmd, args, cols, sort, empty, onMeta, picker (false: no
// column picker), pin (the columns that stay in view, 1 by default)}. The game sorts and
// filters; the page draws only the rows in view and asks for more as you
// scroll.
const BIG = {};
function bigTable(cfg) {
  BIG[cfg.key] = { ...cfg, cache: new Map(), total: null, pending: new Set() };
  const s = keep("sort:" + cfg.key, { k: cfg.sort || null, dir: -1 });
  const head = cfg.cols.map((c) => `<th ${c.nosort ? "" : `data-sort="${cfg.key}|${c.k}"`} data-col="${esc(c.k)}" class="${c.l ? "l" : ""} ${s.k !== c.k && s.k2 === c.k ? "sort2" : ""}"${s.k === c.k ? ` aria-sort="${s.dir < 0 ? "descending" : "ascending"}"` : ""} ${c.h8 ? `data-h8="${esc(c.h8)}"` : `title="${esc(c.tip || c.t)}"`}>${esc(c.t)}</th>`).join("");
  // The game sorts and counts the rows (the line under the table): the
  // table's own search would see only the rows in view.
  return `${stTable(`class="warm big" data-big="${esc(cfg.key)}" data-key="big:${esc(cfg.key)}"`, `<tr>${head}</tr>`, `<tr class="st-empty"><td colspan="${cfg.cols.length}">${stEmpty("", "Loading…")}</td></tr>`, { find: false, cols: cfg.picker, pin: cfg.pin })}<div class="bigfoot muted small" data-bigfoot="${esc(cfg.key)}"></div>`;
}
async function bigFill(key) {
  const B = BIG[key];
  const part = document.querySelector(`[data-big="${key}"]`);
  const box = part && part.querySelector(".st-table-box");
  if (!B || !box) return;
  const rowH = 34, page = 100;
  const from = Math.max(0, Math.floor(box.scrollTop / rowH) - 20);
  const to = from + Math.ceil((box.clientHeight || 600) / rowH) + 40;
  const s = S.keep["sort:" + key] || {};
  for (let p = Math.floor(from / page); p <= Math.floor(to / page); p++) {
    if (B.cache.has(p) || B.pending.has(p) || (B.total != null && p * page >= B.total)) continue;
    B.pending.add(p);
    try {
      const r = await api(B.cmd, { ...B.args, offset: p * page, limit: page, sort: s.k || undefined, dir: s.dir, sort2: s.k2 || undefined, dir2: s.dir2 });
      B.total = r.total;
      B.cache.set(p, r.rows);
      if (B.onMeta) B.onMeta(r);
    } catch (e) { toast(e.message); }
    B.pending.delete(p);
  }
  if (!box.isConnected) return;
  const total = B.total ?? 0;
  const cols = B.cols;
  const end = Math.min(total, to);
  let html = from ? `<tr class="spacer" style="height:${from * rowH}px"><td colspan="${cols.length}"></td></tr>` : "";
  for (let i = from; i < end; i++) {
    const r = (B.cache.get(Math.floor(i / page)) || [])[i % page];
    if (!r) { html += `<tr class="spacer" style="height:${rowH}px"><td colspan="${cols.length}"></td></tr>`; continue; }
    const chips = (r.listed ? '<i class="chipdot listed" title="On my list"></i>' : "") + (r.noted ? '<i class="chipdot noted" title="Has my note"></i>' : "");
    html += `<tr class="${r.mine ? "mine" : ""}" style="height:${rowH}px">${cols.map((c) => `<td class="${c.l ? "l" : ""} ${c.stat ? "statcell" : ""}"${c.stat ? ` data-stat="${esc(c.stat)}"` : ""}>${c.f ? c.f(r) : esc(num(r[c.k]))}${c.chips && chips ? " " + chips : ""}</td>`).join("")}</tr>`;
  }
  if (total > end) html += `<tr class="spacer" style="height:${(total - end) * rowH}px"><td colspan="${cols.length}"></td></tr>`;
  box.querySelector("tbody").innerHTML = total ? html : `<tr class="st-empty"><td colspan="${cols.length}">${B.none || stEmpty("", esc(B.empty || "Nothing matches."))}</td></tr>`;
  const foot = document.querySelector(`[data-bigfoot="${key}"]`);
  if (foot) foot.textContent = total ? `${numText(total)} row${total === 1 ? "" : "s"} · the game sorts them all` : "";
}
function bigWire() {
  for (const part of document.querySelectorAll("[data-big]")) {
    const box = part.querySelector(".st-table-box");
    if (!box || box._wired) continue;
    box._wired = true;
    let t = 0;
    box.addEventListener("scroll", () => { cancelAnimationFrame(t); t = requestAnimationFrame(() => bigFill(part.dataset.big)); }, { passive: true });
    bigFill(part.dataset.big);
  }
}

// ---------- small charts ----------
function spark(values, { w = 160, h = 36, color = "var(--accent)" } = {}) {
  const v = values.filter((x) => x != null);
  if (v.length < 2) return "";
  const lo = Math.min(...v), hi = Math.max(...v), span = hi - lo || 1;
  const pts = values.map((x, i) => `${((i / (values.length - 1)) * w).toFixed(1)},${(h - 3 - ((x - lo) / span) * (h - 6)).toFixed(1)}`).join(" ");
  return `<svg class="spark" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" aria-hidden="true"><polyline points="${pts}" fill="none" stroke="${color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
}
function bars(rows, { max } = {}) {
  const m = max || Math.max(1, ...rows.map((r) => r.value));
  return `<div class="bars">${rows.map((r) => `<div class="barrow"><span>${r.label}</span><i style="--w:${Math.round((r.value / m) * 100)}%"></i><b>${esc(r.text ?? r.value)}</b></div>`).join("")}</div>`;
}

// ---------- the face slot ----------
function face(p, size = 96) {
  const c = p.colors || (p.team && p.team.colors) || ["#3a3f4a", "#1c1f27"];
  return `<span class="face sil"${p.man != null ? ` data-man="${esc(p.man)}"` : ""} style="--s:${size}px;--c1:${c[0]};--c2:${c[1] || c[0]}" aria-hidden="true"><svg viewBox="0 0 100 100"><circle cx="50" cy="38" r="19"/><path d="M12 100c4-25 19-37 38-37s34 12 38 37z"/></svg><b>${esc(p.initials || initials(p.name))}</b></span>`;
}

// ---------- drawn scenes for story posters (9c) ----------
function posterScene(kind, colors) {
  const c1 = (colors && colors[0]) || "#a71930", c2 = (colors && colors[1]) || "#322f2b";
  const id = "g" + Math.random().toString(36).slice(2, 8);
  const ground = `<rect width="320" height="180" fill="#101216"/><rect width="320" height="180" fill="url(#${id})"/>`;
  const field = `<g opacity=".18" stroke="#fff" stroke-width="1.2">${Array.from({ length: 12 }, (_, i) => `<line x1="${i * 34}" y1="0" x2="${i * 34 - 50}" y2="180"/>`).join("")}</g>`;
  const fig = (x, y, s = 1, flip = 1) => `<g transform="translate(${x} ${y}) scale(${s * flip} ${s})" fill="#fff" opacity=".92"><circle cx="0" cy="-48" r="9.5"/><path d="M-11 -37h22l7 27-8 2-5-14-2 22 11 31h-9l-10-27-10 27h-9l10-31 2-22-4 14-8-2z"/></g>`;
  const S2 = {
    game: field + `<ellipse cx="238" cy="66" rx="27" ry="15" fill="#fff" transform="rotate(-30 238 66)"/><path d="M227 71l22-10" stroke="${c1}" stroke-width="2.4"/>` + fig(110, 152, 1.1),
    result: field + `<text x="20" y="128" font-size="86" font-weight="900" fill="#fff" opacity=".14" font-family="Archivo">FINAL</text>` + fig(252, 156, 1.2, -1),
    recruit: `<path d="M150 74c0-23 20-35 46-35s46 12 46 35v6h-92z" fill="${c1}" stroke="#fff" stroke-width="3"/><rect x="146" y="78" width="100" height="10" rx="5" fill="#fff"/><rect x="40" y="132" width="240" height="8" rx="4" fill="#fff" opacity=".3"/><circle cx="196" cy="58" r="5" fill="#fff"/>`,
    portal: `<circle cx="160" cy="92" r="70" fill="none" stroke="#fff" stroke-width="3" opacity=".75"/><circle cx="160" cy="92" r="48" fill="none" stroke="#fff" stroke-width="2" opacity=".45"/><circle cx="160" cy="92" r="26" fill="#fff" opacity=".2"/>` + fig(160, 142, 0.8),
    coach: `<rect x="70" y="40" width="180" height="110" rx="6" fill="#fff" opacity=".1" stroke="#fff" stroke-opacity=".4"/><path d="M96 122l26-32 25 18 30-42 25 30" stroke="#fff" stroke-width="3" fill="none"/><circle cx="96" cy="122" r="6" fill="none" stroke="#fff" stroke-width="3"/><path d="M216 70l18 18M234 70l-18 18" stroke="#fff" stroke-width="3"/>`,
    award: `<path d="M140 40h40v30a20 20 0 0 1-40 0z" fill="#ffd60a"/><path d="M140 48h-14a14 14 0 0 0 14 18M180 48h14a14 14 0 0 1-14 18" stroke="#ffd60a" stroke-width="4" fill="none"/><rect x="154" y="90" width="12" height="22" fill="#ffd60a"/><rect x="138" y="112" width="44" height="10" rx="3" fill="#ffd60a"/>`,
    draft: `<rect x="100" y="34" width="120" height="112" rx="8" fill="#fff"/><text x="160" y="110" text-anchor="middle" font-size="58" font-weight="900" fill="${c1}" font-family="Archivo">1</text><rect x="118" y="50" width="84" height="8" rx="4" fill="${c1}" opacity=".5"/>`,
    weather: `<g stroke="#cde" stroke-width="2" opacity=".55">${Array.from({ length: 28 }, (_, i) => `<line x1="${(i * 37) % 320}" y1="${(i * 23) % 140}" x2="${((i * 37) % 320) - 8}" y2="${((i * 23) % 140) + 22}"/>`).join("")}</g>` + fig(160, 160, 1),
    poll: [70, 110, 52, 130, 90].map((h, i) => `<rect x="${60 + i * 44}" y="${160 - h}" width="28" height="${h}" rx="4" fill="#fff" opacity="${0.45 + i * 0.1}"/>`).join(""),
    office: `<path d="M80 150V72l80-36 80 36v78z" fill="#fff" opacity=".85"/><g fill="#101216">${[100, 130, 160, 190, 220].map((x) => `<rect x="${x - 6}" y="86" width="12" height="54"/>`).join("")}</g>`,
    rise: field + `<path d="M40 150l70-40 50 20 110-90" stroke="#fff" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M250 40h22v22" stroke="#fff" stroke-width="5" fill="none" stroke-linecap="round"/>`,
    practice: field + `<g fill="#ff9f0a">${[70, 120, 170, 220, 270].map((x, i) => `<path d="M${x} ${150 - (i % 2) * 20}l10-26 10 26z"/>`).join("")}</g>` + fig(160, 118, 0.9),
    injury: `<rect x="140" y="44" width="40" height="104" rx="6" fill="#fff"/><rect x="108" y="76" width="104" height="40" rx="6" fill="#fff"/>`,
    record: `<text x="160" y="122" text-anchor="middle" font-size="80" font-weight="900" fill="#fff" font-family="Archivo">#1</text>`,
    fans: Array.from({ length: 15 }, (_, i) => `<circle cx="${14 + i * 21}" cy="${152 - (i % 3) * 9}" r="9" fill="#fff" opacity=".65"/><rect x="${6 + i * 21}" y="${160 - (i % 3) * 9}" width="16" height="30" rx="7" fill="#fff" opacity=".45"/>`).join(""),
    news: `<rect x="70" y="34" width="180" height="118" rx="4" fill="#fff" opacity=".93"/><rect x="84" y="48" width="150" height="15" fill="${c1}"/>${[76, 88, 100, 112, 124, 136].map((y, i) => `<rect x="84" y="${y}" width="${i % 3 === 2 ? 100 : 150}" height="5" rx="2" fill="#8a8f99"/>`).join("")}`,
  };
  return `<svg class="scene" viewBox="0 0 320 180" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><defs><radialGradient id="${id}" cx=".75" cy=".15" r=".95"><stop offset="0" stop-color="${c1}" stop-opacity=".95"/><stop offset=".55" stop-color="${c2}" stop-opacity=".55"/><stop offset="1" stop-color="#101216" stop-opacity="0"/></radialGradient></defs>${ground}${S2[kind] || S2.news}</svg>`;
}

// ---------- hover cards (L5) ----------
const PEEK = { cache: new Map(), timer: 0, hideTimer: 0, el: null, on: null };
function peekForget() { PEEK.cache.clear(); }
function peekHide() {
  clearTimeout(PEEK.timer);
  if (PEEK.el) PEEK.el.remove();
  PEEK.el = null;
  PEEK.on = null;
}
// The card stays only while the pointer is on the name it describes or on the
// card. A page that draws itself again, a row that goes and a sheet that
// opens over it send no mouseout, so after any change to the page or a
// scroll the card looks at what is under the pointer now.
function peekPoint(ev) { PEEK.x = ev.clientX; PEEK.y = ev.clientY; }
function peekCheck() {
  if (!PEEK.el || PEEK.check) return;
  PEEK.check = setTimeout(() => {
    PEEK.check = 0;
    if (!PEEK.el) return;
    const at = document.elementFromPoint(PEEK.x, PEEK.y);
    if (!at || !(PEEK.on.contains(at) || PEEK.el.contains(at))) peekHide();
  }, 200);
}
document.addEventListener("mousemove", peekPoint, true);
document.addEventListener("mouseover", peekPoint, true);
new MutationObserver(peekCheck).observe(document.documentElement, { childList: true, subtree: true, attributes: true });
document.addEventListener("scroll", peekCheck, true);
function peekKey(a) {
  const d = a.dataset;
  // A cell of the depth strip (screens/depthview.js) rests on its group.
  if (d.peek === "depth" && d.g) return { kind: "depth", id: d.g };
  if (d.go === "player" && d.id) return { kind: "player", id: d.id };
  if (d.go === "coach" && d.id) return { kind: "coach", id: d.id };
  if (d.go === "team" && d.kind) return { kind: "team", id: d.id, tkind: d.kind };
  if (d.go === "game" && d.index != null) return { kind: "game", id: d.index };
  return null;
}
function peekHtml(x) {
  if (x.kind === "depth") return dvCard(x.id);
  if (x.kind === "player") {
    return `<div class="pk-head">${face({ name: x.name, initials: x.initials, team: x.team, man: x.id }, 52)}<div><b>${esc(x.name)}</b><small>${esc(x.pos)}${x.jersey != null ? ` · #${x.jersey}` : ""} · ${x.team ? esc(x.team.name) : esc(x.where)}</small><small>${esc(x["class"])} · age ${x.age} · ${esc(x.ht)}, ${x.wt} lb ${stars(x.stars)}</small></div></div>
      <div class="pk-body">${x.read ? `<div class="kvline"><span>Your staff's read</span>${range(x.read)}</div>` : ""}${x.yours ? `<div class="kvline"><span>Your own read</span>${yourRange(x.yours)}</div>` : ""}${x.level_rating ? `<div class="kvline"><span>Level rating</span>${standing(x.level_rating, x.id, { tag: "b" })}</div>` : ""}${x.now ? `<div class="kvline"><span>${esc(x.now_label)}</span><b>${esc(x.now)}</b></div>` : ""}${x.last ? `<div class="kvline"><span>${esc(x.last_label || "Last season")}</span><b>${esc(x.last)}</b></div>` : ""}${x.status ? `<div class="kvline"><span>Status</span><b>${esc(x.status)}</b></div>` : ""}</div>
      ${(() => { const mv = peekMoves(x); return S.status && S.status.mine ? `<div class="pk-moves">${mv.map((m) => moveBtn(m, { id: x.id, name: x.name }, "st-btn small glass")).join("")}${menuBtn(x.id, x.name)}</div>` : ""; })()}
      <div class="pk-foot">${x.listed ? '<span class="st-pill">On my list</span>' : ""}${x.noted ? '<span class="st-pill">Has my note</span>' : ""}<span class="muted small">Click to open · shift-click beside · right-click for more</span></div>`;
  }
  if (x.kind === "coach") {
    const j = x.job;
    return `<div class="pk-head">${face({ name: x.name }, 52)}<div><b>${esc(x.name)}</b><small>${j ? `${esc(j.role)}, ${esc(j.name)} ${sinceYear(j.since)}` : "Out of coaching"}</small><small>Age ${x.age} · ${esc(x.reputation)}</small></div></div>
      <div class="pk-body">${j && j.record ? `<div class="kvline"><span>Record</span><b>${esc(j.record)}</b></div>` : ""}<div class="kvline"><span>Came up as</span><b>${esc(x.came_up)}</b></div>${x.calls ? `<div class="kvline"><span>Calls plays</span><b>${esc(x.calls)}</b></div>` : ""}${x.titles ? `<div class="kvline"><span>Titles</span><b>${x.titles}</b></div>` : ""}</div>`;
  }
  if (x.kind === "team") {
    const n = x.next;
    return `<div class="pk-head">${mark(x, 44)}<div><b>${esc(x.name)}</b><small>${esc(x.line || "")}</small><small>${esc(x.record || "")}</small></div></div>
      <div class="pk-body">${x.coach ? `<div class="kvline"><span>Head coach</span><b>${esc(x.coach)}</b></div>` : ""}${n && n.opp ? `<div class="kvline"><span>Next</span><b>${esc(n.at)} ${esc(n.opp.name)}${n.date ? ` · ${esc(n.date)}` : ""}</b></div>` : ""}</div>`;
  }
  if (x.kind === "game") return `<div class="pk-head"><div><b>${esc(x.names[1])} ${x.score[1]}, ${esc(x.names[0])} ${x.score[0]}</b><small>${esc(x.date)}</small></div></div>`;
  return "";
}
function peekShow(a, x) {
  if (PEEK.on !== a || !a.isConnected) return;
  if (PEEK.el) PEEK.el.remove();
  const el = document.createElement("div");
  el.className = "peek";
  el.innerHTML = peekHtml(x);
  // A card with moves takes the mouse (bug 64); the rest let it pass.
  if (el.querySelector(".pk-moves")) el.classList.add("has-moves");
  // The depth card (depthview.js) is wide and its names are links.
  if (el.querySelector(".dvw-card")) el.classList.add("dvw-wide");
  document.body.appendChild(el);
  if (window.AFMFaces) AFMFaces.decorate(el);
  const r = a.getBoundingClientRect();
  const w = el.offsetWidth, h = el.offsetHeight;
  let left = r.left, top = r.bottom + 8;
  if (left + w > window.innerWidth - 12) left = window.innerWidth - w - 12;
  if (top + h > window.innerHeight - 12) top = r.top - h - 8;
  // The depth card never covers the cell it describes (the click on the cell
  // filters the page): it takes the side with more room and scrolls inside.
  if (el.classList.contains("dvw-wide") && el.querySelector(".dvw-card")) {
    const above = r.top - 20, below = window.innerHeight - r.bottom - 20;
    const up = h > below && above > below;
    const room = Math.max(160, up ? above : below);
    if (h > room) { el.style.boxSizing = "border-box"; el.style.maxHeight = room + "px"; }
    top = up ? r.top - el.offsetHeight - 8 : r.bottom + 8;
  }
  el.style.left = Math.max(12, left) + "px";
  el.style.top = Math.max(12, top) + "px";
  el.addEventListener("mouseenter", () => clearTimeout(PEEK.hideTimer));
  el.addEventListener("mouseleave", () => { PEEK.hideTimer = setTimeout(peekHide, 180); });
  PEEK.el = el;
}
document.addEventListener("mouseover", (ev) => {
  if (prefs.hover === "off") return;
  const a = ev.target.closest && ev.target.closest("a[data-go], [data-peek]");
  if (!a || a === PEEK.on || a.closest(".peek, .find-room, .side")) return;
  const k = peekKey(a);
  if (!k) return;
  clearTimeout(PEEK.timer);
  PEEK.on = a;
  PEEK.timer = setTimeout(async () => {
    const ck = JSON.stringify(k);
    let x = k.kind === "depth" ? { kind: "depth", id: k.id } : PEEK.cache.get(ck);
    if (!x) {
      try {
        x = await api("peek", k.kind === "team" ? { kind: k.tkind, id: Number(k.id) } : { kind: k.kind, id: Number(k.id) });
        if (k.kind === "team") x.kind = "team";
        PEEK.cache.set(ck, x);
      } catch (e) { return; }
    }
    peekShow(a, x);
  }, Number(prefs.hoverDelay) || 450);
});
document.addEventListener("mouseout", (ev) => {
  const a = ev.target.closest && ev.target.closest("a[data-go], [data-peek]");
  if (!a || a !== PEEK.on) return;
  if (ev.relatedTarget && a.contains(ev.relatedTarget)) return;
  clearTimeout(PEEK.timer);
  PEEK.hideTimer = setTimeout(() => { if (PEEK.on === a) peekHide(); }, 180);
});

// ---------- the page beside, and its own window (L6) ----------
function openBeside(screen, args) {
  peekHide();
  S.beside = { screen, args: args || {} };
  drawBeside(true);
}
function closeBeside() {
  S.beside = null;
  document.querySelectorAll(".beside").forEach((b) => b.remove());
  document.documentElement.classList.remove("has-beside");
}
// fresh: a new page, from its top; from: the tab or segment clicked inside
// it, which keeps its place on screen (app.js, keepAnchor).
async function drawBeside(fresh, from) {
  const b = S.beside;
  if (!b || !screens[b.screen]) return;
  let el = document.querySelector(".beside");
  if (!el) {
    el = document.createElement("aside");
    el.className = "beside";
    el.innerHTML = `<div class="beside-bar"><b class="beside-title"></b><span class="tspace"></span><button class="st-btn small glass" data-act="besidefull">Open full</button><button class="st-icon-btn" data-act="besideclose" aria-label="Close">×</button></div><div class="beside-body">${stEmpty("", "Loading…")}</div>`;
    document.body.appendChild(el);
    document.documentElement.classList.add("has-beside");
  }
  const body = el.querySelector(".beside-body");
  const top = fresh ? 0 : body.scrollTop;
  const anchor = fresh ? null : anchorOf(from, body);
  const keepTitle = S.title;
  S.besideDrawing = true;
  // A page that takes its time says so, and one that fails says why with a
  // way to try again, as the screen does (app.js, `render`; K5): a new page
  // in its own place, the page drawn again dimmed where it is.
  const wait = setTimeout(() => {
    if (S.beside !== b) return;
    if (!fresh) return body.setAttribute("aria-busy", "true");
    body.innerHTML = `<div class="pad">${loadingPart("")}</div>`;
    loadingClock(body, Date.now() - LOADING_AFTER);
  }, LOADING_AFTER);
  try {
    // A side preview shouldn't spend the one-time opening, or call a
    // locked school directly. Open full keeps the requested destination.
    const html = S.status?.ground_winter && groundWinter.handles(b.screen)
      ? groundWinter.beside(S.status.ground_winter)
      : await screens[b.screen](b.args);
    if (S.beside !== b) return;
    el.querySelector(".beside-title").textContent = S.title || CRUMBS[b.screen] || b.screen;
    body.innerHTML = html;
    body.scrollTop = top;
    keepAnchor(body, anchor);
    bigWire();
  } catch (e) {
    console.error(e);
    if (S.beside === b) body.innerHTML = `<div class="pad">${failedPart("", failedWhy(e), '<button class="st-btn small primary" data-act="besideretry">Try again</button>')}</div>`;
  } finally {
    clearTimeout(wait);
    body.removeAttribute("aria-busy");
    S.besideDrawing = false;
    S.title = keepTitle;
  }
}
function openWindow(screen, args) {
  // The Mac app has one window: ⌘-click opens the page wide beside the
  // screen there (Claude's pick, logged in docs/game.md); a browser opens a
  // real window on the page's own address.
  if (window.__TAURI__) { openBeside(screen, args); document.querySelector(".beside")?.classList.add("wide"); return; }
  const q = Object.entries(args || {}).filter(([, v]) => v != null && typeof v !== "object").map(([k, v]) => `${k}=${encodeURIComponent(v)}`).join("&");
  window.open(`${location.pathname}#${screen}${q ? "?" + q : ""}`, "_blank", "width=1180,height=860");
}

// ---------- right-click on names (S10) ----------
function ctxMenu(ev, items) {
  ev.preventDefault();
  closeMenu();
  const m = document.createElement("div");
  m.className = "popmenu ctx";
  // An item with `why` can't be picked now: it stays in its place, greyed,
  // with the reason under it.
  m.innerHTML = items.map((it, i) => (it === "-" ? '<hr>' : it.why ? `<button class="shut" aria-disabled="true"><span>${esc(it.label)}<small>${esc(it.why)}</small></span></button>` : `<button data-i="${i}">${esc(it.label)}${it.key ? `<kbd>${esc(it.key)}</kbd>` : ""}</button>`)).join("");
  document.body.appendChild(m);
  m.style.left = Math.min(window.innerWidth - m.offsetWidth - 8, ev.clientX) + "px";
  m.style.top = Math.min(window.innerHeight - m.offsetHeight - 8, ev.clientY) + "px";
  // The item closes the menu before its call, so the sign goes on the control
  // under the menu's place (`acting`), and the run is awaited.
  const from = ev.target instanceof Element ? ev.target : document.elementFromPoint(ev.clientX, ev.clientY);
  m.addEventListener("click", (e) => { const b = e.target.closest("button[data-i]"); if (!b) { e.stopPropagation(); return; } closeMenu(); acting(from, e, () => items[Number(b.dataset.i)].run()); });
  setTimeout(() => document.addEventListener("click", closeMenu, { once: true }), 0);
}
// ---------- moves (minor bugs 62-64) ----------
// One list of what you can do with a player, a coach or a team for your
// seat, from the game ("moves"). A player has one menu (`playerMenu`): the
// right-click on his name or his row, the ⋯ at the end of his row, and More
// on his page and on his hover card all open it, so it reads the same
// wherever you look at him. A move that can't be made today stays in its
// place, greyed, with the game's reason (`why`).
const TALK_SUBJECTS = [["role", "His role"], ["usage", "His touches"], ["money", "His money"], ["behavior", "His behavior"], ["life", "Life away from football"], ["team", "The team"], ["future", "His future"]];
const STAY_GO = [[0, "Stay a year"], [1, "Your call"], [2, "You're ready"]];
function moveMenu(at, title, items, pick) {
  const m = menuAt(at, `<div class="st-label">${esc(title)}</div>${items.map(([v, t]) => `<div class="mrow" data-v="${esc(v)}">${esc(t)}</div>`).join("")}`, (e) => {
    const r = e.target.closest("[data-v]");
    if (!r) return;
    closeMenu();
    return pick(r.dataset.v);
  });
  return m;
}
async function moveDo(cmd, args, ok) {
  try {
    const r = await api(cmd, args);
    toast(plainText((r && (r.text || r.said)) || ok || "Done."));
    peekForget();
    S.status = null;
    refresh();
    return r;
  } catch (e) { toast(e.message || String(e)); return null; }
}
function comparePick(id, name) {
  const t = keep("cmp", { ids: [] });
  t.ids = [...t.ids.filter((x) => x !== id), id].slice(-5);
  if (t.ids.length > 1) go("compare", { ids: t.ids });
  else toast(`${name || "He"} is picked to compare. Pick another player the same way, or tick rows in any table.`);
}
// Runs one move on `who` ({id, name}); `at` is where a choice opens.
async function runMove(m, who, at) {
  if (m.why) { toast(m.why); return; }
  const id = Number(who.id), name = who.name || "him";
  switch (m.k) {
    case "talk": return moveMenu(at, "Talk to him about", TALK_SUBJECTS, (s) => ppGoScene(api("people_talk", { id, subject: s })));
    case "dev": return go("player", { id, tab: "Development" });
    case "deal": return go("fo_talk", { id });
    case "restructure":
    case "release": return foCapMove(m.k, id, name, m.cap);
    case "shop": return go("fo_finder", { id });
    case "block": return moveDo("fo_block", { id, on: m.on }, m.on ? "On the block: buyers will call." : "Off the block.");
    // The game asks first on every move in the world, with its cost (lane A1).
    case "ir": return moveDo("ir_place", { id });
    case "ir_back": return moveDo("ir_back", { id });
    case "reinstate": return moveDo("people_reinstate", { id });
    case "captaincy_back": return moveDo("people_captaincy_back", { id });
    case "to_squad": return moveDo("fo_to_squad", { id });
    // Your answer to his trade request.
    case "trade_yes":
    case "trade_no": return moveDo("fo_trade_ask", { id, yes: m.k === "trade_yes" });
    case "trade": { Object.assign(foTrade(), { team: m.team, give: [], givePicks: [], get: [id], getPicks: [], cond: null, answer: null, request: null }); return go("fo_trades", { team: m.team, get: [id] }); }
    case "trade_with": { Object.assign(foTrade(), { team: m.team, get: [], getPicks: [], cond: null, answer: null }); return go("fo_trades", { team: m.team }); }
    case "visit": return moveDo("fo_visit", { id });
    case "predraft": return moveDo("board_list", { id, list: m.list, on: m.on }, m.on ? `Added to ${m.t.replace(/^Add to /, "")}.` : "Taken off the list.");
    case "keep": return moveDo("keep_talk", { id });
    case "stay_go": return moveMenu(at, "Stay or go: what you tell him", STAY_GO, (v) => moveDo("eval_talk", { id, say: Number(v) }, "Your word is in."));
    case "redshirt": return moveDo("redshirt_set", { id, on: m.on });
    case "cut": return moveDo("college_cut", { id });
    // Cut player on his page: today, after the season, or his plan.
    case "cut_player": return cutMenu(m, { id, name }, at);
    case "cut_season": return moveDo("plan_cut", { id, when: "season" });
    // The same moves on a day of their own (screens/planned.js, lane SS4).
    case "plan_cut": return pmvMenu(at, { id });
    case "plan_release": return pmvMenu(at, { coach: m.coach });
    case "scholarship": return moveDo("college_scholarship", { id });
    case "nil_deal": return fcNilDeal(id, who.name);
    case "pay_cut": return foPayCut(id, who.name);
    case "portal": return go("portal_file", { id });
    case "pcall": {
      try {
        const r = await api("portal_call", { id });
        return go("people_scene", { id: r.scene });
      } catch (e) {
        return toast(e.message || String(e));
      }
    }
    // A coach goes in your place, with your orders (screens/errands.js).
    case "send_coach": return erSheet(id);
    case "ask_offers": return erAsk(id);
    case "rcall":
    case "rmsg": {
      try {
        const r = await api(m.k === "rcall" ? "recruit_call" : "recruit_message", { id });
        return go("people_scene", { id: r.scene });
      } catch (e) {
        return toast(e.message || String(e));
      }
    }
    case "poffer": return moveDo("portal_offer", { id });
    case "pforce": return moveDo("portal_force", { id });
    case "ppull": return moveDo("portal_pull", { id });
    case "offer": return moveDo("recruit_offer", { id });
    case "pull": return moveDo("recruit_pull", { id });
    case "force_sign": return moveDo("recruit_force", { id });
    case "board": return moveDo("recruit_add", { id });
    case "unboard": return moveDo("recruit_remove", { id });
    case "visit_plan":
    case "nil":
    case "file": return go("recruit_file", { id });
    case "date": return go("recruit_file", { id, at: "date" });
    case "squad": return moveDo("set_squad", { id, squad: m.squad });
    case "call": return go("colleges_calling", { call: id });
    case "ask": return moveMenu(at, "Ask your staff for", m.kinds.map((k) => [k, k]), (k) => moveDo("scout_ask", { id, kind: k }));
    case "scout": return go("scout", { id });
    case "film": return go("film", { id });
    case "hunt": return l11Name(id, name, m.busy);
    case "hunt_page": return go("hunt");
    case "list_add": return moveDo("list_add", { id }, `${name} is on your list.`);
    case "list_remove": return moveDo("list_remove", { id }, `${name} is off your list.`);
    case "note": return noteBox({ kind: "player", id, name }, S.title || "Page");
    case "compare": return comparePick(id, name);
    case "depth_up":
    case "depth_down": return depthStep(id, m.k === "depth_up" ? -1 : 1);
    // A coach.
    case "raise": return moveMenu(at, "A raise", [[0.05, "5%"], [0.1, "10%"], [0.15, "15%"], [0.25, "25%: keep him from leaving"]], (v) => moveDo("people_raise", { coach: m.coach, share: Number(v) }));
    // Calling him in moves nothing: the meeting's answer asks first (lane A1).
    case "boss_meeting": return ppGoScene(api("people_boss_meeting"));
    case "fire": return ppGoScene(api("people_fire", { coach: m.coach }));
    // An open graduate assistant, analyst or quality-control post (C36).
    case "junior_hire": return moveDo("people_junior_hire", { coach: m.coach, post: m.post });
    case "interview": return ppGoScene(api("people_interview", { coach: m.coach, role: m.role }));
    // The offer with its years, promises and clauses (hiring.js, lane 18).
    case "hire": return hrOffer(m.coach, m.role);
  }
}
// Moves him one place up or down his position's depth chart.
async function depthStep(id, dir) {
  try {
    const d = await api("depth");
    const g = d.positions.find((x) => x.players.some((p) => p.id === id && p.here));
    if (!g) { toast("He isn't on your depth chart."); return; }
    const ids = g.players.map((p) => p.id);
    const k = ids.indexOf(id), to = k + dir;
    if (to < 0 || to >= ids.length) { toast(dir < 0 ? "He's at the top already." : "He's at the bottom already."); return; }
    [ids[k], ids[to]] = [ids[to], ids[k]];
    const r = await api("set_depth", { pos: g.pos, ids });
    toast(r.note || `${dir < 0 ? "Up" : "Down"} to No. ${to + 1} at ${g.pos}.`);
    peekForget();
    refresh();
  } catch (e) { toast(e.message || String(e)); }
}
// The moves on a menu, in the order the game gives them.
function moveItems(moves, who, at) {
  // After the menu's own click has closed it, so a choice it opens stays.
  return moves.map((m) => ({ why: m.why, label: m.t + (!m.why && (["talk", "ask", "stay_go", "raise", "to_squad", "ir", "ir_back", "reinstate", "captaincy_back", "cut", "release", "cut_season", "plan_cut", "plan_release", "scholarship", "redshirt", "hire", "fire", "junior_hire", "nil_deal", "force_sign"].includes(m.k)) ? "…" : ""), run: () => setTimeout(() => runMove(m, who, at), 0) }));
}
// What a page adds to a player's menu, after his moves: each entry takes his
// row there (or null) and his id, and gives menu items or null.
const MENU_EXTRAS = [];
// A player's one menu: his pages, his moves in the game's order, what the
// page adds, and his name to copy. The same wherever it opens: a name that
// leads to his recruit, portal or scouting file has that file among his
// moves. `at` is where it opens and a choice after it, `row` his table row.
async function playerMenu(who, at, row, extra = []) {
  const id = Number(who.id);
  let x;
  try { x = await api("move_menu", { id }); } catch (e) { toast(e.message || String(e)); return; }
  const name = x.name || who.name || "";
  const own = MENU_EXTRAS.flatMap((f) => f(row, id) || []).concat(extra);
  const items = [
    { label: "Player page", run: () => go("player", { id }) },
    { label: "Open beside", key: "⇧ click", run: () => openBeside("player", { id }) },
    { label: "Open in a new window", key: "⌘ click", run: () => openWindow("player", { id }) },
    "-", ...moveItems(x.moves, { id, name }, at),
    ...(own.length ? ["-", ...own] : []),
    "-", { label: "Copy name", run: () => navigator.clipboard && navigator.clipboard.writeText(name) },
  ];
  const r = at.getBoundingClientRect();
  ctxMenu({ preventDefault() {}, clientX: r.left, clientY: r.bottom + (r.bottom > r.top ? 4 : 0) }, items);
}
// What Cut player on his page opens, under its button.
function cutMenu(m, who, at) {
  const r = at.getBoundingClientRect();
  ctxMenu({ preventDefault() {}, clientX: r.left, clientY: r.bottom + 4 }, moveItems(m.rows, who, at));
}
// The button itself, greyed with the reason when he can't be cut at all.
function cutBtn(p) {
  const m = p.cut_button;
  if (!m) return "";
  return m.why ? `<button class="st-btn glass phero-shut" disabled><span>${esc(m.t)}<small>${esc(m.why)}</small></span></button>` : moveBtn({ ...m, t: `${m.t} ▾` }, { id: p.id, name: p.name });
}
// A coach's one menu, the same way: right-click on his name, and More on his
// page.
async function coachMenu(who, at) {
  const id = Number(who.id), name = who.name || "";
  let moves;
  try { moves = (await api("moves", { kind: "coach", id })) || []; } catch (e) { toast(e.message || String(e)); return; }
  const r = at.getBoundingClientRect();
  ctxMenu({ preventDefault() {}, clientX: r.left, clientY: r.bottom + (r.bottom > r.top ? 4 : 0) }, [
    { label: "Coach page", run: () => go("coach", { id }) },
    { label: "Open beside", key: "⇧ click", run: () => openBeside("coach", { id }) },
    { label: "Open in a new window", key: "⌘ click", run: () => openWindow("coach", { id }) },
    ...(moves.length ? ["-", ...moveItems(moves, { id, name }, at)] : []),
    "-", { label: "Write a note…", run: () => noteBox({ kind: "coach", id, name }, S.title || "Page") },
    { label: "Copy name", run: () => navigator.clipboard && navigator.clipboard.writeText(name) },
  ]);
}
// The hover card's three moves for the screen you're on (topic 17 rule 4).
const PEEK_MOVES = {
  depth: ["dev", "depth_up", "depth_down"],
  roster: ["talk", "dev", "depth"],
  training: ["dev", "talk", "depth"],
  recruit_board: ["force_sign", "offer", "pull", "board", "file"], recruiting: ["force_sign", "offer", "pull", "board", "file"], visits_desk: ["file", "force_sign", "offer", "pull"], recruit_find: ["offer", "pull", "board", "file"],
  portal_desk: ["portal", "pcall", "pforce", "poffer", "keep", "talk"], portal_file: ["pcall", "pforce", "poffer"], nil_desk: ["file", "talk"],
  fo_market: ["deal", "visit", "scout"], fo_expiring: ["deal", "talk"], fo_cap: ["restructure", "release", "deal"], fo_moves: ["release", "to_squad", "ir", "ir_back"], fo_trades: ["trade", "shop", "block", "scout"],
  squads: ["squad", "talk"], colleges_calling: ["call", "recruiting", "talk"],
};
function peekMoves(x) {
  // The card's quick buttons are what he's open to today; its More has all.
  const all = (x.moves || []).filter((m) => !m.why);
  const want = PEEK_MOVES[S.route && S.route.screen] || [];
  const extra = { depth: { k: "go_depth", t: "Depth chart" }, depth_up: { k: "depth_up", t: "Move up" }, depth_down: { k: "depth_down", t: "Move down" }, recruiting: { k: "go_recruiting", t: "Recruiting tab" } };
  const pick = [];
  for (const k of want) {
    const m = all.find((y) => y.k === k) || (x.own && (k === "depth_up" || k === "depth_down" || k === "depth") ? extra[k] : null) || (k === "recruiting" ? extra.recruiting : null);
    if (m && !pick.includes(m)) pick.push(m);
  }
  for (const m of all.filter((y) => y.main)) if (pick.length < 3 && !pick.includes(m)) pick.push(m);
  for (const m of all) if (pick.length < 3 && !pick.includes(m) && !["note", "compare", "list_add", "list_remove"].includes(m.k)) pick.push(m);
  return pick.slice(0, 3);
}
document.addEventListener("click", async (ev) => {
  const b = ev.target.closest && ev.target.closest("[data-move]");
  if (!b) return;
  ev.preventDefault();
  ev.stopPropagation();
  let m;
  try { m = JSON.parse(b.dataset.move); } catch (e) { return; }
  const who = { id: Number(b.dataset.id), name: b.dataset.name || "" };
  await acting(b, ev, () => moveClick(b, m, who));
}, true);
async function moveClick(b, m, who) {
  if (m.k === "go_depth") { peekHide(); return go("depth", { pid: who.id }); }
  if (m.k === "go_recruiting") { peekHide(); return go("player", { id: who.id, tab: "Recruiting" }); }
  // The hover card goes away: a menu the move opens anchors where it was.
  const rect = b.getBoundingClientRect();
  const at = { getBoundingClientRect: () => rect };
  const row = b.closest("tr");
  if (b.closest(".peek")) peekHide();
  if (m.k === "more") return playerMenu(who, at, row);
  return runMove(m, who, at);
}
// A move as a button (the hero) or a quiet link (the hover card).
function moveBtn(m, who, cls = "st-btn glass") {
  return `<button class="${cls}" data-move="${esc(JSON.stringify(m))}" data-id="${who.id}" data-name="${esc(who.name || "")}">${esc(m.t)}</button>`;
}
// More on a card about a player: his whole menu.
function menuBtn(id, name) {
  return moveBtn({ k: "more", t: "More ▾" }, { id, name }, "st-btn small glass");
}
// The ⋯ at the end of a player row (SC4): his menu, as right-click opens it.
function rowMore(id, name) {
  return `<button class="rowmore" data-move='{"k":"more"}' data-id="${id}" data-name="${esc(name || "")}" title="Moves for ${esc(name || "him")}" aria-label="Moves">⋯</button>`;
}
document.addEventListener("contextmenu", async (ev) => {
  const a = ev.target.closest && ev.target.closest("a[data-go]");
  if (!S.status || !S.status.mine) return;
  const row = ev.target.closest && ev.target.closest("tr");
  if (!a) {
    // Off his name, his row still opens his menu: a table's row with a ⋯, or
    // a board's row that says whose it is (`data-prow`).
    const board = ev.target.closest && ev.target.closest("[data-prow]");
    const m = ev.target.closest && !ev.target.closest("input, st-menu") && (board || (row && row.closest("st-table") && row.querySelector(".rowmore[data-id]")));
    if (!m) return;
    ev.preventDefault();
    peekHide();
    const x = ev.clientX, y = ev.clientY;
    return playerMenu({ id: m.dataset.prow || m.dataset.id, name: m.dataset.name }, { getBoundingClientRect: () => ({ left: x, right: x, top: y, bottom: y }) }, row);
  }
  ev.preventDefault();
  const d = a.dataset;
  const args = linkArgs(d);
  const name = a.textContent.trim();
  const at = { x: ev.clientX, y: ev.clientY };
  // Where a choice opens: at the click.
  const anchor = { getBoundingClientRect: () => ({ left: at.x, right: at.x, top: at.y, bottom: at.y }) };
  peekHide();
  // A name that opens one of his files is still a player (bug 62).
  if (PLAYER_PAGES.includes(d.go) && args.id != null) return playerMenu({ id: args.id, name }, anchor, row);
  if (d.go === "coach") return coachMenu({ id: args.id, name }, anchor);
  const items = [
    { label: "Open", run: () => go(d.go, args) },
    { label: "Open beside", key: "⇧ click", run: () => openBeside(d.go, args) },
    { label: "Open in a new window", key: "⌘ click", run: () => openWindow(d.go, args) },
  ];
  if (d.go === "team") {
    let moves = [];
    try { moves = (await api("moves", { kind: args.kind, id: args.id })) || []; } catch (e) { moves = []; }
    items.push("-", ...moveItems(moves, { id: args.id, name }, anchor), { label: "Roster", run: () => go("roster", args) }, { label: "Schedule", run: () => go("schedule", args) }, { label: "Write a note…", run: () => noteBox({ kind: "team", id: teamCode(args), name }, S.title || "Page") });
  }
  items.push("-", { label: "Copy name", run: () => navigator.clipboard && navigator.clipboard.writeText(name) });
  ctxMenu({ preventDefault() {}, clientX: at.x, clientY: at.y }, items);
});
const teamCode = (a) => (a.kind === "nfl" ? a.id : a.kind === "college" ? 100000 + a.id : 1000000 + a.id);

// ---------- search everything (S6, ⌘K) ----------
function openFind(q = "") {
  peekHide();
  if (document.querySelector(".find-room")) { document.querySelector(".find-room input").focus(); return; }
  const room = document.createElement("div");
  room.className = "find-room";
  room.innerHTML = `<div class="find-box"><div class="find-in">${icon("search")}<input placeholder="Screens, players, coaches, teams, towns, games, records, notes, mail" autocomplete="off" spellcheck="false"><kbd>esc</kbd></div><div class="find-out"><div class="find-hint">Type a screen's name or two letters of anything. ↑ ↓ to move, return to open, shift-return to open beside.</div></div></div>`;
  document.body.appendChild(room);
  const inp = room.querySelector("input"), out = room.querySelector(".find-out");
  let seq = 0, items = [], at = 0;
  const close = () => room.remove();
  const open = (it, beside) => {
    close();
    const target = it.kind === "player" ? ["player", { id: it.id }] : it.kind === "coach" ? ["coach", { id: it.id }] : it.kind === "team" ? ["team", it.ref] : it.kind === "game" ? ["game", { index: it.index }] : it.kind === "screen" ? [it.go, {}] : it.kind === "history" ? ["history", it.args] : it.kind === "finder" ? ["finder", it.args] : it.kind === "mail" ? ["inbox", { open: it.id }] : it.kind === "note" ? ["notes", {}] : null;
    if (!target) return;
    if (target[0] === "notes") { openNotes(); return; }
    if (beside) openBeside(target[0], target[1]); else go(target[0], target[1]);
  };
  // The screens this seat has come from the sidebar's table (nav.js) at
  // once, from the first letter; the game's answer follows them.
  const draw = (x, note) => {
    items = [];
    const screensGroup = navFind(inp.value);
    x = { ...x, groups: [...(screensGroup ? [screensGroup] : []), ...x.groups] };
    out.innerHTML = (x.groups.length ? x.groups.map((g) => `<div class="find-group"><div class="st-label">${esc(g.name)}${g.more ? ` <small>and ${g.more} more</small>` : ""}</div>${g.items.map((it) => { items.push(it); const i = items.length - 1; return `<button class="find-item" data-i="${i}">${it.colors ? mark({ name: it.name, colors: it.colors }, 22) : ""}<span><b>${esc(plainText(it.name))}</b><small>${esc(it.sub || "")}</small></span></button>`; }).join("")}</div>`).join("") : `<div class="find-hint">Nothing matches "${esc(inp.value)}".</div>`) + (note ? `<div class="find-hint">${note}</div>` : "");
    at = 0;
    mark_();
  };
  const mark_ = () => out.querySelectorAll(".find-item").forEach((b) => b.classList.toggle("on", Number(b.dataset.i) === at));
  // One question at a time. The game answers one call at a time, so a
  // call sent for every keystroke queued up behind the ones before it and
  // the bar sat on old words while it worked through them. While one is out
  // the latest words wait, and only they are asked next.
  let asking = false;
  const ask = async () => {
    if (asking || !room.isConnected) return;
    const n = seq, text = inp.value;
    if (text.trim().length < 2) return;
    asking = true;
    if (!items.length) out.innerHTML = '<div class="find-hint">Searching…</div>';
    try {
      const x = await api("find", { q: text });
      if (n === seq && room.isConnected) draw(x);
    } catch (e) {
      if (n === seq && room.isConnected) draw({ groups: [] }, `The search could not finish: ${esc(e.message || "the game is busy")}. Type again to retry.`);
    }
    asking = false;
    if (n !== seq) ask();
  };
  inp.addEventListener("input", () => {
    ++seq;
    clearTimeout(inp._t);
    // A screen's name shows at once, from the first letter; the rest of the
    // world is asked for from two letters, and its answer joins the screens.
    const short = inp.value.trim().length < 2;
    if (short || !items.length) {
      if (navFind(inp.value)) draw({ groups: [] });
      else if (short) { out.innerHTML = '<div class="find-hint">Type two letters.</div>'; items = []; }
    }
    if (!short) inp._t = setTimeout(ask, 110);
  });
  inp.addEventListener("keydown", (e) => {
    if (e.key === "Escape") close();
    else if (e.key === "ArrowDown") { e.preventDefault(); at = Math.min(items.length - 1, at + 1); mark_(); out.querySelector(".find-item.on")?.scrollIntoView({ block: "nearest" }); }
    else if (e.key === "ArrowUp") { e.preventDefault(); at = Math.max(0, at - 1); mark_(); out.querySelector(".find-item.on")?.scrollIntoView({ block: "nearest" }); }
    else if (e.key === "Enter" && items[at]) open(items[at], e.shiftKey);
  });
  out.addEventListener("click", (e) => { const b = e.target.closest(".find-item"); if (b) open(items[Number(b.dataset.i)], e.shiftKey); });
  room.addEventListener("mousedown", (e) => { if (e.target === room) close(); });
  inp.value = q;
  inp.focus();
  if (q) inp.dispatchEvent(new Event("input"));
}
document.addEventListener("focusin", (ev) => {
  if (ev.target.id === "q") { const v = ev.target.value; ev.target.blur(); ev.target.value = ""; openFind(v); }
});

// ---------- notes on anything (10g) ----------
function noteBox(about, page) {
  const pageName = page || S.title || "Page";
  dialog(`<b>A note${about && about.name ? ` on ${esc(about.name)}` : ""}</b><textarea id="nb" placeholder="Only you see your notes." style="min-height:120px"></textarea><small class="sub">Written on: ${esc(pageName)}</small>`, "Save note", async (box) => {
    const text = box.querySelector("#nb").value.trim();
    if (!text) return;
    try {
      await api("note_write", { text, page: pageName, about: about && about.id != null ? { kind: about.kind, id: Number(about.id) } : null, about_name: about ? about.name : "" });
      toast("Note saved.");
      peekForget();
      if (document.querySelector(".notes-sheet")) openNotes();
    } catch (e) { toast(e.message); }
  });
  setTimeout(() => { const t = document.querySelector("#nb"); if (t) t.focus(); }, 30);
}
async function openNotes() {
  // The notebook sits in the same place: one at a time (screens/notebook.js).
  if (typeof NOTEBOOK !== "undefined" && NOTEBOOK.open) notebookClose();
  let el = document.querySelector(".notes-sheet");
  if (!el) {
    el = document.createElement("aside");
    el.className = "notes-sheet";
    document.body.appendChild(el);
  }
  const x = await api("notes_all");
  const ab = (n) => {
    const a = n.about;
    if (!a || !a.name) return "";
    if (a.kind === "player") return playerLink(a.id, a.name);
    if (a.kind === "coach") return coachLink(a.id, a.name);
    if (a.kind === "team" && a.ref) return `<a class="link" data-go="team" data-kind="${a.ref.kind}" data-id="${a.ref.id}">${esc(a.name)}</a>`;
    return esc(a.name);
  };
  el.innerHTML = `<div class="ns-head"><div><div class="st-label">Your notes</div><b>${x.notes.length} note${x.notes.length === 1 ? "" : "s"}</b></div><span class="tspace"></span><button class="st-btn small primary" data-act="noteadd">Add a note</button><button class="st-icon-btn" data-act="notesclose" aria-label="Close">×</button></div>
    <div class="ns-list">${x.notes.map((n) => `<div class="ns-note" data-src="${n.src}" data-id="${n.id ?? ""}" data-k="${n.k}"><div class="ns-meta"><span>${esc(n.date)}</span><span class="ns-page">${esc(n.page || "")}</span></div>${ab(n) ? `<div class="ns-about">${ab(n)}</div>` : ""}<div class="ns-text" contenteditable="true" spellcheck="true">${esc(n.text)}</div><div class="ns-act"><a class="link" data-act="notesave">Save edit</a><a class="link" data-act="notedel">Delete</a></div></div>`).join("") || stEmpty("", "No notes yet.", "Write one from any page: right-click a name, or \"Add a note\" in a letter.")}</div>`;
}

// ---------- the inbox's letter (10a, 10c) ----------
const MAIL = { list: [], at: -1 };
function letterHead(m) {
  const c = m.colors || (S.status && S.status.mine && S.status.mine.colors) || ["#333", "#999"];
  const when = `${esc(m.pretty)}`;
  switch (m.head) {
    case "school":
    case "club": {
      // The sender's own logo when a pack has it (screens/logos.js).
      const lg = typeof logoFor === "function" ? logoFor({ name: m.org }) : null;
      return `<div class="lh lh-school" style="--c1:${c[0]};--c2:${c[1]}">${lg ? `<span class="lh-crest lgo-lh">${logoImg(lg)}</span>` : `<span class="lh-crest">${esc(initials(m.org))}</span>`}<div><b>${esc(m.org)}</b><small>${esc(m.org_line)}</small></div></div><div class="lh-date">${when}</div>`;
    }
    case "conference":
    case "league":
      return `<div class="lh lh-office">${(() => { const lg = typeof compLogo === "function" ? compLogo(m.org) : null; return lg ? `<div class="lh-seal lgo-seal">${logoImg(lg)}</div>` : `<div class="lh-seal">${esc(initials(m.org))}</div>`; })()}<b>${esc(m.org)}</b><small>${esc(m.org_line)}</small></div><div class="lh-date">${when}</div>`;
    case "paper":
      return `<div class="lh lh-paper"><div class="mast">${esc(m.org)}</div><small>${esc(m.org_line)}</small></div>`;
    case "email":
      return `<div class="lh lh-email"><div class="em-row"><span>From</span><b>${esc(m.from)}</b>${m.role ? ` <small>· ${esc(m.role)}</small>` : ""}</div><div class="em-row"><span>To</span>${esc(m.to)}</div><div class="em-row"><span>Date</span>${when}, ${esc(m.time)}</div><div class="em-row"><span>Subject</span><b>${esc(m.subject)}</b></div></div>`;
    default:
      return `<div class="lh lh-memo" style="--c1:${c[0]}"><div class="memo-word">Memorandum</div><small>${esc(m.org)} · ${esc(m.org_line)}</small><div class="memo-grid"><span>To</span><b>${esc(m.to)}</b><span>From</span><b>${esc(m.from)}, ${esc(m.role)}</b><span>Date</span><b>${when}</b><span>Re</span><b>${esc(m.subject)}</b></div></div>`;
  }
}
// A table in a letter, on the paper's plain table: its first row names the
// columns, and a row of one cell that starts "## " heads a section.
function letterTable(t) {
  const sec = (r) => r.length === 1 && String(r[0]).startsWith("## ");
  const head = `<tr>${t[0].map((h) => `<th>${esc(h)}</th>`).join("")}</tr>`;
  const body = t.slice(1).map((r) => (sec(r) ? `<tr class="group"><td colspan="${t[0].length}">${esc(String(r[0]).slice(3))}</td></tr>` : `<tr>${r.map((c) => `<td>${rich(c)}</td>`).join("")}</tr>`)).join("");
  return stTable('class="lt-table plain"', head, body, { pin: 0, find: false });
}
// The day's staff note (the Calm switch): what waits on you stands
// over it, and the letters that ask nothing of you are listed under it.
function letterNeeds(m) {
  if (!m.needs || !m.needs.length) return "";
  return `<div class="lt-list"><b>Needs you</b>${m.needs.map((p) => `<a class="link" ${needOpen(p)}>${esc(p.text)}</a>`).join("")}</div>`;
}
function letterBehind(m) {
  if (!m.behind || !m.behind.length) return "";
  return `<div class="lt-list"><b>${m.behind.length === 1 ? "One letter came in" : `${m.behind.length} letters came in`}</b>${m.behind.map((l) => `<a class="link" data-act="openmail" data-id="${l.id}">${esc(l.subject)} <small>${esc(l.from)}</small></a>`).join("")}</div>`;
}
function letterHtml(m) {
  const paper = m.head === "paper";
  const tableHtml = m.table && m.table.length > 1 ? letterTable(m.table) : "";
  const formal = !["email", "memo", "paper"].includes(m.head);
  const body = paper
    ? `<div class="clips">${m.body.map((l, i) => (i === 0 ? `<p class="clip-intro">${rich(l)}</p>` : `<article class="clip"><p>${rich(l)}</p></article>`)).join("")}</div>`
    : m.body.map((l) => `<p>${rich(l)}</p>`).join("");
  const sign = m.head === "paper" ? `<p class="lt-sign small muted">${esc(m.sign || "")}</p>` : `<div class="lt-sign">${m.sign ? `<p>${esc(m.sign)}</p>` : ""}${m.head === "email" ? "" : `<p class="sig">${esc(m.from)}</p><small>${esc(m.role)}</small>`}</div>`;
  return `<div class="lt-paper head-${m.head}">${letterHead(m)}${formal ? `<div class="lt-to"><small>To</small> ${esc(m.to)}</div><div class="lt-subject">${esc(m.subject)}</div>` : m.head === "paper" ? `<div class="lt-subject paper">${esc(m.subject)}</div>` : ""}<div class="lt-body">${letterNeeds(m)}${body}${letterBehind(m)}${aiLetterHtml(m)}${tableHtml}${typeof hpWhy === "function" ? hpWhy(m.why) : ""}</div>${sign}${m.attach && m.attach.length ? `<div class="lt-attach">${m.attach.map((a) => `<span class="att">${icon("note")}${esc(a)}</span>`).join("")}</div>` : ""}</div>`;
}
function letterSide(m, pane) {
  const about = m.about;
  const aboutBtn = about ? (about.kind === "player" ? `<button class="st-btn glass" data-act="letterabout" data-go2="player" data-id="${about.id}">Open ${esc(about.name)}</button>` : about.kind === "team" ? `<button class="st-btn glass" data-act="letterabout" data-go2="team" data-args='${esc(JSON.stringify(about.ref))}'>Open ${esc(about.name)}</button>` : about.kind === "game" ? `<button class="st-btn glass" data-act="letterabout" data-go2="game" data-args='${esc(JSON.stringify({ index: about.index }))}'>Open the game page</button>` : about.kind === "coach" ? `<button class="st-btn glass" data-act="letterabout" data-go2="coach" data-id="${about.id}">Open ${esc(about.name)}</button>` : about.kind === "deal" ? `<button class="st-btn primary" data-act="letterabout" data-go2="yourdeal" data-args="{}">Open ${esc(about.name)}</button>` : "") : "";
  const answers = m.answers.length
    ? `<div class="lt-answers"><div class="st-label">${m.answered != null ? "Your answer" : "Answer"}${m.answer_by && m.answered == null ? ` · by ${esc(m.answer_by)}` : ""}</div>${m.answers.map((a, i) => `<button class="ans ${m.answered === i ? "picked" : ""}" data-act="answer" data-i="${i}" ${m.answered != null ? "disabled" : ""}><b>${esc(a.label)}</b><small>${esc(a.does)}</small></button>`).join("")}</div>`
    : "";
  const tools = `<div class="lt-tools"><button class="st-icon-btn ${m.saved ? "on" : ""}" data-act="letterstar" title="${m.saved ? "Saved: stays until you delete it" : "Save: keeps it past 30 days"}">${icon("star")}</button><button class="st-btn small glass" data-act="letterunread">Mark unread</button><button class="st-btn small glass" data-act="letterdel">Delete</button></div>`;
  const filed = m.job ? `<div class="muted small">From your job at ${esc(m.job)}. You've left it, so it's here to read, not to answer.</div>` : "";
  const clears = `${filed}${m.clears_in != null ? `<div class="muted small">Clears in ${m.clears_in} d unless saved.</div>` : ""}`;
  const noteBtn = `<button class="st-btn glass" data-act="letternote">Add a note</button>`;
  const notes = m.notes && m.notes.length ? `<div class="lt-notes">${m.notes.map((n) => `<div class="ns-note"><div class="ns-meta"><span>${esc(n.date)}</span></div>${esc(n.text)}</div>`).join("")}</div>` : "";
  const nav = m.note ? `<div class="lt-nav"><button class="st-btn small glass" data-act="openmail" data-id="${m.note}">‹ Staff note</button></div>` : `<div class="lt-nav"><button class="st-btn small glass" data-act="letterprev" ${MAIL.at > 0 ? "" : "disabled"}>‹ Newer</button><span class="muted small">${MAIL.at + 1} of ${MAIL.list.length}</span><button class="st-btn small glass" data-act="letternext" ${MAIL.at < MAIL.list.length - 1 ? "" : "disabled"}>Older ›</button></div>`;
  // Beside the inbox the letter has its own pane: the tools sit over the
  // sheet and the answers under it.
  if (pane) return { bar: `<div class="ib-bar">${tools}<span class="tspace"></span>${nav}</div>`, foot: `<div class="lt-side">${clears}${answers}${aboutBtn}${noteBtn}${notes}</div>` };
  return `<div class="lt-side">
    ${tools}
    ${clears}
    ${answers}
    ${aboutBtn}
    ${noteBtn}
    ${notes}
    ${nav}
    <div class="muted small">← → to move, esc to close</div>
  </div>`;
}
// The pane beside the inbox list, when the window is wide enough to show it.
function ibPane() {
  const p = document.querySelector(".ib-read");
  // Narrow, or squeezed by a page opened beside, the letter takes the room.
  if (!p || p.offsetParent === null || p.clientWidth < 360) return null;
  return document.documentElement.classList.contains("has-beside") ? null : p;
}
async function showLetter(id, list) {
  if (list) MAIL.list = list;
  MAIL.at = MAIL.list.indexOf(String(id));
  peekHide();
  // The letter is read before the room opens: an empty room showed its
  // blank paper stack over the inbox until the letter came (minor bug 1).
  const ask = (MAIL.ask = String(id));
  let m;
  try { m = await api("letter", { id: String(id) }); } catch (e) { toast(e.message); closeLetter(); return; }
  if (MAIL.ask !== ask) return;
  aiLetterBegin(m);
  const pane = document.querySelector(".letter-room") ? null : ibPane();
  if (pane) {
    const same = !!MAIL.cur && MAIL.cur.id === m.id;
    MAIL.cur = m;
    const side = letterSide(m, true);
    const keepAt = same ? (pane.querySelector(".ib-scroll") || {}).scrollTop || 0 : 0;
    pane.classList.add("on");
    pane.innerHTML = `${side.bar}<div class="ib-scroll"><div class="lt-sheet">${letterHtml(m)}</div>${side.foot}</div>`;
    pane.querySelector(".ib-scroll").scrollTop = keepAt;
    document.querySelectorAll(".mrow[aria-current]").forEach((r) => r.removeAttribute("aria-current"));
    const sel = document.querySelector(`.mrow[data-id="${id}"]`);
    if (sel) {
      sel.setAttribute("aria-current", "true"); sel.classList.remove("unread"); sel.scrollIntoView({ block: "nearest" });
      if (m.answered != null) sel.querySelector(".tag.need")?.remove();
      sel.classList.toggle("saved", !!m.saved);
      sel.querySelector(".mstar")?.classList.toggle("on", !!m.saved);
    }
    mailCounts(m);
    return;
  }
  let room = document.querySelector(".letter-room");
  // The letter already on the sheet drawn again (a star, an answer) changes
  // in place: replaying the turn faded the sheet out and back for a blink.
  const same = !!room && !!MAIL.cur && MAIL.cur.id === m.id;
  MAIL.cur = m;
  const fresh = !room;
  if (!room) {
    room = document.createElement("div");
    room.className = "letter-room";
    room.innerHTML = `<div class="lt-stage"><div class="lt-sheet"></div></div><div class="lt-aside"></div><button class="lt-close st-icon-btn" data-act="letterclose" aria-label="Close">×</button>`;
  }
  const sheet = room.querySelector(".lt-sheet");
  if (!same) {
    sheet.classList.remove("rise", "turn");
    void sheet.offsetWidth;
  }
  sheet.innerHTML = letterHtml(m);
  if (!same) sheet.classList.add(fresh ? "rise" : "turn");
  room.querySelector(".lt-aside").innerHTML = letterSide(m);
  if (fresh) {
    document.body.appendChild(room);
    document.documentElement.classList.add("reading");
  }
  if (!same) room.querySelector(".lt-stage").scrollTop = 0;
  mailCounts(m);
  const row = document.querySelector(`.mrow[data-id="${id}"]`);
  if (row) row.classList.remove("unread");
}
function closeLetter() {
  document.querySelectorAll(".letter-room").forEach((r) => r.remove());
  document.documentElement.classList.remove("reading");
  if (S.route.screen === "inbox") refresh();
}
// The inbox line's counts (sanity check T6): the badge counts what needs
// you, the unread rest counts quietly beside it.
function badge() {
  const nav = document.querySelector('.nav[data-nav="inbox"]');
  if (!nav) return;
  nav.querySelectorAll(".badge").forEach((b) => b.remove());
  nav.insertAdjacentHTML("beforeend", navCountsHtml("inbox"));
}
// A mail command's answer carries the inbox's counts.
function mailCounts(r) {
  if (!S.status || !r) return;
  S.status.unread = r.unread;
  if (r.quiet != null) S.status.quiet = r.quiet;
  if (r.need != null) S.status.needs = r.need;
  badge();
}
document.addEventListener("keydown", (ev) => {
  if (ev.metaKey || ev.ctrlKey || ev.altKey) return;
  const room = document.querySelector(".letter-room");
  // Beside the list only while the pane shows a message (a list that was
  // filtered or redrawn shows "Pick a message" and keeps the keys to itself).
  const pane = !room && S.route.screen === "inbox" ? ibPane() : null;
  const beside = !!(pane && pane.classList.contains("on") && MAIL.cur);
  if ((!room && !beside) || (ev.target.closest && ev.target.closest("input, textarea, st-menu, [contenteditable]"))) return;
  if (ev.key === "Escape" && room) { ev.preventDefault(); closeLetter(); }
  if (ev.key === "ArrowRight" || ev.key === "j" || (beside && ev.key === "ArrowDown")) { ev.preventDefault(); if (MAIL.at < MAIL.list.length - 1) showLetter(MAIL.list[MAIL.at + 1]); }
  if (ev.key === "ArrowLeft" || ev.key === "k" || (beside && ev.key === "ArrowUp")) { ev.preventDefault(); if (MAIL.at > 0) showLetter(MAIL.list[MAIL.at - 1]); }
});

// ---------- the big moments (screens topic 9) ----------
// The full-screen show (Cain's yes, 2026-11-14): a recruit's hat table and
// "He chose ...", the job you are given, the one you lose, a final won, a
// record that falls, a Hall of Fame class, a first start. Wins glow; a
// miss or a firing stays dark and quiet. Several in a row play one after
// another; a click skips the hat table, Escape the reveal, "Skip all" the
// queue. The text of each is the world's own (the server's Reveal).
// The show is for the stop you stand on: what happened while you were
// away (a holiday, a run past your next stop) comes after it as one
// grouped recap (sanity check T4, showRecap below).
const REVEALS = [];
const BM = { timers: [], n: 0, recap: null };
function bmClear() { BM.timers.forEach(clearTimeout); BM.timers = []; }
async function showReveals(n) {
  if (!n) return;
  let x;
  try { x = await api("reveals"); } catch (e) { return; }
  REVEALS.push(...x.moments);
  if (x.recap) BM.recap = x.recap;
  if (!document.querySelector(".reveal-room")) { BM.n = 0; nextReveal(); }
}
function bmShade(c, pct) { return `color-mix(in oklab, ${c} ${pct}%, #000)`; }
function bmFrame(r, inner, opt = {}) {
  const c = r.colors || ["#a71930", "#322f2b"];
  const gold = r.kind === "hall" || r.kind === "title";
  const bg = r.quiet
    ? `background:radial-gradient(60% 55% at 50% 30%, color-mix(in oklab, ${c[0]} 18%, #1b1e26), transparent 70%), #050608`
    : `background:radial-gradient(60% 55% at 50% 30%, color-mix(in oklab, ${c[0]} 62%, transparent), transparent 70%), radial-gradient(55% 40% at 50% 108%, color-mix(in oklab, ${gold ? "#ffd60a" : c[1] || c[0]} 24%, transparent), transparent 70%), #050608`;
  const left = REVEALS.length;
  const q = !opt.hats && (left || BM.n) ? `<div class="bm-q"><span>${BM.n + 1} of ${BM.n + 1 + left}</span>${left ? `<button type="button" data-act="revealskipall">Skip all</button>` : ""}</div>` : "";
  return `<div class="st-moment fixed bm kind-${esc(r.kind)}${r.quiet ? " quiet" : ""}${gold ? " gold" : ""}" style="--accent:${c[0]};--accent-2:${c[1] || c[0]};${bg}" role="dialog" aria-modal="true" aria-label="${esc(r.kicker)}">${r.quiet ? "" : '<div class="bm-rays" aria-hidden="true"></div>'}${q}${inner}</div>`;
}
function bmHatTable(r) {
  const hats = r.hats.map((h, i) => {
    const c = h.colors || ["#666", "#333"];
    // The school's short name, the one on its crest ("LOU").
    const ab = h.short || h.name;
    return `<div class="bm-hat${i === r.chosen ? " pick" : ""}"><span class="nub" style="background:${c[0]}"></span><span class="cap" style="background:${c[0]};color:#fff;font-size:${ab.length > 4 ? 20 : ab.length > 2 ? 24 : 36}px">${esc(ab)}</span><span class="brim" style="background:${bmShade(c[0], 70)}"></span></div>`;
  }).join("");
  const names = r.hats.map((h) => `<div><b>${esc(h.name)}</b></div>`).join("");
  const room = r.room ? `<div class="bm-room">${esc(r.room)}</div>` : "";
  return `<div class="st-reveal bm-ceremony"><span class="st-label bm-where">${r.kind === "signing" ? "Your gym · the signing" : "He is deciding"}</span><h2 class="st-wide bm-hat-h" id="bm-hat-h">${r.hats.length} hats on the table</h2><p class="bm-hat-p">${esc(r.name)} picks one up.</p><div class="bm-hats" id="bm-hats" style="--n:${r.hats.length}">${hats}</div><div class="bm-top"></div>${room}<div class="bm-names" style="--n:${r.hats.length}">${names}</div><small class="bm-skip">Click to skip</small></div>`;
}
function bmReveal(r) {
  const num = r.number ? `<span class="st-outline bm-num${r.number.length > 4 ? " long" : ""}" aria-hidden="true">${esc(r.number)}</span>` : "";
  const verdict = r.token || r.verdict ? `<div class="st-verdict">${r.token ? `<b>${esc(r.token)}</b>` : ""}<span>${esc(r.verdict)}</span></div>` : "";
  // A pill with your staff's reason beside the verdict: a man who said yes
  // and can't sign as things stand (lane J17).
  const flag = r.flag ? `<div class="bm-flag"><span class="st-pill gold">${esc(r.flag[0])}</span><small>${esc(r.flag[1])}</small></div>` : "";
  const bars = r.bars && r.bars.length ? `<div class="bm-bars">${r.bars.map((b, i) => `<div class="bm-bar${i === r.bars.length - 1 ? " new" : ""}"><span>${esc(b[0])}</span><i style="width:${Math.round(b[2] * 100)}%"></i><b>${esc(b[1])}</b></div>`).join("")}</div>` : "";
  const cards = r.cards && r.cards.length ? `<div class="bm-cards">${r.cards.map((cd, i) => `<div class="bm-card" style="animation-delay:${1.3 + i * 0.15}s"><small>${esc(cd[0])}</small>${cd[1].map((l) => `<p>${esc(l)}</p>`).join("")}</div>`).join("")}</div>` : "";
  const steps = r.steps && r.steps.length ? `<div class="bm-steps" style="--n:${r.steps.length}">${r.steps.map((st, i) => `<div${i === r.steps.length - 1 ? ' class="now"' : ""}><i></i><b>${esc(st[0])}</b>${esc(st[1])}</div>`).join("")}</div>` : "";
  const facts = r.facts && r.facts.length ? `<div class="bm-facts">${r.facts.map((f) => `<span class="st-fact">${esc(f[0])} <b>${esc(f[1])}</b></span>`).join("")}</div>` : "";
  const goB = (label, go2, args, id) => `<button class="st-btn glass" type="button" data-act="revealopen" data-go2="${go2}"${args ? ` data-args='${esc(JSON.stringify(args))}'` : ""}${id != null ? ` data-id="${id}"` : ""}>${esc(label)}</button>`;
  let acts = "";
  if (r.kind === "fired" || r.kind === "retired") acts += goB("See what's next", "market", {});
  else if (r.kind === "hire") acts += goB("Meet your staff", "staff", {});
  else if (r.about && r.about.kind === "player") acts += goB(r.kind === "commit" || r.kind === "signing" || r.kind === "miss" ? "Open his file" : "Open his page", "player", null, r.about.id);
  else if (r.about && r.about.kind === "coach") acts += goB("Open his page", "coach", null, r.about.id);
  else if (r.about && r.about.kind === "team" && r.about.ref && r.kind !== "hire") acts += goB("Open the team", "team", r.about.ref);
  if (r.also) acts += goB(r.also.label, "history", {});
  const more = REVEALS.length;
  const done = `<button class="st-btn primary" type="button" data-act="revealnext">${more ? "Next" : r.kind === "commit" || r.kind === "signing" || r.kind === "miss" ? "Back to the board" : "Continue"}</button>`;
  return `<div class="st-reveal bm-reveal"><span class="st-kicker">${esc(r.kicker)}</span>${num}${r.sub ? `<span class="st-reveal-sub">${esc(r.sub)}</span>` : ""}<h2 class="bm-name${r.name.length > 22 ? " long" : ""}">${esc(r.name)}</h2>${bars}${verdict}${flag}${steps}${cards}${facts}<div class="bm-acts">${done}${acts}</div><small class="bm-date">${esc(r.date)}</small></div>`;
}
function nextReveal() {
  bmClear();
  document.querySelectorAll(".reveal-room").forEach((x) => x.remove());
  const r = REVEALS.shift();
  if (!r) { BM.n = 0; recapPending(); return; }
  const room = document.createElement("div");
  room.className = "reveal-room";
  const calm = document.documentElement.classList.contains("calm");
  const show = () => { bmClear(); room.innerHTML = bmFrame(r, bmReveal(r)); BM.n += 1; };
  if (r.hats && r.hats.length > 1 && !calm) {
    room.innerHTML = bmFrame(r, bmHatTable(r), { hats: true });
    room.dataset.hats = "1";
    BM.timers.push(setTimeout(() => {
      const t = room.querySelector("#bm-hats");
      if (!t) return;
      t.classList.add("picked");
      const h = room.querySelector("#bm-hat-h"); if (h) h.textContent = `He picked up the ${r.hats[r.chosen].name} hat`;
      BM.timers.push(setTimeout(show, 2600));
    }, 3200));
  } else {
    room.innerHTML = bmFrame(r, bmReveal(r));
    BM.n += 1;
  }
  room._show = show;
  document.body.appendChild(room);
}
document.addEventListener("click", (ev) => {
  const room = ev.target.closest && ev.target.closest(".reveal-room[data-hats]");
  if (room && room._show) { delete room.dataset.hats; room._show(); }
});
document.addEventListener("keydown", (ev) => {
  if (ev.key !== "Escape" || !document.querySelector(".reveal-room")) return;
  if (ev.target.closest && ev.target.closest("input, textarea, st-menu, [contenteditable]")) return;
  ev.preventDefault();
  const hats = document.querySelector(".reveal-room[data-hats]");
  if (hats && hats._show) { delete hats.dataset.hats; hats._show(); return; }
  nextReveal();
});

// ---------- what happened while you were away (sanity check T4) ----------
// After a holiday, Finish the day or a run past your next stop, the big
// moments of the stretch come as one sheet over the screen you are on,
// grouped by kind (commits, misses and the rest), not one full-screen show
// each ("1 of 75" after a holiday). Each row opens its own page; the play
// button shows that one moment over the sheet. Your career's Big moments
// keeps the last recap until the next one.
const RECAP_ROWS = 6;
function recapPending() {
  if (!BM.recap) return;
  const x = BM.recap;
  BM.recap = null;
  showRecap(x);
}
// The page a row opens: your next job for the one you lost, else the
// player, the coach or the team it is about.
function recapGo(r) {
  const a = r.about;
  if (r.kind === "fired" || r.kind === "retired") return ' data-go="market"';
  if (!a) return "";
  if (a.kind === "player" || a.kind === "coach") return ` data-go="${a.kind}" data-id="${a.id}"`;
  if (a.kind === "team" && a.ref) return ` data-go="team" data-args='${esc(JSON.stringify(a.ref))}'`;
  return "";
}
const RECAP_PLAY = '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M8 5.5v13l10.5-6.5z"/></svg>';
function recapRow(r) {
  // A line with no moment to play (sanity check T3): your games, who was
  // hurt, left and joined, your job and staff, what your staff took, what
  // ended without you, another team's big day.
  if (r.x !== undefined) {
    // News for you (your games, who left and joined) names its own token.
    const tok = r.tok || { staff: "Staff", lapsed: "Lapsed", elsewhere: "Other" }[r.kind] || "";
    return `<div class="rc-row also"><span class="rc-main"><span class="rc-tok">${esc(tok)}</span><span class="rc-who"><b>${rich(r.x)}</b></span><span class="rc-note">${esc(r.note || "")}</span><span class="rc-date">${esc(r.date)}</span></span></div>`;
  }
  const tok = r.number || r.token;
  const go = recapGo(r);
  const who = `<span class="rc-tok">${esc(tok)}</span><span class="rc-who"><b>${esc(r.name)}</b><small>${esc(r.sub || r.kicker)}</small></span><span class="rc-note">${esc(r.verdict)}${r.flag ? ` <span class="st-pill gold" title="${esc(r.flag[1])}">${esc(r.flag[0])}</span>` : ""}</span><span class="rc-date">${esc(r.date)}</span>`;
  const main = go ? `<a class="rc-main"${go}>${who}</a>` : `<span class="rc-main">${who}</span>`;
  return `<div class="rc-row${r.quiet ? " quiet" : ""}">${main}<button type="button" class="rc-play" data-act="revealagain" data-recap="${r.k}" aria-label="Play ${esc(r.name)}'s moment" title="Play the moment">${RECAP_PLAY}</button></div>`;
}
// The groups, each with its count; a long one shows its first rows and
// opens the rest in place.
function recapGroups(x, all) {
  return x.groups.map((g) => {
    const long = !all && g.rows.length > RECAP_ROWS;
    const rows = (long ? g.rows.slice(0, RECAP_ROWS) : g.rows).map(recapRow).join("");
    const more = long ? `<button type="button" class="link rc-more" data-act="recapmore" data-kind="${esc(g.kind)}">Show all ${g.rows.length}</button>` : "";
    return `<section class="rc-group" data-kind="${esc(g.kind)}"><div class="rc-gh"><span class="st-label">${esc(g.title)}</span><b>${g.rows.length}</b></div><div class="rc-rows">${rows}</div>${more}</section>`;
  }).join("");
}
function recapClose() {
  document.querySelectorAll(".rc-scrim, .rc-sheet").forEach((x) => x.remove());
}
function showRecap(x) {
  recapClose();
  const counts = x.groups.map((g) => `${g.rows.length} ${g.title.charAt(0).toLowerCase()}${g.title.slice(1)}`).join(" · ");
  const sheet = document.createElement("div");
  sheet.className = "st-sheet rc-sheet";
  sheet.setAttribute("role", "dialog");
  sheet.setAttribute("aria-modal", "true");
  sheet.setAttribute("aria-label", "While you were away");
  sheet.innerHTML = `<span class="st-grab"></span>
    <div class="rc-head"><span class="st-label">While you were away · ${esc(x.span)}</span><h3>${x.count === 1 ? "One thing" : `${x.count} things`} happened without you</h3><small>${esc(counts)}</small></div>
    <div class="rc-body">${recapGroups(x, false)}</div>
    <div class="st-actions"><button type="button" class="st-btn primary" data-act="recapclose">Close</button><a class="st-btn glass" data-go="you" data-args='{"tab":"Big moments"}'>All big moments</a></div>`;
  sheet._recap = x;
  const scrim = document.createElement("div");
  scrim.className = "st-scrim rc-scrim";
  scrim.dataset.act = "recapclose";
  document.body.append(scrim, sheet);
}
// A row's page opens and the sheet goes (shift- and ⌘-click open it beside
// or in its own window and leave the sheet up).
document.addEventListener("click", (ev) => {
  const sheet = document.querySelector(".rc-sheet");
  const go = sheet && ev.target.closest && ev.target.closest("[data-go]");
  if (go && sheet.contains(go) && !ev.shiftKey && !ev.metaKey && !ev.ctrlKey) recapClose();
}, true);
document.addEventListener("keydown", (ev) => {
  if (ev.key !== "Escape" || ev.defaultPrevented || !document.querySelector(".rc-sheet")) return;
  if (document.querySelector(".reveal-room")) return;
  ev.preventDefault();
  recapClose();
});

// ---------- holiday mode on screen ----------
// A holiday under way (`S.away`): the room shows the day it has reached, and
// its button (or Escape) ends it at the stop it is on. The game plays a slice
// at a time and answers `going` until you are back, as Next for you does.
function awayStopHtml(stop) {
  return `<button type="button" class="st-btn glass hol-stop ${stop ? "busy" : ""}" data-act="awaystop" title="Come back at the stop it has reached (Escape)">${icon("stop")}<span>${stop ? "Coming back…" : "Come back now"}</span></button>`;
}
function awayPaint(room, r) {
  room.querySelector(".hol-day").textContent = r.day ? `Day ${r.day} of ${r.days}` : "On your way out";
  room.querySelector(".hol-clock").textContent = r.clock;
  room.querySelector(".st-bar i").style.width = `${Math.min(100, (100 * r.day) / Math.max(1, r.days))}%`;
}
function awayStop() {
  if (!S.away || S.away.stop) return;
  S.away.stop = true;
  const b = document.querySelector(".holiday-room .hol-stop");
  if (b) b.outerHTML = awayStopHtml(true);
}
async function awayRun(args, room) {
  S.away = { stop: false };
  try {
    let r = await api("holiday", { ...args, run: "start" });
    while (r.going) {
      awayPaint(room, r);
      r = await api("holiday", { run: S.away.stop ? "stop" : "on" });
    }
    return r;
  } finally { S.away = null; }
}
document.addEventListener("keydown", (ev) => {
  if (ev.key !== "Escape" || ev.defaultPrevented || !S.away) return;
  ev.preventDefault();
  awayStop();
});

async function holiday() {
  if (S.busy) return;
  const picked = new Set();
  // Each huge date inside the holiday: yours, and the rounds your team may
  // reach, start switched on, the rest off (sanity check T3). Kept across the
  // lengths, by date.
  const big = new Map();
  const { f: box } = dialog(`<b>Go on holiday</b><p class="sub">Your staff runs the team while you're away and makes every call for you, meetings and choices included. The game comes back early for a day that is yours (your team's playoff, bowl and title games and its biggest games, and at your level the days that belong to you, like the NFL's draft, cutdown day and trade deadline) and for a decision of yours that comes due on the way, such as a letter's answer-by day or the NIL payday with players who have no deal: you are back that morning. News nobody can see coming, such as a firing or an arrest, brings you back when it happens. Other teams' and leagues' big days don't; they wait in the recap. Every huge date inside the holiday that is known today is listed below with a switch: turn one on to be back that morning, or off to let it pass. What is due the day you leave is on the row under Continue.</p>
    ${stSwitch('class="hol-span" aria-label="How long"', [[7, "A week"], [14, "Two weeks"], [30, "A month"], [90, "Three months"]], 7, (d) => `data-days="${d}"`)}
    <div class="ho-prev"></div>`, "Go on holiday", async (b) => {
    if (S.busy) return;
    const pressed = b.querySelector('.hol-span [aria-pressed="true"]');
    const days = Number(pressed ? pressed.dataset.days : 7);
    const stops = [...picked];
    // A round your team may reach is no day to stop at by itself: the game
    // comes back on it only if your team plays. Switched off, its days pass,
    // except the ones another switch keeps.
    const all = [...big.entries()].map(([d, v]) => ({ d: Number(d), ...v }));
    const span = (v) => Array.from({ length: v.last - v.d + 1 }, (_, k) => v.d + k);
    const stop_dates = all.filter((v) => v.on && !v.maybe).map((v) => v.d);
    const kept = new Set(all.filter((v) => v.on).flatMap(span));
    const pass_dates = all.filter((v) => (v.mine || v.maybe) && !v.on).flatMap(span).filter((d) => !kept.has(d));
    const room = document.createElement("div");
    room.className = "holiday-room";
    room.innerHTML = `<div class="hol-sun"></div><div class="hol-copy"><div class="st-label">On holiday</div><div class="h1 hol-day" aria-live="polite">Your staff has the keys</div><div class="hol-clock"></div><div class="st-bar"><i style="width:0"></i></div><p class="sub">Away for ${days} days, or until a day of yours${stops.length || stop_dates.length ? " or a day you picked" : ""}.</p>${awayStopHtml(false)}</div>`;
    document.body.appendChild(room);
    // The days play: Space, a second holiday and the autosave wait.
    S.busy = true;
    let r = null;
    try {
      r = await awayRun({ days, stops, stop_dates, pass_dates }, room);
    } catch (e) { toast(e.message); }
    S.busy = false;
    if (r) {
      S.status = r.status;
      if (!r.ended) toast(`Back from holiday: ${r.days} day${r.days === 1 ? "" : "s"}, now ${r.today}.${r.why && r.why.length ? " " + r.why.map((w) => w.text).slice(0, 2).join(" · ") : ""}`);
      go("home", {}, { root: true });
      showReveals(r.status && r.status.reveals);
    }
    room.remove();
  });
  if (!box) return;
  // What falls inside the holiday, meeting by meeting (hand-off projections).
  box.classList.add("ho-wide");
  const prev = box.querySelector(".ho-prev");
  let seq = 0;
  const preview = async () => {
    const mine = ++seq;
    const pressed = box.querySelector('.hol-span [aria-pressed="true"]');
    try {
      const p = await api("people_holiday_preview", { days: Number(pressed ? pressed.dataset.days : 7) });
      if (mine !== seq || !prev.isConnected) return;
      // A pick whose meeting no longer falls inside is dropped.
      const ids = new Set(p.rows.map((r) => r.id));
      [...picked].forEach((id) => { if (!ids.has(id)) picked.delete(id); });
      // A huge date's switch starts on when it is yours or may be; one no longer
      // inside the holiday is dropped.
      const dates = new Set((p.big || []).map((b) => b.date));
      [...big.keys()].forEach((d) => { if (!dates.has(d)) big.delete(d); });
      (p.big || []).forEach((b) => { if (!big.has(b.date)) big.set(b.date, { mine: b.mine, maybe: b.maybe, last: b.last, on: b.mine || b.maybe }); });
      prev.innerHTML = typeof hoHolidayHtml === "function" ? hoHolidayHtml(p, picked, big) : "";
    } catch (e) { if (mine === seq) prev.innerHTML = ""; }
  };
  box.addEventListener("click", (e) => {
    const t = e.target.closest("[data-days]");
    if (t) {
      box.querySelectorAll("[data-days]").forEach((x) => x.setAttribute("aria-pressed", String(x === t)));
      preview();
      return;
    }
    const bg = e.target.closest("[data-big]");
    if (bg) {
      const d = Number(bg.dataset.big);
      const v = big.get(d);
      if (v) { v.on = !v.on; bg.setAttribute("aria-pressed", String(v.on)); }
      return;
    }
    const st = e.target.closest("[data-stop]");
    if (st) {
      const id = Number(st.dataset.stop);
      if (picked.has(id)) picked.delete(id); else picked.add(id);
      st.setAttribute("aria-pressed", String(picked.has(id)));
    }
  });
  preview();
}

// ---------- clicks this lane answers ----------
async function coreAct(act, el, ev) {
  if (!act) return false;
  if (["tchip", "tfdel", "tfilter", "tsave", "tcsv", "pick", "pickall", "compare"].includes(act)) return tableAct(act, el);
  if (["mbclear", "mblist", "mbplan", "mbmore"].includes(act)) return moveBarAct(act, el);
  // Awaited, so the control says it is busy until the action ends (`acting`).
  if (CORE_MORE[act]) { await CORE_MORE[act](el, ev); return true; }
  const d = el.dataset;
  switch (act) {
    case "tab": {
      const k = keep(d.key, { t: d.t });
      k.t = d.t;
      // The page keeps the tab you pick. The page beside does too: opened
      // on a tab of its own (a name that opens his Development tab), it
      // drew that tab again on every click (Cain, 2026-11-02).
      if (!el.closest(".beside")) S.route.args = { ...S.route.args, tab: d.t };
      else if (S.beside) S.beside.args = { ...S.beside.args, tab: d.t };
      refresh(el);
      return true;
    }
    case "holiday": holiday(); return true;
    case "awaystop": awayStop(); return true;
    case "notes": await openNotes(); return true;
    case "notesclose": document.querySelector(".notes-sheet")?.remove(); return true;
    case "noteadd": noteBox(null, S.title || "Page"); return true;
    case "notesave":
    case "notedel": {
      const n = el.closest(".ns-note");
      const args = { src: n.dataset.src, k: Number(n.dataset.k) };
      if (n.dataset.id) args.id = Number(n.dataset.id);
      if (act === "notedel") { if (!(await sure("Delete this note?", "It can't be brought back."))) return true; args.delete = true; }
      else args.text = n.querySelector(".ns-text").innerText.trim();
      try { await api("note_edit", args); toast(act === "notedel" ? "Note deleted." : "Note saved."); await openNotes(); peekForget(); if (S.route.screen === "player") refresh(); } catch (e) { toast(e.message); }
      return true;
    }
    case "openmail": go("inbox", { open: d.id }); return true;
    case "unfilter": { const f = UNFILTER[d.key]; if (f) { f(); refresh(el); } return true; }
    case "mshow": keep("mail", {}).show = d.v; refresh(el); return true;
    case "mchip": keep("mail", {}).key = d.v; refresh(el); return true;
    case "msaved": { const m = keep("mail", {}); m.saved = !m.saved; refresh(el); return true; }
    case "mpast": { Object.assign(keep("mail", {}), { past: !keep("mail", {}).past, show: "all", key: "" }); refresh(el); return true; }
    case "mallread": mailCounts(await api("mail_set", { all: true, read: true })); refresh(el); return true;
    case "mrow": await showLetter(d.id, [...document.querySelectorAll(".mrow[data-id]")].map((r) => r.dataset.id)); return true;
    case "mstar": {
      ev.stopPropagation();
      const on = !el.classList.contains("on");
      await api("mail_set", { id: d.id, saved: on });
      el.classList.toggle("on", on);
      el.closest(".mrow")?.classList.toggle("saved", on);
      if (MAIL.cur && MAIL.cur.id === d.id) {
        MAIL.cur.saved = on;
        document.querySelector(".ib-read [data-act=letterstar]")?.classList.toggle("on", on);
      }
      return true;
    }
    case "letterclose": closeLetter(); return true;
    case "letterprev": if (MAIL.at > 0) await showLetter(MAIL.list[MAIL.at - 1]); return true;
    case "letternext": if (MAIL.at < MAIL.list.length - 1) await showLetter(MAIL.list[MAIL.at + 1]); return true;
    case "letterstar": { const m = MAIL.cur; await api("mail_set", { id: m.id, saved: !m.saved }); await showLetter(m.id); return true; }
    case "letterunread": {
      const m = MAIL.cur;
      const r = await api("mail_set", { id: m.id, read: false });
      mailCounts(r);
      // Beside the list the row turns bold where it stands; the overlay closes.
      if (ibPane()) { document.querySelector(`.mrow[data-id="${m.id}"]`)?.classList.add("unread"); toast("Marked unread."); } else closeLetter();
      return true;
    }
    case "letterdel": {
      const m = MAIL.cur;
      const r = await api("mail_set", { id: m.id, delete: true });
      mailCounts(r);
      MAIL.list = MAIL.list.filter((x) => x !== m.id);
      document.querySelector(`.mrow[data-id="${m.id}"]`)?.remove();
      if (MAIL.list.length) await showLetter(MAIL.list[Math.min(MAIL.at, MAIL.list.length - 1)]); else closeLetter();
      toast("Deleted.");
      return true;
    }
    case "letternote": noteBox(MAIL.cur.about && MAIL.cur.about.kind !== "game" ? { kind: MAIL.cur.about.kind, id: MAIL.cur.about.kind === "team" ? teamCode(MAIL.cur.about.ref) : MAIL.cur.about.id, name: MAIL.cur.about.name } : null, `Inbox · ${MAIL.cur.subject}`); return true;
    case "letterabout": {
      const args = d.args ? JSON.parse(d.args) : { id: Number(d.id) };
      openBeside(d.go2, args);
      return true;
    }
    case "answer": {
      const m = MAIL.cur;
      try {
        await api("mail_answer", { id: m.id, pick: Number(d.i) });
        toast(`Answered: ${m.answers[Number(d.i)].label}.`);
        S.status = await api("status");
        await showLetter(m.id);
        peekForget();
      } catch (e) { toast(e.message); }
      return true;
    }
    case "revealnext": nextReveal(); return true;
    case "revealskipall": REVEALS.length = 0; nextReveal(); return true;
    case "revealagain": {
      // A moment kept on Big moments (n), or one of the last recap's.
      const which = d.recap != null ? { recap: Number(d.recap) } : { n: Number(d.n) };
      try { REVEALS.push(...(await api("reveal_again", which))); } catch (e) { toast(e.message); return true; }
      BM.n = 0; nextReveal();
      return true;
    }
    case "revealopen": {
      el.closest(".reveal-room").remove();
      REVEALS.length = 0; bmClear(); BM.n = 0;
      // Its page opens over the recap's sheet, which goes; a recap still to
      // show comes up over the page.
      recapClose();
      go(d.go2, d.args ? JSON.parse(d.args) : { id: Number(d.id) });
      recapPending();
      return true;
    }
    case "recapclose": recapClose(); return true;
    case "recapmore": {
      const g = el.closest(".rc-group");
      const sheet = el.closest(".rc-sheet");
      const grp = sheet && sheet._recap.groups.find((q) => q.kind === d.kind);
      if (g && grp) g.querySelector(".rc-rows").innerHTML = grp.rows.map(recapRow).join("");
      el.remove();
      return true;
    }
    case "besideclose": closeBeside(); return true;
    case "besideretry": await drawBeside(true); return true;
    case "besidefull": { const b = S.beside; closeBeside(); go(b.screen, b.args); return true; }
    case "l7pitch": {
      try { const r = await api("hs_pitch", { id: Number(d.id) }); toast(r.text); refresh(el); } catch (e) { toast(e.message); }
      return true;
    }
    case "l7stake": {
      const id = Number(d.id);
      let pub = await sure(`Say it in public: ${d.name} is your guy?`, "The press hears it. If he hits, the credit is bigger; if he busts, it costs you more. Three years will tell.", "Say it in public");
      if (!pub && !(await sure(`Keep your call on ${d.name} between you and your staff?`, "Your staff knows. A hit still earns their respect; a bust costs a little.", "Keep it private"))) return true;
      try { const r = await api("stake_name", { id, public: pub }); toast(r.text); refresh(el); } catch (e) { toast(e.message); }
      return true;
    }
    case "listadd":
    case "listremove": {
      const id = Number(d.id);
      try { await api(act === "listadd" ? "list_add" : "list_remove", { id }); toast(act === "listadd" ? "Added to my players." : "Taken off my players."); peekForget(); refresh(el); } catch (e) { toast(e.message); }
      return true;
    }
    case "pnote": noteBox({ kind: "player", id: Number(d.id), name: d.name }, `Player page · ${d.name}`); return true;
    case "pmore": {
      // His own page adds his Dynamic Links.
      const links = () => { go("player", { id: Number(d.id), tab: "Overview" }); setTimeout(() => document.getElementById("plinks")?.scrollIntoView({ block: "start", behavior: "smooth" }), 120); };
      await playerMenu({ id: d.id, name: d.name }, el, null, d.links ? [{ label: "Dynamic Links", run: links }] : []);
      return true;
    }
    case "cmore": {
      await coachMenu({ id: d.id, name: d.name }, el);
      return true;
    }
    case "pnotedel": {
      if (!(await sure("Delete this note?", "It can't be brought back."))) return true;
      await api("note_edit", { src: "player", id: Number(d.id), k: Number(d.k), delete: true });
      refresh(el);
      return true;
    }
    case "pnoteedit": {
      const n = el.closest(".pnote");
      const text = n.querySelector(".ns-text").innerText.trim();
      await api("note_edit", { src: "player", id: Number(d.id), k: Number(d.k), text });
      toast("Note saved.");
      return true;
    }
    case "cnote": noteBox({ kind: "coach", id: Number(d.id), name: d.name }, `Coach page · ${d.name}`); return true;
    case "pcmp": { const t = keep("cmp", { ids: [] }); const id = Number(d.id); t.ids = [...t.ids.filter((x) => x !== id), id].slice(-5); if (t.ids.length > 1) go("compare", { ids: t.ids }); else toast("Picked to compare. Pick another player the same way, or tick rows in any table."); return true; }
    case "set": {
      const k = d.k;
      prefs[k] = d.v;
      savePrefs();
      applyPrefs();
      refresh(el);
      return true;
    }
    case "lscope": case "lview": case "lper": {
      const L = keep("leaders", {});
      L[act.slice(1)] = d.v;
      if (act !== "lper") { L.columns = null; S.keep["sort:leaders"] = { k: null, dir: -1 }; }
      refresh(el);
      return true;
    }
    case "lcols": {
      const L = keep("leaders", {});
      const all = (S.leadersMeta && S.leadersMeta.all_columns) || [];
      const cur = new Set((S.leadersMeta && S.leadersMeta.columns.map((c) => c.key)) || []);
      menuAt(el, `<div class="st-label">Columns</div><div class="mcols">${all.map((c) => `<label class="mrow"><input type="checkbox" data-k="${esc(c.key)}" ${cur.has(c.key) ? "checked" : ""}> ${esc(c.long)}</label>`).join("")}</div><button class="st-btn small primary" data-x="ok">Show</button>`, (e) => {
        if (!e.target.closest('[data-x="ok"]')) return;
        L.columns = [...document.querySelectorAll(".popmenu input[data-k]:checked")].map((x) => x.dataset.k);
        closeMenu();
        refresh();
      });
      return true;
    }
    case "lcsv": {
      const L = S.leadersArgs || {};
      const s = S.keep["sort:leaders"] || {};
      try { const r = await api("table_csv", { ...L, table: "leaders", sort: s.k || undefined, dir: s.dir }); toast("Saved " + r.path); } catch (e) { toast(e.message); }
      return true;
    }
    case "fadd": {
      const F = keep("finder", { filters: [] });
      // Short names in the list; the examples ("QB, CB, DL…") go in the value box.
      const hint = (t) => (t.match(/ \((.*)\)$/) || [])[1];
      const m = menuAt(el, filterForm(["ff", "fo", "fv2"], FINDER_FIELDS.map(([k, t]) => [k, t.replace(/ \(.*\)$/, "")]), ["=", ">=", "<="]), (e) => {
        if (!e.target.closest('[data-x="add"]')) return;
        const field = m.querySelector("#ff").value;
        const flag = ["listed", "noted", "mine"].includes(field);
        const v = m.querySelector("#fv2").value.trim();
        if (!v && !flag) return;
        F.filters.push({ field, op: m.querySelector("#fo").value, value: flag ? true : v });
        closeMenu();
        refresh();
      });
      const box = m.querySelector("#fv2");
      const sel = m.querySelector("#ff");
      const place = () => {
        const f = FINDER_FIELDS.find((x) => x[0] === sel.value) || [];
        const flag = ["listed", "noted", "mine"].includes(sel.value);
        const h = hint(f[1] || "") || "";
        const ex = h.split(", ").length > 2 ? h.split(", ")[0] : h;
        box.placeholder = flag ? "No value needed" : ex ? `Like ${ex}` : "Value";
        box.title = h;
      };
      sel.addEventListener("change", place);
      place();
      box.focus();
      box.addEventListener("keydown", (ev) => { if (ev.key === "Enter") m.querySelector('[data-x="add"]').click(); });
      return true;
    }
    case "fdel": { const F = keep("finder", { filters: [] }); F.filters.splice(Number(d.i), 1); refresh(el); return true; }
    case "fwatch": {
      const F = keep("finder", { filters: [] });
      const name = await ask("Save this search as a watch", { placeholder: "A name, like \"Texas 4-star corners\"", ok: "Watch", note: "Every Monday your personnel office tells you about players it finds that it hadn't before." });
      if (!name) return true;
      await api("watch_set", { name, query: { filters: F.filters } });
      toast(`Watching: ${name}`);
      return true;
    }
    case "unwatch": await api("watch_set", { remove: Number(d.k) }); refresh(el); return true;
    case "fcsv": {
      const F = keep("finder", { filters: [] });
      try { const r = await api("table_csv", { table: "finder", filters: F.filters }); toast("Saved " + r.path); } catch (e) { toast(e.message); }
      return true;
    }
    case "hslide": { const H = keep("home", { i: 0 }); H.i = Number(d.i); homeSlide(true); return true; }
    case "hprev": case "hnext": { const H = keep("home", { i: 0 }); H.i += act === "hnext" ? 1 : -1; homeSlide(true); return true; }
    case "newskind": { const N = keep("newsfeed", {}); N.kind = d.v; N.chain = null; S.route.args = { kind: d.v }; refresh(el); return true; }
    case "hist": { const H = keep("history", {}); H[d.k] = d.v; refresh(el); return true; }
  }
  return false;
}
// A stat cell opens that stat's leaderboard (S8).
document.addEventListener("click", (ev) => {
  const td = ev.target.closest && ev.target.closest("td.statcell[data-stat]");
  if (!td || ev.target.closest("a, button, input")) return;
  ev.stopPropagation();
  if (S.route.screen === "leaders") { S.keep["sort:leaders"] = { k: td.dataset.stat, dir: -1 }; refresh(); return; }
  go("leaders", { sort: td.dataset.stat });
}, true);
document.addEventListener("change", (ev) => {
  const t = ev.target;
  if (!t.dataset) return;
  if (t.dataset.act === "lsel") {
    const L = keep("leaders", {});
    L[t.dataset.k] = t.value;
    if (t.dataset.k === "scope") { L.year = null; L.conf = null; L.state = null; L.cls = null; L.age = null; }
    refresh(t);
  }
  if (t.dataset.act === "hsel") { const H = keep("history", {}); H[t.dataset.k] = t.value; refresh(t); }
  if (t.dataset.act === "bdiv") { keep("brackets", {}).division = t.value; refresh(t); }
});
document.addEventListener("input", (ev) => {
  const t = ev.target;
  if (t.id === "mq") {
    clearTimeout(t._t);
    t._t = setTimeout(() => { keep("mail", {}).q = t.value; refresh().then(() => { const n = document.querySelector("#mq"); if (n) { n.focus(); n.setSelectionRange(n.value.length, n.value.length); } }); }, 220);
  }
  if (t.dataset && t.dataset.act === "textsize") { prefs.textSize = t.value; savePrefs(); applyPrefs(); }
});

// After each screen draws: the Go-to line on the first playable's team
// screens, the engine-paged tables, the hero carousel, a letter asked for.
function afterRender() {
  const r = S.route;
  if (GOTO_AFTER.includes(r.screen) && !document.querySelector(".view .goto")) {
    const h = document.querySelector(".view .h1, .view .hero");
    const line = gotoFor(r.screen, r.args);
    if (h && line) (h.classList.contains("hero") ? h : h.parentElement).insertAdjacentHTML("afterend", `<div class="pad goto-pad">${line}</div>`);
  }
  bigWire();
  if (typeof cvFit === "function") cvFit();
  // The depth strip and the four steps on the recruiting pages (depthview.js).
  if (typeof dvAfter === "function") dvAfter();
  // The Rive scenes a page asks for start, move or stop (screens/rive.js).
  if (typeof rvAfter === "function") rvAfter();
  // Big moments waiting from before this page loaded (a save, a reload).
  if (S.status && S.status.reveals > 0 && !document.querySelector(".reveal-room")) { const n = S.status.reveals; S.status.reveals = 0; showReveals(n); }
  if (r.screen === "home") homeWire();
  if (r.screen === "training" && typeof twAfter === "function") twAfter();
  if (r.screen === "inbox" && r.args.open) { const id = r.args.open; delete r.args.open; showLetter(id, [...document.querySelectorAll(".mrow[data-id]")].map((x) => x.dataset.id)); }
}

// ---------- Home (9a-9e) ----------
let homeTimer = 0;
// The slide you pick is remembered by its kind (lane 16, HH4), so Home
// opens on it again even when the season's slides around it change.
const HOME_PICK = "afm.home.slide";
function homeSlide(picked) {
  const H = keep("home", { i: 0 });
  const slides = [...document.querySelectorAll(".hcar .hs")];
  if (!slides.length) return;
  H.i = ((H.i % slides.length) + slides.length) % slides.length;
  slides.forEach((s, i) => s.classList.toggle("on", i === H.i));
  document.querySelectorAll(".hcar .hdots button").forEach((b, i) => b.setAttribute("aria-current", String(i === H.i)));
  const name = document.querySelector(".hcar .hbar-name");
  if (name) name.textContent = slides[H.i].dataset.name || "";
  if (picked) {
    H.picked = slides[H.i].dataset.kind;
    try { localStorage.setItem(HOME_PICK, H.picked); } catch (e) { /* kept for this session only */ }
  }
}
function homeWire() {
  clearInterval(homeTimer);
  const car = document.querySelector(".hcar");
  if (!car) return;
  if (typeof heroDraw === "function") heroDraw();
  const know = document.querySelector(".hr-know");
  if (know && typeof heroFaces === "function") heroFaces(know);
  homeSlide();
  let hold = false;
  car.addEventListener("mouseenter", () => (hold = true));
  car.addEventListener("mouseleave", () => (hold = false));
  homeTimer = setInterval(() => {
    if (!car.isConnected) return clearInterval(homeTimer);
    if (hold || document.hidden || document.documentElement.classList.contains("calm")) return;
    keep("home", { i: 0 }).i++;
    homeSlide();
  }, 8000);
}
function mailRow(m) {
  const tag = m.answer_by ? `<span class="tag due">Answer by ${esc(m.answer_by)}</span>` : m.answers && m.answered == null ? '<span class="tag">Needs an answer</span>' : "";
  const clears = `${m.job ? `<span class="tag soft" title="From your job at ${esc(m.job)}">${esc(m.job)}</span>` : ""}${m.clears_in != null ? `<span class="tag soft">Clears in ${m.clears_in} d</span>` : ""}`;
  return `<div class="mrow ${m.unread ? "unread" : ""} ${m.saved ? "saved" : ""} head-${m.head}" data-act="mrow" data-id="${m.id}" role="button" tabindex="0">
    <span class="mdot"></span><button class="mstar ${m.saved ? "on" : ""}" data-act="mstar" data-id="${m.id}" title="${m.saved ? "Saved" : "Save"}">${icon("star")}</button>
    <span class="mfrom">${esc(m.from)}<small>${esc(m.org)}</small></span>
    <span class="msubj"><b>${esc(m.subject)}</b><small>${esc(m.preview)}</small></span>
    <span class="mtags">${tag}${clears}${(m.keys || []).slice(0, 2).map((k) => `<span class="tag key">${esc(k)}</span>`).join("")}</span>
    <span class="mtime">${esc(m.time)}</span></div>`;
}
// What needs you (the open-decisions list, lane T1) as rows: what it is,
// what happens if you leave it, and by when; each opens its decision.
function needsHtml(list, n) {
  if (!list.length) return stEmpty("", "Nothing waits on your call.");
  return `<div class="needs">${list.slice(0, n).map((p) => `<button class="need-row" ${needOpen(p)}><span class="need-copy"><small>${esc(p.kind)}</small><b>${esc(p.text)}</b><em>${esc(p.if_not)}${p.cost ? " " + esc(p.cost) : ""}</em></span><span class="need-when ${p.holds || p.in === 0 ? "now" : ""}">${esc(needWhen(p))}</span>${needX(p)}</button>`).join("")}</div>`;
}
// What a hero slide's button opens, in words.
const SLIDE_GO = { game: "Game page", games: "Game pages", schedule: "Schedule", player: "Player page", team: "Team page", coach: "Coach page", standings: "Standings", inbox: "Read it", news: "News", calendar: "Calendar", roster: "Squad", recruiting: "Recruiting", history: "History", leaders: "Leaderboards" };
// Yours this week (sanity check J23): what is yours to do this week and
// not yet done, each with its door, still yours first. The ⋯ hands one to
// your staff for the week or leaves it to them for the season. Nothing on
// it stops Continue, and it is not the list of what needs you.
const YW_DOOR = {
  talk: ["Talk to the team", 'data-act="ppteamtalk"'],
  film: ["Film room", `data-go="gameday" data-args='{"tab":"Film room"}'`],
  plan: ["The plan", `data-go="gameday" data-args='{"tab":"Game plan"}'`],
  rules: ["Game rules", `data-go="plans" data-args='{"tab":"Identity","seg":"rules"}'`],
  wet: ["Wet sheet", 'data-act="ywwet"'],
};
function leversHtml(x) {
  const tile = (l) => {
    const [label, open] = YW_DOOR[l.k] || ["Open it", ""];
    const mark = l.used ? `<span class="yw-done">✓ ${l.handed ? "Your staff's" : "Used"}</span>` : '<span class="yw-dot" aria-hidden="true"></span>';
    return `<div class="yw ${l.used ? "used" : ""}"><div class="yw-top">${mark}<b>${esc(l.name)}</b><button class="rowmore yw-more" data-act="ywmore" data-k="${esc(l.k)}" data-name="${esc(l.name)}" data-handed="${l.handed ? 1 : 0}" title="More for ${esc(l.name)}" aria-label="More for ${esc(l.name)}">⋯</button></div><div class="yw-state">${esc(l.state)}</div><div class="yw-why">${esc(l.why)}</div><a class="link yw-door" ${open}>${esc(label)} ›</a></div>`;
  };
  const tiles = x.levers.length && x.levers.every((l) => l.used)
    ? '<div class="yw-clear"><span class="yw-done">✓</span><span>Nothing of yours is left unused this week.</span></div>'
    : x.levers.map(tile).join("");
  const season = x.season.length
    ? `${x.season.length} left to your staff for the season: ${x.season.map((l) => `${esc(l.name.replace(/^The /, "the "))}. <a class="link" data-act="ywrow" data-k="${esc(l.k)}">Put it back ›</a>`).join(" ")}`
    : "";
  const foot = [x.opens ? esc(x.opens) : "", season].filter(Boolean).join(" ");
  const empty = !x.levers.length ? `<div class="yw-clear"><span class="yw-done">✓</span><span>Nothing of yours is on the row this week.</span></div>` : "";
  return `<section class="panel yw-panel" aria-label="Yours this week"><h2>Yours this week <small>${esc(x.sub)}</small><span class="yw-count">${esc(x.count)}</span></h2><div class="yw-row">${tiles}${empty}</div>${foot ? `<div class="yw-foot">${foot}</div>` : ""}</section>`;
}
async function leverSet(k, to, said) {
  try {
    await api("lever_set", { k, to });
    if (said) toast(said);
    refresh();
  } catch (e) { toast(e.message || String(e)); }
}
screens.home = async () => {
  const x = await api("dashboard");
  S.status = x.status;
  // Out of work, home is the job market (lane 10, screens/fo-school.js),
  // and the sidebar's first line and the path say so (lane N5).
  if (!x.team) {
    if (!(S.status && S.status.you && screens.market)) return `<div class="pad">${pageHead({ title: "Home" })}</div>`;
    title("Job market");
    return screens.market();
  }
  setColors(x.team.colors);
  title("Home");
  // The slide to open on: the one you picked last, by its kind.
  const H = keep("home", { i: 0 });
  if (!H.picked) try { H.picked = localStorage.getItem(HOME_PICK) || ""; } catch (e) { H.picked = ""; }
  const at = H.picked ? x.slides.findIndex((s) => s.kind === H.picked) : -1;
  if (at >= 0) H.i = at;
  if (typeof HERO !== "undefined") HERO.data = x.slides;
  const names = { stadium: "Under the lights", story: "The program's story", room: "The room", game: "Next game", result: "Last game", recruit: "Recruiting class", team: "Your team" };
  const slides = x.slides.map((s, i) => {
    const on = i === ((H.i % x.slides.length) + x.slides.length) % x.slides.length;
    const label = names[s.kind] || s.kicker.split(" · ")[0];
    if (typeof HERO !== "undefined" && HERO.kinds.has(s.kind)) return heroFrame(s, i, on, label);
    const c = s.colors || x.team.colors;
    const goBtn = s.go ? linkTo(s.go.screen, s.go.args || {}, esc(s.go.label || SLIDE_GO[s.go.screen] || "Open"), "st-btn glass small") : "";
    const long = s.stat != null && String(s.stat).length > 6 ? " long" : "";
    return `<div class="hs ${on ? "on" : ""}${long}" data-kind="${esc(s.kind)}" data-name="${esc(label)}" style="--c1:${c[0]};--c2:${c[1] || c[0]}"><div class="hs-art">${posterScene(s.kind === "team" ? "game" : s.kind, c)}</div><div class="hs-copy"><div class="st-label">${esc(s.kicker)}</div><h2>${rich(s.title)}</h2><div class="hs-sub">${rich(s.sub || "")}</div><div class="st-actions">${goBtn}</div></div>${s.stat != null ? `<div class="hs-stat"><b>${esc(s.stat)}</b><small>${esc(s.stat_label || "")}</small></div>` : ""}</div>`;
  }).join("");
  // Arrows and dots always on show under the slides (HH4); the timer moves
  // on every 8 seconds unless the pointer rests on the hero.
  const car = `<section class="hcar" aria-roledescription="carousel"><div class="hstage">${slides}</div><div class="hbar"><span></span><div class="hctl"><button class="hnav" data-act="hprev" aria-label="Previous slide">${icon("back")}</button><div class="hdots">${x.slides.map((s, i) => `<button data-act="hslide" data-i="${i}" aria-label="Slide ${i + 1}" title="${esc(names[s.kind] || s.kicker.split(" · ")[0])}"></button>`).join("")}</div><button class="hnav" data-act="hnext" aria-label="Next slide">${icon("fwd")}</button></div><span class="hbar-name"></span></div></section>`;
  const stories = x.stories.length
    ? `<div class="posters">${x.stories.map((s) => `<article class="poster ${s.mine ? "mine" : ""}">${posterScene(s.scene, x.team.colors)}<div class="poster-cap"><div class="st-label">${esc(s.kicker)} · ${esc(s.date)}</div><p>${rich(s.text)}</p></div></article>`).join("")}</div>`
    : stEmpty("", "No stories about your team yet.", "They come with the season.");
  const week = x.week.length ? `<div class="wk">${x.week.map((e) => `<div class="wk-row ${e.mine ? "mine" : ""}"><span class="wk-when"><b>${e.in === 0 ? "Today" : e.in === 1 ? "Tomorrow" : "In " + e.in + " d"}</b><small>${esc(e.date)}</small></span><span class="wk-kind">${esc(e.kind)}</span><span>${rich(e.text)}</span></div>`).join("")}</div>` : stEmpty("", "A quiet week.");
  const tracked = x.tracked.length
    ? `<div class="trk">${x.tracked.slice(0, 7).map((p) => {
      const then = p.then && p.then.read, now = p.read;
      const d = then && now ? Math.round(mid(now) - mid(then)) : null;
      return `<div class="trk-row"><span>${playerLink(p.id, p.name)}<small>${esc(p.pos)} · ${esc(p.where)}</small></span>${now ? range(now, null, { p: p.id, k: "ovr" }) : `<small class="muted">${esc(p.level)}</small>`}${d != null && d !== 0 ? `<span class="delta ${d > 0 ? "up" : "down"}">${d > 0 ? "▲" : "▼"} ${Math.abs(d)}</span>` : "<span></span>"}</div>`;
    }).join("")}</div>`
    : stEmpty("", "Nobody on your list yet.", "Right-click any name, or use \"Add to my players\" on a player's page.", { label: "Open the player finder", screen: "finder" });
  const boss = x.boss;
  const bossCard = `<div class="boss">${face({ name: boss.name }, 44)}<div><b>${esc(boss.name)}</b><small>${esc(boss.role)}${boss.date ? " · " + esc(boss.date) : ""}</small>${boss.job ? `<div><small>${esc(boss.job)}${boss.deal ? ` ${linkTo("yourdeal", {}, "Read it")}` : ""}</small></div>` : ""}${boss.line ? `<p>"${esc(boss.line)}"</p>` : '<p class="muted">Nothing from him lately.</p>'}${boss.mail ? `<a class="link small" data-act="openmail" data-id="${boss.mail}">Read the letter</a>` : ""}</div></div>`;
  const mail = x.mail.length ? `<div class="mlist compact">${x.mail.map(mailRow).join("")}</div>` : stEmpty("", "Nothing in the inbox.", "Mail lands here as the days pass.", { label: "See what is coming", screen: "calendar" });
  // Your first week as a path (sanity check H2, firstweek.js): on top while
  // the week lasts, in place of the Needs you panel, whose rows it holds.
  const fw = x.first_week && typeof fwPath === "function" ? `<div class="pad fw-pad">${fwPath(x.first_week)}</div>` : "";
  const needs = fw ? "" : `<div class="panel"><h2>Needs you <small>${x.needs && x.needs.length ? `${x.needs.length} open · <a class="link" data-go="inbox" data-args='{"show":"need"}'>all of them</a>` : "what waits on your call"}</small></h2>${needsHtml(x.needs || [], 6)}</div>`;
  const waits = (x.waiting_on || []).length ? `<div class="panel"><h2>You're waiting on <small>${x.waiting_on.length}</small></h2>${waitsHtml(x.waiting_on, 5)}</div>` : "";
  return `${fw}${car}<div class="pad home">
    ${gotoLine([[S.status.needs ? `Inbox · ${S.status.needs} need you` : "Inbox", "inbox"], ["Calendar", "calendar"], ["Squad", "roster"], ["Standings", "standings"], ["History", "history"], ["News", "news"], ["My players", "myplayers"]])}
    ${typeof lifeStrip === "function" && x.life ? lifeStrip(x.life) : ""}
    ${x.levers ? leversHtml(x.levers) : ""}
    <div class="home-grid">
      <div class="col">
        ${typeof heroKnow === "function" && x.know ? `<div class="panel"><h2>People to know first <small><a class="link" data-go="people" data-args='{"tab":"Room"}'>the room</a></small></h2>${heroKnow(x.know, x.team.colors)}</div>` : ""}
        <div class="panel"><h2>Storylines <small>your team, your rivals, your people</small></h2>${stories}</div>
        <div class="panel"><h2>Inbox <small>${S.status.needs || 0} need you · ${S.status.quiet || 0} other unread · <a class="link" data-nav="inbox">open the inbox</a></small></h2>${mail}</div>
        <div class="panel"><h2>Around football <small>what concerns you</small></h2>${x.around.length ? `<div class="feed">${x.around.map((e) => `<div class="feed-row"><span class="feed-when">${esc(e.date)}</span><span class="feed-kind">${esc(e.kind)}</span><span>${rich(e.text)}</span></div>`).join("")}</div>` : stEmpty("", "Quiet around the league.")}</div>
      </div>
      <div class="col">
        ${needs}
        ${waits}
        <div class="panel"><h2>The next seven days</h2>${week}</div>
        <div class="panel"><h2>${esc(boss.role)}</h2>${bossCard}</div>
        <div class="panel"><h2>${esc(x.team.name)} in words</h2><div class="words">${x.words.map((w) => `<p>${rich(w)}</p>`).join("")}</div></div>
        <div class="panel"><h2>Tracked players <small><a class="link" data-nav="myplayers">my players</a></small></h2>${tracked}</div>
      </div>
    </div></div>`;
};

// ---------- Inbox (10a-10i) ----------
// A two-pane inbox, like the mail box of Football Manager: the list on the
// left, the open message on the right. A message that waits on you carries
// a "Needs you" tag, a compound one a count of what it holds, and the
// background (the morning clips) sits dimmer.
const IB_GLYPH = { Portal: ["PT", "portal"], Recruiting: ["RC", "rec"], Money: ["$", "money"], "Your players": ["PL", ""], Injuries: ["IN", ""], "Your job": ["JB", ""], Media: ["MD", ""], League: ["LG", ""], Staff: ["ST", ""], "Your people": ["PP", ""], "Draft and NFL": ["NF", ""], "Spring practice": ["SP", ""] };
function ibRow(m) {
  const key = (m.keys || [])[0] || "";
  const [tag, cls] = IB_GLYPH[key] || [String(m.org || m.from || "?").trim().slice(0, 2).toUpperCase(), ""];
  const need = m.kind === "need" ? `<span class="tag need">${m.answer_by ? `Answer by ${esc(m.answer_by)}` : "Needs you"}</span>` : "";
  const count = m.count > 1 ? `<span class="badge ib-count" title="${m.count} entries in this message">${m.count}</span>` : "";
  const clears = `${m.job ? `<span class="tag soft" title="From your job at ${esc(m.job)}">${esc(m.job)}</span>` : ""}${m.clears_in != null ? `<span class="tag soft">Clears in ${m.clears_in} d</span>` : ""}`;
  return `<div class="mrow irow kind-${m.kind || "news"} ${m.unread ? "unread" : ""} ${m.saved ? "saved" : ""} head-${m.head}" data-act="mrow" data-id="${m.id}" role="button" tabindex="0">
    <span class="mdot"></span><span class="iglyph ${cls}">${esc(tag)}</span>
    <span class="imain"><span class="ifrom">${esc(m.from)}${m.org ? ` · ${esc(m.org)}` : ""}</span><span class="isubj"><b>${esc(m.subject)}</b></span><span class="iprev">${esc(m.preview)}</span></span>
    <span class="iside"><span class="itime">${esc(m.time)}</span>${count}${need}${clears}<button class="mstar ${m.saved ? "on" : ""}" data-act="mstar" data-id="${m.id}" title="${m.saved ? "Saved" : "Save"}">${icon("star")}</button></span></div>`;
}
screens.inbox = async (a) => {
  const M = keep("mail", { show: "all", key: "", q: "", saved: false, past: false });
  if (a.key) { M.key = a.key; delete a.key; }
  if (a.show) { M.show = a.show; M.key = ""; M.q = ""; M.saved = false; M.past = false; delete a.show; }
  let x = await api("mail", { show: M.show, key: M.key, q: M.q, saved: M.saved, past: M.past });
  // The last letter from a job you left has cleared: back to the inbox.
  if (M.past && !x.past) {
    M.past = false;
    x = await api("mail", { show: M.show, key: M.key, q: M.q, saved: M.saved });
  }
  mailCounts(x);
  title("Inbox");
  let day = null;
  // "Needs you" holds what has no letter of its own too (a meeting, a
  // calendar call, a story, the NIL payday), above the letters.
  const beside = M.show === "need" && x.decisions && x.decisions.length ? `<div class="mday">Waiting on you, no letter of its own</div>${needsHtml(x.decisions, x.decisions.length)}` : "";
  const rows = beside + x.rows.map((m) => {
    const h = m.day !== day ? `<div class="mday">${esc(m.day)}</div>` : "";
    day = m.day;
    return h + ibRow(m);
  }).join("");
  const seg = stSwitch('aria-label="Show"', [["all", "All", x.total], ["need", "Needs you", x.need], ["unread", "Unread", x.unread], ["read", "Read", x.total - x.unread]].map(([v, t, n]) => [v, t, { badge: n }]), M.show, { act: "mshow" });
  const chips = [["", "All", x.total], ...x.keywords.filter((k) => k.count > 0 || k.name === M.key).map((k) => [k.name, k.name, k.count])].map(([v, t, n]) => `<button class="chip" data-act="mchip" data-v="${esc(v)}" aria-pressed="${M.key === v}">${esc(t)}<small>${n}</small></button>`).join("");
  const on = [{ need: "Needs you", unread: "Unread", read: "Read" }[M.show], M.key && esc(M.key), M.saved && "Saved mails", M.past && "From past jobs", M.q && `the search "${esc(M.q)}"`];
  const none = (x.total && stFiltered("mail", "No mail matches.", on, () => Object.assign(M, { show: "all", key: "", q: "", saved: false, past: false })))
    || stEmpty("", x.total ? "No mail matches." : "No mail yet. It arrives each morning as the days play.");
  return `<div class="pad inbox ib">
    <header class="phead"><div class="phead-copy"><div class="st-label">${x.need} need you · ${x.quiet} other unread · kept 30 days</div><div class="h1">Inbox</div></div><div class="phead-act"><div class="msearch">${icon("search")}<input id="mq" value="${esc(M.q)}" placeholder="Search subject, sender and letters" autocomplete="off"></div></div></header>
    <div class="mbar">${seg}<span class="tspace"></span><button class="tbtn ${M.saved ? "on" : ""}" data-act="msaved">${icon("star")} Saved mails <small>${x.saved}</small></button>${x.past ? `<button class="tbtn ${M.past ? "on" : ""}" data-act="mpast" title="Mail from the jobs you left">From past jobs <small>${x.past}</small></button>` : ""}${x.asking ? `<button class="tbtn" data-go="asking" title="Calls and texts that come to you">${icon("note")} Asking for you <small>${x.asking}</small></button>` : ""}<button class="tbtn" data-act="notes">${icon("note")} Notes <small>${x.notes}</small></button><button class="tbtn" data-act="mallread">Mark all read</button></div>
    <div class="ib-chips">${chips}</div>
    <div class="ib-panes"><div class="mlist ib-list" data-keep="iblist">${rows || none}</div><div class="ib-read">${stEmpty("", "Pick a message", `${x.need ? `${x.need} wait${x.need === 1 ? "s" : ""} on you.` : "Nothing waits on you."} Arrow keys move between messages.`)}</div></div></div>`;
};

// ---------- the player page (S1-S3) ----------
// Every tab of the player page in one table (sanity check N2): the groups on
// the top row in order, each with its own row of tabs in order. Before it,
// ten tabs lived here and each lane slid its own in after a named one while
// its script loaded, so the row grew to 18 and its order rested on the load
// order. PT[name] draws a tab (below, or a lane's playerTab); a tab drawn
// but not in the table, or in it and never drawn, fails the screens' test
// (`player_tabs` in crates/afm-game/src/lib.rs). Links name the tab
// ({tab: "Development"}). His picture fills the hero (screens/faces.js).
const PLAYER_TAB_GROUPS = [
  ["Profile", ["Overview", "Shape", "Attributes", "Worth", "Body and testing", "Tendencies"]],
  ["Reports", ["Reports", "Scouting", "At our place"]],
  ["Development", ["Development"]],
  ["Stats", ["Stats", "Data", "Trends", "Passing"]],
  ["Contracts & Finances", ["Contract", "Financials", "Career earnings"]],
  ["Career", ["Career", "Moves", "School", "Recruiting", "Story"]],
  ["Personal", ["People", "History with you", "Notes"]],
  ["Editor", ["Editor"]],
];
const ROLE_SHORT = { "High school": "HS", College: "College", NFL: "NFL" };
function seasonsTable(p) {
  if (!p.seasons.length) return stEmpty("", "No season lines yet.");
  return table("pseasons", [
    { k: "year", t: "Year" },
    { k: "level", t: "Level", l: true },
    { k: "team", t: "Team", l: true, f: (r) => (r.team ? teamChip(r.team, 18) : '<span class="muted">Free agent</span>'), v: (r) => (r.team ? r.team.name : "") },
    { k: "pos", t: "Pos", l: true },
    { k: "games", t: "G" },
    { k: "starts", t: "GS", hide: !p.seasons.some((s) => s.starts != null), f: (r) => (r.starts == null ? "" : r.starts) },
    { k: "line", t: "Season", l: true, wrap: true, f: (r) => esc(r.line) },
    { k: "honors", t: "Honors", l: true, v: (r) => [...((r.honor_teams || []).length ? r.honor_teams : [r.all_america && "All-American"]), r.pro_bowl && "Pro Bowl", r.all_pro && "All-Pro", ...(r.awards || [])].filter(Boolean).join(", "), f: (r) => [...((r.honor_teams || []).length ? r.honor_teams.map((h) => `<span class="tag gold">${esc(h)}</span>`) : [r.all_america && '<span class="tag gold">All-American</span>']), r.pro_bowl && '<span class="tag gold">Pro Bowl</span>', r.all_pro && '<span class="tag gold">All-Pro</span>', ...(r.awards || []).map((a) => `<span class="tag gold">${esc(a)}</span>`)].filter(Boolean).join(" ") },
  ], p.seasons, { sort: null, tools: false });
}
function measurablesHtml(p) {
  if (!p.measurables.length) return "";
  return `<div class="meas">${p.measurables.map((m) => `<div><b>${esc(m.value)}</b><small>${esc(m.label)}</small><em>${esc(m.at || "")}</em></div>`).join("")}</div>`;
}
// Dynamic Links: the physical gifts your staff sees, strongest first, each
// named by its measured numbers (or a film guess) and where it helps.
function linksHtml(p) {
  if (!p.links || !p.links.length) return "";
  const src = p.links.some((l) => !l.measured) ? "a read from film and his frame until he tests" : "measured";
  return `<div class="panel" id="plinks"><h2>Dynamic Links <small>physical gifts your staff sees · ${esc(src)}</small></h2><div class="items">${p.links.map((l) => `<div class="item" title="${esc(l.edge)}"><span class="when"><span class="tag ${l.strength === "full" ? "gold" : "soft"}">${esc(l.strength)}</span></span><span><b>${esc(l.name)}</b> <small class="muted">${esc(l.numbers)}</small><br><small class="sub">${esc(l.edge)}</small></span></div>`).join("")}</div></div>`;
}
function readCard(p) {
  const pot = p.potential;
  const who = p.mine ? "Your position coach" : "Your scouts";
  // Own potential: your own read leads from your first own look; your
  // staff's line stays under it.
  const mine = potMine(pot);
  const label = mine ? "Your own read" : `${who}'s read`;
  const staffLine = mine && pot.staff ? ` ${esc(who)}: ${esc(pot.staff.tier)}, ${esc(pot.staff.sure)}.` : mine ? ` ${esc(who)} ${p.mine ? "hasn't" : "haven't"} projected him.` : "";
  const t = p.truth;
  const truth = t ? `<div class="rc-tier truth-only" title="His true overall at ${esc(p.pos)} today, and his potential: his overall there if every skill reached its ceiling (sandbox)">${Math.round(t.ovr)} now, potential ${rnum(Math.round(t.pot))}</div>` : "";
  return `<div class="readcard"><div class="rc-top"><div><div class="st-label">${esc(label)}</div><div class="rc-tier${t ? " truth-hide" : ""}">${pot ? esc(pot.tier) : p.ovr ? "Rated, not projected" : "Not scouted"}</div>${truth}</div>${standing(p.level_rating, p.id, { big: true })}</div>
    ${pot ? `<p class="sub">${mine ? "You're" : "Staff"} ${esc(words(pot.sure))}.${pot.hints && pot.hints.length ? " " + pot.hints.map(esc).join(". ") + "." : ""}${staffLine}</p>` : `<p class="sub">${p.ovr ? "Your staff rates what he is now; nobody has projected what he could become." : "Nobody on your staff has seen him. Only his measurables and public profile are known."}</p>`}
    <div class="kv"><dt>Rating now</dt><dd>${range(p.ovr, who.toLowerCase(), { p: p.id, k: "ovr" })}</dd><dt>Your own read</dt><dd>${yourRange(p.yours, p.yours_looks, { p: p.id, k: "ovr" })}</dd><dt>Mood</dt><dd>${esc(p.mood)}</dd><dt>Status</dt><dd>${esc(p.status || "Available")}</dd>${p.born ? `<dt>Born</dt><dd>${esc(p.born)} <small class="sub">(${p.age})</small></dd>` : ""}${p.on_camera ? `<dt>On camera</dt><dd>${esc(p.on_camera)}</dd>` : ""}${p.followers ? `<dt>Followers</dt><dd>${countShort(p.followers)}</dd>` : ""}${p.hs_nil ? hsNil(p.hs_nil) : p.brand ? `<dt>Ads and deals</dt><dd>${money(p.brand)} <small class="sub">a year, reported</small></dd>` : ""}</div></div>`;
}
// The truth switch (Cain, 2026-12-13): his size now in the hero becomes
// his grown size, and the Overview leads with everything hidden about him.
// Both come with the page (`truth.rs`, `full`), so the switch flips them
// with no new call.
function truthSize(p) {
  const b = p.truth && p.truth.full && p.truth.full.body;
  if (!b) return "";
  return `<span class="truth-only" title="Today ${esc(b.ht)}, ${b.weight} lb. His frame carries ${b.frame_weight} lb before a weight program (sandbox)">Grown <b>${esc(b.grown_ht)}</b>, <b>${b.grown_weight}</b> lb <small class="muted">frame ${b.frame_weight}</small></span>`;
}
function truthPanel(p) {
  const f = p.truth && p.truth.full;
  if (!f) return "";
  const t = p.truth;
  const n = (v) => rnum(Math.round(v));
  const cell = (label, val, sub) => `<div><span>${esc(label)}${sub ? ` <small>${esc(sub)}</small>` : ""}</span><b>${val}</b></div>`;
  const grid = (cells) => `<div class="truth-grid">${cells.join("")}</div>`;
  const signed = (z) => (z > 0 ? "+" : "") + z.toFixed(1);
  const best = Object.entries(t.at).sort((a, b) => b[1][1] - a[1][1]).slice(0, 5);
  const proj = f.projects;
  const body = f.body;
  const limits = f.limits.length ? table("trlim", [
    { k: "label", t: "Skill", l: true },
    { k: "now", t: "Now", f: (r) => n(r.now) },
    { k: "ceiling", t: "Ceiling", tip: "The most this skill can grow to as things stand; each year's growth closes part of the gap", f: (r) => n(r.ceiling) },
    { k: "limit", t: "Limit", tip: "The most his body and makeup could ever allow; coaching, a project or a breakout raises the ceiling toward it", f: (r) => n(r.limit) },
    { k: "room", t: "Room", tip: "Limit less ceiling: what coaching and a project can still open", f: (r) => (r.room >= 0.5 ? n(r.room) : "-") },
  ], f.limits, { tools: false, sort: null }) : stEmpty("", "No skill with a limit at his position.");
  const links = (list) => (list.length ? list.map((l) => `${esc(l.name)} <small>${esc(l.words)}</small>`).join(", ") : '<span class="muted">none</span>');
  const crafts = f.crafts.length ? grid(f.crafts.map((c) => cell(c.name, `${n(c.games)}`, `${c.flaw ? "flaw" : "tool"}, practice ${n(c.practice)}`))) : '<p class="sub">No flaws or tools.</p>';
  return `<div class="panel truth-only truth-panel"><h2>The truth <small>sandbox · what every read on his pages reads</small></h2>
    ${grid([cell("Overall now", n(t.ovr), p.pos), cell(f.open ? "Forecast" : "Potential", n(t.pot), f.open ? "what everyone reads, before their errors" : "every attribute at its ceiling"), cell("Bloom", esc(f.bloom_words), signed(f.bloom)), ...(f.aptitude == null ? [] : [cell("Aptitude", f.aptitude, "of 20, how fast he learns")]), ...best.map(([pos, v]) => cell(`At ${pos}`, `${n(v[0])}→${n(v[1])}`, f.open ? "now→forecast" : "now→ceiling"))])}
    <h3 class="st-label">Body</h3>${grid([cell("Height", `${esc(body.ht)} → ${esc(body.grown_ht)}`, "now → grown"), cell("Weight", `${body.weight} → ${body.grown_weight} lb`, "now → grown"), cell("Frame weight", `${body.frame_weight} lb`, "before a weight program"), cell("Arms, hands", `${body.arm}", ${body.hand}"`, "grown"), cell("Wingspan", `${body.wingspan}"`, "grown")])}
    <h3 class="st-label">How he grows</h3>${grid([...f.knacks.map((k) => cell(`${k.name[0].toUpperCase()}${k.name.slice(1)} knack`, esc(k.words), signed(k.z))), cell("Body knack", esc(f.body_knack.words), signed(f.body_knack.z)), ...(f.open ? [] : [cell("Skill project", proj.skill ? `${esc(proj.skill)}, +${proj.skill_lift}` : "none", proj.skill ? `${proj.skill_years} yr` : "")]), cell("Body project", proj.body ? `${esc(proj.body)}, +${proj.body_lbs} lb` : "none", proj.body ? `${proj.body_years} yr` : ""), ...(f.open ? [] : [cell("Clicks", proj.clicks, "over his career")])])}
    <h3 class="st-label">Ceilings and limits</h3>${f.open ? '<p class="sub">No skill has a ceiling in this career. His forecast moves with his age, coaches, hours, snaps and how much he improved lately.</p>' : limits}
    <h3 class="st-label">Makeup <small>1 to 20</small></h3>${grid(f.makeup.map(([l, v]) => cell(l, v)))}
    <h3 class="st-label">Game day and his body over time</h3>${grid([cell("Consistency", f.game.consistency), cell("Temperament", f.game.temperament), cell("Recovery", f.game.recovery), cell("Injury proneness", f.injury_proneness, "higher, more injuries"), cell("Longevity", signed(f.longevity), `years on every decline age: born ${signed(f.longevity_parts.born)}, build ${signed(f.longevity_parts.build)}, injuries ${signed(f.longevity_parts.injuries)}, habits ${signed(f.longevity_parts.habits)}`), cell("Wear", f.wear)])}
    <h3 class="st-label">Flaws and tools <small>severity in games, 0 to 100</small></h3>${crafts}
    <h3 class="st-label">Dynamic Links</h3><p class="sub">Now: ${links(f.links_now)}<br>Grown: ${links(f.links_grown)}</p></div>`;
}
// A high schooler's NIL line (N3): his deals a year and who pays, then his
// school's state rule, its note on hover.
function hsNil(n) {
  const deals = n.money ? `${money(n.money)} <small class="sub">a year, reported · ${esc(n.kinds)}</small>` : `<span class="muted">${n.open ? "No deals" : "None"}</span>`;
  return `<dt>NIL deals</dt><dd>${deals}<br><small class="sub" title="${esc(n.note)}">${esc(n.rule)}</small></dd>`;
}
// His next five seasons (the truth switch, Cain 2026-12-13): about 200
// copies of him played forward on the yearly growth step under your staff,
// his role and his plan today, worked out once a day beside the game
// (crates/afm-game/src/forecast.rs). The truth, so only while the switch
// shows it (truth-only).
function forecastPanel(p) {
  const f = p.forecast;
  if (!f) return "";
  const head = `<h2>Five-season forecast <small>the truth · ${f.copies || 200} copies of him under your staff, his role and his plan today${f.made ? ` · made ${esc(f.made)}` : ""}</small></h2>`;
  if (f.pending) return `<div class="panel truth-only">${head}${stEmpty("", "Working out his forecast", "His copies are being played forward beside the game. It shows the next time this page opens.")}</div>`;
  const band = (b) => `<b>${b.mid}</b> <small class="muted">${b.low}–${b.high}</small>`;
  const share = (v) => (v == null ? '<span class="muted">-</span>' : `${v}%`);
  const keys = f.now.keys.map((k, i) => ({ k: "k" + i, t: k.label, tip: `${k.label}: the middle copy, and the 10th to the 90th in a hundred (now ${k.v})`, v: (r) => r.keys[i].mid, f: (r) => band(r.keys[i]) }));
  const cols = [
    { k: "year", t: "Season", l: true, f: (r) => `${r.year}${r.gone ? ' <small class="muted">after he leaves</small>' : ""}` },
    { k: "age", t: "Age" },
    { k: "ovr", t: "Overall", tip: `The middle copy, and the 10th to the 90th in a hundred (now ${f.now.overall})`, v: (r) => r.overall.mid, f: (r) => band(r.overall) },
    ...keys,
    { k: "backup", t: "Backup level", tip: f.marks.backup != null ? `Copies at or above your level's typical backup at his position (${f.marks.backup})` : "No marks at his level", f: (r) => share(r.backup) },
    { k: "starter", t: "Starter level", tip: f.marks.starter != null ? `Copies at or above your level's typical starter at his position (${f.marks.starter})` : "No marks at his level", f: (r) => share(r.starter) },
  ];
  const rows = f.seasons.map((x) => ({ ...x, cls: x.gone ? "muted" : "" }));
  return `<div class="panel truth-only">${head}${table("pfore", cols, rows, { sort: null, tools: false, moves: false })}<p class="sub">Now ${f.now.overall} overall. Each copy grows by the role his own rating would earn, not by real snaps. Weekly practice, real injuries and trouble, a move up a level and the teammates and marks around him aren't played forward.</p></div>`;
}
// Why he stands where he does in the coming draft (Cain, 2026-12-24): the
// four parts of the scouts' grade, each his place among the men at his spot
// (`draft_case`), beside his place in the class and where film alone would
// put him.
function draftCase(p) {
  const c = p.draft_case;
  if (!c) return "";
  const at = (n) => `<b>${TP_ORD(n)}</b>`;
  const rows = [
    { part: "Film", what: "What he can do now, against the level he plays at", place: at(c.film) },
    c.made != null ? { part: "Production", what: c.season ? `What he did there. ${c.season.year}: ${c.season.line}` : "What he did there", place: at(c.made) } : null,
    { part: "Tests and body", what: "Size, length, speed and burst nobody can teach him", place: c.body != null ? at(c.body) : '<span class="muted">Nothing that stands out</span>' },
    c.by_age
      ? { part: "Age", what: "How young he is on draft day: a younger man has more football ahead of him", place: at(c.room) }
      : { part: "Can still learn", what: "How much better the scouts think he gets", place: at(c.room) },
  ].filter(Boolean);
  const head = c.place > 300 ? "Not in the picture for the draft today" : `${TP_ORD(c.place)} in the class, ${TP_ORD(c.at_spot)} at ${esc(c.pos)}`;
  const film = c.place <= 300 && c.on_film !== c.place ? `On film alone he'd be ${TP_ORD(c.on_film)}.` : "";
  // What the trouble on his record costs him.
  const lost = c.clean == null ? 0 : c.place - c.clean;
  const record = lost > 0 && c.clean <= 300 ? `The trouble on his record costs him ${lost} place${lost === 1 ? "" : "s"}: without it he'd be ${TP_ORD(c.clean)}.` : "";
  return `<div class="panel"><h2>Where he stands for the ${c.year} draft <small>how the league's scouts see him</small></h2><p class="bigline">${head}</p>${film || record ? `<p class="sub">${[film, record].filter(Boolean).join(" ")}</p>` : ""}${table("pdcase", [
    { k: "part", t: "What they judge", l: true },
    { k: "what", t: "", l: true, wrap: true },
    { k: "place", t: `Of ${c.spot} at ${esc(c.pos)}`, f: (r) => r.place },
  ], rows, { sort: null, tools: false, moves: false })}</div>`;
}
// Where he comes from (open careers): what he did before high school, in
// points beside the typical boy at 14, and what is left of it (`roots`). On
// a high schooler's first tab, later with his career.
function rootsPanel(p) {
  const r = p.roots;
  if (!r) return "";
  const pts = (n) => (n === 0 ? "0" : `${n > 0 ? "+" : "\u2212"}${Math.abs(n)}`);
  const side = (n) => (n === 0 ? "level with the typical boy" : `about ${Math.abs(n)} point${Math.abs(n) === 1 ? "" : "s"} ${n > 0 ? "ahead of" : "behind"} the typical boy`);
  const then = `At ${r.from} that put him ${side(r.start)} in the skills coaches teach.`;
  const now = r.start === 0 || r.left === r.start ? "" : r.left === 0 ? " Nothing of it is left today." : ` Today it's about ${Math.abs(r.left)}.`;
  return `<div class="panel"><h2>Where he comes from <small>points at ${r.from}, beside the typical boy</small></h2><div class="items">${r.rows.map((x) => `<div class="item"><span class="when ${x.points < 0 ? "amber" : ""}">${pts(x.points)}</span><span>${esc(x.text)}</span></div>`).join("")}</div><p class="sub">${then}${now}</p></div>`;
}
// How long his body should hold up, in the words of the people who see him
// (`scouting::lasts`): never a number.
function lastsPanel(p) {
  const r = p.lasts;
  if (!r) return "";
  const dot = (way) => `<span class="dot ${way > 0 ? "good" : way < 0 ? "warn" : ""}"></span>`;
  return `<div class="panel"><h2>How long he'll last <small>most ${esc(r.men)} ${esc(r.fade)} at ${r.age}</small></h2><p class="bigline">${esc(r.words)}</p><div class="items">${r.signs.map((s) => `<div class="item"><span class="when">${esc(s.who)}</span><span>${s.way ? dot(s.way) + " " : ""}${esc(s.text)}</span></div>`).join("")}</div></div>`;
}
const PT = {
  Overview: (p) => {
    const last = p.seasons.filter((s) => s.level !== "NFL playoffs").pop();
    const fit = p.fit && p.fit.length > 1
      ? `<div class="panel"><h2>Where else he could play <small>your staff's read at each spot</small></h2>${p.fit.map((f) => `<div class="attr"><span>${esc(f.pos)}${f.now ? ' <span class="tag soft">Now</span>' : ""}</span>${range(f.read, null, { p: p.id, k: "at:" + f.pos })}</div>`).join("")}</div>`
      : "";
    return `${truthPanel(p)}<div class="grid2"><div class="panel">${readCard(p)}</div>
      <div class="panel"><h2>Five that matter at ${esc(p.pos)} <small>the mental side</small></h2>${p.key_mental.map((a) => `<div class="attr"><span>${esc(a.label)}</span>${range(a.read, null, { p: p.id, k: a.key })}</div>`).join("") || stEmpty("", "Not seen.")}</div></div>
      ${draftCase(p)}
      ${/^(HighSchool|PrepSchool)$/.test(p.stage) ? rootsPanel(p) : ""}
      ${forecastPanel(p)}
      ${p.measurables.length ? `<div class="panel"><h2>Measurables <small>where each was taken</small></h2>${measurablesHtml(p)}</div>` : ""}
      ${lastsPanel(p)}
      ${linksHtml(p)}
      <div class="grid2">${last ? `<div class="panel"><h2>Latest season <small>${esc(last.year)} · ${esc(last.level)}</small></h2><p class="bigline">${esc(last.line)}</p>${last.team ? `<p class="sub">${teamChip(last.team, 18)} · ${last.games} game${last.games === 1 ? "" : "s"}</p>` : ""}</div>` : ""}${p.taken ? `<div class="panel"><h2>How often he goes down <small>sacks and hits as he threw, of all his dropbacks</small></h2><p class="bigline">${esc(p.taken)}</p></div>` : ""}${fit}</div>
      ${p.stories.length ? `<div class="panel"><h2>What happened</h2><div class="items">${p.stories.slice(0, 8).map((s) => `<div class="item story"><span>${rich(s)}</span></div>`).join("")}</div></div>` : ""}
      ${p.left && p.left.length ? `<div class="panel"><h2>When he left you <small>your staff's read the day he decided</small></h2><div class="items">${p.left.map((s) => `<div class="item story"><span>${rich(s)}</span></div>`).join("")}</div></div>` : ""}`;
  },
  // The attributes page: screens/attrs.js.
  Attributes: (p) => attrTab(p),
  Reports: (p) => `<div class="grid2"><div class="panel">${readCard(p)}</div><div class="panel"><h2>Reports on file</h2>${(p.reports || []).length ? `<div class="items">${p.reports.map((r) => `<div class="item"><span class="when">${esc(r.date)}</span><span><b>${esc(r.by || "")}</b> ${rich(r.text)}</span></div>`).join("")}</div>` : stEmpty("", p.mine ? "Your position coach grades him every week; his read is the bar on each attribute." : "No written reports yet. Put him on your list and your scouts will keep looking.")}</div></div>`,
  Stats: (p) => {
    const v = keep("pstats", { v: "Seasons" });
    const seg = stSwitch("", ["Seasons", "Game logs", "Splits"], v.v, { act: "pstatv" });
    let body = "";
    if (v.v === "Seasons") body = seasonsTable(p);
    else if (v.v === "Game logs") body = p.game_logs.length ? table("plogs", [{ k: "date", t: "Date", l: true }, { k: "opp", t: "Opponent", l: true }, { k: "result", t: "Result", l: true, f: (r) => `<a class="link" data-go="game" data-index="${r.index}">${esc(r.result)}</a>` }, { k: "line", t: "His line", l: true, wrap: true }], p.game_logs, { tools: false, pin: 2 }) : stEmpty("", "Game logs come from the games you play and watch; he hasn't played in one yet.");
    else body = p.splits.length ? table("psplits", [{ k: "name", t: "Split", l: true }, { k: "games", t: "G" }, { k: "yards", t: "Yards a game", f: (r) => r.yards.toFixed(1) }, { k: "td", t: "TD" }, { k: "tackles", t: "Tackles a game", f: (r) => r.tackles.toFixed(1) }], p.splits, { tools: false }) : stEmpty("", "No splits until he plays in your games.");
    return `<div class="tbar">${seg}</div>${body}`;
  },
  Career: (p) => {
    const hon = p.honors;
    const honors = [...(hon ? hon.awards.map((a) => `${a.year} ${a.award}`) : []), ...(hon ? hon.all_america.map((a) => `${a.year} All-American (${a.division})`) : []), ...(hon ? hon.teams.map((a) => `${a.year} ${a.what}`) : []), ...(hon && hon.all_conference ? [`All-conference, ${hon.all_conference} season${hon.all_conference === 1 ? "" : "s"}`] : []), ...(p.other_awards || []).map((a) => `${a.year} ${a.award}`), ...p.nfl_awards.map((a) => `${a.year} ${a.award}`), ...(hon && hon.hall ? [`College Football Hall of Fame, ${hon.hall}`] : [])];
    const pos = p.positions_detail && p.positions_detail.length > 1 ? `<div class="panel"><h2>Positions</h2><div class="poshist">${p.positions_detail.map((x) => `<span><b>${esc(x.pos)}</b><small>from age ${x.age}</small></span>`).join('<i>→</i>')}</div></div>` : "";
    return `${honors.length ? `<div class="panel"><h2>Honors</h2><div class="honors">${honors.map((h) => `<span class="tag gold">${esc(h)}</span>`).join("")}</div></div>` : ""}${pos}
      ${/^(HighSchool|PrepSchool)$/.test(p.stage) ? "" : rootsPanel(p)}
      <div class="panel"><h2>Year by year</h2>${table("pcareer", [
        { k: "age", t: "Age" }, { k: "level", t: "Level", l: true }, { k: "pos", t: "Pos", l: true }, { k: "role", t: "Role", l: true },
        { k: "team", t: "Team", l: true, f: (r) => (r.team ? logoIn({ name: r.team }) + esc(r.team) : "") }, { k: "missed", t: "Missed" }, { k: "events", t: "What happened", l: true, wrap: true, f: (r) => esc((r.events || []).map(words).join(", ")) },
      ], p.history, { tools: false })}</div>
      ${p.career_story.length ? `<div class="panel"><h2>His story</h2><div class="items">${p.career_story.map((s) => `<div class="item story"><span>${rich(s)}</span></div>`).join("")}</div></div>` : ""}`;
  },
  "History with you": (p) => {
    const w = p.with_you || { seasons: [], contacts: [] };
    return `<div class="grid2"><div class="panel"><h2>Seasons with you</h2>${w.seasons.length ? `<div class="items">${w.seasons.map((s) => `<div class="item"><span class="when">${s.year}</span><span>${teamChip(s.team, 18)}</span></div>`).join("")}</div>` : stEmpty("", "He hasn't played for you.")}</div>
      <div class="panel"><h2>What you've done <small>calls, notes, letters</small></h2>${w.contacts.length ? `<div class="items">${w.contacts.map((c) => `<div class="item"><span class="when">${esc(c.date)}</span><span>${esc(c.what)}</span></div>`).join("")}</div>` : stEmpty("", "No contact logged yet.", "Answers to your mail land here.")}</div></div>`;
  },
  Tendencies: (p) => `<div class="panel"><h2>Tendencies <small>how often he tries things, not how well</small></h2><div class="attrs">${p.tendencies.map((t) => `<div class="attr"><span>${esc(t.label)}</span>${range(t.read, null, { p: p.id, k: "tend:" + t.key, card: false })}</div>`).join("")}</div></div>`,
  Recruiting: (p) => {
    const r = p.recruiting;
    const line = (x) => `<div class="item"><span class="when">${esc(x.date || "")}</span><span>${teamChip(x.team, 18)}${x.kind ? ` <small class="muted">${esc(x.kind)}</small>` : ""}</span></div>`;
    return `<div class="st-tiles rtiles"><div><b>${r.stars ? stars(r.stars) : "Unrated"}</b><small>${r.class_of ? "Class of " + r.class_of : "Recruiting stars"}</small></div>${r.camp_stars ? `<div><b>${stars(r.camp_stars)}</b><small>at camps</small></div>` : ""}<div><b>${r.offers.length}</b><small>offers</small></div><div><b>${r.visits.length}</b><small>visits</small></div>${r.all_state ? `<div><b>${esc(r.all_state)}</b><small>honors</small></div>` : ""}</div>
      ${r.commit || r.signed ? `<div class="panel"><h2>Where he's going</h2><div class="items">${r.signed ? `<div class="item"><span class="when">${esc(r.signed.date)}</span><span>Signed with ${teamChip(r.signed.team, 18)}${r.signed.early ? " · early enrollee" : ""}</span></div>` : ""}${r.commit ? `<div class="item"><span class="when">${esc(r.commit.date)}</span><span>Committed to ${teamChip(r.commit.team, 18)}${r.commit.walk_on ? " as a walk-on" : ""}</span></div>` : ""}</div></div>` : ""}
      <div class="grid2"><div class="panel"><h2>Offers</h2>${r.offers.length ? `<div class="items">${r.offers.map(line).join("")}</div>` : stEmpty("", "No offers.")}</div><div class="panel"><h2>Visits</h2>${r.visits.length ? `<div class="items">${r.visits.map(line).join("")}</div>` : stEmpty("", "No visits.")}</div></div>`;
  },
  Notes: (p) => `<div class="panel"><h2>Your notes on ${esc(p.name)} <small>only you see them; they stay with him for his whole career</small></h2>
    <div class="pnotes">${p.notes.map((n) => `<div class="pnote"><div class="ns-meta"><span>${esc(n.date)}</span><span class="tspace"></span><a class="link" data-act="pnoteedit" data-id="${p.id}" data-k="${n.k}">Save edit</a><a class="link" data-act="pnotedel" data-id="${p.id}" data-k="${n.k}">Delete</a></div><div class="ns-text" contenteditable="true" spellcheck="true">${esc(n.text)}</div></div>`).join("") || stEmpty("", "No notes yet.")}</div>
    <button class="st-btn small primary" data-act="pnote" data-id="${p.id}" data-name="${esc(p.name)}">Add a note</button></div>`,
};
// When a tab shows (no entry: always) and the count on it.
const PT_SHOW = {
  Tendencies: (p) => p.tendencies.length > 0,
  Recruiting: (p) => !!(p.recruiting && (p.recruiting.stars || p.recruiting.offers.length || p.stage === "HighSchool")),
};
const PT_BADGE = { Notes: (p) => p.notes.length || "" };
// A lane's tab: its drawing (it may return a promise of HTML), when it shows
// and its count. Where it sits is the table's business, not the lane's.
function playerTab(name, { show, draw, badge }) {
  if (!PLAYER_TAB_GROUPS.some(([, list]) => list.includes(name))) console.error(`The player tab "${name}" isn't in PLAYER_TAB_GROUPS, so it never shows.`);
  PT[name] = draw;
  if (show) PT_SHOW[name] = show;
  if (badge) PT_BADGE[name] = badge;
}
// His groups, each with the tabs he has in the table's order; a group with
// none is left out (Development on a player who isn't yours).
function playerTabs(p) {
  return PLAYER_TAB_GROUPS.map(([name, list]) => ({
    name,
    tabs: list.filter((t) => PT[t] && (!PT_SHOW[t] || PT_SHOW[t](p))).map((t) => ({ name: t, badge: PT_BADGE[t] ? PT_BADGE[t](p) : "" })),
  })).filter((g) => g.tabs.length);
}
// The tab a group opens on: the one last open in it, else its first.
function playerTabIn(g) {
  const last = keep("ptabg", {})[g.name];
  return g.tabs.some((t) => t.name === last) ? last : g.tabs[0].name;
}
// The tab to draw: the link's, else the one you had open. A tab he doesn't
// have (a quarterback's Passing on a back's page) or a group's name opens
// that group on its tab; with no such group, his first tab.
function playerTabOf(groups, a) {
  const names = groups.flatMap((g) => g.tabs.map((t) => t.name));
  const pick = (want) => {
    if (!want) return null;
    if (names.includes(want)) return want;
    const g = groups.find((x) => x.name === want || PLAYER_TAB_GROUPS.some(([n, list]) => n === x.name && list.includes(want)));
    return g ? playerTabIn(g) : null;
  };
  const k = keep("ptab", { t: names[0] });
  return (k.t = pick(a.tab) || pick(k.t) || names[0]);
}
// The two rows: the groups, then the open group's own tabs (no second row
// for a group of one; the Development tab draws its own). A group's button
// opens its tab; data-v tells the rows apart, so the button you pressed
// stays where it was when the page draws again (anchorOf in app.js).
function playerTabBar(groups, cur) {
  const open = groups.find((g) => g.tabs.some((t) => t.name === cur)) || groups[0];
  keep("ptabg", {})[open.name] = cur;
  const each = (row) => (t) => `data-act="tab" data-key="ptab" data-t="${esc(t)}" data-v="${row}"`;
  const top = stTabs("", groups.map((g) => [playerTabIn(g), esc(g.name)]), (t) => t === playerTabIn(open), each("group"));
  const sub = open.tabs.length > 1 ? stTabs(`class="sub" aria-label="${esc(open.name)}"`, open.tabs.map((t) => [t.name, esc(t.name), { badge: t.badge || null }]), cur, each("tab")) : "";
  return `<div class="ptabs">${top}${sub}</div>`;
}
// A school named for its town reads as the town on its own ("Prattville,
// AL · Prattville"): say it's the high school.
const hsName = (n) => (/\b(High|Academy|School|Prep|Institute|Catholic|Christian|Military)\b/i.test(n) ? n : `${n} High`);
screens.player = async (a) => {
  // His lowest worths for the card in the hero come with the page (worth.js).
  const [p, low] = await Promise.all([api("profile", { id: a.id }), api("worth_low", { id: a.id }).catch(() => null)]);
  // The truth switch: the page brings his truth, so his ranges draw it at once.
  if (p.truth) { truthFresh(); TRUTH.of.set(p.id, p.truth); }
  const c = p.colors || ["#2a2f3a", "#111"];
  setColors(c);
  title(p.name, p.pos);
  const groups = playerTabs(p);
  const tab = playerTabOf(groups, a);
  const body = await PT[tab](p);
  const posHist = (p.positions || []).map(([age, pos]) => `${pos} from age ${age}`).join(" · ");
  const lr = standing(p.level_rating, p.id, { cls: "lvlpill" });
  const listBtn = p.listed
    ? `<button class="st-btn glass" data-act="listremove" data-id="${p.id}" aria-pressed="true">${iconOn("star")} On my players</button>`
    : `<button class="st-btn glass" data-act="listadd" data-id="${p.id}" aria-pressed="false">${icon("star")} Add to my players</button>`;
  return `<div class="hero phero" style="--c1:${c[0]};--c2:${c[1] || c[0]}"><div class="art"></div><div class="jersey" aria-hidden="true">${esc(p.jersey != null ? p.jersey : p.pos)}</div>
    <div class="phero-in">${face({ ...p, colors: c }, 132)}<div class="copy">
      <div class="st-label"><span class="pos" title="${esc(posHist || p.pos)}">${esc(p.pos)}</span> · ${clsOf(p)} · ${p.team ? logoIn(p.team) + teamA(p.team) : esc(p.where)}</div>
      <h1>${esc(p.name)}${p.nick ? ` <span class="pnick" title="The name he goes by">“${esc(p.nick)}”</span>` : ""}</h1>
      <div class="meta"><span>Age <b>${p.age}</b></span>${p.pro && p.pro.finance && typeof ctrEntry === "function" ? `<button type="button" class="phero-entry" data-act="tab" data-key="ptab" data-t="Contract" data-v="tab" title="Open his contract and pay">${esc(ctrEntry(p.pro.finance))}</button>` : ""}<span${p.truth ? ' class="truth-hide"' : ""}><b>${esc(p.ht)}</b>, <b>${p.wt}</b> lb</span>${truthSize(p)}<span>${esc(p.home)}</span>${p.high_school ? `<span>${p.high_school_id != null ? `<a class="link team" data-go="team" data-kind="hs" data-id="${p.high_school_id}">${esc(hsName(p.high_school))}</a>` : esc(hsName(p.high_school))}</span>` : ""}${p.national ? `<span>${esc(p.national)} <span class="muted">U Sports, Canada</span></span>` : ""}${p.stars ? `<span>${stars(p.stars)}</span>` : ""}${p.status ? `<span class="st-pill live">${esc(p.status)}</span>` : ""}${lr}</div>${p.ended ? `<div class="pjoin">${rich(p.ended)}</div>` : ""}${joinLine(p.joining)}${cameLine(p)}${pmvNote(p.planned_cut)}${myRate(p)}
      <div class="st-actions">${heroMoves(p, listBtn)}${l7Stake(p)}${typeof l11Hunt === "function" ? l11Hunt(p) : ""}${truthToggle()}</div></div>${typeof pwvLowCard === "function" ? pwvLowCard(p, low, groups) : ""}</div></div>
    <div class="pad" data-hpos="${esc(p.pos)}">${gotoFor("player", a, p)}${playerTabBar(groups, tab)}<div class="tabbody">${body}</div></div>`;
};
// When he can sign with your team and his first day with it, or the first
// day he is due once he has signed (Cain, 2026-11-15; `joining.rs`).
function joinLine(j) {
  if (!j) return "";
  const can = j.can ? `<span class="pj-can"> · ${esc(j.can[0].toUpperCase() + j.can.slice(1))}</span>` : "";
  return `<div class="pjoin"><b>${esc(j.head)}</b>, first day <b>${esc(j.first)}</b>${j.why ? ` <span class="pj-why">(${esc(j.why)})</span>` : ""}${j.or ? `, or ${esc(j.or)}` : ""}${can}</div>`;
}
// Your own rating of him (Cain, 2026-12-13): ten stars in half stars,
// set with one click and kept in the save. Yours alone: nothing in the game
// reads it. A click sets it (the left half of a star for a half), a click
// on the rating he has clears it, as do × and Delete; the arrows move it
// half a star.
const MYR_PATH = "M10 1.3l2.6 5.4 5.9.8-4.3 4.1 1.1 5.9L10 14.7l-5.3 2.8 1.1-5.9-4.3-4.1 5.9-.8z";
const myrSvg = () => `<svg viewBox="0 0 200 20" aria-hidden="true">${Array.from({ length: 10 }, (_, i) => `<path transform="translate(${i * 20} 0)" d="${MYR_PATH}"/>`).join("")}</svg>`;
const myrWords = (h) => (h ? `${h / 2} of 10 stars` : "Not rated");
function myRate(p) {
  const h = p.my_stars || 0;
  return `<div class="phero-rate" role="slider" tabindex="0" data-id="${p.id}" data-h="${h}" aria-label="Your rating of ${esc(p.name)}" aria-valuemin="0" aria-valuemax="10" aria-valuenow="${h / 2}" aria-valuetext="${myrWords(h)}" title="Your own rating, out of ten stars. Only you see it.">
    <span class="phero-rk">Your rating</span><span class="phero-rs"><span class="phero-roff">${myrSvg()}</span><span class="phero-ron" style="width:${h * 5}%">${myrSvg()}</span></span>
    <b class="phero-rn">${h ? h / 2 : ""}</b><span class="phero-rnone">${h ? "" : "Not rated"}</span><button class="phero-rx" ${h ? "" : "hidden"} aria-label="Clear your rating" title="Clear your rating">×</button></div>`;
}
// Draw a rating (h half stars) on the control; `look` only previews it.
function myrDraw(box, h, look) {
  box.querySelector(".phero-ron").style.width = `${h * 5}%`;
  box.querySelector(".phero-rn").textContent = h ? h / 2 : "";
  box.querySelector(".phero-rnone").textContent = h ? "" : "Not rated";
  box.classList.toggle("look", !!look);
  if (look) return;
  box.dataset.h = h;
  box.setAttribute("aria-valuenow", h / 2);
  box.setAttribute("aria-valuetext", myrWords(h));
  box.querySelector(".phero-rx").hidden = !h;
}
// The half stars under the pointer, 1 to 20.
const myrAt = (box, ev) => {
  const r = box.querySelector(".phero-rs").getBoundingClientRect();
  return Math.max(1, Math.min(20, Math.ceil(((ev.clientX - r.left) / r.width) * 20)));
};
async function myrSet(box, h) {
  const was = Number(box.dataset.h);
  if (h === was) return;
  myrDraw(box, h);
  try {
    await api("my_stars_set", { id: Number(box.dataset.id), halves: h || null });
  } catch (e) {
    myrDraw(box, was);
    toast(e.message);
  }
}
document.addEventListener("pointermove", (ev) => {
  const box = ev.target.closest && ev.target.closest(".phero-rate");
  if (box && ev.target.closest(".phero-rs")) myrDraw(box, myrAt(box, ev), true);
  else if (box && box.classList.contains("look")) myrDraw(box, Number(box.dataset.h));
});
document.addEventListener("pointerout", (ev) => {
  const box = ev.target.closest && ev.target.closest(".phero-rate");
  if (box && !box.contains(ev.relatedTarget)) myrDraw(box, Number(box.dataset.h));
});
document.addEventListener("click", (ev) => {
  const box = ev.target.closest && ev.target.closest(".phero-rate");
  if (!box) return;
  if (ev.target.closest(".phero-rx")) {
    box.focus();
    return myrSet(box, 0);
  }
  if (!ev.target.closest(".phero-rs")) return;
  const h = myrAt(box, ev);
  myrSet(box, h === Number(box.dataset.h) ? 0 : h);
});
document.addEventListener("keydown", (ev) => {
  const box = ev.target.closest && ev.target.closest(".phero-rate");
  if (!box || ev.altKey || ev.metaKey || ev.ctrlKey) return;
  const h = Number(box.dataset.h);
  const to = { ArrowRight: h + 1, ArrowUp: h + 1, ArrowLeft: h - 1, ArrowDown: h - 1, Home: 0, End: 20, Delete: 0, Backspace: 0 }[ev.key];
  if (to == null) return;
  ev.preventDefault();
  myrSet(box, Math.max(0, Math.min(20, to)));
});
// Your rating in a table: the number with a star, blank when unrated.
const myStarsCol = (hide) => ({ k: "my_stars", t: "Mine", tip: "Your own rating, out of ten stars", hide, v: (r) => r.my_stars ?? null, f: (r) => (r.my_stars ? `<span class="phero-mine"><i>★</i> ${r.my_stars / 2}</span>` : '<span class="muted">-</span>') });
// The hero's moves (minor bug 63): the main ones he's open to as buttons,
// and More with his whole menu, the same as on every other page.
function heroMoves(p, listBtn) {
  const who = { id: p.id, name: p.name };
  const moves = (p.moves || []).filter((m) => m.k !== "list_add" && m.k !== "list_remove");
  const main = moves.filter((m) => m.main && !m.why).slice(0, 4);
  const more = moves.length ? `<button class="st-btn glass" data-act="pmore" data-id="${p.id}" data-name="${esc(p.name)}"${p.links && p.links.length ? ' data-links="1"' : ""}>More ▾</button>` : "";
  return `${main.map((m, k) => moveBtn(m, who, k === 0 ? "st-btn primary" : "st-btn glass")).join("")}${listBtn}${cutBtn(p)}${more}`;
}
// His path at your place (lane 7, SK64): when he'd play, who's ahead of
// him the year he arrives, his fit and who teaches him.
playerTab("At our place", {
  show: (p) => !!(p.stake && p.stake.can),
  draw: async (p) => {
    let x = null;
    try { x = await api("l7_path", { id: p.id }); } catch (e) { x = null; }
    if (!x) return stEmpty("", "Your staff hasn't seen enough of him to project his path here.");
    const ahead = x.ahead.length ? table("l7ahead", [{ k: "name", t: "Ahead of him the year he arrives", l: true, f: (r) => `${playerLink(r.id, r.name)} <small class="sub">${esc(r.class)}</small>` }, { k: "read", t: "Staff read", v: (r) => mid(r.read), f: (r) => range(r.read, null, { p: r.id, k: "ovr" }) }, { k: "leaves", t: "Through" }], x.ahead, { tools: false }) : stEmpty("", `Nobody ahead of him at ${esc(p.pos)} the year he arrives.`);
    return `<div class="grid2"><div class="panel"><h2>His path here <small>arrives ${x.arrives} · ${x.starters} starter${x.starters === 1 ? "" : "s"} at ${esc(p.pos)}</small></h2>
      <p class="bigline">${esc(x.when)}${x.start ? ` <small class="sub">(${x.start})</small>` : ""}</p>${x.transfer_risk ? '<p class="sub">A kid this rated who sits two years often transfers.</p>' : ""}
      <div class="kv"><dt>Fit</dt><dd>${esc(x.fit_words)} <small class="sub">${esc(words(x.scheme))}</small></dd><dt>Who teaches him</dt><dd>${x.teacher ? coachLink(x.teacher.id, x.teacher.name) : "Nobody yet"}${x.takes ? ` · he ${esc(x.takes)}` : ""}</dd><dt>Best for us</dt><dd><b>${Math.round(x.for_us)}</b> <small class="sub">${x.whose === "yours" ? "your own read" : "his read"} and its road, less the years he waits, plus his fit</small></dd></div></div>
      <div class="panel">${ahead}</div></div>`;
  },
});

// Your name on him (lane 7, SK40): the button, or the call you made. At a
// high school, the pitch to his family instead (SK42).
function l7Stake(p) {
  const hp = p.pitch;
  if (hp && hp.on) return `<span class="st-pill ${hp.on.moved ? "good" : "gold"}" title="You talked to his family on ${esc(hp.on.date)}">${hp.on.moved ? "Came to your school" : hp.on.done ? "Stayed put" : "Family deciding by June"}</span>`;
  if (hp && hp.can) return `<button class="st-btn glass" data-act="l7pitch" data-id="${p.id}" data-name="${esc(p.name)}" title="Talk his family into a transfer to your school: most states bar it">Recruit him to your school</button>`;
  const s = p.stake;
  if (!s) return "";
  if (s.on) {
    const how = s.on.done ? (s.on.hit ? `came true: ${s.on.turned}` : `didn't come through: ${s.on.turned}`) : "three years will tell";
    return `<span class="st-pill ${s.on.done ? (s.on.hit ? "good" : "bad") : "gold"}" title="You staked your name on him ${s.on.public ? "in public" : "privately"} on ${esc(s.on.date)}; ${esc(how)}">Your guy${s.on.public ? ", on record" : ""}</span>`;
  }
  return s.can ? `<button class="st-btn glass" data-act="l7stake" data-id="${p.id}" data-name="${esc(p.name)}" title="Mark him as your guy: credit if he hits, a cost if he busts">Stake your name</button>` : "";
}
GOTO.player = (a, p) => [p.team ? ["Squad", "roster", p.team.ref ? { kind: p.team.ref.kind, id: p.team.ref.id } : {}] : null, p.team ? ["Schedule", "schedule", p.team.ref ? { kind: p.team.ref.kind, id: p.team.ref.id } : {}] : null, ["Leaderboards", "leaders"], ["My players", "myplayers"]];

// ---------- compare (S8) ----------
screens.compare = async (a) => {
  const ids = (a.ids || keep("cmp", { ids: [] }).ids || []).slice(0, 5);
  if (ids.length < 2) return `<div class="pad">${pageHead({ title: "Compare", sub: "Pick two to five players: tick rows in any table, or press Compare on a player's page." })}</div>`;
  const all = !!keep("cmp", { ids: [] }).all;
  const x = await api("compare", { ids, all });
  title("Compare", `${x.players.length} players`);
  const ps = x.players;
  const attrs = new Map();
  ps.forEach((p, i) => p.groups.forEach((g) => g.attrs.forEach((t) => { const k = g.name + "|" + t.label; if (!attrs.has(k)) attrs.set(k, { g: g.name, label: t.label, key: t.key, reads: [] }); attrs.get(k).reads[i] = t.read; })));
  const head = `<tr><th class="l"></th>${ps.map((p) => `<th class="l cmp-h">${face({ ...p, man: p.id }, 44)}<div>${playerLink(p.id, p.name)}<small>${esc(p.pos)} · ${clsOf(p)}${p.team ? " · " + esc(p.team.name) : ""}</small></div><button class="st-icon-btn" data-act="cmpdrop" data-id="${p.id}" aria-label="Take out">×</button></th>`).join("")}</tr>`;
  const row = (label, cells) => `<tr><td class="l">${label}</td>${cells.map((c) => `<td class="l">${c}</td>`).join("")}</tr>`;
  let body = row("Rating now", ps.map((p) => range(p.ovr, null, { p: p.id, k: "ovr" }))) + row("Your own read", ps.map((p) => yourRange(p.yours, undefined, { p: p.id, k: "ovr" }))) + row("Level rating", ps.map((p) => standing(p.level_rating, p.id))) + row("Size", ps.map((p) => `${esc(p.ht)}, ${p.wt} lb`)) + row("Age", ps.map((p) => p.age)) + row("Stars", ps.map((p) => stars(p.stars))) + (ps.some((p) => p.now) ? row("This season, so far", ps.map((p) => esc(p.now ? `${p.now_label.split(", so far")[0]}: ${p.now}` : ""))) : "") + row("Last season", ps.map((p) => esc(p.last ? `${p.last_label ? p.last_label.replace(" season", "") + ": " : ""}${p.last}` : "")));
  let g = null;
  for (const v of attrs.values()) {
    if (v.g !== g) { body += `<tr class="group"><td colspan="${ps.length + 1}">${esc(v.g)}</td></tr>`; g = v.g; }
    const best = Math.max(...v.reads.map((r) => (r ? mid(r) : -1)));
    body += `<tr><td class="l">${esc(v.label)}</td>${ps.map((_, i) => `<td class="l ${v.reads[i] && mid(v.reads[i]) === best && best > 0 ? "best" : ""}">${range(v.reads[i], null, { p: ps[i].id, k: v.key })}</td>`).join("")}</tr>`;
  }
  // Only the skills in play at their positions, as on the player page; men
  // at different spots show what is in play at any of them.
  const spots = (x.spots || []).join(" and ");
  const seg = stSwitch('aria-label="Which attributes"', [["play", `In play at ${esc(spots)}`, { badge: x.in_play }], ["all", `All ${x.total}`]], x.all ? "all" : "play", { act: "cmpview" });
  const note = x.all ? "" : `<span class="muted small">${x.hidden} skills that are not part of ${(x.spots || []).length > 1 ? "their jobs" : "the job"} are left out</span>`;
  return `<div class="pad">${pageHead({ kicker: "Side by side · your staff's reads", title: "Compare" })}<div class="tbar cmp-bar">${seg}${note}</div>${stTable('class="warm cmp"', head, body, { noun: ["line", "lines"] })}</div>`;
};

// ---------- the coach page and your own (section 6 on screen) ----------
const cap = (t) => String(t || "").replace(/^./, (c) => c.toUpperCase());
// A coach's first season in his job, in words: a man hired in December for
// next season hasn't been there "since" a year that hasn't come.
const sinceYear = (y) => (S.status && Number(y) > S.status.season ? `hired for ${esc(y)}` : `since ${esc(y)}`);
const jobLine = (j) => (j ? `${esc(cap(j.role))} · ${j.team ? teamA({ ref: j.team, name: j.name }) : esc(j.name)} ${sinceYear(j.since)}${j.record ? ` · ${esc(j.record)}` : ""}` : "Out of work");
function treeHtml(list, empty) {
  return list.length ? `<div class="tree">${list.map((t) => `<div class="tree-node">${face({ name: t.name }, 34)}<span>${coachLink(t.id, t.name)}<small>${t.job ? esc(`${t.job.role}, ${t.job.name}`) : "Out of work"}${t.reputation ? " · " + esc(t.reputation) : ""}</small></span></div>`).join("")}</div>` : stEmpty("", empty);
}
screens.coach = async (a) => {
  const c = await api("coach_page", { id: a.id });
  title(c.name, c.job ? c.job.role : "Coach");
  // Your read of him: your staff's season by season (update 2, board 18);
  // anyone else's from what you've put in (lane 18, C24).
  // Your own coach is he or she as you set it up; every other coach is he.
  const { he, him } = pronoun(c);
  const developed = `Players ${he} developed`;
  const names = ["Profile", ...(c.you ? [] : ["Ratings"]), ...(c.record ? ["Recruiting record"] : []), "Jobs", "Coaching tree", developed, "Notes"];
  const tab = tabOf("ctab", names, a);
  let body = "";
  if (tab === "Ratings") {
    body = c.your_staff ? await rrCoachTab(a.id) : typeof hrReadTab === "function" ? await hrReadTab(a.id) : "";
  } else if (tab === "Profile") {
    const holds = typeof ppCoachHolds === "function" ? ppCoachHolds(c.holds) : { stand: "", between: "" };
    const contract = `<div class="panel"><h2>Contract <small>as reported</small></h2>${c.contract ? `<div class="st-tiles"><div><b>${money(c.contract.salary)}</b><small>a year</small></div><div><b>${c.contract.through}</b><small>through</small></div><div><b>${c.contract.buyout > 0 ? money(c.contract.buyout) : "None"}</b><small>buyout now</small></div></div>` : stEmpty("", "No contract reported.")}</div>`;
    const right = `${holds.stand}${(c.closest || []).length ? `<div class="panel"><h2>Closest to ${him}</h2><div class="items">${c.closest.map((r) => `<div class="item"><span class="when">${esc(r.step)}</span><span>${playerLink(r.id, r.name)} <small class="sub">${esc(r.pos)}</small></span></div>`).join("")}</div></div>` : ""}${(c.awards || []).length ? `<div class="panel"><h2>Awards <small>${c.awards.length}</small></h2><div class="items">${c.awards.map((x) => `<div class="item"><span class="when">${x.year}</span><span>${esc(x.award)}${x.team ? ` ${teamChip(x.team, 18)}` : ""}</span></div>`).join("")}</div></div>` : ""}`;
    body = `<div class="grid2"><div class="col"><div class="panel"><h2>Who ${he} is</h2><div class="kv"><dt>Age</dt><dd>${c.age}</dd><dt>Standing</dt><dd>${esc(c.reputation)}${c.standing_among ? ` <small class="muted">${esc(c.standing_among)}</small>` : ""}</dd>${c.renown ? `<dt>Name</dt><dd>${esc(c.renown)}</dd>` : ""}<dt>Came up as</dt><dd>${esc(c.came_up)}</dd>${c.calls ? `<dt>Calls plays</dt><dd>${esc(c.calls)}</dd>` : ""}<dt>As a player</dt><dd>${c.played ? esc(c.played.replace(/^Played: /, "")) : c.ex_pro ? "Played pro" : "Didn't play college football"}</dd><dt>Titles</dt><dd>${c.titles}</dd>${c.ats ? `<dt>Against the spread</dt><dd>${esc(c.ats)}</dd>` : ""}${c.mentor_line ? `<dt>Learned under</dt><dd>${rich(c.mentor_line)}</dd>` : ""}${c.voice ? `<dt>How you come across</dt><dd>${esc(c.voice)}</dd>` : ""}</div></div>${right ? contract : ""}${holds.between}</div>
      <div class="col">${right || contract}</div></div>`;
  } else if (tab === "Recruiting record") {
    // His calls on recruits for you (lane 7, SK30): whom he wanted, whom he
    // passed on, and how they turned out three years on.
    const r = c.record;
    body = `<div class="panel"><h2>His word on recruits <small>${r.wanted} wanted · ${r.passed} passed · you overruled him ${r.overruled} time${r.overruled === 1 ? "" : "s"}${r.settled ? ` · right on ${r.right} of ${r.settled} settled` : ""}</small></h2>${r.heart ? '<p class="sub">Overruled again and again lately: he works his area with less heart and listens to other offers.</p>' : ""}
      ${table("crec", [{ k: "date", t: "When", l: true }, { k: "name", t: "Recruit", l: true, f: (x) => `${playerLink(x.id, x.name)} <small class="sub">${esc(x.pos)}</small>` }, { k: "call", t: "His call", l: true }, { k: "you", t: "You", l: true, f: (x) => (x.you === "Overruled" ? '<span class="st-pill warn">Overruled</span>' : "Agreed") }, { k: "turned", t: "Three years on", l: true, wrap: true, f: (x) => (x.turned ? `${esc(x.turned)}${x.right === true ? ' <span class="st-pill good">He was right</span>' : x.right === false ? ' <span class="st-pill bad">He was wrong</span>' : ""}` : '<span class="muted">Too soon</span>') }], r.rows, { tools: false, pin: 2 })}</div>`;
  } else if (tab === "Jobs") {
    body = table("cjobs", [{ k: "where", t: "Where", l: true }, { k: "role", t: "Role", l: true }, { k: "from", t: "From" }, { k: "to", t: "To" }, { k: "record", t: "Record", l: true }, { k: "ended", t: "How it ended", l: true }], c.history, { tools: false });
  } else if (tab === "Coaching tree") {
    body = `<div class="panel"><h2>Coaches who learned under ${him} <small>${c.tree.length}</small></h2>${treeHtml(c.tree, `Nobody has come up under ${him} yet.`)}</div>`;
  } else if (tab === developed) {
    body = c.developed.length ? table("cdev", [{ k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) }, { k: "pos", t: "Pos", l: true }, { k: "year", t: "Drafted" }, { k: "round", t: "Rd" }, { k: "pick", t: "Pick" }, { k: "team", t: "By", l: true, f: (r) => teamChip(r.team, 18), v: (r) => r.team.name }], c.developed, { tools: false }) : stEmpty("", `No player ${he} coached has been drafted yet.`);
  } else {
    body = `<div class="panel"><h2>Your notes on ${esc(c.name)}</h2>${(c.notes || []).length ? `<div class="items">${c.notes.map((n) => `<div class="item"><span class="when">${esc(n.date)}</span><span>${esc(n.text)}</span></div>`).join("")}</div>` : stEmpty("", "No notes yet.")}<button class="st-btn small primary" data-act="cnote" data-id="${c.id ?? a.id}" data-name="${esc(c.name)}">Add a note</button></div>`;
  }
  return `<div class="pad">${pageHead({ kicker: c.job || !c.now ? jobLine(c.job) : esc(c.now), title: `${esc(c.name)}${c.you ? ' <span class="st-pill gold">You</span>' : ""}`, actions: `${!c.you && !c.your_staff && foIsHead() ? `<button class="st-btn small primary" data-act="hrhire" data-id="${a.id}" title="Interview him or make an offer for a job you have open">Hire</button>` : ""}<button class="st-btn small glass" data-act="cnote" data-id="${a.id}" data-name="${esc(c.name)}">${icon("note")} Add a note</button>${!c.you && S.status && S.status.mine ? `<button class="st-btn small glass" data-act="cmore" data-id="${a.id}" data-name="${esc(c.name)}">More ▾</button>` : ""}` })}${gotoFor("coach", a, c)}${tabs("ctab", tab === "Notes" ? names : [...names.slice(0, -1), { name: "Notes", badge: (c.notes || []).length || "" }], tab)}<div class="tabbody">${body}</div></div>`;
};
// Hiring is your staff screen's tab (people.js): only a career with a job has one.
GOTO.coach = (a, c) => [c.job && c.job.team ? ["His team", "team", c.job.team] : null, c.job && c.job.team ? ["His staff", "staff", c.job.team] : null, S.status && S.status.mine && foIsHead() && screens.people_staff ? ["Hiring", "people_staff", { tab: "Hiring" }] : null, ["Coaching carousel", "history", { tab: "Coaching carousel" }]];

const STYLE = [["risk", "Risk", "Conservative", "Aggressive"], ["freedom", "Structure or freedom", "Do your job", "Freelance"], ["physical", "Physical", "Protective", "Physical"], ["ball_hunting", "Ball hunting", "Sound", "Ball hunting"], ["mould", "Mould or adapt", "Adapt to him", "Mould him"]];
// Your profile's own tabs, the second row under "Profile" on Your career
// (hosts.js): its first is the overview, so the row never says "Profile"
// under "Profile" (sanity check seed 402, N3).
const YOU_TABS = ["Overview", "Contract", "Coaching tree", "Job market", "Jobs", "Big moments"];
screens.you = async (a) => {
  const y = await api("career_page");
  if (!y) return `<div class="pad">${pageHead({ title: "No career yet" })}</div>`;
  title("Your profile");
  const row = (t, v) => `<div class="attr"><span>${esc(t)}</span><span class="rg"><span class="t"><i style="left:0;width:${(v / 20) * 100}%;background:${rateColor(v * 5)}"></i></span><b>${v.toFixed(1)}</b></span></div>`;
  const p = y.profile || {};
  const tab = tabOf("ytab", YOU_TABS, a);
  let body = "";
  if (tab === "Overview") {
    const from = [p.hometown, y.home_state].filter(Boolean).join(", ");
    const school = [p.alma_mater, p.college_years].filter(Boolean).join(", ") + (p.degree ? ` (${p.degree})` : "");
    // Each child's age comes from the game, as on the family page.
    const kids = ((y.family && y.family.children) || []).map((k) => `${k.name}, ${k.age}`).join("; ");
    // Your family from the game (your people), not the setup page's record.
    const fm = y.family || {};
    const to = fm.partner && (fm.status === "Married" || fm.status === "Engaged") ? `to ${fm.partner.name}` : "";
    const family = [fm.status, to].filter(Boolean).join(" ") + (kids ? `; children: ${kids}` : "");
    body = `<div class="grid2"><div class="panel"><h2>You</h2><div class="kv"><dt>Age</dt><dd>${y.age}</dd>${y.road ? `<dt>Came up as</dt><dd>${esc(y.road)}</dd>` : ""}<dt>Reputation</dt><dd>${esc(y.reputation)}${y.stock && y.stock !== y.reputation ? ` · <span class="muted">${esc(y.stock)}</span>` : ""}${y.standing_among ? ` <small class="muted">${esc(y.standing_among)}</small>` : ""}</dd><dt>Record</dt><dd>${y.record === "0-0" && !(S.status && S.status.seat && S.status.seat.head) ? '<span class="sub">No games as a head coach yet</span>' : esc(y.record)}</dd><dt>Titles</dt><dd>${y.titles}</dd>${y.calls ? `<dt>Calls the plays</dt><dd>${esc(y.calls)}</dd>` : ""}${from ? `<dt>From</dt><dd>${esc(from)}${p.high_school ? ` · ${esc(p.high_school)}` : ""}</dd>` : ""}${school.trim() ? `<dt>College</dt><dd>${esc(school)}</dd>` : ""}${family.trim() ? `<dt>Family</dt><dd>${esc(family)}</dd>` : ""}${y.mentor ? `<dt>Learned under</dt><dd>${coachLink(y.mentor.id, y.mentor.name)}${y.mentor.job ? ` <small class="muted">${esc(y.mentor.job.role)}, ${esc(y.mentor.job.name)}</small>` : ""}</dd>` : ""}</div></div>
      <div class="panel"><h2>Your ten attributes <small>5 is weak, 10 ordinary, 16 one of the best</small></h2>${(y.ten || []).map((t) => row(t.name, t.value)).join("")}<p class="sub" style="margin-top:10px">${y.archetype ? `${esc(y.archetype)} · ` : ""}${linkTo("coachdev", {}, "Coach development ›", "link")}</p></div></div>
      ${y.style ? `<div class="grid2"><div class="panel"><h2>Your coaching style <small>1-20</small></h2>${STYLE.map(([k, t, lo, hi]) => `<div class="attr"><span>${esc(t)} <small class="sub">${esc(lo)} to ${esc(hi)}</small></span><span class="rg"><span class="t"><i style="left:0;width:${(y.style[k] / 20) * 100}%;background:${rateColor(y.style[k] * 5)}"></i></span><b>${Math.round(y.style[k])}</b></span></div>`).join("")}</div></div>` : ""}${typeof youLife === "function" ? youLife(y) : ""}`;
  } else if (tab === "Contract") {
    body = await ydContract(y);
    if (y.stand && typeof ppStand === "function") body += ppStand(y.stand, "Where your job stands", "as your staff would tell you", "What holds it", "What puts it at risk");
    if (typeof leaveJob === "function") body += leaveJob();
  } else if (tab === "Coaching tree") {
    body = `<div class="panel"><h2>Coaches who learned under you</h2>${treeHtml(y.tree, "Nobody has come up under you yet. Assistants who work for you a few years join your tree when they move on.")}</div>`;
  } else if (tab === "Big moments") {
    const [list, recap] = await Promise.all([api("reveal_list"), api("reveal_recap")]);
    // The last recap of what happened while you were away (T4), whole.
    const away = recap ? `<div class="panel rc-panel"><h2>While you were away <small>${esc(recap.span)} · each row opens its page</small></h2><div class="rc-body">${recapGroups(recap, true)}</div></div>` : "";
    const played = list.length ? `<div class="panel"><h2>Big moments <small>play any of them again</small></h2><div class="bm-list">${list.map((m) => `<div class="bm-li"><span class="bm-lk">${esc(m.kicker)}</span><b>${esc(m.name)}</b><small>${esc(m.date)}</small><button type="button" class="st-btn small glass" data-act="revealagain" data-n="${m.n}">Replay</button></div>`).join("")}</div></div>` : "";
    body = away || played ? away + played : stEmpty("", "Nothing yet.", "A recruit's commitment, a new job, a final won, a record that falls or a first start shows up here after it happens.");
  } else if (tab === "Job market") {
    body = `${screens.market ? `<div class="sub" style="margin-bottom:12px">${linkTo("market", {}, "Open the job market", "st-btn small primary")} to apply, put your name in and answer offers.</div>` : ""}<div class="panel"><h2>Head jobs that opened <small>this year and last · your stock: ${esc(y.stock)}</small></h2>${y.market.length ? table("ymarket", [{ k: "team", t: "Job", l: true, f: (r) => teamChip(r.team, 18), v: (r) => r.team.name }, { k: "line", t: "Where", l: true }, { k: "prestige", t: "Program", l: true }, { k: "date", t: "Opened", l: true }, { k: "filled", t: "Filled by", l: true, f: (r) => (r.filled ? coachLink(r.filled.id, r.filled.name) : '<span class="tag due">Open</span>'), v: (r) => (r.filled ? r.filled.name : "") }], y.market, { tools: false }) : stEmpty("", "No head jobs have opened yet.", "Black Monday and the end of the college season move the carousel.")}</div>`;
  } else {
    body = y.history && y.history.length ? table("yjobs", [{ k: "where", t: "Where", l: true }, { k: "role", t: "Role", l: true }, { k: "from", t: "From" }, { k: "to", t: "To" }, { k: "record", t: "Record", l: true }], y.history, { tools: false }) : stEmpty("", "This is your first job.");
  }
  return `<div class="pad">${pageHead({ kicker: esc(y.title || `Head coach since ${y.started}`), title: esc(y.name), sub: esc(y.record) })}${gotoLine([["Your staff", "staff"], ["Your boss's letters", "inbox", { key: "Your job" }], ["Coaching carousel", "history", { tab: "Coaching carousel" }]])}${pageTabs(tabs("ytab", YOU_TABS, tab))}<div class="tabbody">${body}</div></div>`;
};

// ---------- the team page (the shared template, Cain 2026-11-14) ----------
// One page for every level, in the same order: the hero, four key numbers,
// the key players, then the level's middle (strength by unit, the next four
// games, the books an NFL club or a college keeps, the group's table), the
// season bars and Lately. A block the world can't fill is left out. Calm and
// monochrome: gold only for what is yours.
const TP_ORD = (n) => (n == null ? "" : `${n}${["th", "st", "nd", "rd"][(n % 100 >= 11 && n % 100 <= 13) || n % 10 > 3 ? 0 : n % 10]}`);
const TP_WHOSE = { yours: "your read", staff: "your staff's read", film: "the read off film" };
function tpRing(v) {
  const c = 138.2, f = Math.max(0, Math.min(1, (v || 0) / 100)) * c;
  return `<svg class="tp-ring" width="52" height="52" viewBox="0 0 56 56" aria-hidden="true"><circle cx="28" cy="28" r="22" fill="none" stroke="var(--fill-2)" stroke-width="5"/><circle cx="28" cy="28" r="22" fill="none" stroke="var(--fg)" stroke-width="5" stroke-linecap="round" stroke-dasharray="${f.toFixed(1)} ${c}" transform="rotate(-90 28 28)"/><text x="28" y="33" text-anchor="middle" font-size="15" font-weight="800" fill="var(--fg)">${v == null ? "–" : Math.round(v)}</text></svg>`;
}
function tpTiles(t) {
  const tiles = [];
  tiles.push([t.record, esc(t.record_note || "this season")]);
  if (t.table && t.table.place) tiles.push([TP_ORD(t.table.place), (t.table.champ ? `${esc(t.table.league || t.table.name)} champions` : esc(t.table.name)) + (t.table.year ? ` in ${t.table.year}` : "")]);
  const b = t.books || {};
  if (t.ref.kind === "nfl") {
    if (b.capped) tiles.push([b.over ? "Over" : `${b.room}%`, b.over ? "over the cap" : "of the cap still free"]);
    if (b.picks && b.picks.year) tiles.push([String(b.picks.list.length), `picks in the ${b.picks.year} draft`]);
  } else if (t.ref.kind === "college") {
    tiles.push(b.rank ? [`#${b.rank}`, `${b.sign_year} class among ${b.rank_of} ${esc(b.division)} programs`] : ["–", `no commitments yet for the ${b.sign_year} class`]);
    if (b.portal) tiles.push([`${b.portal.in} in · ${b.portal.out} out`, "the portal this cycle"]);
  } else if (t.ref.kind === "hs") {
    if (t.alive) tiles.push(["Alive", "still in the state playoffs"]);
    if (t.roster_count != null) tiles.push([String(t.roster_count), "players on the roster"]);
  }
  return tiles.length ? `<div class="tp-tiles">${tiles.slice(0, 4).map(([b2, s]) => `<div><b>${esc(b2)}</b><span>${s}</span></div>`).join("")}</div>` : "";
}
function tpKeys(t) {
  const k = t.key_players || [];
  if (!k.length) return "";
  const nfl = t.ref.kind === "nfl";
  return `<div class="panel"><h2>Key players <small>who it leans on</small></h2><div class="tp-cards">${k.map((p) => `<div class="tp-pc"><div class="tp-pr">${tpRing(p.value)}<div>${playerLink(p.id, p.name)}<span>${esc(p.pos)} · ${nfl ? `age ${p.age}` : clsOf(p)}</span></div></div>${p.word ? `<div class="tp-rd">${esc(p.word)}<small>${esc(TP_WHOSE[p.whose] || "")}</small></div>` : ""}${p.line ? `<p>${esc(p.line)}${p.note ? ` ${esc(p.note)}` : ""}</p>` : ""}</div>`).join("")}</div></div>`;
}
function tpUnits(t) {
  const u = t.units;
  if (!u || !u.rows || !u.rows.some((r) => r.value != null)) return "";
  return `<div class="panel"><h2>Strength by unit <small>the starters ${esc(u.among)} · the line is the level's middle starter</small></h2><div class="tp-units">${u.rows.map((r) => `<div class="tp-ur" title="${r.value == null ? "Nobody there" : `${r.grade} · starters' read ${r.value}`}"><span>${esc(r.name)}</span><div class="tp-ub"><i style="width:${r.pct ?? 0}%"></i><u></u></div><b>${r.rank_words ? esc(r.rank_words) : "–"}</b></div>`).join("")}</div></div>`;
}
function tpComing(t) {
  const g = t.coming || [];
  if (!g.length) return "";
  return `<div class="panel"><h2>Next games <small>win chances from the power rating</small></h2><div class="tp-gms">${g.map((x) => `<div class="tp-gm"><small>${esc(x.date)}</small><b>${x.neutral ? "vs" : x.home ? "vs" : "at"} ${x.opp ? teamA(x.opp) : ""}</b><div class="tp-wb"><i style="width:${parseInt(x.chance, 10) || 0}%"></i></div><span>${esc(x.chance)} win chance</span></div>`).join("")}</div></div>`;
}
// One bar per season, oldest on the left: its height the share of games
// won, its shade how far it went. A bar opens that season's schedule.
function tpBars(t) {
  const list = (t.seasons || []).slice().reverse().filter((s) => s.w != null);
  if (list.length < 2) return "";
  const kind = t.ref.kind;
  const ta = { kind: t.ref.kind, id: t.ref.id };
  const shade = (s) => {
    if (kind === "nfl") return s.round >= 5 ? "var(--fg)" : s.round >= 2 ? "var(--fg2)" : s.round === 1 ? "var(--fill-3)" : "var(--fill-2)";
    if (s.nat) return "var(--fg)";
    if (s.conf || (kind === "hs" && s.semi)) return "var(--fg2)";
    if (kind === "hs" && s.playoff_wins) return "var(--fill-3)";
    return "var(--fill-2)";
  };
  const legend = kind === "nfl"
    ? [["var(--fg)", "Won the Super Bowl"], ["var(--fg2)", "Won a playoff game"], ["var(--fill-3)", "Lost in the wild card round"], ["var(--fill-2)", "Missed"]]
    : kind === "hs"
      ? [["var(--fg)", "State champions"], ["var(--fg2)", "Final four"], ["var(--fill-3)", "Won a playoff game"], ["var(--fill-2)", "The rest"]]
      : [["var(--fg)", list.find((s) => s.nat && s.nat_word) ? `${list.find((s) => s.nat && s.nat_word).nat_word} champions` : "Champions"], ["var(--fg2)", "Won the conference"], ["var(--fill-2)", "The rest"]];
  const n = list.length, W = 360, step = W / n, bw = Math.max(4, Math.min(14, step - 4)), top = 8, h = 66;
  const bars = list.map((s, i) => {
    const g = (s.w || 0) + (s.l || 0);
    const bh = Math.max(3, h * (g ? s.w / g : 0));
    const x = i * step + (step - bw) / 2;
    return `<g class="tp-bar" data-go="schedule" data-args='${esc(JSON.stringify({ ...ta, season: s.year }))}'><title>${s.year}: ${esc(s.record)}${s.coach ? ` · ${esc(s.coach)}` : ""}${s.note ? ` · ${esc(s.note)}` : ""}</title><rect x="${(i * step).toFixed(1)}" y="0" width="${step.toFixed(1)}" height="${top + h}" fill="transparent"/><rect x="${x.toFixed(1)}" y="${(top + h - bh).toFixed(1)}" width="${bw.toFixed(1)}" height="${bh.toFixed(1)}" rx="3" fill="${shade(s)}"/></g>`;
  }).join("");
  const every = Math.max(1, Math.ceil(n / 8));
  const labels = list.map((s, i) => (i % every === 0 || i === n - 1 ? `<text x="${(i * step + step / 2).toFixed(1)}" y="${top + h + 12}" text-anchor="middle" font-size="8" fill="var(--fg3)">${String(s.year).slice(2)}</text>` : "")).join("");
  return `<div class="panel"><h2>Seasons <small>share of games won, shade is how far it went · click a bar for its schedule</small></h2><svg class="tp-bars" viewBox="0 0 ${W} ${top + h + 16}" width="100%" role="img" aria-label="Wins by season">${bars}${labels}</svg><div class="tp-leg">${legend.map(([c, l]) => `<span><i style="background:${c}"></i>${esc(l)}</span>`).join("")}</div></div>`;
}
function tpNflBooks(t) {
  const b = t.books;
  if (!b) return "";
  let out = "";
  if (b.capped) {
    const parts = [["var(--fg)", "Offense", b.off], ["var(--fg2)", "Defense", b.def], ["var(--fill-3)", "Special teams", b.st], ["var(--fg3)", "Dead money", b.dead]].filter((x) => x[2] > 0);
    out += `<div class="panel"><h2>Cap and contracts <small>${b.year} · share of the cap</small></h2><div class="tp-capbar">${parts.map(([c, , v]) => `<i style="width:${Math.min(100, v)}%;background:${c}"></i>`).join("")}</div><div class="tp-leg">${parts.map(([c, l, v]) => `<span><i style="background:${c}"></i>${l} ${v}%</span>`).join("")}</div><div class="kv">${b.top ? `<dt>Biggest hit</dt><dd>${playerLink(b.top.id, b.top.name)} <small class="muted">${esc(b.top.pos)}</small> · ${b.top.share}% of the cap</dd>` : ""}<dt>Expiring</dt><dd>${b.ending} deal${b.ending === 1 ? "" : "s"} ${b.ending_now ? "run out when the new league year opens" : "after this season"}</dd><dt>Cap space</dt><dd>${b.over ? '<span class="tp-low">Over the cap</span>' : `<b>${b.room}%</b> of the cap`}</dd></div></div>`;
  }
  const p = b.picks;
  if (p && p.year) out += `<div class="panel"><h2>Draft picks <small>${p.year} · ${p.list.length} in all</small></h2>${p.list.length ? `<div class="chips">${p.list.map((x) => `<span class="st-pill" title="${esc(x.text)}">R${x.round}${x.comp ? " comp" : ""}${x.from ? ` · from ${esc(x.from.name)}` : ""}</span>`).join("")}</div>` : stEmpty("", "No picks in this draft: they were traded away.")}</div>`;
  return out;
}
function tpCollegeBooks(t) {
  const b = t.books;
  if (!b) return "";
  const mine = t.mine;
  const needs = (b.needs || []).length
    ? b.needs.map((n) => `<div class="tp-ur"><span>${esc(n.pos)}</span><div class="tp-ub"><i style="width:${n.need ? Math.min(100, (100 * n.have) / n.need) : 100}%"></i></div><b>${n.have}/${n.need}</b></div>`).join("")
    : stEmpty("", "No places left to fill in this class.");
  const pin = b.portal.in_names.map((x) => `${esc(x.pos)} ${playerLink(x.id, x.name)}`).join(", ");
  const kv = `<div class="kv"><dt>Committed</dt><dd><b>${b.committed}</b> of ${b.places} places</dd>${b.conf_rank ? `<dt>In the conference</dt><dd>${TP_ORD(b.conf_rank)} of ${b.conf_of}</dd>` : ""}<dt>Portal in</dt><dd><b>${b.portal.in}</b>${pin ? ` · ${pin}${b.portal.in > b.portal.in_names.length ? " and more" : ""}` : ""}</dd><dt>Portal out</dt><dd><b>${b.portal.out}</b>${b.portal.out_starters ? ` · ${b.portal.out_starters} starter${b.portal.out_starters === 1 ? "" : "s"}` : ""}</dd></div>`;
  let out = `<div class="panel"><h2>Class and portal <small>class of ${b.sign_year} · committed against the places ${mine ? "you still need" : "it needs"}</small></h2><div class="tp-units">${needs}</div>${kv}</div>`;
  const pl = b.pipeline;
  if (pl && pl.rows.length) {
    const top = Math.max(...pl.rows.map((r) => r.n), 1);
    out += `<div class="panel"><h2>Where its recruits come from <small>classes of ${pl.classes[0]}-${pl.classes[1]} · ${pl.total} signees</small></h2><div class="tp-units">${pl.rows.map((r) => `<div class="tp-ur tp-pipe"><span>${esc(r.state)}${r.home ? ' <small class="muted">home</small>' : ""}</span><div class="tp-ub"><i class="${r.home && mine ? "tp-gold" : ""}" style="width:${(100 * r.n) / top}%"></i></div><b>${r.n}</b></div>`).join("")}</div></div>`;
  }
  return out;
}
function tpTable(t) {
  const x = t.table;
  if (!x || !x.rows || x.rows.length < 2) return "";
  const conf = !!x.conf;
  const pts = x.rows.some((r) => r.diff != null && r.diff !== 0);
  const rec = (r) => (r.t ? `${r.w}-${r.l}-${r.t}` : `${r.w}-${r.l}`);
  return `<div class="panel"><h2>${t.ref.kind === "nfl" ? "Division" : t.ref.kind === "college" ? "Conference" : "Its group"} <small>${esc(x.name)}${x.year ? ` · ${x.year} final` : ""}</small></h2>${stTable('class="warm"', `<tr><th class="l">Team</th>${conf ? '<th class="l">Conf</th>' : ""}<th class="l">Record</th>${pts ? '<th class="l">Points</th>' : ""}</tr>`, x.rows.map((r) => `<tr class="${r.this ? "tp-this" : ""} ${r.mine ? "tp-mine" : ""}"><td class="l">${teamChip(r.team, 18)}${r.champ ? ' <small class="muted">champions</small>' : ""}</td>${conf ? `<td class="l">${r.cw}-${r.cl}</td>` : ""}<td class="l">${rec(r)}</td>${pts ? `<td class="l">${r.diff > 0 ? "+" : r.diff < 0 ? "−" : ""}${Math.abs(r.diff || 0)}</td>` : ""}</tr>`).join(""), { noun: ["team", "teams"] })}</div>`;
}

// ---- the high school middle (Cain's mock-up, 2026-11-14) ----
// A school's page is read as a recruiter reads it: the three to know first,
// the talent in each class, the rest of the roster, where its players go and
// its coach. A college seat sees where each player stands with it; every
// other seat sees his college interest. Gold marks what is yours.
const TP_RANGE = (r) => (r ? `${rnum(r[0])}–${rnum(r[1])}` : "–");
const tpStand = (p) => `<span class="st-pill${p.kind === "mine" ? " gold" : ""}">${esc(p.stand)}</span>`;
function tpHsProspects(t) {
  const h = t.hs;
  if (!h || !h.prospects.length) return "";
  return `<div class="panel"><h2>Top prospects <small>the three you should know first</small></h2><div class="tp-cards">${h.prospects.map((p) => `<div class="tp-pc"><div class="tp-pr">${tpRing(p.value)}<div>${playerLink(p.id, p.name)}<span>${esc(p.pos)} · ${esc(p.class)}</span></div></div><div class="tp-rd">${TP_RANGE(p.read)}<small>${esc(TP_WHOSE[p.whose] || "")}</small></div>${p.best.length ? `<p>Strongest: ${p.best.map(esc).join(", ")}.${p.worst.length ? ` Short: ${p.worst.map(esc).join(", ")}.` : ""}</p>` : ""}${tpStand(p)}</div>`).join("")}</div></div>`;
}
function tpHsClasses(t) {
  const h = t.hs;
  if (!h || !h.classes.length) return "";
  const x = (v) => Math.max(2, Math.min(98, ((v - 40) / 40) * 100));
  const rows = h.classes.map((c) => `<div class="tp-dr"><span>${esc({ Sr: "Seniors", Jr: "Juniors", So: "Sophomores", Fr: "Freshmen" }[c.class] || c.class)}</span><div class="tp-ax">${c.dots.map((d) => `<a class="tp-d ${d.kind}" data-go="player" data-id="${d.id}" style="left:${x(d.v).toFixed(1)}%" title="${esc(d.name)} · ${esc(d.pos)} · ${d.v} · ${esc(d.stand)}"></a>`).join("")}</div></div>`).join("");
  const legend = h.college_seat
    ? [["mine", "Offered or committed to you"], ["visited", "Visited or watching"], ["none", "Not contacted"], ["away", "Committed elsewhere"]]
    : [["none", "Uncommitted"], ["away", "Committed to a college"]];
  return `<div class="panel"><h2>Talent by class <small>each dot is a player, placed by ${h.mine_school ? "your staff's read" : "your read where you have one"}</small></h2>${rows}<div class="tp-scale"><span>40</span><span>50</span><span>60</span><span>70</span><span>80</span></div><div class="tp-leg">${legend.map(([k, l]) => `<span><i class="tp-d ${k}"></i>${l}</span>`).join("")}</div></div>`;
}
function tpHsRest(t) {
  const h = t.hs;
  if (!h || !h.rest.length) return "";
  const rows = h.rest.map((p) => `<tr><td class="l">${playerLink(p.id, p.name)}</td><td class="l">${esc(p.pos)}</td><td class="l">${esc(p.class)}</td><td class="l"><span class="tp-rb"><i style="left:${Math.max(0, p.read[0])}%;width:${Math.max(2, p.read[1] - p.read[0])}%"></i></span>${TP_RANGE(p.read)}</td><td class="l${p.kind === "mine" ? " tp-gold-t" : ""}">${esc(p.stand)}</td></tr>`).join("");
  return `<div class="panel"><h2>The rest of the roster <small>${h.rest.length} of ${Math.max(0, h.judged - h.prospects.length)} · the full list is on Squad</small></h2>${stTable('class="warm"', `<tr><th class="l">Player</th><th class="l">Pos</th><th class="l">Class</th><th class="l">Read</th><th class="l">${h.college_seat ? "Where you stand" : "College interest"}</th></tr>`, rows, { noun: ["player", "players"] })}</div>`;
}
function tpHsTiles(t) {
  const h = t.hs;
  if (!h) return "";
  const tiles = [[String(t.titles || 0), "State titles"]];
  if (h.poll) tiles.push([`#${h.poll.rank}`, `${esc(h.poll.which)}${h.poll.when === "Final" ? ` · ${h.poll.year} final` : ""}`]);
  if (h.places.to_college) tiles.push([String(h.places.per_year), "Players a year to college"]);
  tiles.push([String(h.places.nfl), "Reached the NFL"]);
  return `<div class="tp-tiles">${tiles.map(([b, s]) => `<div><b>${esc(b)}</b><span>${s}</span></div>`).join("")}</div>`;
}
function tpHsPlaces(t) {
  const h = t.hs;
  if (!h || !h.places.rows.length) return "";
  const pl = h.places, top = Math.max(...pl.rows.map((r) => r.n), 1);
  const rows = pl.rows.map((r) => `<div class="tp-ur tp-pipe"><span>${r.yours ? "Your school" : teamA({ ref: { kind: "college", id: r.id }, name: r.name })}</span><div class="tp-ub"><i class="${r.yours ? "tp-gold" : ""}" style="width:${(100 * r.n) / top}%"></i></div><b>${r.n}</b></div>`).join("");
  const sg = pl.signed ? `<div class="kv"><dt>You signed</dt><dd><b>${pl.signed.n}</b> · ${pl.signed.list.map((x) => `${playerLink(x.id, x.name)} (${x.year})`).join(", ")}</dd></div>` : "";
  return `<div class="panel"><h2>Where its players go <small>last ${pl.classes} classes · ${pl.to_college} went on to college</small></h2><div class="tp-units">${rows}</div>${sg}</div>`;
}
function tpHsCoach(t) {
  const c = t.hs && t.hs.coach;
  if (!c) return "";
  const b = c.before;
  return `<div class="panel"><h2>Head coach</h2><div class="kv"><dt>Coach</dt><dd><b>${coachLink(c.id, c.name)}</b>${c.since ? ` · ${sinceYear(c.since)}` : ""}${c.years && c.record ? ` · ${c.record} in ${c.years} season${c.years === 1 ? "" : "s"}` : ""}</dd>${b ? `<dt>Before</dt><dd>${coachLink(b.id, b.name)}, ${b.from === b.to ? b.from : `${b.from}–${b.to}`} · ${esc(b.record)}</dd>` : ""}</div></div>`;
}
screens.team = async (a) => {
  const t = await api("team_page", a.kind ? { kind: a.kind, id: a.id } : {});
  setColors(t.colors);
  title(t.name, t.level);
  const pro = t.ref.kind === "nfl";
  const ta = { kind: t.ref.kind, id: t.ref.id };
  const seasons = t.seasons && t.seasons.length
    ? pro
      ? table("tseasons", [{ k: "year", t: "Season", f: (s) => linkTo("schedule", { ...ta, season: s.year }, String(s.year)) }, { k: "record", t: "Record", l: true }, { k: "coach", t: "Head coach", l: true }, { k: "note", t: "Playoffs", l: true }], t.seasons, { tools: false })
      : table("tseasons", [{ k: "year", t: "Season", f: (s) => linkTo("schedule", { ...ta, season: s.year }, String(s.year)) }, { k: "record", t: "Record", l: true }, { k: "coach", t: "Coach", l: true }, { k: "pts", t: "Points", l: true, v: (s) => (s.g ? s.pf - s.pa : null), f: (s) => (s.g ? `${s.pf}-${s.pa}` : '<span class="muted">–</span>') }, { k: "titles", t: "Titles", l: true, wrap: true, v: (s) => (s.nat ? 2 : s.conf ? 1 : 0), f: (s) => [s.conf ? "Conference" : "", s.nat ? (t.ref.kind === "hs" ? "State" : s.nat_word || "National") : ""].filter(Boolean).join(", ") || '<span class="muted">–</span>' }], t.seasons, { tools: false })
    : stEmpty("", pro ? "The league's book of seasons starts with this world's next season." : "No seasons kept.");
  const leaders = (t.leaders || []).length ? `<div class="panel"><h2>Leaders <small>${t.leaders_year}${t.leaders_open ? ", so far" : ""}</small></h2><div class="items">${t.leaders.map((l) => `<div class="item"><span class="when">${esc(l.label)}</span><span>${playerLink(l.id, l.name)} <small class="muted">${esc(l.pos)}</small><br><small>${esc(l.line)}</small></span></div>`).join("")}</div></div>` : "";
  const news = t.news.length ? `<div class="items">${t.news.map((n) => `<div class="item"><span class="when">${esc(n.date)}</span><span><small class="muted">${esc(n.kind)}</small> ${rich(n.text)}</span></div>`).join("")}</div>` : stEmpty("", "Nothing in the last two months.");
  const level = pro && t.table && t.table.name ? `NFL · ${t.table.name}` : t.level;
  const rivals = !pro && t.rivals.length ? `<div class="panel"><h2>${t.ref.kind === "hs" ? "Rivals and neighbours" : "Rivals"}</h2><div class="chips">${t.rivals.map((r) => teamChip(r, 20)).join("")}</div></div>` : "";
  const books = pro ? tpNflBooks(t) : t.ref.kind === "college" ? tpCollegeBooks(t) : "";
  const hs = t.ref.kind === "hs";
  return `<div class="hero tp-hero" style="--c1:${t.colors[0]};--c2:${t.colors[1] || t.colors[0]}"><div class="art"></div>${(typeof logoHero === "function" && logoHero(t)) || `<div class="st-outline">${esc(initials(t.name))}</div>`}<div class="copy"><div class="st-label">${esc(level)}</div><h1>${esc(t.name)}</h1>
    <div class="meta"><span><b>${esc(t.record)}</b> ${esc(t.record_note || "this season")}</span>${t.place ? `<span>${esc(t.place)}</span>` : ""}${t.prestige ? `<span>${esc(t.prestige)}</span>` : ""}${t.coach ? `<span>Head coach ${coachLink(t.coach.id, t.coach.name)}</span>` : ""}${t.stadium ? `<span>${numText(t.stadium)} seats</span>` : ""}</div>
    <div class="st-actions">${logoChange(t)}</div></div></div>
    <div class="pad">${gotoFor("team", a, t)}${tpTiles(t)}<div class="grid2"><div class="col">${hs ? tpHsProspects(t) + tpHsClasses(t) : tpKeys(t)}${tpUnits(t)}${tpComing(t)}${hs ? tpHsRest(t) : ""}<div class="panel"><h2>Lately <small>the last 60 days</small></h2>${news}</div>${leaders}<div class="panel"><h2>Every season</h2>${seasons}</div></div>
    <div class="col">${hs ? tpHsTiles(t) : ""}${tpBars(t)}${hs ? tpHsPlaces(t) + tpHsCoach(t) : books}${tpTable(t)}${rivals}</div></div></div>`;
};
// The team's own screens are Go to chips, not hero buttons (topic 17 rule 7).
GOTO.team = (a, t) => {
  const ta = t.ref ? { kind: t.ref.kind, id: t.ref.id } : {};
  return [["Schedule", "schedule", ta], ["Standings", "standings"], ["Squad", "roster", ta], ["Staff", "staff", ta], ["History", "history"], t.ref && t.ref.kind === "nfl" ? ["Trade history", "tradelog", { team: t.ref.id }] : null];
};

// ---------- news feeds (topic 9 on screen) ----------
const FEEDS = [["beat", "Beat writers"], ["national", "National"], ["recruits", "Recruiting"], ["level", "Your level"], ["fans", "Fans"]];
screens.news = async (a) => {
  const N = keep("newsfeed", { kind: "beat", chain: null });
  if (a.kind) N.kind = a.kind;
  let x = await api("feed", { kind: N.kind, chain: N.chain || undefined, limit: 120 });
  // A quiet feed you didn't pick yourself: open the first one with stories.
  if (!x.rows.length && !x.fans && !a.kind && !N.chain) {
    for (const [k] of FEEDS.filter(([k]) => k !== N.kind && k !== "fans")) {
      const y = await api("feed", { kind: k, limit: 120 });
      if (y.rows.length) { N.kind = k; x = y; break; }
    }
  }
  title("News");
  const seg = stSwitch('aria-label="Feed"', FEEDS, N.kind, { act: "newskind" });
  if (N.kind === "fans") return `<div class="pad">${pageHead({ kicker: "What the town is saying", title: "News", actions: seg })}${fansFeed(x.fans)}</div>`;
  const rows = x.rows.map((r) => `<article class="story ${r.mine ? "mine" : ""} loud-${esc(r.loud || "small")}"><div class="story-art">${posterScene(r.scene || "news", (S.status && S.status.mine && S.status.mine.colors) || ["#3b4252", "#1c1f27"])}</div><div class="story-copy"><div class="story-meta"><span class="st-label">${esc(r.kind)}</span><span class="cert cert-${esc((r.certainty || "").toLowerCase())}" title="How sure the source is">${esc(r.certainty || "")}</span><span class="muted">${esc(r.source || "")} · ${esc(r.date)}</span></div><p>${rich(r.text)}</p>${typeof hpWhy === "function" ? hpWhy(r.why, "small") : ""}${r.chain ? `<a class="link small" data-act="newschain" data-k="${esc(r.chain.key)}">${r.chain.count} more in this story</a>` : ""}</div></article>`).join("");
  const chain = N.chain ? `<div class="chainbar">Following one story <a class="link" data-act="newschain" data-k="">Show everything</a></div>` : "";
  return `<div class="pad">${pageHead({ kicker: "Rumours are marked as rumours", title: "News", actions: seg })}${chain}<div class="stories">${rows || stEmpty("", N.kind === "beat" ? "Your beat writers haven't filed anything yet." : "Nothing in this feed yet.")}</div></div>`;
};
GOTO.news = () => [["Inbox", "inbox"], ["Calendar", "calendar"], ["Standings", "standings"]];

// The fans (people topic 9): the town after your last game, the call-in
// show and the message board, all drawn as the page opens.
function fansFeed(f) {
  if (!f) return stEmpty("", "Take a job and your fans will have plenty to say.");
  const who = (v) => `<div class="fn-who">${esc(v.who)}${v.place ? `, ${esc(v.place)}` : ""}</div>`;
  const town = f.town && f.town.voices.length
    ? `<section class="panel warm fn-town"><h2>${esc(f.town.label)} <small>${esc(f.town.date)} · around town that night and the morning after · <a class="link" data-go="game" data-index="${f.town.index}" data-tab="Fans">the game's fans</a></small></h2><div class="fn-voices">${f.town.voices.map((v) => `<div class="fn-voice"><p>${rich(v.text)}</p>${who(v)}</div>`).join("")}</div></section>`
    : "";
  const shows = f.shows.length
    ? f.shows.map((s) => `<div class="fn-show"><div class="fn-show-h"><span class="st-label">${esc(s.date)}</span><b>${esc(s.name)}</b></div>${s.calls.map((c) => `<div class="fn-call">${c.intro ? `<div class="fn-host">${esc(c.intro)}</div>` : ""}<p>${rich(c.text)}</p><div class="fn-who">${esc(c.caller)}${c.regular ? ' <span class="st-pill">Regular</span>' : ""}</div></div>`).join("")}</div>`).join("")
    : stEmpty("", "The phone lines are quiet this fortnight.");
  const threads = f.threads.length
    ? f.threads.map((t) => `<div class="fn-thread"><div class="fn-show-h"><span class="st-label">${esc(t.date)}</span><b>${rich(t.title)}</b><span class="muted small">${t.posts.length} post${t.posts.length === 1 ? "" : "s"}</span></div>${t.posts.map((p) => `<div class="fn-post"><span class="fn-by">${esc(p.by)}</span><p>${rich(p.text)}</p></div>`).join("")}</div>`).join("")
    : stEmpty("", "Nothing new on the board this fortnight.");
  return `<div class="fn-head"><span class="st-label">The fans</span><b class="fn-mood fn-${esc(f.mood_key)}">${esc(f.mood)}</b><span class="muted">${esc(f.team ? f.team.name : "")} · every line here is a fan's, not your staff's</span></div>
    ${town}<div class="grid2 fn-grid"><section class="panel"><h2>On the air <small>${esc(f.station)} · the call-in show</small></h2>${shows}</section><section class="panel"><h2>${esc(f.board)} <small>the threads this fortnight</small></h2>${threads}</section></div>`;
}

// ---------- the calendar (section 4 on screen) ----------
screens.calendar = async (a) => {
  const C = keep("calmonth", {});
  if (a.day) { C.day = a.day; C.month = null; }
  const x = await api("calendar_month", C.day ? { day: C.day } : C.month ? { month: C.month } : {});
  title("Calendar", x.title);
  const head = weekHeads().map((d) => `<div class="cal-dh">${d}</div>`).join("");
  const cell = (d) => {
    const g = d.game;
    const res = g && g.score ? (g.score[0] > g.score[1] ? "W" : g.score[0] < g.score[1] ? "L" : "T") : "";
    const game = g ? `<div class="cal-game ${res ? "r" + res : ""}" title="${esc([g.opp ? `${g.at} ${g.opp.name}` : g.waits, g.name, g.where].filter(Boolean).join(" · "))}">${g.score ? `<b>${res} ${g.score[0]}-${g.score[1]}</b>` : ""}<span>${g.opp ? `${mark(g.opp, 14)} ${esc(g.at)} ${esc(g.opp.name)}` : esc(g.name)}</span></div>` : "";
    return `<div class="cal-d ${d.in_month ? "" : "out"} ${d.today ? "today" : ""} ${d.past ? "past" : ""} ${C.day === d.iso ? "picked" : ""}" data-act="calday" data-iso="${d.iso}"><span class="cal-n">${d.day}</span>${game}${d.items.map((e) => `<div class="cal-e ${e.mine ? "mine" : ""} loud-${e.loud.toLowerCase()}" title="${esc(plainText(e.text))}">${esc(plainText(e.text))}</div>`).join("")}${d.more ? `<div class="cal-more">+${d.more} more</div>` : ""}</div>`;
  };
  const grid = `<div class="cal-grid">${head}${x.weeks.flat().map(cell).join("")}</div>`;
  const d = x.day;
  const side = d
    ? `<div class="panel"><h2>${esc(d.pretty)} <small>${d.in === 0 ? "today" : d.in > 0 ? "in " + d.in + " days" : -d.in + " days ago"}</small></h2>${d.game ? `<p class="bigline">${d.game.opp ? `${esc(d.game.at)} ${teamA(d.game.opp)}` : esc(d.game.waits || "Opponent to be decided")}${d.game.name ? ` · ${esc(d.game.name)}` : ""}${d.game.where ? ` · ${esc(d.game.where)}` : ""}${d.game.score ? ` · ${d.game.score[0]}-${d.game.score[1]}` : ""}${d.game.page != null ? ` · <a class="link" data-go="game" data-index="${d.game.page}">game page</a>` : ""}</p>` : ""}${d.items.length ? `<div class="items">${d.items.map((e) => `<div class="item"><span class="when">${esc(e.kind)}</span><span>${e.mine ? "<b>" : ""}${rich(e.text)}${e.mine ? "</b>" : ""}</span></div>`).join("")}</div>` : stEmpty("", d.in > 0 ? "Nothing posted for this day yet." : "Nothing kept for this day.")}</div>`
    : "";
  const ahead = (x.ahead || []).length ? `<div class="panel"><h2>Coming up</h2><div class="items">${x.ahead.map((e) => `<div class="item cal"><span class="when">${esc(e.date)}<br><small>${e.in === 0 ? "today" : "in " + e.in + " d"}</small></span><span>${e.mine ? "<b>" + esc(e.text) + "</b>" : esc(e.text)}</span></div>`).join("")}</div></div>` : "";
  return `<div class="pad">${pageHead({ kicker: `Today is ${esc(S.status ? S.status.today : x.today)}`, title: esc(x.title), actions: `<button class="st-icon-btn" data-act="calmove" data-v="${x.prev}" aria-label="Previous month">${icon("back")}</button><button class="st-btn small glass" data-act="calmove" data-v="">Today</button><button class="st-icon-btn" data-act="calmove" data-v="${x.next}" aria-label="Next month">${icon("fwd")}</button>` })}
    <div class="cal-wrap"><div>${grid}<p class="muted small">Your games and the dates that concern you are in bold; big moments for everyone show too. Click a day for all of it.</p></div><div class="col">${side}${ahead}</div></div></div>`;
};
GOTO.calendar = () => [["Schedule", "schedule"], ["Inbox", "inbox"], ["News", "news"]];

// ---------- standings and playoff brackets ----------
function bracketHtml(b) {
  if (!b.rounds || !b.rounds.length) return stEmpty("", b.why || (b.pending ? "The bracket fills in once the playoffs are set." : "No playoffs to show yet."));
  // A side: a team with its seed and score, or the words standing in for one
  // ("Winner of Texas and Ohio State"). The NFL's and the high schools'
  // games come as home and away.
  const side = (x) => `<div class="bk-t ${x.won ? "won" : ""} ${x.team && x.team.mine ? "mine" : ""}">${x.seed ? `<i class="bk-seed">${x.seed}</i>` : ""}${x.team ? `${mark(x.team, 18)}${teamA(x.team)}` : `<span class="muted">${esc(x.text || "To be decided")}</span>`}<b>${x.score ?? ""}</b></div>`;
  const pair = (g) => {
    const s = g.score;
    return [{ team: g.away, score: s ? s[1] : null, won: s && s[1] > s[0] }, { team: g.home, score: s ? s[0] : null, won: s && s[0] > s[1] }];
  };
  const game = (g, round) => {
    const sides = g.sides || pair(g);
    if (g.bye) return `<div class="bk-game bye">${side(sides.find((x) => x.team || x.text !== "Bye"))}<small class="muted">Bye to the next round</small></div>`;
    const facts = [g.name === round ? "" : g.name, g.date, g.where].filter(Boolean).map(esc).join(" · ");
    const page = g.page != null ? `<a class="link" data-go="game" data-index="${g.page}">game page</a>` : "";
    return `<div class="bk-game">${sides.map(side).join("")}${facts || page ? `<small class="muted">${[facts, page].filter(Boolean).join(" · ")}</small>` : ""}</div>`;
  };
  const rounds = b.rounds.map((r) => `<div class="bk-round"><div class="st-label">${esc(r.name)}</div>${r.games.map((g) => game(g, r.name)).join("") || stEmpty('class="bk-game"', "Not played yet")}</div>`).join("");
  const more = (b.more || []).map((m) => `<h2 class="bk-more">${esc(m.title)}</h2>${bracketHtml(m)}`).join("");
  return `<div class="bracket">${rounds}</div>${more}`;
}
// Standings' own tabs, the second row under the Standings tab (hosts.js):
// the regular season's tables, then the playoffs (N3).
const STAND_TABS = ["Regular season", "Playoffs"];
screens.standings = async (a) => {
  const tab = tabOf("stab", STAND_TABS, a);
  title("Standings");
  let body = "";
  if (tab === "Regular season") {
    const x = await api("standings", a.conference ? { conference: a.conference } : {});
    const groups = x.groups.map((g) => `<div class="panel"><h2>${compIn(x.conference || g.name)}${esc(g.name)}${g.note ? ` <small>${esc(g.note)}</small>` : ""}</h2>${table("st:" + g.name, [
      { k: "team", t: "Team", l: true, f: (t) => teamChip(t.team, 20) + (t.champ ? ' <small class="muted">champions</small>' : ""), v: (t) => t.team.name },
      ...(g.teams[0] && g.teams[0].cw != null ? [{ k: "conf", t: "Conf", f: (t) => `${t.cw}-${t.cl}`, v: (t) => t.cw - t.cl + t.cw / 100 }] : []),
      { k: "all", t: "Overall", f: (t) => `<b>${t.w}-${t.l}${t.t ? "-" + t.t : ""}</b>`, v: (t) => t.w - t.l + t.w / 100 },
    ], g.teams.map((t) => ({ ...t, mine: t.team.mine })), { tools: false })}</div>`).join("");
    const confs = x.conferences ? stMenu('data-act="conf" aria-label="Conference"', x.conferences, x.conference || null) : "";
    body = `${confs ? `<div class="tbar">${confs}</div>` : ""}<div class="${x.groups.length > 1 ? "grid2" : ""}">${groups || stEmpty("", "No standings until the season starts.")}</div>`;
  } else {
    const B = keep("brackets", {});
    const b = await api("brackets", B.division ? { level: "college", division: B.division } : {});
    const divs = b.level === "college" ? stMenu('data-act="bdiv" aria-label="Division"', ["FBS", "FCS", "D2", "D3", "NAIA", "JUCO"], b.division) : "";
    body = `<div class="tbar">${divs}<b>${esc(b.title || "")}</b></div>${bracketHtml(b)}`;
  }
  return `<div class="pad">${pageHead({ title: "Standings" })}${gotoLine([["Schedule", "schedule"], ["Leaderboards", "leaders"], ["History", "history"]])}${pageTabs(tabs("stab", STAND_TABS, tab))}<div class="tabbody">${body}</div></div>`;
};

// ---------- my players (S5) ----------
screens.myplayers = async () => {
  const x = await api("my_players");
  title("My players", `${x.rows.length}`);
  const rows = x.rows.map((r) => ({ ...r, listed: false, noted: r.notes > 0 }));
  const delta = (r) => (r.then && r.then.read && r.read ? Math.round(mid(r.read) - mid(r.then.read)) : null);
  const t = table("myplayers", [
    { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "level", t: "Level", l: true },
    { k: "class", t: "Class", l: true, v: (r) => classRank(r.class) ?? r.class, f: (r) => clsOf(r) },
    { k: "team", t: "Team", l: true, f: (r) => (r.team ? teamChip(r.team, 18) : esc(r.where)), v: (r) => (r.team ? r.team.name : r.where) },
    { k: "stars", t: "Stars", f: (r) => stars(r.stars) },
    { k: "read", t: "Your read now", l: true, f: (r) => range(r.read, null, { p: r.id, k: "ovr" }), v: (r) => mid(r.read) },
    { k: "change", t: "Since added", f: (r) => { const d = delta(r); return d == null || d === 0 ? '<span class="muted">·</span>' : `<span class="delta ${d > 0 ? "up" : "down"}">${d > 0 ? "▲" : "▼"} ${Math.abs(d)}</span>`; }, v: (r) => delta(r) ?? 0, tip: "How your staff's read moved since you added him" },
    { k: "added", t: "Added", l: true, f: (r) => esc(r.then ? r.then.date : ""), v: (r) => (r.then ? r.then.date : ""), hide: true },
    { k: "status", t: "Status", l: true, f: (r) => esc(r.status || "") },
    myStarsCol(false),
    { k: "note", t: "Your last note", l: true, wrap: true, f: (r) => (r.note ? `<span class="muted">${esc(r.note)}</span>` : "") },
    { k: "x", t: "", f: (r) => `<button class="st-icon-btn small" data-act="listremove" data-id="${r.id}" title="Take off my players">×</button>` },
  ], rows, { empty: "Nobody yet. Right-click any name, or press \"Add to my players\" on a player's page.", select: (r) => r.id, groupBy: (r) => r.level });
  const watches = x.watches.length
    ? `<div class="items">${x.watches.map((w) => `<div class="item"><span class="when">${esc(w.since)}</span><span><b>${esc(w.name)}</b> <small class="muted">${w.seen} found so far</small></span>${linkTo("finder", w.query || {}, "Open", "st-btn small glass")}<button class="st-btn small" data-act="unwatch" data-k="${w.k}">Stop watching</button></div>`).join("")}</div>`
    : stEmpty("", "No saved searches.", "Build one in the player finder and press \"Watch\"; every Monday your personnel office reports who's new.", { label: "Open the player finder", screen: "finder" });
  return `<div class="pad">${pageHead({ kicker: "Your list, your notes, your watches", title: "My players", actions: linkTo("finder", {}, `${icon("search")} Player finder`, "st-btn small primary") })}${gotoLine([["Player finder", "finder"], ["Recruiting", "recruiting"], ["Leaderboards", "leaders"]])}${t}<div class="panel"><h2>Saved searches <small>watched every Monday</small></h2>${watches}</div></div>`;
};

// ---------- leaderboards (S8) ----------
const SCOPES = [["fbs", "FBS"], ["fcs", "FCS"], ["d2", "Division II"], ["d3", "Division III"], ["naia", "NAIA"], ["juco", "Junior college"], ["college", "All college"], ["nfl", "NFL"], ["hs", "High school"]];
// One position each (Cain 2026-11-14: never lump jobs that differ).
const POS_GROUPS = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S", "K", "P"];
const fmtCell = (v, d) => (v == null ? "" : typeof v === "number" ? numText(v, d) : esc(v));
screens.leaders = async (a) => {
  const L = keep("leaders", { per: "total" });
  if (a.sort) { S.keep["sort:leaders"] = { k: a.sort, dir: -1 }; delete a.sort; }
  for (const k of ["scope", "view", "year"]) if (a[k] != null) { L[k] = a[k]; delete a[k]; }
  const s = keep("sort:leaders", { k: null, dir: -1 });
  const filters = [...(L.pos ? [{ field: "pos", value: L.pos }] : []), ...(L.conf ? [{ field: "conf", value: L.conf }] : []), ...(L.cls ? [{ field: "class", value: L.cls }] : []), ...(L.age ? [{ field: "age", op: "=", value: Number(L.age) }] : []), ...(L.listed ? [{ field: "listed", value: true }] : [])];
  const args = { scope: L.scope, year: L.year ? Number(L.year) : undefined, view: L.view, columns: L.columns || undefined, per: L.per, filters, state: L.state || undefined };
  const x = await api("leaders", { ...args, offset: 0, limit: 100, sort: s.k || undefined, dir: s.dir, sort2: s.k2 || undefined, dir2: s.dir2 });
  if (!x.years.length) x.years = [x.year];
  S.leadersMeta = x;
  S.leadersArgs = args;
  L.scope = x.scope;
  title("Leaderboards", `${x.year}`);
  const view = L.view || (x.views[0] && x.views[0].name);
  const cols = [
    { k: "rank", t: "#", nosort: true },
    { k: "name", t: "Player", l: true, chips: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "team", t: "Team", l: true, f: (r) => (r.team ? teamChip(r.team, 18) : "") },
    ...x.columns.map((c) => ({ k: c.key, t: c.label, tip: c.long + " · click a number to rank by it", stat: c.key, h8: c.key, f: (r) => fmtCell(r.cells[c.key], c.fmt) })),
  ];
  // Its own Columns button asks the game for any stat it keeps, so the
  // part's picker (which only hides the columns drawn) stays off.
  // A pick whose list is gone at this level (a conference, at the NFL) still
  // filters, so an empty board names every one.
  const on = [L.pos && esc(L.pos), L.conf && esc(L.conf), L.cls && `Class ${esc(L.cls)}`, L.age && `Age ${esc(L.age)}`, L.state && esc(STATE_NAMES[L.state] || L.state), L.listed && "On my list"];
  const none = stFiltered("leaders", "Nobody who qualifies matches.", on, () => Object.assign(L, { pos: "", conf: "", cls: "", age: "", state: "", listed: false }));
  const html = bigTable({ key: "leaders", cmd: "leaders", args, cols, picker: false, pin: 2, none, empty: "Nobody qualifies yet." });
  BIG.leaders.cache.set(0, x.rows);
  BIG.leaders.total = x.total;
  const sel = (k, list, cur, all) => stMenu(`data-act="lsel" data-k="${k}"`, [...(all ? [["", all]] : []), ...list], cur ?? "");
  const college = !["nfl", "hs"].includes(x.scope);
  const [a0, a1] = x.scope === "nfl" ? [21, 41] : x.scope === "hs" ? [13, 19] : [17, 26];
  const ages = Array.from({ length: a1 - a0 + 1 }, (_, k) => a0 + k);
  const bar = `<div class="tbar">${sel("scope", SCOPES, x.scope)}${sel("year", x.years.map((y) => [y, y]), x.year)}${sel("pos", POS_GROUPS.map((p) => [p, p]), L.pos, "Every position")}${college && x.conferences.length ? sel("conf", x.conferences.map((c) => [c, c]), L.conf, "Every conference") : ""}${x.scope === "hs" ? sel("state", Object.entries(STATE_NAMES), L.state || (S.status && S.status.mine && S.status.mine.state) || "", "Your state") : ""}${x.scope !== "nfl" ? sel("cls", (x.scope === "hs" ? ["Fr", "So", "Jr", "Sr"] : ["Fr", "So", "Jr", "Sr", "Gr"]).map((c) => [c, c]), L.cls, "Every class") : ""}${sel("age", ages.map((n) => [n, `Age ${n}`]), L.age, "Every age")}<span class="tspace"></span>${stSwitch('aria-label="Per"', [["total", "Totals"], ["game", "Per game"], ["snap", "Per 100 snaps"]], L.per, { act: "lper" })}</div>
    <div class="tbar">${stSwitch('aria-label="View"', x.views.map((v) => [v.name, esc(v.name)]), (n) => view === n && !L.columns, { act: "lview" })}<span class="tspace"></span><button class="tchip" data-act="lmine" aria-pressed="${!!L.listed}"><i class="chipdot listed"></i>On my list</button><button class="tbtn" data-act="lcols">Columns</button><button class="tbtn" data-act="lcsv">CSV</button></div>`;
  return `<div class="pad">${pageHead({ kicker: `${(SCOPES.find((z) => z[0] === x.scope) || ["", x.scope])[1]} · ${x.year} · ${L.per === "total" ? "season totals" : L.per === "game" ? "per game" : "per 100 snaps"}`, title: "Leaderboards", sub: "Rate stats need the usual minimums. Click any number to rank by it; shift-click a heading for a second sort." })}${bar}${html}</div>`;
};
GOTO.leaders = () => [["Player finder", "finder"], ["Record books", "history", { tab: "Record book" }], ["Standings", "standings"]];

// ---------- the player finder (S6, S8) ----------
const FINDER_FIELDS = [["pos", "Position (QB, CB, DL…)"], ["level", "Level (High school, College, NFL, Draft pool)"], ["state", "Home state (TX)"], ["town", "Hometown (Austin, TX)"], ["stars", "Stars"], ["class", "Class of"], ["age", "Age"], ["ht", "Height in inches"], ["wt", "Weight"], ["team", "Team name has"], ["name", "Name has"], ["listed", "On my list"], ["noted", "Has my note"], ["mine", "On my team"]];
screens.finder = async (a) => {
  const F = keep("finder", { filters: [] });
  if (a.filters) { F.filters = a.filters; delete a.filters; }
  title("Player finder");
  const label = (f) => { const t = (FINDER_FIELDS.find((x) => x[0] === f.field) || [f.field, f.field])[1].replace(/ \(.*\)$/, ""); return f.value === true ? esc(t) : `${esc(t)} ${f.op === ">=" ? "at least" : f.op === "<=" ? "at most" : "is"} <b>${esc(f.value)}</b>`; };
  const chips = F.filters.map((f, i) => `<span class="tfilter">${label(f)}<button data-act="fdel" data-i="${i}" aria-label="Remove">×</button></span>`).join("");
  const cols = [
    { k: "name", t: "Player", l: true, chips: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "stars", t: "Stars", f: (r) => stars(r.stars) },
    { k: "class", t: "Class of" },
    { k: "level", t: "Level", l: true },
    { k: "ht", t: "Ht", f: (r) => esc(r.ht || "") },
    { k: "wt", t: "Wt" },
    { k: "state", t: "From", l: true },
    { k: "team", t: "Where", l: true, nosort: true, f: (r) => (r.team ? teamChip(r.team, 18) : esc(r.where || "")) },
  ];
  const html = bigTable({ key: "finder", cmd: "finder", args: { filters: F.filters }, cols, sort: "stars", none: stFiltered("finder", "Nobody matches these filters.", F.filters.map(label), () => { F.filters = []; }) });
  return `<div class="pad">${pageHead({ kicker: "Everyone in football, sorted by the game", title: "Player finder", sub: "Build a search from filters. Save it as a watch and your personnel office tells you every Monday who's new." })}
    <div class="tbar">${chips || '<span class="muted small">No filters: everyone.</span>'}<button class="tbtn" data-act="fadd">+ Filter</button><span class="tspace"></span><button class="tbtn" data-act="fwatch" ${F.filters.length ? "" : "disabled"}>${icon("star")} Watch this search</button><button class="tbtn" data-act="fcsv">CSV</button></div>${html}</div>`;
};
GOTO.finder = () => [["My players", "myplayers"], ["Leaderboards", "leaders"], ["Recruiting", "recruiting"]];

// ---------- history: champions, record books, halls, awards, the carousel, drafts ----------
const HIST = [["Champions", "champions"], ["Record book", "records"], ["NFL records", "nfl_records"], ["Hall of Fame", "hall"], ["Awards", "awards"], ["Coaching carousel", "carousel"], ["Drafts", "drafts"]];
screens.history = async (a) => {
  if (a.tab) { const m = HIST.find((h) => h[1] === a.tab); if (m) a.tab = m[0]; }
  const H = keep("history", {});
  if (a.division) { H.division = a.division; H.book = "level"; delete a.division; }
  const tab = tabOf("htab", HIST.map((h) => h[0]), a);
  const key = HIST.find((h) => h[0] === tab)[1];
  const x = await api("history", { tab: key, division: H.division || undefined, book: H.book || undefined, conf: H.conf || undefined, state: H.state || undefined, year: H["y:" + key] ? Number(H["y:" + key]) : undefined });
  title("History", tab);
  const b = x.body;
  const yearSel = (cur) => stMenu(`data-act="hsel" data-k="y:${key}" aria-label="Season"`, x.years, (y) => y === cur);
  let body = "";
  if (key === "champions") {
    body = table("hchamps", [{ k: "year", t: "Year" }, { k: "level", t: "Level", l: true }, { k: "team", t: "Champion", l: true, f: (r) => teamChip(r.team, 20), v: (r) => r.team.name }, { k: "record", t: "Record", l: true }, { k: "coach", t: "Coach", l: true, f: (r) => (r.coach ? coachLink(r.coach.id, r.coach.name) : ""), v: (r) => (r.coach ? r.coach.name : "") }], b, { tools: false, empty: "No champions kept yet." });
  } else if (key === "records") {
    // A level's book, one of its conferences', or a state's high schools'.
    const bookSel = stMenu('data-act="hsel" data-k="book" aria-label="Record book"', [["level", "Level"], ["conference", "Conference"], ["state", "State (high school)"]], x.book);
    const divSel = x.book === "state" ? "" : stMenu('data-act="hsel" data-k="division" aria-label="Division"', ["FBS", "FCS", "D2", "D3", "NAIA", "JUCO"], x.division);
    const subSel = x.book === "conference" ? stMenu('data-act="hsel" data-k="conf" aria-label="Conference"', x.confs || [], x.conf) : x.book === "state" ? stMenu('data-act="hsel" data-k="state" aria-label="State"', x.states || [], x.state) : "";
    body = `<div class="tbar">${bookSel}${divSel}${subSel}<span class="muted small">Season, career and streak records; a live record is still being added to.</span></div>
      <div class="books">${b.map((bk) => `<div class="panel book"><h2>${esc(bk.name)}</h2><ol>${bk.rows.map((r) => `<li class="${r.live ? "live" : ""}"><b>${esc(r.value)}</b><span>${r.id ? playerLink(r.id, r.name) : esc(r.name)}<small>${r.team ? esc(r.team.name) + " · " : ""}${esc(r.year)}${r.live ? " · active" : ""}</small></span></li>`).join("")}</ol></div>`).join("") || stEmpty("", "No records yet.")}</div>`;
  } else if (key === "nfl_records") {
    body = table("hnfl", [{ k: "stat", t: "Record", l: true }, { k: "career", t: "Kind", l: true, f: (r) => (r.career ? "Career" : "Season") }, { k: "value", t: "Mark", l: true }, { k: "holder", t: "Held by", l: true }, { k: "year", t: "Year" }, { k: "world", t: "", l: true, f: (r) => (r.world ? '<span class="tag gold">Set in this world</span>' : '<span class="muted">Real record</span>') }], b, { tools: false });
  } else if (key === "hall") {
    body = b.length ? `<div class="hof">${b.map((h) => `<div class="hof-card">${face({ name: h.name, man: h.id || undefined }, 56)}<div><div class="st-label">${esc(h.level)} · ${h.year}</div><b>${h.id ? playerLink(h.id, h.name) : h.coachId != null ? coachLink(h.coachId, h.name) : esc(h.name)}</b>${h.pos ? ` <small class="muted">${esc(h.pos)}</small>` : ""}${h.coach ? ' <span class="tag soft">Coach</span>' : ""}<p class="sub">${esc(h.why || "")}</p>${(h.teams || []).length ? `<div class="chips">${h.teams.map((t) => teamChip(t, 16)).join("")}</div>` : ""}</div></div>`).join("")}</div>` : stEmpty("", "Nobody inducted yet.");
  } else if (key === "awards") {
    body = `<div class="tbar">${yearSel(b.year)}</div>${table("hawards", [{ k: "award", t: "Award", l: true }, { k: "level", t: "Level", l: true }, { k: "name", t: "Winner", l: true, f: (r) => (r.coach ? coachLink(r.coachId, r.name) : playerLink(r.id, r.name)) }, { k: "pos", t: "Pos", l: true, f: (r) => esc(r.coach ? "Coach" : r.pos || "") }, { k: "team", t: "Team", l: true, f: (r) => (r.team ? teamChip(r.team, 18) : ""), v: (r) => (r.team ? r.team.name : "") }], b.rows, { tools: false, empty: "No awards that year." })}`;
  } else if (key === "carousel") {
    body = `<div class="tbar">${yearSel(b.year)}</div>${b.rows.length ? `<div class="items">${b.rows.map((r) => `<div class="item"><span class="when">${esc(r.date || "")}</span><span><span class="tag ${r.kind === "Fired" ? "due" : "soft"}">${esc(r.kind)}</span> ${rich(r.text)}</span></div>`).join("")}</div>` : stEmpty("", "No coaching moves that year yet.")}`;
  } else {
    body = `<div class="tbar">${yearSel(b.year)}</div>${table("hdraft", [{ k: "round", t: "Rd" }, { k: "pick", t: "Pick" }, { k: "team", t: "Team", l: true, f: (r) => teamChip(r.team, 18), v: (r) => r.team.name }, { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) }, { k: "pos", t: "Pos", l: true }, { k: "college", t: "College", l: true, f: (r) => (r.college ? teamA(r.college) : ""), v: (r) => (r.college ? r.college.name : "") }], b.rows, { tools: false, sort: null, empty: "No draft that year yet." })}`;
  }
  return `<div class="pad">${pageHead({ kicker: "The world's memory", title: "History" })}${pageTabs(tabs("htab", HIST.map((h) => h[0]), tab))}<div class="tabbody">${body}</div></div>`;
};

// ---------- settings ----------
screens.settings = async () => {
  title("Settings");
  const seg = (k, list, cur) => stSwitch("", list, cur, { act: "set", k });
  const row = (t, sub, ctl) => `<div class="setrow"><div><b>${t}</b><small>${sub}</small></div>${ctl}</div>`;
  const [nf, sb, cm] = await Promise.all([api("no_fire").catch(() => null), api("sandbox").catch(() => null), api("calm").catch(() => null)]);
  const keys = [["Space", "Continue"], ["⌘K", "Search anything"], ["⌘[ and ⌘]", "Back and forward"], ["Shift-click", "Open beside this screen"], ["⌘-click", "Open in its own window"], ["Right-click a name", "Add to my players, add a note, compare"], ["↑ ↓ and return", "Move through a table and open the row"], ["← →", "Older and newer letter"], ["Esc", "Close the letter or panel"]];
  return `<div class="pad">${pageHead({ title: "Settings" })}<div class="grid2"><div class="panel"><h2>Look</h2>
    ${row("Theme", "Showtime dark, or light for daytime", seg("theme", [["", "Dark"], ["light", "Light"]], prefs.theme || ""))}
    ${row("Text size", `${Math.round((Number(prefs.textSize) || 1) * 100)}%`, `<input type="range" min="0.9" max="1.3" step="0.05" value="${Number(prefs.textSize) || 1}" data-act="textsize" aria-label="Text size">`)}
    ${row("Motion", "Reduced motion stops the hero carousel and the letter's rise", seg("motion", [["", "Like the system"], ["full", "Full"], ["reduce", "Reduced"]], prefs.motion || ""))}
    ${row("Animated scenes", "The Depth Chart formation and Home weather scene. Scenes run only while visible.", stToggle(`data-act="set" data-k="rive" data-v="${prefs.rive === "on" ? "" : "on"}" aria-label="Animated scenes"`, prefs.rive === "on"))}</div>
    <div class="panel"><h2>Reading</h2>
    ${row("Hover cards", "A card when you rest on a name", stToggle(`data-act="set" data-k="hover" data-v="${prefs.hover === "off" ? "" : "off"}" aria-label="Hover cards"`, prefs.hover !== "off"))}
    ${row("Hover delay", "How long to rest first", seg("hoverDelay", [["250", "Quick"], ["", "Normal"], ["900", "Slow"]], prefs.hoverDelay || ""))}</div></div>
    ${cmSettings(cm, row)}
    ${sb && sb.career ? sandboxPanel(sb, nf, row) : ""}
    ${typeof editorPanel === "function" ? await editorPanel(row) : ""}
    ${await aiSettingsPanel()}
    ${window.AFMPortraits ? await AFMPortraits.panel() : ""}
    ${typeof verPanel === "function" ? await verPanel(row) : ""}
    <div class="panel"><h2>Logos</h2>${row("Logo packs", "AFM has no logos of its own: install a pack, the way Football Manager's work", linkTo("logos", {}, "Logos", "st-btn small"))}</div>
    <div class="panel"><h2>Keys and clicks</h2><div class="keys">${keys.map(([k, t]) => `<div><kbd>${esc(k)}</kbd><span>${esc(t)}</span></div>`).join("")}</div></div></div>`;
};

// Sandbox mode (a test switch): each switch lifts one of your own limits
// while it is on; the AI and the world play by the real rules. The no-fire
// override is one of its switches, and the times it kept you in a job are
// listed under it.
function sandboxPanel(sb, nf, row) {
  // A click flips it: data-v is what it turns to.
  const onOff = (act, on, k) => stToggle(`data-act="${act}"${k ? ` data-key="${esc(k)}"` : ""} data-v="${on ? "" : "1"}"`, on);
  const mark = sb.since ? ` This career is marked as a sandbox career since ${esc(sb.since)}, on its saves too; the mark stays when you turn it off.` : " Turning it on lifts every switch below and marks this career and its saves for good.";
  const groups = [...new Set(sb.switches.map((s) => s.group))];
  const sw = groups.map((g) => `<h3 class="st-label sbx-group">${esc(g)}</h3>${sb.switches.filter((s) => s.group === g).map((s) => row(esc(s.label), esc(s.what), onOff("sbsw", s.lifted, s.key))).join("")}`).join("");
  const spared = (nf && nf.spared) || [];
  const list = spared.slice(0, 12).map((x) => `<div class="setrow"><div><b>${esc(x.date)}</b><small>${esc(x.at)}: ${esc(x.why)}</small></div></div>`).join("");
  const more = spared.length > 12 ? `<small class="muted">and ${spared.length - 12} more</small>` : "";
  const kept = spared.length ? `<h3 class="st-label sbx-group">Times no-fire kept you in a job (${spared.length})</h3>${list}${more}` : "";
  const max = isoAdd(sb.today, sb.jump_max);
  const min = isoAdd(sb.today, 1);
  const jump = row("Jump to a date", "Every day plays as Continue plays it, with no stop for huge moments: your staff makes every call you leave, a live draft included. Up to two years at a time.", `<div class="sbx-jump"><input type="date" class="ssel" min="${min}" max="${max}" value="${min}" aria-label="Day to jump to"${sb.on ? "" : " disabled"}><button class="st-btn small ${sb.on ? "primary" : "glass"}" data-act="sbjump"${sb.on ? "" : " disabled"}>Jump</button></div>`);
  return `<div class="panel sandbox${sb.on ? " on" : ""}"><h2><span class="sbx-title">Sandbox mode${sb.on ? ' <span class="st-pill gold">On</span>' : ""}</span> <small>for testing</small></h2>
    ${row("Sandbox mode", `Lifts your own limits so you can test without them. Only yours: the AI programs, the AI clubs and the rest of the world play by the real rules.${mark}`, onOff("sandbox", sb.on))}
    <div class="sbx-switches"${sb.on ? "" : ' aria-disabled="true"'}>${sb.on ? "" : '<small class="muted">The switches apply while sandbox mode is on.</small>'}${sw}<h3 class="st-label sbx-group">Calendar</h3>${jump}</div>${kept}</div>`;
}

// ---------- search as a page (the palette is ⌘K) ----------
screens.search = async (a) => {
  const x = await api("find", { q: a.q || "" });
  const sc = navFind(a.q);
  if (sc) x.groups.unshift(sc);
  title("Search", a.q);
  const target = (it) => (it.kind === "player" ? ["player", { id: it.id }] : it.kind === "coach" ? ["coach", { id: it.id }] : it.kind === "team" ? ["team", it.ref] : it.kind === "game" ? ["game", { index: it.index }] : it.kind === "screen" ? [it.go, {}] : it.kind === "history" ? ["history", it.args] : it.kind === "finder" ? ["finder", it.args] : it.kind === "mail" ? ["inbox", { open: it.id }] : null);
  return `<div class="pad">${pageHead({ kicker: "Search", title: `"${esc(a.q || "")}"` })}<div class="sgrid">${x.groups.map((g) => `<div class="panel"><h2>${esc(g.name)}${g.more ? ` <small>and ${g.more} more</small>` : ""}</h2><div class="items">${g.items.map((it) => { const t = target(it); return `<div class="item">${it.colors ? mark({ name: it.name, colors: it.colors }, 20) : ""}<span>${t ? linkTo(t[0], t[1], esc(plainText(it.name))) : esc(plainText(it.name))}<br><small class="muted">${esc(it.sub || "")}</small></span></div>`; }).join("")}</div></div>`).join("") || stEmpty("", "Nothing matches.")}</div></div>`;
};

// ---------- the live rooms' shared presentation ----------
// liveRoom({kicker, title, sub, colors, clock, body, side, actions}) draws
// the full-bleed room the draft, signing day, the deadline and the war
// room share (Lane 7 owns what happens in them).
function liveRoom(o) {
  const c = o.colors || (S.status && S.status.mine && S.status.mine.colors) || ["#1d2330", "#0c0f15"];
  return `<div class="liveroom" style="--c1:${c[0]};--c2:${c[1] || c[0]}"><header class="lr-head"><span class="st-pill live">Live</span><div><div class="st-label">${esc(o.kicker || "")}</div><h1>${esc(o.title || "")}</h1>${o.sub ? `<p>${rich(o.sub)}</p>` : ""}</div>${o.clock ? `<div class="lr-clock">${esc(o.clock)}</div>` : ""}</header><div class="lr-body"><div class="lr-main">${o.body || ""}</div>${o.side ? `<aside class="lr-side">${o.side}</aside>` : ""}</div>${o.actions ? `<footer class="lr-foot">${o.actions}</footer>` : ""}</div>`;
}
if (!screens.studio) screens.studio = async (a) => liveRoom({ kicker: a.kicker || "Live", title: a.title || "The room", sub: a.sub || "", body: (a.lines || []).map((l) => `<p>${rich(l)}</p>`).join("") || stEmpty("", "Nothing live right now.") });

// The actions the screens above add.
const CORE_MORE = {
  // Yours this week (J23): the ⋯ on a lever, the wet sheet's door and
  // putting a lever back on the row.
  ywmore: (el) => {
    const d = el.dataset, r = el.getBoundingClientRect();
    const [label] = YW_DOOR[d.k] || ["Open it"];
    const talk = d.k === "talk";
    const items = [
      { label: `Open: ${label}`, run: () => { const a = el.closest(".yw")?.querySelector(".yw-door"); if (a) a.click(); } },
      d.handed === "1"
        ? { label: talk ? "Put it back on this week's row" : "Take it back this week", run: () => leverSet(d.k, "back") }
        : { label: talk ? "Not this week" : "Hand it to my staff this week", run: () => leverSet(d.k, "week", `${d.name}: left to your staff this week.`) },
      { label: talk ? "Leave it off the row this season" : "Leave it to my staff this season", run: () => leverSet(d.k, "season", `${d.name}: off the row until next season. Your staff keeps doing it.`) },
    ];
    ctxMenu({ preventDefault() {}, clientX: r.left, clientY: r.bottom + 4 }, items);
  },
  ywrow: (el) => leverSet(el.dataset.k, "row", "Back on the row."),
  ywwet: () => {
    const k = keep("dpsheet", { side: null, wet: false });
    k.wet = true;
    go("plans", { tab: "Call sheet" });
  },
  // The truth switch (app.js, truthFlip): no new call once it is lifted.
  truthflip: () => truthFlip(),
  // The on/off switches (onOff, stToggle): data-v is what a click turns them to.
  sandbox: async (el) => {
    const on = el.dataset.v === "1";
    if (on && !(await sure("Turn on sandbox mode?", "It lifts your own limits for testing; the AI and the world keep the real rules. This career is marked as a sandbox career, on its saves too, even after you turn it off.", "Turn it on"))) return;
    try {
      const r = await api("sandbox_set", { on });
      if (S.status) { S.status.sandbox = r.on; S.status.truth_switch = r.truth_switch; }
      toast(on ? "Sandbox mode on: your limits are lifted." : "Sandbox mode off: the real limits are back.");
      refresh(el);
    } catch (e) { toast(e.message); }
  },
  sbsw: async (el) => {
    const on = el.dataset.v === "1";
    // Lifting a switch with the mode off turns it on: the same question.
    const box = el.closest(".sbx-switches");
    const off = box && box.getAttribute("aria-disabled") === "true";
    if (on && off && !(await sure("Turn on sandbox mode?", "Lifting a switch turns sandbox mode on. It lifts your own limits for testing; the AI and the world keep the real rules. This career is marked as a sandbox career, on its saves too, even after you turn it off.", "Turn it on"))) return;
    try {
      const r = await api("sandbox_switch", { key: el.dataset.key, on });
      if (S.status) { S.status.sandbox = r.on; S.status.truth_switch = r.truth_switch; }
      refresh(el);
    } catch (e) { toast(e.message); }
  },
  sbjump: async (el) => {
    const box = el.closest(".sbx-jump");
    const until = box && box.querySelector("input").value;
    if (!until) return toast("Pick a day to jump to.");
    const room = document.createElement("div");
    room.className = "holiday-room";
    room.innerHTML = `<div class="hol-sun"></div><div class="hol-copy"><div class="st-label">Sandbox mode</div><div class="h1">Jumping to ${esc(until)}</div><p class="sub">Every day plays; your staff makes the calls.</p><div class="st-bar scan"><i></i></div></div>`;
    document.body.appendChild(room);
    try {
      const r = await api("sandbox_jump", { until });
      S.status = r.status;
      toast(`Jumped ${r.days} day${r.days === 1 ? "" : "s"}: now ${r.today}.`);
      go("home", {}, { root: true });
      if (typeof showReveals === "function") showReveals(r.status && r.status.reveals);
    } catch (e) { toast(e.message); }
    room.remove();
  },
  nofire: async (el) => {
    const on = el.dataset.v === "1";
    if (el.getAttribute("aria-pressed") === "true") return;
    if (on && !(await sure("Turn on the no-fire override?", "Nothing will end your job while it is on. This career is marked as having used it, on its saves too, even after you turn it off.", "Turn it on"))) return;
    try {
      await api("no_fire_set", { on });
      toast(on ? "No-fire override on: nothing ends your job." : "No-fire override off.");
      refresh(el);
    } catch (e) { toast(e.message); }
  },
  pstatv: (el) => { keep("pstats", {}).v = el.dataset.v; refresh(el); },
  cmpview: (el) => { keep("cmp", { ids: [] }).all = el.dataset.v === "all"; refresh(el); },
  cmpdrop: (el) => { const t = keep("cmp", { ids: [] }); const id = Number(el.dataset.id); t.ids = (S.route.args.ids || t.ids).filter((x) => x !== id); go("compare", { ids: t.ids }, false); },
  newschain: (el) => { keep("newsfeed", {}).chain = el.dataset.k || null; refresh(el); },
  calday: (el) => { const C = keep("calmonth", {}); C.day = el.dataset.iso; C.month = null; refresh(el); },
  calmove: (el) => { const C = keep("calmonth", {}); C.day = null; C.month = el.dataset.v || null; S.route.args = {}; refresh(el); },
  lmine: (el) => { const L = keep("leaders", {}); L.listed = !L.listed; refresh(el); },
};
Object.assign(CRUMBS, { finder: "Player finder", studio: "Live" });
