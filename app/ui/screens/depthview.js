// The position depth overview (Cain, 2026-11-12). At the start of a save a
// coach checks each group's depth for the next falls by hand, on the Depth
// chart, and picks the position again on every recruiting page. This puts
// one strip of the twelve groups, the four offseason steps and a hover card
// with the exact players on the Recruiting board, Find recruits and the
// Transfer portal.
//
// It adds no data and works nothing out twice. The words in a cell and the
// players in its card are the Needs map's own (sb_needs: its verdicts, its
// starters, its list of men by fall); the step counts are the desks' own
// (recruit_board's class, portal_desk's roster and targets, board_cap's
// roster places); "If he goes" is one sort and one subtraction on the Needs
// map's reads. Everything is fetched after the page draws, so a page opens
// as fast as it did before; the strip fills in a moment later.
"use strict";

// The twelve groups, as the Squad's rail has them: one position each
// (Cain 2026-11-14: tackles and guards, edge rushers and tackles, corners
// and safeties are recruited and played as different jobs), only the
// specialists together.
const DV_GROUPS = [
  ["QB", "Quarterbacks", ["QB"]],
  ["RB", "Running backs", ["RB"]],
  ["WR", "Wide receivers", ["WR"]],
  ["TE", "Tight ends", ["TE"]],
  ["OT", "Offensive tackles", ["OT"]],
  ["IOL", "Interior line", ["IOL"]],
  ["EDGE", "Edge rushers", ["EDGE"]],
  ["DT", "Defensive tackles", ["DT"]],
  ["LB", "Linebackers", ["LB"]],
  ["CB", "Cornerbacks", ["CB"]],
  ["S", "Safeties", ["S"]],
  ["ST", "Specialists", ["K", "P", "LS"]],
];
// The filters' own wider groups (Find recruits and the portal still offer
// them as a filter). The strip has no cell for them: a pick of one stays
// the page's own and lights the cells it covers.
const DV_WIDE = { OL: ["OT", "IOL"], DL: ["EDGE", "DT"], DB: ["CB", "S"] };
const DV_RANK = { Hole: 0, Thin: 1, Average: 2, Solid: 3, Strength: 4 };
const DV_TTL = 10000;
// sel: the pick every page follows (g a group key or "ALL"; p one position
// inside the group; raw a page's own group such as Offense). seen: the
// string each page last showed, to tell a pick made on the page itself.
const DV = { sel: { g: "ALL", p: null, raw: null }, seen: {}, data: {}, at: {}, st: {}, portalPage: null };

const dvGroupOf = (pos) => DV_GROUPS.find((g) => g[2].includes(pos));
const dvGroupKey = (k) => DV_GROUPS.find((g) => g[0] === k);
const dvStamp = () => (S.status && S.status.today) || "";

// ---------- the one position pick ----------
// A page's own position string as the shared pick. The board keeps a group
// as "g:ST"; Find and the portal take Specialists, and OL, DL and DB as
// wider filters.
function dvFromPage(v) {
  if (!v || v === "ALL") return { g: "ALL", p: null, raw: null };
  if (v.startsWith("g:")) return dvGroupKey(v.slice(2)) ? { g: v.slice(2), p: null, raw: null } : { g: "ALL", p: null, raw: DV_WIDE[v.slice(2)] ? v.slice(2) : null };
  const g = dvGroupOf(v);
  if (g) return { g: g[0], p: g[2].length > 1 ? v : null, raw: null };
  return v === "Specialists" ? { g: "ST", p: null, raw: null } : { g: "ALL", p: null, raw: v };
}
// The shared pick as a page's own string. A wider group (OL, DL, DB) goes
// to the pages that filter by it; Find takes its other filters too.
function dvToPage(page, s) {
  if (s.g === "ALL") return s.raw && (page === "find" || (page === "portal" && DV_WIDE[s.raw])) ? s.raw : "ALL";
  if (s.p) return s.p;
  const g = dvGroupKey(s.g);
  if (!g) return "ALL";
  if (g[2].length === 1) return g[2][0];
  if (page === "board") return `g:${s.g}`;
  return s.g === "ST" ? "Specialists" : s.g;
}
// Called as a page draws, with the position it holds. A pick made on the
// page itself (its own menu, a saved search, a plan link) becomes the shared
// pick; otherwise the shared pick, made on the strip or another page, is
// written into the page. Returns what the page shows.
function dvSync(page, cur) {
  const seen = DV.seen[page];
  const own = seen !== undefined ? cur !== seen : DV.sel.g === "ALL" && !DV.sel.raw && cur && cur !== "ALL";
  if (own) DV.sel = dvFromPage(cur);
  const want = dvToPage(page, DV.sel);
  DV.seen[page] = want;
  return want;
}
// The positions a page's pick covers (the board's filter).
function dvPosHas(v, pos) {
  if (!v || v === "ALL") return true;
  if (v.startsWith("g:")) {
    const g = dvGroupKey(v.slice(2));
    return g ? g[2].includes(pos) : (DV_WIDE[v.slice(2)] || []).includes(pos);
  }
  return v === pos;
}

// ---------- what the screens already know ----------
// A page hands over its own answer so nothing is asked twice.
function dvOwn(key, x) {
  DV.data[key] = x;
  DV.at[key] = Date.now();
  DV.st[key] = dvStamp();
}
// What each piece is asked from. The portal's counts need no entrant rows: no
// entrant matches this name, so none are built.
const DV_ASK = {
  needs: ["sb_needs", { year: 0 }],
  board: ["recruit_board", {}],
  portal: ["portal_desk", { pos: "NONE" }],
  cap: ["board_cap", {}],
};
const DV_LIVE = {};
function dvLoad(key) {
  if (DV.data[key] && DV.st[key] === dvStamp() && Date.now() - DV.at[key] < DV_TTL) return Promise.resolve();
  if (!DV_LIVE[key]) {
    const [cmd, args] = DV_ASK[key];
    DV_LIVE[key] = api(cmd, args).then((x) => dvOwn(key, x)).catch(() => {}).finally(() => { delete DV_LIVE[key]; });
  }
  return DV_LIVE[key];
}
const dvFetch = (keys = Object.keys(DV_ASK)) => Promise.all(keys.map(dvLoad));
// After each of the three pages draws (core.js, afterRender): fetch what is
// missing, then fill the strip; a page that was left meanwhile is skipped.
async function dvAfter() {
  const boxes = [...document.querySelectorAll(".dvw[data-dv-page]")];
  if (!boxes.length) return;
  await dvFetch();
  for (const box of boxes) {
    if (!box.isConnected) continue;
    // The strip is a help, never the page: a surprise in its data leaves the page as it was.
    try {
      const html = dvInner(box.dataset.dvPage);
      if (box.innerHTML !== html) box.innerHTML = html;
    } catch (e) {
      console.error(e);
    }
  }
}
function dvBlock(page) {
  return `<div class="dvw" data-dv-page="${page}">${dvInner(page)}</div>`;
}
function dvInner(page) {
  const x = DV.data.needs;
  if (!x || !x.spots) return '<div class="dvw-skel" aria-hidden="true"></div>';
  return dvSteps(page) + dvStrip(page, x);
}

// ---------- the words of a cell ----------
// Where a group is weakest over the three falls, in the Needs map's own
// words: the first fall it reads Thin and the first it reads Hole.
function dvWords(x, grp) {
  const spots = x.spots.filter((s) => grp[2].includes(s.pos));
  if (!spots.length) return { text: "–", low: false, worst: [2, 2, 2], spots };
  const yy = (n) => `’${String(x.falls[n]).slice(2)}`;
  const worst = [0, 1, 2].map((n) => Math.min(...spots.map((s) => DV_RANK[s.verdicts[n]] ?? 2)));
  const parts = [];
  let floor = 2;
  worst.forEach((r, n) => {
    if (r <= 1 && r < floor) { parts.push(`${r === 0 ? "Hole" : "Thin"} ${yy(n)}`); floor = r; }
  });
  if (parts.length) return { text: parts.map((p, i) => (i ? p[0].toLowerCase() + p.slice(1) : p)).join(", "), low: true, worst, spots };
  return { text: `${Math.min(...worst) >= 3 ? "Solid" : "No gaps"} to ${yy(2)}`, low: false, worst, spots };
}
const dvGroupFull = (grp) => grp[1];

// The page's own number under the words.
function dvNote(page, grp) {
  const d = DV.data;
  if (page === "portal") {
    const mine = d.portal && d.portal.roster ? d.portal.roster.filter((r) => grp[2].includes(r.pos)) : null;
    if (!mine) return "";
    const left = mine.filter((r) => r.in_portal).length;
    if (left) return `<small class="low">${left} of yours in the portal</small>`;
    const restless = mine.filter((r) => r.rank === 1 || r.rank === 2).length;
    return restless ? `<small>${restless} restless</small>` : '<small class="dim">–</small>';
  }
  const bp = d.board && d.board.class ? d.board.class.by_pos.filter((p) => grp[2].includes(p.pos)) : null;
  if (!bp) return "";
  const open = bp.reduce((a, p) => a + p.open, 0);
  return `<small>${open ? `${open} open` : "none open"}</small>`;
}

function dvStrip(page, x) {
  const cells = DV_GROUPS.map((grp) => {
    const w = dvWords(x, grp);
    const on = DV.sel.g === grp[0];
    return `<button type="button" class="dvw-cell ${w.low ? "low" : ""}" data-dv="cell" data-g="${grp[0]}" data-peek="depth" title="${on ? "Click to show every group" : `Click to show only ${esc(dvGroupFull(grp).toLowerCase())}`}. Shift-click opens the Needs map beside this page." aria-pressed="${on}" aria-label="${esc(dvGroupFull(grp))}: ${esc(w.text)}"><b>${grp[0]}</b><span class="dvw-w">${esc(w.text)}</span>${dvNote(page, grp)}</button>`;
  }).join("");
  return `<div class="dvw-strip" role="group" aria-label="Depth by position group">${cells}</div>`;
}

// ---------- the four steps ----------
function dvCurrentStep(page) {
  if (page !== "portal") return 4;
  const k = S.keep.fcp;
  return k && k.tab === "roster" ? 2 : 3;
}
function dvSteps(page) {
  const d = DV.data;
  const cur = dvCurrentStep(page);
  const cap = d.cap && d.cap.scholarships;
  const steps = [];
  // 1. Roster cuts: the one roster count, its limit's reason on hover; it
  // opens the staff's list (rostercount.js).
  if (cap && (cap.whole || cap.limit)) {
    const c = cap.places;
    steps.push({ n: 1, t: "Roster cuts", main: `${c.n} of ${c.of} for ${c.season}`, note: c.over ? `${c.over} over` : `${c.open} to spare`, low: c.over > 0, tip: `${c.standing}. ${c.why}` });
  } else if (cap) steps.push({ n: 1, t: "Roster cuts", main: `${cap.count.n} on the roster`, note: "", tip: cap.count.words });
  else steps.push({ n: 1, t: "Roster cuts", main: "Your squad", note: "" });
  // 2 and 3: the portal desk's roster and targets.
  const p = d.portal;
  if (p && p.roster) {
    const left = p.roster.filter((r) => r.in_portal).length;
    const restless = p.roster.filter((r) => !r.in_portal && (r.rank === 1 || r.rank === 2)).length;
    steps.push({ n: 2, t: "Leavers", main: left ? `${left} in the portal` : "Nobody in the portal", note: restless ? `${restless} more restless` : "Nobody restless", low: restless > 0 });
    const live = (p.targets || []).filter((t) => !t.settled);
    const offered = live.filter((t) => t.offered).length;
    steps.push({ n: 3, t: "Portal targets", main: `${offered} offered`, note: `${live.length} on your list`, low: live.length > offered });
  } else {
    steps.push({ n: 2, t: "Leavers", main: "Your roster", note: "" });
    steps.push({ n: 3, t: "Portal targets", main: "Your list", note: "" });
  }
  // 4. The class: everyone in it and its places left (the game's one count).
  const c = d.board && d.board.class;
  if (c) {
    const left = c.left.n;
    steps.push({ n: 4, t: `Class of ${c.year}`, main: `${c.count.n} in the class`, note: `${left} ${left === 1 ? "place" : "places"} left`, low: left > 0, tip: `${c.count.words}. ${c.left.words}.` });
  } else steps.push({ n: 4, t: "The class", main: "Your board", note: "" });
  const html = steps.map((s) => `<button type="button" class="dvw-step ${s.n === cur ? "on" : ""}" data-dv="step" data-n="${s.n}" ${s.n === cur ? 'aria-current="step"' : ""}${s.tip ? ` title="${esc(s.tip)}"` : ""}><i>${s.n}</i><span><b>${esc(s.t)}</b><small>${esc(s.main)}</small>${s.note ? `<small class="${s.low ? "low" : "dim"}">${esc(s.note)}</small>` : ""}</span></button>`).join("");
  return `<div class="dvw-steps" role="group" aria-label="The four offseason steps">${html}</div>`;
}

// ---------- the hover card ----------
// Every man in the group by fall, bold where he starts, with who leaves, who
// is in the portal and who arrives, and what each starter's exit would cost.
function dvCard(g) {
  const d = DV.data, x = d.needs, grp = dvGroupKey(g);
  if (!x || !grp) return "";
  const yy = (n) => `’${String(x.falls[n]).slice(2)}`;
  const w = dvWords(x, grp);
  const men = (x.men || []).filter((m) => grp[2].includes(m.pos));
  const spotAt = new Map(x.spots.map((s, i) => [s.key, i]));
  // A spot in the map's own words ("Left guard"), never its letters.
  const spotName = (k) => ((x.spots.find((s) => s.key === k) || {}).full || String(k).replace(/\d$/, "")).toLowerCase();
  const start = (m) => m.spots.findIndex((s) => s);
  const lastCount = new Map();
  men.forEach((m) => { const l = dvLast(m); lastCount.set(l, (lastCount.get(l) || 0) + 1); });
  const who = (m) => (lastCount.get(dvLast(m)) > 1 ? `${String(m.name)[0]}. ${dvLast(m)}` : dvLast(m));
  const shown = men
    .filter((m) => start(m) >= 0 || m.portal || m.commit)
    .sort((a, b) => (start(a) < 0 ? 9 : start(a)) - (start(b) < 0 ? 9 : start(b))
      || (spotAt.get(a.spots[start(a)]) ?? 99) - (spotAt.get(b.spots[start(b)]) ?? 99)
      || Math.max(...b.vals.map((v) => v ?? 0)) - Math.max(...a.vals.map((v) => v ?? 0)));
  // As many rows as the window has room for above the strip (the card sits
  // there): starters and men in the portal first, then the commits who don't start.
  const rowsMax = Math.max(6, Math.min(12, Math.floor((window.innerHeight - 320) / 56)));
  const first = (m) => (start(m) >= 0 || m.portal ? 0 : 1);
  const keep = new Set([...shown].sort((a, b) => first(a) - first(b)).slice(0, rowsMax));
  const rows = shown.filter((m) => keep.has(m));
  const more = men.length - rows.length;
  const stayed = new Map((x.portal || []).map((q) => [q.id, q]));
  const cell = (m, n) => {
    const v = m.vals[n];
    if (v == null) return `<td class="dvw-v${m.portal ? " low" : ""}">–</td>`;
    return `<td class="dvw-v${m.spots[n] ? " on" : ""}">${v}</td>`;
  };
  const tag = (m) => {
    if (m.portal) return `<span class="low">in the portal${stayed.get(m.id) && stayed.get(m.id).on_hold ? ", plays on through the playoffs" : ""}</span>`;
    if (m.commit) { const f = m.vals.findIndex((v) => v != null); return `${f >= 0 ? x.falls[f] + " " : ""}commit`; }
    if (m.gone && m.gone.at >= 1) return `${m.draft_risk ? "likely to declare" : "leaves"} after ${yy(m.gone.at - 1)}`;
    return "";
  };
  const goes = (m) => {
    if (m.portal) {
      const q = stayed.get(m.id), s = q && q.stayed ? q.stayed.find((z) => z && z.role === "Starter") : null;
      const any = q && q.stayed ? q.stayed.find((z) => z) : null;
      const yr = (z) => String(z.fall > 100 ? z.fall : x.falls[z.fall]).slice(2);
      return s ? `<span class="low">would start at ${esc(spotName(s.spot))} in ’${yr(s)}</span>` : any ? `<span class="low">would be ${esc(String(any.words || any.role || "").replace(/^Starter at /, "a starter at ").toLowerCase())}</span>` : "";
    }
    const n = start(m);
    if (n < 0 || m.vals.filter((v) => v != null).length < 2) return "";
    const next = men.filter((q) => q !== m && q.pos === m.pos && !q.portal && q.vals[n] != null && !q.spots[n]).sort((a, b) => b.vals[n] - a.vals[n])[0];
    if (!next) return `<span class="low" title="Nobody else at ${esc(m.pos)} is ready in ${yy(n)}">nobody behind him</span>`;
    const drop = m.vals[n] - next.vals[n];
    return `<span title="In ${yy(n)} the next man up is ${esc(next.name)}, ${next.vals[n]}">${drop > 0 ? `−${drop}` : "no drop"} · ${esc(who(next))} ${next.vals[n]}</span>`;
  };
  // The role sections (Cain's approved design, 2026-11-14): left and
  // right end, guards and center, X and Z and the slot, outside and
  // nickel, every-down and third-down back. The role names the section,
  // not each row. A man goes where he first starts, else where his read
  // fits best (the Needs map's `fit`).
  const roleOf = (k) => (x.spots.find((s) => s.key === k) || {}).role || "";
  const roles = dvRoles(w.spots);
  const headed = w.spots.length > 1 && roles.length > 0;
  const sectionOf = (m) => roleOf(start(m) >= 0 ? m.spots[start(m)] : m.fit);
  const rowHtml = (m) => {
    const n = start(m);
    const place = headed ? "" : n >= 0 ? spotName(m.spots[n]) : m.pos;
    const small = [place, m.commit ? "" : m.classes[Math.max(0, n)] || m.classes[0], tag(m)].filter(Boolean).join(" · ");
    return `<tr class="dvw-r${m.portal ? " gone" : ""}"><td class="l dvw-who">${playerLink(m.id, who(m))}<small>${small}</small></td>${[0, 1, 2].map((i) => cell(m, i)).join("")}<td class="l dvw-go">${goes(m)}</td></tr>`;
  };
  const holes = w.spots.map((s) => ({ s, at: [0, 1, 2].filter((n) => s.names[n] === null) })).filter((h) => h.at.length);
  const holeHtml = (h) => `<tr class="dvw-r"><td class="l dvw-who low">Nobody <small>${esc(spotName(h.s.key))} in ${h.at.map(yy).join(", ")}</small></td>${[0, 1, 2].map((n) => `<td class="dvw-v low">${h.at.includes(n) ? "hole" : ""}</td>`).join("")}<td></td></tr>`;
  const body = headed
    ? roles.map((r) => {
        const mine = rows.filter((m) => sectionOf(m) === r.role);
        const hs = holes.filter((h) => h.s.role === r.role);
        if (!mine.length && !hs.length) return "";
        return `<tr class="group dvw-sec"><td colspan="5"><span class="dvw-k">${esc(r.role)}</span></td></tr>${mine.map(rowHtml).join("")}${hs.map(holeHtml).join("")}`;
      }).join("") + rows.filter((m) => !roles.some((r) => r.role === sectionOf(m))).map(rowHtml).join("")
    : rows.map(rowHtml).join("") + holes.map(holeHtml).join("");
  // Why it reads weak: each weak spot's first weak fall, in the map's own names.
  const why = [];
  for (const s of w.spots) {
    for (let n = 0; n < 3; n++) {
      const v = s.verdicts[n];
      if (!(v === "Hole" || v === "Thin") || (n > 0 && (DV_RANK[s.verdicts[n - 1]] ?? 2) <= DV_RANK[v])) continue;
      const nm = s.names[n], prev = n > 0 ? s.names[n - 1] : null;
      const key = spotName(s.key);
      if (!nm) why.push(`${yy(n)} ${key}: ${prev ? `nobody behind ${dvLast(prev)}` : "nobody plays here now"}.`);
      else why.push(`${yy(n)} ${key}: ${v.toLowerCase()}, ${dvLast(nm)} ${s.vals[n]}${prev && prev.id !== nm.id ? ` steps in for ${dvLast(prev)}` : ""}.`);
    }
  }
  const whyHtml = why.length ? `<div class="dvw-why"><span class="dvw-k low">Why it reads weak</span><p>${why.slice(0, 5).map(esc).join(" ")}${why.length > 5 ? ` ${why.length - 5} more in the Needs map.` : ""}</p></div>` : "";
  // The class plan and the portal's own numbers, where the page has them.
  const foot = [];
  const bp = d.board && d.board.class ? d.board.class.by_pos.filter((p) => grp[2].includes(p.pos)) : null;
  if (bp) {
    const sum = (k) => bp.reduce((a, p) => a + p[k], 0);
    const open = sum("open");
    const split = bp.length > 1 ? bp.filter((p) => p.open).map((p) => `${esc(p.pos)} ${p.open}`) : dvSplit(w.spots, open);
    foot.push(`Class plan for ${g}: chase ${sum("need")} · committed ${sum("committed") + sum("signed")} · <b>open ${open}</b>${split.length ? ` (${split.join(", ")})` : ""}`);
  }
  // On the portal page itself, the entrants at this group when the page is on it.
  const pp = DV.portalPage;
  if (S.route.screen === "portal_desk" && pp && pp.div === "ALL" && pp.pos === dvToPage("portal", { g, p: null, raw: null })) foot.push(`Entrants at ${g}: <b>${pp.shown}</b> · see them in the Entrants tab`);
  return `<div class="dvw-card"><div class="dvw-ch"><b>${esc(g)} · ${men.length} ${men.length === 1 ? "player" : "players"}</b><span class="${w.low ? "low" : ""}">${esc(w.text)}</span></div>
    ${stTable('class="dvw-t"', `<tr><th class="l">Depth by fall · bold starts</th>${[0, 1, 2].map((n) => `<th>${yy(n)}</th>`).join("")}<th class="l">If he goes</th></tr>`, body, { find: false })}
    ${more > 0 ? `<div class="dvw-more">+ ${more} more behind them</div>` : ""}${whyHtml}
    <div class="dvw-foot">${foot.map((f) => `<span>${f}</span>`).join("")}</div></div>`;
}
// A group's role sections in the Needs map's spot order, each with its
// spots and the short word the class plan uses.
function dvRoles(spots) {
  const out = [];
  for (const s of spots) {
    if (!s.role) continue;
    const r = out.find((q) => q.role === s.role);
    if (r) r.spots.push(s);
    else out.push({ role: s.role, short: s.role_short || s.role.toLowerCase(), spots: [s] });
  }
  return out;
}
// A position's open places by role: the roles that read weakest in the
// falls a recruit arrives in (next fall, then two falls out) first, one
// place a turn; with no weak role, a turn for each of a role's spots. "guard 1, center 1". Proposed, not confirmed.
function dvSplit(spots, open) {
  const roles = dvRoles(spots);
  if (roles.length < 2 || !open) return [];
  const worst = (r) => Math.min(...r.spots.flatMap((s) => [1, 2].map((n) => DV_RANK[s.verdicts[n]] ?? 2)));
  const order = [...roles].sort((a, b) => worst(a) - worst(b) || b.spots.length - a.spots.length);
  const weak = order.filter((r) => worst(r) <= 1);
  // No weak role: a turn for each of a role's spots (X and Z two, the slot one).
  const turn = weak.length ? weak : [...order].sort((a, b) => b.spots.length - a.spots.length).flatMap((r) => r.spots.map(() => r));
  const got = new Map();
  for (let i = 0; i < open; i++) {
    const r = turn[i % turn.length];
    got.set(r, (got.get(r) || 0) + 1);
  }
  return order.filter((r) => got.has(r)).map((r) => `${esc(r.short)} ${got.get(r)}`);
}
const dvLast = (m) => String(m.name).split(" ").slice(1).join(" ") || String(m.name);

// ---------- clicks ----------
// The weakest spot of a group, to open the Needs map on it.
function dvOpenNeeds(g) {
  const x = DV.data.needs, grp = dvGroupKey(g);
  if (x && grp) {
    let best = null;
    for (const s of x.spots.filter((q) => grp[2].includes(q.pos))) {
      for (let n = 0; n < 3; n++) {
        const r = DV_RANK[s.verdicts[n]] ?? 2;
        if (!best || r < best.r) best = { r, k: s.key, n };
      }
    }
    if (best) { keep("sbneeds", { k: "QB" }).k = best.k; keep("sbneedy", { y: 0 }).y = best.n; }
  }
  openBeside("needs", {});
}
function dvStep(n) {
  if (n === 1) return go("rostercount");
  if (n === 2 || n === 3) {
    const k = keep("fcp", { tab: "entrants", pos: "ALL", div: "ALL" });
    k.tab = n === 2 ? "roster" : "targets";
    // The portal opens on your roster the first time you visit; a step you pick is your choice of tab.
    k.seen = true;
    return S.route.screen === "portal_desk" ? render($(".view") ? $(".view").scrollTop : 0) : go("portal_desk");
  }
  return go("recruit_board", { tab: "board" });
}
document.addEventListener("click", (ev) => {
  const link = ev.target.closest && ev.target.closest(".dvw-card a[data-go]");
  if (link) { peekHide(); return; }
  const el = ev.target.closest && ev.target.closest("[data-dv]");
  if (!el) return;
  const d = el.dataset;
  peekHide();
  if (d.dv === "cell") {
    if (ev.shiftKey) return dvOpenNeeds(d.g);
    DV.sel = DV.sel.g === d.g && !DV.sel.p ? { g: "ALL", p: null, raw: null } : { g: d.g, p: null, raw: null };
    // On the board the position filter lives on the Full board tab.
    if (DV.sel.g !== "ALL" && S.route.screen === "recruit_board") keep("fcb", {}).tab = "board";
    render($(".view") ? $(".view").scrollTop : 0);
  } else if (d.dv === "step") dvStep(Number(d.n));
  else if (d.dv === "clear") {
    DV.sel = { g: "ALL", p: null, raw: null };
    render($(".view") ? $(".view").scrollTop : 0);
  }
});
// The pick the strip made, shown beside a page's own position filter.
function dvPickPill() {
  const s = DV.sel;
  if (s.g === "ALL") return "";
  const grp = dvGroupKey(s.g);
  return `<span class="dvw-pick">${esc(grp ? grp[1] : s.g)}${s.p ? ` · ${esc(s.p)}` : ""} (from the strip) <button type="button" data-dv="clear" aria-label="Clear the position pick">×</button></span>`;
}
