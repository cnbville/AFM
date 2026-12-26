// Draft data: the coming NFL draft's whole class with its college numbers,
// as leaderboards and a stat finder. The class runs to tens of thousands of
// men in the fall, so the game filters, ranks and pages it (`draft_class`)
// and this page draws the page it gets back. A missing number is a dash and
// never sorts as a zero.
"use strict";

const DraftClass = (() => {
  let CAT = null; // the game's list of stats: { groups: [{name, keys}], stats: {key: {...}} }
  const featured = ["Yac", "Rec", "DeepCmp", "Defended", "Pressure", "Yaco", "NDeepCmp", "CatchRate", "CmpA"];
  const presets = {
    "YAC receivers": ["Yac", ["Rec", ">=", 30], ["YacR", ">=", 5]],
    "Deep passers": ["DeepCmp", ["NDeepAtt", ">=", 20], ["DeepCmp", ">=", 40]],
    "Ball skills": ["Defended", ["TgtAllowed", ">=", 25], ["BallsPlayed", ">=", 15]],
    "Edge pressure": ["Pressure", ["RushSnaps", ">=", 150], ["Pressure", ">=", 12]],
    "Pass protection": ["PressAllowed", ["PbSnaps", ">=", 200], ["PressAllowed", "<=", 4]],
    "Kickers": ["FgPct", ["FgAtt", ">=", 10]],
  };
  const columns = {
    Receiving: ["Targets", "Rec", "RecYds", "Yac", "Yprr", "CatchRate"],
    Passing: ["Att", "CmpPct", "PassYds", "NDeepAtt", "NDeepCmp", "DeepCmp"],
    Rushing: ["Rush", "RushYds", "Ypc", "Yaco", "Explosive", "RushTd"],
    Coverage: ["TgtAllowed", "Ints", "Pbus", "Defended", "CmpA", "YdsTgtA"],
    "Pass rush": ["RushSnaps", "Pressures", "Sacks", "Pressure", "PrWin"],
    Defense: ["SnapsDef", "Tackles", "Tfl", "Stops", "Miss", "ForcedFumbles"],
    Blocking: ["PbSnaps", "PressuresAllowed", "SacksAllowed", "RbSnaps", "RbWin"],
    "Special teams": ["FgAtt", "FgPct", "Punts", "NetPunt", "Returns", "RetAvg"],
    Alignment: ["SlotRate", "WideRate", "InlineRate", "BoxRate", "DSlotRate", "DeepSpot"],
    Workload: ["Games", "SnapsOff", "SnapsDef", "SnapsSt"],
  };
  // The leaderboards open on FBS: a Division II line next to an FBS one
  // reads as the same thing. Every division is one pick away.
  function fresh() {
    return { tab: "leaders", status: "", pos: "", conf: "", division: "FBS", q: "", group: "Featured", single: "",
      sort: "Yac", dir: -1, view: "Receiving", rules: [], mode: "all", qualified: true, page: 0, extra: [] };
  }
  const def = (k) => CAT.stats[k];
  const groupKeys = (name) => (CAT.groups.find((g) => g.name === name) || {}).keys;
  const allKeys = () => CAT.groups.flatMap((g) => g.keys);
  const places = (k) => (def(k).unit === "r" ? 2 : def(k).unit ? 1 : 0);
  // The fewest decimals the rounded number needs ("12.5", "12", "0.41").
  const fmt = (v, k) => {
    if (v == null) return "—";
    const max = places(k);
    let d = 0;
    while (d < max && Number(v.toFixed(d)) !== Number(v.toFixed(max))) d++;
    return numText(v, d) + (def(k).unit === "%" ? "%" : "");
  };
  const threshold = (k, s) => (s.qualified ? def(k).min : Math.min(1, def(k).min));
  function order(s, k) { s.sort = k; s.dir = def(k).low ? 1 : -1; s.page = 0; }
  function expand(s, k) {
    order(s, k);
    Object.assign(s, { tab: "search", mode: "all", view: def(k).group, extra: [] });
    s.rules = [{ k: def(k).base, op: ">=", v: threshold(k, s) }, { k, op: "present", v: 0 }];
  }
  function preset(s, name) {
    const [key, ...tests] = presets[name];
    order(s, key);
    Object.assign(s, { tab: "search", mode: "all", view: def(key).group, extra: [], rules: tests.map(([k, op, v]) => ({ k, op, v })) });
  }
  const shownCols = (s) => [...new Set([s.sort, ...s.rules.map((r) => r.k), ...s.extra, ...(columns[s.view] || [])])];
  const boardKeys = (s) => (s.single ? [s.single] : s.group === "Featured" ? featured : groupKeys(s.group) || featured);
  // What the game needs for this state.
  function ask(s, extra = {}) {
    const a = { season: s.season, year: s.year, status: s.status, pos: s.pos, division: s.division, conf: s.conf, q: s.q, catalog: !CAT };
    if (s.tab === "leaders") return { ...a, boards: CAT ? boardKeys(s) : featured, qualified: s.qualified, ...extra };
    const rules = s.rules.filter((r) => r.op === "present" || (r.v !== "" && Number.isFinite(+r.v)));
    return { ...a, rules, mode: s.mode, sort: s.sort, dir: s.dir, cols: CAT ? shownCols(s) : [s.sort], page: s.page, ...extra };
  }

  const h = (v) => stMenuEsc(v);
  const btn = (key, text, v = "", cls = "dc-link", attrs = "") =>
    `<button type="button" class="${cls}" data-dc="${key}" data-v="${h(v)}" ${attrs}>${text}</button>`;
  const menu = (key, label, opts, val, i = "") => stMenu(`data-dc="${key}" aria-label="${h(label)}" data-index="${i}"`, opts, val);
  const statMenu = (key, label, value, i = "", empty = "") => menu(key, label, [
    ...(empty ? [["", empty]] : []),
    ...CAT.groups.map((g) => ({ group: g.name, items: g.keys.map((k) => [k, def(k).title + " · " + def(k).short]) })),
  ], value, i);
  const inline = (a, b) => `<div class="dc-line">${a}${b}</div>`;
  const textBox = (k, label, val, kind = "search", i = "") =>
    `<input class="dc-in" data-dc="${k}" data-index="${i}" type="${kind}" ${kind === "number" ? 'step="any" inputmode="decimal"' : ""} aria-label="${h(label)}" placeholder="${h(label)}" value="${h(val)}">`;
  const glass = "st-btn glass small";
  const blank = (what, why) => stEmpty('class="small"', what, why, btn("reset", "Clear filters"));
  const person = (p, detail = "") => `<div class="dc-person"><div>${linkTo("prospect", { id: p.id }, esc(p.name))}<small>${h(p.pos)} · ${h(p.school)}${p.division ? " · " + h(p.division) : ""}${detail}</small></div></div>`;
  const where = (k, need) => {
    const m = def(k);
    const deep = (k.startsWith("Deep") && k !== "DeepSpot") || k.startsWith("NDeep") ? "20+ air yards · " : "";
    return deep + (need > 1 ? numText(need) + "+ " + def(m.base).title.toLowerCase() : m.low ? "Lowest first" : m.unit ? "Highest first" : "Season total");
  };

  function tile(b) {
    const k = b.key, m = def(k);
    let place = 1;
    const items = b.top.map((r, i) => {
      if (i && r.v !== b.top[i - 1].v) place = i + 1;
      const sample = m.unit === "%" && m.min > 1 && r.base != null ? " · " + numText(r.base) + " " + h(def(m.base).short.toLowerCase()) : "";
      return `<li><span class="dc-rank">${place}</span>${person(r.p, sample)}<strong>${fmt(r.v, k)}</strong>${ngStar(r.p.id, r.p.name)}</li>`;
    }).join("");
    return `<section class="dc-panel dc-tile"><div class="dc-line"><div><div class="dc-label">${h(m.group)} · ${h(m.short)}</div><h2>${h(m.title)}</h2></div>
      ${btn("expand", numText(b.n) + " →", k, "dc-more", `aria-label="Open the full ranking for ${h(m.title)}" title="Open the ranking in the stat finder"`)}</div>
      <small>${h(where(k, b.need))}</small>${items ? `<ol>${items}</ol>` : stEmpty('class="small"', "No qualifying lines", "Try another group, division or minimum.")}</section>`;
  }
  function boards(x, s) {
    return `<div class="dc-line"><div class="dc-bar">
      ${menu("group", "Leaderboard category", ["Featured", ...CAT.groups.map((g) => g.name)], s.group)}
      ${statMenu("single", "Find a leaderboard", s.single, "", "Find a stat · " + allKeys().length)}
      ${s.single ? btn("all", "Show category") : ""}</div>
      ${stSwitch('class="small" aria-label="Leaderboard minimums"', [["min", "Qualified"], ["any", "All samples"]], s.qualified ? "min" : "any", { dc: "min" })}</div>
      ${!x.shown ? blank("No players in this group", "Try another position, division or draft status.") : `<div class="dc-grid">${x.boards.map(tile).join("")}</div>`}
      <small>Open a ranking with the arrow to see every player or add filters. All samples takes in players with as few as one chance.</small>`;
  }
  function rule(r, i, mode) {
    const ops = [[">=", "At least"], ["<=", "At most"], [">", "More than"], ["<", "Less than"], ["=", "Exactly"], ["present", "Recorded"]];
    return `<div class="dc-rule"><span class="dc-label">${i ? (mode === "all" ? "AND" : "OR") : "STAT"}</span>
      ${statMenu("metric", "Statistic " + (i + 1), r.k, i)}
      ${menu("op", "Condition " + (i + 1), ops, r.op, i)}
      ${r.op !== "present" ? textBox("value", "Value " + (i + 1), r.v, "number", i) : ""}
      <span class="dc-unit">${r.op !== "present" && def(r.k).unit === "%" ? "%" : ""}</span>
      ${btn("remove", "×", i, "dc-more", `aria-label="Remove condition ${i + 1}"`)}</div>`;
  }
  const saved = () => prefs.draftClassViews || [];
  function builder(s) {
    const tools = `<div class="dc-bar">${s.rules.length > 1 ? stSwitch('class="small" aria-label="Combine conditions"', [["all", "Match all"], ["any", "Match any"]], s.mode, { dc: "mode" }) : ""}
      ${btn("add", "+ Add condition", "", glass)}${btn("save", "Save search", "", glass)}</div>`;
    const list = saved();
    return `<section class="dc-panel dc-build">
      ${inline(`<h2>Filter by production</h2>`, tools)}
      <div class="dc-bar"><span class="dc-label">Try</span>${Object.keys(presets).map((t) => btn("preset", t, t, "dc-more")).join("")}</div>
      ${s.rules.map((r, i) => rule(r, i, s.mode)).join("")}
      ${s.saving ? `<div class="dc-bar">${textBox("savename", "Search name", s.savename || "", "text")}${btn("confirm", "Save", "", "st-btn primary small")}${btn("cancel", "Cancel")}</div>` : ""}
      ${list.length ? `<div class="dc-bar"><span class="dc-label">Saved</span>${list.map((t, i) => `<span class="dc-pair">${btn("recall", h(t.name), i)}${btn("forget", "×", i, "dc-link", `aria-label="Remove ${h(t.name)}"`)}</span>`).join("")}</div>` : ""}
      </section>`;
  }
  function table(x, s) {
    const cols = x.cols, offset = x.page * x.per;
    const label = (k) => (cols.some((j) => j !== k && def(j).short === def(k).short) ? def(k).group + " " + def(k).short : def(k).short);
    const hdr = cols.map((k) => `<th>${btn("sort", h(label(k)) + (s.sort === k ? (s.dir === 1 ? " ↑" : " ↓") : ""), k, "dc-sort", `title="${h(def(k).title)}" aria-label="Sort by ${h(def(k).title)}"`)}</th>`).join("");
    const trs = x.rows.map((r, i) => `<tr><td class="l"><div class="dc-bar"><span class="dc-rank">${numText(offset + i + 1)}</span>${person(r.p)}${ngStar(r.p.id, r.p.name)}</div></td>
      <td class="l">${h(r.p.status)}</td><td>${r.p.rank ? "#" + numText(r.p.rank) : "—"}</td>${cols.map((k, j) => `<td class="${k === s.sort ? "dc-number" : ""}">${fmt(r.vals[j], k)}</td>`).join("")}</tr>`).join("");
    const nav = `<div class="dc-bar">${x.page ? btn("prev", "← Previous") : ""}<small>${numText(offset + 1)}–${numText(offset + x.rows.length)} of ${numText(x.total)}</small>${offset + x.per < x.total ? btn("next", "Next →") : ""}</div>`;
    const extra = s.extra.map((k) => btn("dropcol", h(def(k).title) + " ×", k, "dc-more")).join("");
    return `<section class="dc-panel dc-results">
      ${inline(`<h2>${numText(x.total)} ${x.total === 1 ? "player" : "players"}</h2>`, `<div class="dc-bar">${btn("csv", "Export CSV", "", "dc-link", x.total ? "" : "disabled")}</div>`)}
      <div class="dc-bar">${menu("view", "Column group", CAT.groups.map((g) => g.name), s.view)}
      ${statMenu("sortBy", "Rank by", s.sort)}${statMenu("column", "Add a column", "", "", "+ Column")}${extra}</div>
      ${inline(`<small>Sorted by ${h(def(s.sort).title.toLowerCase())} · ${s.dir === 1 ? "lowest" : "highest"} first</small>`, x.total ? nav : "")}
      ${x.total ? stTable('class="dc-table"', `<tr><th class="l">Player</th><th class="l">Status</th><th title="The public board's rank, as deep as it is published">Public rank</th>${hdr}</tr>`, trs, { pin: 1, find: false, cols: false }) : blank("No matches", "Change a threshold or clear your filters.")}
      </section>`;
  }
  function choices(list, field, label, value) {
    return menu(field, label, [["", "All " + label.toLowerCase() + "s"], ...list.map((v) => [v, v])], value);
  }
  function draw(x, s) {
    const year = menu("season", "College season", (x.seasons.length ? x.seasons : [x.season]).map((y) => [y, y + " season"]), x.season);
    const top = inline(stTabs('class="large" aria-label="Draft data"', [["leaders", "Leaderboards"], ["search", "Stat finder"]], s.tab, { dc: "tab" }), year);
    const statuses = [["", "All " + numText(x.count)], ["Declared", "Declared " + numText(x.declared)], ["Eligible", "Eligible only " + numText(x.count - x.declared)]];
    const scope = '<div class="dc-wide">' + stSwitch('class="small" aria-label="Draft status"', statuses, s.status, { dc: "status" }) + '</div><div class="dc-narrow">' + menu("status", "Draft status", statuses, s.status) + "</div>";
    const o = x.options;
    const selectors = `<div class="dc-bar">${choices(o.pos, "pos", "Position", s.pos)}${menu("division", "Division", [["", "All divisions"], ...o.division.map((v) => [v, v])], s.division)}${choices(o.conf, "conf", "Conference", s.conf)}
      ${textBox("query", "Name or school", s.q)}${btn("reset", "Clear filters")}</div>`;
    const body = !x.count ? stEmpty("", "No players in the coming class", "The list fills as players become eligible or declare.")
      : s.tab === "leaders" ? (x.with_stats ? boards(x, s) : stEmpty("", "No college lines yet", "The class is in the stat finder. Leaders show once games are recorded.", btn("tab", "View players", "search", glass)))
      : builder(s) + table(x, s);
    return `<div class="dc-page">${top}
      <div class="dc-panel dc-scope">${inline(scope, `<small>${numText(x.with_stats)} of ${numText(x.count)} have ${x.season} lines · ${numText(x.shown)} in these filters</small>`)}${selectors}</div>
      ${s.message ? `<div class="dc-line dc-note" role="status">${h(s.message)}${btn("dismiss", "Dismiss")}</div>` : ""}
      ${body}
      <small>The class is everyone a club could take in the ${x.year} draft today: every declared player, and every college player three years out of high school whose time to declare hasn't run out. A season changes only the college numbers. A dash is no recorded number. Deep throws travel 20 yards or more in the air. PD counts interceptions and breakups. FBS and FCS lines are charted; lower divisions have box scores.</small></div>`;
  }

  const filters = (s) => Object.fromEntries(["status", "pos", "conf", "division", "q", "sort", "dir", "view", "rules", "mode", "extra"].map((k) => [k, JSON.parse(JSON.stringify(s[k]))]));
  async function load(s) {
    const x = await api("draft_class", ask(s));
    if (x.catalog) CAT = x.catalog;
    if (s.year && s.year !== x.year) Object.assign(s, fresh(), { tab: s.tab, season: undefined });
    s.year = x.year;
    s.season = x.season;
    if (s.page != null && x.page != null) s.page = x.page;
    return x;
  }
  // A new page of numbers from the game, drawn in place; a reply that a
  // later change has overtaken is dropped.
  let seq = 0, typing = null;
  async function update(s, focus) {
    const n = ++seq;
    let x;
    try { x = await load(s); } catch (e) { if (n === seq) toast(String(e.message || e)); return; }
    const root = document.querySelector(".dc-page");
    if (n !== seq || !root) return;
    root.outerHTML = draw(x, s);
    if (focus) {
      const f = document.querySelector(`.dc-page [data-dc="${focus.key}"][data-index="${focus.i}"]`);
      f?.focus({ preventScroll: true });
      if (focus.at != null) try { f?.setSelectionRange(focus.at, focus.at); } catch {}
    }
  }
  function handle(el) {
    const s = keep("draftclass", fresh());
    if (!CAT) return;
    const key = el.dataset.dc, i = Number(el.dataset.index);
    const v = el.dataset.v ?? el.value;
    s.message = "";
    if (!["next", "prev", "csv", "save", "confirm", "cancel", "savename", "forget", "dismiss"].includes(key)) s.page = 0;
    switch (key) {
      case "tab": case "status": case "pos": case "division": case "conf": case "mode": s[key] = v; break;
      case "season": s.season = Number(v); break;
      case "group": s.group = v; s.single = ""; break;
      case "single": s.single = v; if (v) s.group = def(v).group; break;
      case "all": s.single = ""; break;
      case "min": s.qualified = v === "min"; break;
      case "expand": expand(s, v); break;
      case "query": s.q = v; break;
      case "reset": Object.assign(s, fresh(), { tab: s.tab, season: s.season, year: s.year }); break;
      case "preset": preset(s, v); break;
      case "metric": s.rules[i].k = v; break;
      case "op": s.rules[i].op = v; if (v === "present") s.rules[i].v = 0; break;
      case "value": s.rules[i].v = v; break;
      case "add": s.rules.push({ k: s.sort, op: ">=", v: "" }); break;
      case "remove": s.rules.splice(+v, 1); break;
      case "save": s.saving = true; break;
      case "savename": s.savename = v; return;
      case "cancel": s.saving = false; break;
      case "confirm": {
        const name = (s.savename || "").trim();
        if (!name) { s.message = "Give this search a name."; break; }
        prefs.draftClassViews = [{ name, criteria: filters(s) }, ...saved().filter((t) => t.name !== name)];
        savePrefs();
        s.saving = false; s.savename = ""; s.message = "Saved “" + name + "” on this computer."; break;
      }
      case "forget": prefs.draftClassViews = saved().filter((t, k) => k !== +v); savePrefs(); break;
      case "recall": Object.assign(s, filters(saved()[+v].criteria), { saving: false }); break;
      case "dismiss": break;
      case "prev": s.page = Math.max(0, s.page - 1); break;
      case "next": s.page++; break;
      case "view": s.view = v; order(s, columns[v][0]); break;
      case "sortBy": order(s, v); break;
      case "sort": if (s.sort === v) s.dir *= -1; else order(s, v); break;
      case "column": if (v && !shownCols(s).includes(v)) s.extra.push(v); break;
      case "dropcol": s.extra = s.extra.filter((k) => k !== v); break;
      case "csv": return csv(s);
      default: return;
    }
    // Typing waits for a pause, so each key doesn't ask the game again.
    if (key === "query" || key === "value") {
      clearTimeout(typing);
      const focus = { key, i: el.dataset.index ?? "", at: el.selectionStart };
      typing = setTimeout(() => update(s, focus), 250);
      return;
    }
    update(s, key === "save" ? { key: "savename", i: "" } : null).then(() => {
      if (key === "prev" || key === "next") document.querySelector(".dc-results")?.scrollIntoView({ block: "start" });
    });
  }
  async function csv(s) {
    const x = await api("draft_class", ask(s, { csv: true }));
    const a = document.createElement("a");
    const url = URL.createObjectURL(new Blob([x.csv], { type: "text/csv;charset=utf-8" }));
    a.href = url;
    a.download = `draft-${x.year}-season-${x.season}.csv`;
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
  }
  if (typeof document !== "undefined") {
    document.addEventListener("click", (e) => { const el = e.target.closest?.(".dc-page button[data-dc]"); if (el) handle(el); });
    document.addEventListener("change", (e) => { if (e.target.matches?.(".dc-page st-menu[data-dc]")) handle(e.target); });
    document.addEventListener("input", (e) => { if (e.target.matches?.(".dc-page input[data-dc]")) handle(e.target); });
  }
  return { fresh, load, draw };
})();

CRUMBS.draftclass = "Draft data";
GOTO.draftclass = () => [["Prospects", "prospects"], ["Stat finder", "statfind"], ["Player analytics", "analytics"]];
screens.draftclass = async () => {
  const s = keep("draftclass", DraftClass.fresh());
  // The stars beside each man say whether he is in one of your pools (NFL Ground).
  const [x] = await Promise.all([DraftClass.load(s), ngIds()]);
  title("Draft data", x.year + " NFL draft");
  const head = pageHead({ kicker: (seatKind() === "nfl" ? "NFL Ground · " : "Data · ") + x.year + " NFL draft", title: "Draft data",
    sub: "College numbers for everyone eligible or declared for the coming draft.", goto: gotoFor("draftclass") });
  return `<div class="pad sl dt grd">${head}${DraftClass.draw(x, s)}</div>`;
};
