// Coach development (docs/design/coach-system-visualization-decisions.md),
// a tab of Your career (hosts.js): your ten attributes as one shape on the
// left, the one you picked on the right with the work that makes you
// better at it and what that work changes, and your archetype's two
// abilities under them. No overall score: the shape is you. The numbers
// and the rules are the engine's (`coach_dev`, `world::ten`).
//
// Gold is for the attribute you picked, today's shape and the one button
// that starts the work. Every class is cd- so the app's global names never
// restyle these.
"use strict";

const CD_ICON = {
  evaluation: '<circle cx="11" cy="11" r="6"/><path d="M15.5 15.5L20 20M8.5 11l2 2 3-3.5"/>',
  relationships: '<circle cx="9" cy="9" r="3"/><path d="M3.5 19c.5-3.5 2.7-5 5.5-5s5 1.5 5.5 5M15 6.500a3 3 0 0 1 0 5.500M17 14.500c2 .600 3.2 2 3.5 4.5"/>',
  negotiation: '<path d="M4 6h16v10h-9l-4 3v-3H4zM8 10h8M8 13h5"/>',
  development: '<path d="M5 19V13M10 19V9M15 19v-7M20 19V5M4 9l5-5 4 3 6-5"/>',
  leadership: '<path d="M4 10v4h3l8 4V6l-8 4zM18.5 9.500a4 4 0 0 1 0 5"/>',
  scheme: '<circle cx="6" cy="18" r="2"/><path d="M16 4l4 4M20 4l-4 4M8 17c5-1 2-9 8-8"/>',
  preparation: '<rect x="5" y="4" width="14" height="17" rx="2"/><path d="M9 4V2.500h6V4M9 10h6M9 14h6"/>',
  adjustments: '<path d="M4 8h11l-3-3M20 16H9l3 3"/>',
  game_management: '<circle cx="12" cy="13" r="7.5"/><path d="M12 9v4l2.5 2M10 2.500h4"/>',
  discipline: '<path d="M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6zM9 12l2 2 4-4"/>',
};
const cdIcon = (k) => `<svg class="cd-ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${CD_ICON[k] || ""}</svg>`;

// The chart: ten axes from 0 to 20, always in the same places. `series` is
// drawn in order, each {k: "start" | "season" | "now", v: [ten]}; `sel` is
// the picked attribute (null on a page where nothing is picked).
const CD_BOX = { w: 640, h: 500, x: 320, y: 254, r: 178 };
const cdAt = (i, n, v) => {
  const a = -Math.PI / 2 + (i / n) * 2 * Math.PI, r = (Math.max(0, Math.min(20, v)) / 20) * CD_BOX.r;
  return [CD_BOX.x + r * Math.cos(a), CD_BOX.y + r * Math.sin(a)];
};
const cdPoints = (v) => v.map((x, i) => cdAt(i, v.length, x).map((n) => n.toFixed(1)).join(",")).join(" ");
function cdRadar(attrs, series, sel) {
  const n = attrs.length;
  const web = [5, 10, 15, 20].map((v) => `<polygon class="cd-web${v === 10 ? " mid" : ""}" points="${cdPoints(Array(n).fill(v))}"/>`).join("");
  const axes = attrs.map((a, i) => {
    const [x, y] = cdAt(i, n, 20);
    return `<line class="cd-axis${a.key === sel ? " on" : ""}" x1="${CD_BOX.x}" y1="${CD_BOX.y}" x2="${x.toFixed(1)}" y2="${y.toFixed(1)}"/>`;
  }).join("");
  const shapes = series.map((s) => `<polygon class="cd-shape ${s.k}" points="${cdPoints(s.v)}"/>`).join("");
  const last = series[series.length - 1];
  const dots = last.v.map((v, i) => {
    const [x, y] = cdAt(i, n, v).map((q) => q.toFixed(1));
    const on = attrs[i].key === sel;
    return `${on ? `<circle class="cd-halo" cx="${x}" cy="${y}" r="13"/>` : ""}<circle class="cd-dot ${last.k}${on ? " on" : ""}" data-i="${i}" cx="${x}" cy="${y}" r="${on ? 6 : 4}"/>`;
  }).join("");
  const labels = attrs.map((a, i) => {
    const [x, y] = cdAt(i, n, 23);
    const side = Math.abs(x - CD_BOX.x) < 20 ? "mid" : x < CD_BOX.x ? "left" : "right";
    const at = `left:${((x / CD_BOX.w) * 100).toFixed(2)}%;top:${((y / CD_BOX.h) * 100).toFixed(2)}%`;
    const text = `${cdIcon(a.key)}<span>${esc(a.name)}</span><b>${Math.floor(last.v[i] + 1e-6)}</b>`;
    return sel == null
      ? `<span class="cd-lab ${side}" style="${at}">${text}</span>`
      : `<button type="button" class="cd-lab ${side}${a.key === sel ? " on" : ""}" style="${at}" data-act="cdpick" data-k="${a.key}" aria-pressed="${a.key === sel}">${text}</button>`;
  }).join("");
  const words = attrs.map((a, i) => `${a.name} ${Math.floor(last.v[i] + 1e-6)}`).join(", ");
  return `<div class="cd-radar"><svg viewBox="0 0 ${CD_BOX.w} ${CD_BOX.h}" role="img" aria-label="${esc(words)}">${web}${axes}${shapes}${dots}</svg>${labels}</div>`;
}

const CD_VIEWS = [["start", "Day one"], ["season", "Season start"], ["now", "Today"]];

// The strip under an attribute's name: day one, the season's start, today
// and the forecast. Forty thin segments, half a point each; none of them is
// a level or an unlock.
function cdStrip(a, to) {
  const at = (v) => `${((Math.max(0, Math.min(20, v)) / 20) * 100).toFixed(2)}%`;
  const seg = Array.from({ length: 40 }, (_, i) => {
    const v = i / 2 + 0.25;
    return `<i class="${v < a.start && v < a.now ? "one" : v < a.now ? "got" : ""}"></i>`;
  }).join("");
  const more = to > a.now ? `<span class="cd-more" style="left:${at(a.now)};width:calc(${at(to)} - ${at(a.now)})"></span>` : "";
  return `<div class="cd-strip" role="img" aria-label="${esc(`${a.name}: day one ${a.start}, season start ${a.season}, today ${a.now} of 20`)}">${seg}${more}<span class="cd-sea" style="left:${at(a.season)}"></span><span class="cd-now" style="left:${at(a.now)}"></span></div>
    <div class="cd-key"><span><i class="one"></i>Day one <b>${a.start.toFixed(1)}</b></span><span><i class="sea"></i>Season start <b>${a.season.toFixed(1)}</b></span><span><i class="now"></i>Today <b>${a.now.toFixed(2)}</b></span></div>`;
}

const cdTimes = (d) => `${esc(d.text)}${d.times > 1 ? ` <small>${d.times} times</small>` : ""}`;

// What the work changes, in one comparison.
function cdEffect(a, from, to, head, tail, chip) {
  return `<div class="cd-eff"><div class="cd-eh"><b>Practical effect</b><small>Same situation</small></div><p>${esc(a.situation)}</p>
    <div class="cd-cmp"><div><small>${head}</small><b>${esc(from)}</b></div><i aria-hidden="true">→</i><div class="to"><small>${tail}</small><b>${esc(to)}</b></div><span class="cd-chip">${esc(chip)}</span></div>
    <p class="cd-whyit">${esc(a.why)}</p></div>`;
}

function cdPanel(x, a, K) {
  const ahead = a.ahead.find((w) => w.name === K.ahead) || a.ahead[1];
  const L = a.learned;
  const learned = K.side === "learned";
  const same = `<p class="cd-same"><svg viewBox="0 0 10 12" aria-hidden="true"><rect x="1" y="5" width="8" height="6.5" rx="1.2"/><path d="M3 5V3.6a2 2 0 0 1 4 0V5" fill="none" stroke-width="1.4"/></svg>${esc(a.same)}</p>`;
  const waits = a.waits ? `<p class="cd-waits">${esc(a.waits)}</p>` : "";
  let body;
  if (learned) {
    const did = L.did.length
      ? `<ul class="cd-did">${L.did.map((d) => `<li>${cdTimes(d)}</li>`).join("")}</ul>`
      : `<p>You did none of this work yourself in the last four weeks. What you see is what the job teaches everybody.</p>`;
    const flat = L.step === "No change yet";
    body = `<div class="cd-sec"><h3>What you learned <small>the last four weeks</small></h3></div>${did}
      ${cdEffect(a, L.says_from, a.says, "Before", "Now", L.step)}
      ${flat ? '<p class="cd-waits">No change you can measure yet. Small steps add up: the strip above shows them.</p>' : ""}
      ${L.now.length ? `<p class="cd-week">This week so far: ${L.now.map(cdTimes).join(", ")}. It counts on Monday.</p>` : ""}
      <button type="button" class="st-btn cd-go" data-act="cdside" data-v="plan">Plan next session <span aria-hidden="true">→</span></button>${same}`;
  } else {
    const menu = stMenu('class="small" data-act="cdahead" aria-label="How far ahead"', a.ahead.map((w) => [w.name, w.name]), ahead.name);
    const go = a.go
      ? `<button type="button" class="st-btn cd-go" data-go="${esc(a.go.screen)}">${esc(a.go.text)} <span aria-hidden="true">→</span></button>`
      : '<p class="cd-waits">This work opens with your next job.</p>';
    body = `<div class="cd-sec"><h3>How to improve</h3>${menu}</div><p>${esc(a.work)}</p>
      ${cdEffect(a, a.says, ahead.says, "Now", "After the work", ahead.step)}
      ${waits}${go}${same}
      <p class="cd-note">The estimate is for weeks in which half of your work goes here. A week is too short to grow all ten at once.</p>`;
  }
  const i = x.ten.indexOf(a), n = x.ten.length;
  const near = (d) => x.ten[(i + d + n) % n];
  const step = (d, t) => `<button type="button" class="cd-step" data-act="cdpick" data-k="${near(d).key}" aria-label="${esc(`${t}: ${near(d).name}`)}">${d < 0 ? "‹" : "›"}</button>`;
  return `<section class="cd-one" id="cd-one"><div class="cd-top">${step(-1, "Previous")}${step(1, "Next")}</div>
    <span class="cd-kick">Coach development</span><h2>${esc(a.name)}</h2><p class="cd-mast">${esc(a.mastery)}</p>
    ${cdStrip(a, learned ? a.now : ahead.to)}
    ${stSwitch('class="small cd-side" aria-label="Show"', [["plan", "What to do next"], ["learned", "What you learned"]], learned ? "learned" : "plan", { act: "cdside" })}
    ${body}
    <button type="button" class="st-btn small glass cd-other" data-act="cdchart">Choose another attribute</button></section>`;
}

// An ability: what it does today, and what makes it better.
function cdGift(g, level) {
  const nfl = level === "nfl";
  const steps = g.steps.map((s, i) => {
    const have = i <= g.up, next = i === g.up + 1;
    const how = nfl ? s.earn_nfl : s.earn_college;
    const bar = next && g.next ? `<span class="cd-prog"><i style="width:${Math.min(100, (g.next.have / g.next.of) * 100).toFixed(0)}%"></i></span><small>${g.next.have} of ${g.next.of}</small>` : "";
    return `<div class="cd-gs${have ? " have" : next ? " next" : ""}"><small>${i === 0 ? "From day one" : have ? "Earned" : "Next"}</small><p>${esc(nfl ? s.nfl : s.college)}</p>${i && !have ? `<p class="cd-how">${esc(how)}</p>` : ""}${bar ? `<div class="cd-pr">${bar}</div>` : ""}</div>`;
  }).join("");
  const men = g.men.length
    ? `<div class="cd-men"><small>Who it won you</small>${g.men.map((m) => `<span>${playerLink(m.id, m.name)} <small>${esc(m.pos)}${m.star ? " · star" : ""}</small></span>`).join("")}</div>`
    : "";
  return `<article class="cd-gift"><h3>${esc(g.name)}</h3><p>${esc(g.line)}</p><div class="cd-gss">${steps}</div>${men}</article>`;
}

function cdArchetype(x) {
  const a = x.archetype;
  if (!a) {
    const rows = x.choices.map((c) => `<article class="cd-gift cd-pick"><span class="cd-kick">Archetype</span><h3>${esc(c.name)}</h3><p>${esc(c.line)}</p>
      <div class="cd-gss two">${c.gifts.map((g) => `<div class="cd-gs have"><small>${esc(g.name)}</small><p>${esc(g.line)}</p></div>`).join("")}</div>
      <button type="button" class="st-btn cd-go" data-act="cdarch" data-k="${c.key}" data-name="${esc(c.name)}">Become a ${esc(c.name)}</button></article>`).join("");
    return `<section class="panel cd-arch"><h2>Pick your archetype <small>once, for this career</small></h2><p class="cd-lede">An archetype has two abilities no other coach can learn. Your ten attributes stay as they are. More archetypes come later.</p>${rows}</section>`;
  }
  return `<section class="panel cd-arch"><h2>${esc(a.name)} <small>your archetype</small></h2><p class="cd-lede">${esc(a.line)}</p>
    ${a.waits ? `<p class="cd-waits">${esc(a.waits)}</p>` : ""}${a.spot ? `<p class="cd-lede">Your yes on the spot this season: ${playerLink(a.spot.id, a.spot.name)}.</p>` : ""}
    <div class="cd-gifts">${a.gifts.map((g) => cdGift(g, x.level)).join("")}</div></section>`;
}

function cdWeek(x) {
  const w = x.last_week;
  const now = x.this_week.length
    ? `<ul class="cd-did">${x.this_week.slice().sort((a, b) => b.times - a.times).map((d) => `<li>${cdTimes(d)} <small>· ${esc(d.name)}</small></li>`).join("")}</ul>`
    : "<p>Nothing yet. What you do yourself this week counts on Monday; what your staff does for you teaches you a little of everything.</p>";
  const last = w ? `<p class="cd-lede">Last week taught you most in ${w.most.map((m) => `<button type="button" class="cd-link" data-act="cdpick" data-k="${m.key}">${esc(m.name)}</button> (+${m.gain.toFixed(2)})`).join(", ")}.</p>` : "";
  return `<section class="panel cd-wk"><h2>This week's work <small>what you did yourself</small></h2>${now}${last}</section>`;
}

screens.coachdev = async () => {
  const x = await api("coach_dev");
  title("Coach development");
  if (!x) return `<div class="pad">${pageHead({ title: "Coach development" })}${stEmpty("", "No career yet.", "Your ten attributes start with your first job.")}</div>`;
  const K = keep("coachdev", { sel: null, view: "now", ahead: "4 weeks", side: "plan" });
  const a = x.ten.find((t) => t.key === K.sel) || x.ten[0];
  const v = (k) => x.ten.map((t) => t[k]);
  const all = { start: { k: "start", v: v("start") }, season: { k: "season", v: v("season") }, now: { k: "now", v: v("now") } };
  const series = K.view === "start" ? [all.start] : K.view === "season" ? [all.start, all.season] : [all.start, all.season, all.now];
  CD_GROW.x = { start: v("start"), season: v("season"), now: v("now") };
  const who = x.photo ? `<img class="cd-photo" src="${esc(x.photo)}" alt="">` : `<span class="cd-ini" aria-hidden="true">${esc(x.initials)}</span>`;
  const day = K.view === "start" ? x.days.start : K.view === "season" ? (x.days.season ? `The start of ${x.days.season}` : x.days.start) : x.days.today;
  const past = K.view === "now" ? "" : '<button type="button" class="cd-link" data-act="cdview" data-v="now">Back to today</button>';
  return `<div class="pad cd">
    <div class="cd-main"><section class="cd-you" id="cd-chart"><header>${who}<div><span class="cd-kick">${esc(x.title || "Your career")}</span><h1>${esc(x.name)}</h1><p>${esc(x.archetype ? x.archetype.name : "No archetype yet")} · ${esc(day)}</p></div></header>
      ${cdRadar(x.ten, series, a.key)}
      <div class="cd-leg" aria-hidden="true"><span class="now">Today</span><span class="season">Season start</span><span class="start">Day one</span></div>
      <footer>${stSwitch('class="small" aria-label="Which day"', CD_VIEWS, K.view, { act: "cdview" })}${past}<button type="button" class="cd-watch" data-act="cdwatch"><i aria-hidden="true"></i>Watch growth</button></footer></section>
    ${cdPanel(x, a, K)}</div>
    ${cdArchetype(x)}${cdWeek(x)}</div>`;
};
GOTO.coachdev = () => [["Film room", "film"], ["People", "people"], ["Training", "training"], ["Playbook", "plans"]];

// Watch growth: today's shape grows from day one through the season's start
// and comes back to today. Without motion (the system's setting) it stays.
const CD_GROW = { x: null, run: 0 };
function cdWatch() {
  const g = CD_GROW.x, box = document.querySelector(".view .cd-radar svg");
  const shape = box && box.querySelector(".cd-shape.now");
  if (!g || !shape || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const run = ++CD_GROW.run, t0 = performance.now(), LEG = 1100;
  const dots = [...box.querySelectorAll(".cd-dot")], halo = box.querySelector(".cd-halo"), on = box.querySelector(".cd-dot.on");
  const ease = (t) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2);
  const frame = (t) => {
    if (run !== CD_GROW.run || !shape.isConnected) return;
    const at = Math.min(2, (t - t0) / LEG);
    const [from, to] = at < 1 ? [g.start, g.season] : [g.season, g.now];
    const e = ease(at < 1 ? at : at - 1);
    const v = from.map((f, i) => f + (to[i] - f) * e);
    shape.setAttribute("points", cdPoints(v));
    for (const d of dots) {
      const [x, y] = cdAt(Number(d.dataset.i), v.length, v[Number(d.dataset.i)]);
      d.setAttribute("cx", x.toFixed(1)); d.setAttribute("cy", y.toFixed(1));
    }
    if (halo && on) { halo.setAttribute("cx", on.getAttribute("cx")); halo.setAttribute("cy", on.getAttribute("cy")); }
    if (at < 2) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}

const cdNarrow = () => matchMedia("(max-width: 900px)").matches;
document.addEventListener("change", (ev) => {
  const t = ev.target;
  if (t.dataset && t.dataset.act === "cdahead") { keep("coachdev", {}).ahead = t.value; refresh(t); }
});
Object.assign(CORE_MORE, {
  cdpick: async (el) => {
    keep("coachdev", {}).sel = el.dataset.k;
    await refresh(el);
    if (cdNarrow()) document.querySelector("#cd-one")?.scrollIntoView({ block: "start" });
  },
  cdview: (el) => { keep("coachdev", {}).view = el.dataset.v; refresh(el); },
  cdside: (el) => { keep("coachdev", {}).side = el.dataset.v; refresh(el); },
  cdchart: () => document.querySelector("#cd-chart")?.scrollIntoView({ behavior: "smooth", block: "start" }),
  cdwatch: async (el) => {
    const K = keep("coachdev", {});
    if (K.view !== "now") { K.view = "now"; await refresh(el); }
    cdWatch();
  },
  cdarch: async (el) => {
    if (!(await sure(`Become a ${el.dataset.name}?`, "You pick an archetype once in a career. Your ten attributes stay as they are.", `Become a ${el.dataset.name}`))) return;
    try { const r = await api("coach_archetype", { key: el.dataset.k }); toast(r.text); refresh(el); } catch (e) { toast(e.message || String(e)); }
  },
  // The game asks first, with what it uses up.
  cdspot: (el) => moveDo("coach_spot", { id: +el.dataset.id }),
});

// What your archetype does with one man, for his file (`lane_coach::on_him`):
// a line an ability, and the yes on the spot when he can give it.
function cdOnHim(h, id) {
  if (!h) return "";
  const spot = h.spot ? `<div class="cd-spot"><button class="st-btn small primary" data-act="cdspot" data-id="${id}" title="Once a season a man says yes to you on the spot">Get his yes today</button></div>` : "";
  return `<div class="cd-him"><div class="cd-him-h"><span class="st-label">Your archetype</span>${linkTo("coachdev", {}, esc(h.name || "Coach development"))}</div>${h.lines.map((l) => `<p>${esc(l)}</p>`).join("")}${spot}</div>`;
}
