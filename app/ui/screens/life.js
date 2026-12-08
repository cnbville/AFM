// The You page (coach life lane CS1, docs/design/coach-life.md, item 9):
// you as a person, a tab of Your career (hosts.js). Your three readings as
// bars (you know yourself: words and a bar, no number), your nights this
// week with tonight and your staff's offer to take it, your weeks as they
// turned (one small line a reading on one time axis, the table beside),
// your people as cards in words (you read them, you don't see their
// numbers), what's coming, your health, your family in the program and
// your life as a timeline. Home's strip (lifeStrip): your energy and your
// next night at home.
//
// Press Box: raised panels, hairlines, monochrome bars and lines; gold only
// for tonight (yours, now); amber (--live) only for a reading that is low.
// The look is Claude's, proposed, not confirmed. Every class is lf- so the
// app's global names never restyle these.
"use strict";

// A night's short name for the week's cells; its long words are the
// cell's title and the strip's.
const LF_NIGHT = { home: "Home", freed: "Home", off: "Off", resting: "Resting", between: "Home", office: "Office", road: "Road", team: "Team", game: "Game", date: "Out" };

// A reading's bar: monochrome, amber when it reads low. The words beside
// it carry what it says; the bar is the shape of it.
function lfBar(v, low) {
  const pct = Math.round(Math.max(0, Math.min(1, Number(v) || 0)) * 100);
  return `<span class="lf-bar${low ? " low" : ""}" aria-hidden="true"><i style="width:${pct}%"></i></span>`;
}

function lfReadings(r) {
  if (!r) return stEmpty("", "Your readings start with your first evening in the job.", "Stress, energy and home move with each week.");
  return `<div class="lf-reads">${r.map((x) => `<div class="lf-read${x.low ? " low" : ""}">
    <div class="lf-rh"><span class="st-label">${esc(x.name)}</span><span class="lf-toward">${esc(x.toward)}</span></div>
    <b class="lf-words">${esc(x.words)}</b>${lfBar(x.v, x.low)}<p class="lf-why">${rich(x.why)}</p></div>`).join("")}</div>`;
}

// This week's nights, Monday to Sunday: the ones gone dimmed, tonight in
// gold, the ones to come as the week stands. A night at home is a filled
// mark, a night away an open one.
function lfWeek(x) {
  const w = x.week;
  if (!w) return stEmpty("", "Your week starts with your first evening in the job.");
  const cells = w.days.map((d) => `<div class="lf-day${d.home ? " home" : ""}${d.past ? " past" : ""}${d.today ? " now" : ""}" title="${esc(d.words)}"><small>${esc(d.day)}</small><small>${esc(d.date)}</small><b>${esc(LF_NIGHT[d.key] || d.words)}</b><i aria-hidden="true"></i></div>`).join("");
  const n = (k, one, many) => `${k} ${k === 1 ? one : many}`;
  const need = w.need != null ? ` · home needs ${w.need}` : "";
  const line = `${w.hours} hours in the building · ${n(w.late, "late night", "late nights")} · ${n(w.at_home, "night", "nights")} at home${need}`;
  const t = x.tonight;
  const act = t && t.free
    ? `<div class="lf-tonight"><button type="button" class="st-btn small primary" data-act="lfhome">Go home tonight</button><small>${esc(t.cost)}</small></div>`
    : t ? `<div class="lf-tonight"><span>Tonight: <b>${esc(t.words)}</b></span></div>` : "";
  const next = x.next_home ? `<p class="lf-line">Next night at home: <b>${esc(x.next_home.when)}</b></p>` : "";
  return `<div class="lf-week">${cells}</div><p class="lf-line">${esc(line)}</p>${next}${act}`;
}

// Your weeks as they turned: one line a reading, on one time axis and one
// 0-to-1 scale each, the newest week's dot at the end; a crosshair and a
// tip on every week, and the same weeks as a table.
const LF_TIPS = {};
let lfSeq = 0;
function lfChart(weeks, low) {
  const n = weeks.length;
  const W = 600, L = 64, R = 10, top = 6, row = 46, gap = 16, xh = 20;
  const rows = [["stress", "Stress"], ["energy", "Energy"], ["home", "Home"]];
  const H = top + rows.length * row + (rows.length - 1) * gap + xh;
  const X = (i) => (n === 1 ? (L + W - R) / 2 : L + (i / (n - 1)) * (W - L - R));
  const body = rows.map(([k, name], r) => {
    const y0 = top + r * (row + gap);
    const Y = (v) => y0 + (1 - Math.max(0, Math.min(1, Number(v) || 0))) * row;
    const pts = weeks.map((w, i) => `${X(i).toFixed(1)},${Y(w[k]).toFixed(1)}`);
    const floor = (y0 + row).toFixed(1);
    const area = n > 1 ? `<path class="lf-area" d="M${X(0).toFixed(1)},${floor}L${pts.join("L")}L${X(n - 1).toFixed(1)},${floor}Z"/>` : "";
    const end = `<circle class="lf-end${low[k] ? " low" : ""}" cx="${X(n - 1).toFixed(1)}" cy="${Y(weeks[n - 1][k]).toFixed(1)}" r="4"/>`;
    return `<line class="lf-base" x1="${L}" x2="${W - R}" y1="${floor}" y2="${floor}"/><text class="lf-cl" x="0" y="${(y0 + row / 2 + 4).toFixed(1)}">${name}</text>${area}${n > 1 ? `<polyline class="lf-ln" points="${pts.join(" ")}"/>` : ""}${end}`;
  }).join("");
  const at = [0, Math.floor((n - 1) / 2), n - 1].filter((v, i, a) => a.indexOf(v) === i);
  const xl = at.map((i) => `<text class="lf-xl${i === n - 1 && n > 1 ? " last" : i === 0 && n > 1 ? " first" : ""}" x="${X(i).toFixed(1)}" y="${H - 4}">${esc(i === n - 1 ? weeks[i].short : weeks[i].week)}</text>`).join("");
  const id = "lfc" + ++lfSeq;
  LF_TIPS[id] = weeks.map((w) => `<b>Week of ${esc(w.week)}</b><span>Stress: ${esc(w.stress_words)}</span><span>Energy: ${esc(w.energy_words)}</span><span>Home: ${esc(w.home_words)}</span><small>${w.hours} hours · ${w.late} late · ${w.at_home} at home${w.road ? ` · ${w.road} on the road` : ""}</small>`);
  const bottom = top + rows.length * row + (rows.length - 1) * gap;
  const hits = weeks.map((w, i) => {
    const a = i === 0 ? L : (X(i - 1) + X(i)) / 2, b = i === n - 1 ? W - R : (X(i) + X(i + 1)) / 2;
    return `<rect class="lf-hit" data-c="${id}" data-i="${i}" data-x="${X(i).toFixed(1)}" x="${a.toFixed(1)}" y="${top}" width="${Math.max(1, b - a).toFixed(1)}" height="${bottom - top}"/>`;
  }).join("");
  return `<div class="lf-chart" id="${id}"><svg viewBox="0 0 ${W} ${H}" role="img" aria-label="Your stress, energy and home over the last ${n} week${n === 1 ? "" : "s"}">${body}${xl}<line class="lf-cross" x1="0" x2="0" y1="${top}" y2="${bottom}" visibility="hidden"/>${hits}</svg><div class="lf-tip" hidden></div></div>`;
}
document.addEventListener("mouseover", (ev) => {
  const t = ev.target;
  if (!t.classList || !t.classList.contains("lf-hit")) return;
  const box = document.getElementById(t.dataset.c);
  const html = box && (LF_TIPS[t.dataset.c] || [])[Number(t.dataset.i)];
  if (!html) return;
  const tip = box.querySelector(".lf-tip"), cross = box.querySelector(".lf-cross");
  const x = Number(t.dataset.x);
  cross.setAttribute("x1", x); cross.setAttribute("x2", x); cross.setAttribute("visibility", "visible");
  tip.innerHTML = html;
  tip.hidden = false;
  const vb = box.querySelector("svg").viewBox.baseVal.width || 600;
  const left = (x / vb) * box.clientWidth;
  tip.style.left = `${Math.min(Math.max(8, left + 12), box.clientWidth - tip.offsetWidth - 8)}px`;
});
document.addEventListener("mouseout", (ev) => {
  const t = ev.target;
  if (!t.classList || !t.classList.contains("lf-hit")) return;
  const box = document.getElementById(t.dataset.c);
  if (!box || (ev.relatedTarget && ev.relatedTarget.classList && ev.relatedTarget.classList.contains("lf-hit"))) return;
  box.querySelector(".lf-tip").hidden = true;
  box.querySelector(".lf-cross").setAttribute("visibility", "hidden");
});

function lfWeeksTable(weeks) {
  const head = "<tr><th class=\"l\">Week</th><th class=\"l\">Stress</th><th class=\"l\">Energy</th><th class=\"l\">Home</th><th>Hours</th><th>Late</th><th>At home</th><th>Road</th><th>Team</th></tr>";
  const body = weeks.slice().reverse().map((w) => `<tr><td class="l">${esc(w.week)}</td><td class="l">${esc(w.stress_words)}</td><td class="l">${esc(w.energy_words)}</td><td class="l">${esc(w.home_words)}</td><td class="num">${w.hours}</td><td class="num">${w.late}</td><td class="num">${w.at_home}</td><td class="num">${w.road}</td><td class="num">${w.team}</td></tr>`).join("");
  return stTable('class="plain" data-key="lfweeks"', head, body, { text: true, noun: ["week", "weeks"], find: false, cols: false, pin: 1 });
}

function lfWeeks(x, view) {
  const weeks = x.weeks || [];
  if (!weeks.length) return stEmpty("", "No week has turned yet.", "Each Sunday night the week is kept here.");
  const low = {};
  for (const r of x.readings || []) low[r.k] = r.low;
  return view === "table" ? lfWeeksTable(weeks) : lfChart(weeks, low);
}

// Your people as cards, in words.
function lfCard(c) {
  const head = `<div class="lf-ch"><span class="st-label">${esc(c.who)}</span>${c.name ? `<b>${rich(c.name)}${c.age != null ? `<small>, ${c.age}</small>` : ""}</b>` : ""}</div>`;
  if (c.list) {
    return `<article class="lf-card">${head}<div class="lf-list">${c.list.map((e) => `<div class="lf-li${e.alive === false ? " gone" : ""}"><small>${esc(e.who)}</small><b>${esc(e.name)}</b><span>${rich(e.line)}</span></div>`).join("")}</div></article>`;
  }
  const lines = (c.lines || []).map((l) => `<p>${rich(l)}</p>`).join("");
  const rem = c.remembers && c.remembers.length
    ? `<div class="lf-rem"><span class="st-label">What ${esc(c.her)} remembers lately</span>${c.remembers.map((m) => `<div class="lf-ri"><small>${esc(m.date)}</small><span>${esc(m.text)}</span></div>`).join("")}</div>`
    : "";
  return `<article class="lf-card${c.kind === "partner" ? " lf-partner" : ""}">${head}<div class="lf-lines">${lines}</div>${rem}</article>`;
}

function lfPeople(p) {
  if (!p || !p.cards.length) return stEmpty("", "Nobody in your life yet.", "The people you meet, and the ones you came with, show here.");
  return `<div class="lf-cards">${p.cards.map(lfCard).join("")}</div>`;
}

function lfComing(rows) {
  if (!rows.length) return stEmpty('class="small"', "Nothing on the calendar at home.");
  return `<div class="lf-rows">${rows.map((r) => `<div class="lf-row"><span class="lf-when"><b>${r.in === 0 ? "Today" : r.in === 1 ? "Tomorrow" : `In ${r.in} days`}</b><small>${esc(r.date)}</small></span><span>${esc(r.text)}</span></div>`).join("")}</div>`;
}

function lfHealth(x) {
  const rows = x.health || [];
  const list = rows.length
    ? `<div class="lf-rows">${rows.map((e) => `<div class="lf-row"><span class="lf-when"><small>${esc(e.date)}</small></span><span>${esc(e.what)}${e.answer ? `<br><small class="lf-dim">${esc(e.answer)}</small>` : ""}</span></div>`).join("")}</div>`
    : stEmpty('class="small"', "A clean bill of health.", "Long weeks and a hard season build toward a scare; nights at home bring you back.");
  return list;
}

function lfProgram(p) {
  if (!p) return "";
  const lines = [p.circle, p.table, p.son].filter(Boolean).map((t) => `<p>${rich(t)}</p>`).join("");
  const dinners = p.dinners.length
    ? `<div class="lf-rows"><span class="st-label">Official visits' dinners at your house</span>${p.dinners.map((d) => `<div class="lf-row"><span class="lf-when"><small>${esc(d.date)}</small></span><span>${rich(d.who)} <small class="lf-dim">· ${esc(d.how)}</small></span></div>`).join("")}</div>`
    : "";
  return `<section class="panel lf-p"><h2>Your family in the program</h2><div class="lf-lines">${lines}</div>${dinners}</section>`;
}

function lfTimeline(years) {
  if (!years.length) return stEmpty("", "Your story starts here.", "Moves, weddings, births and losses are kept as they happen.");
  return `<div class="lf-years">${years.map((y) => `<div class="lf-year"><div class="lf-yh"><b>${y.year}</b>${y.job ? `<span>${rich(y.job)}</span>` : ""}</div>${y.rows.map((r) => `<div class="lf-ti ${esc(r.kind)}"><small>${esc(r.date)}</small><span>${rich(r.text)}</span></div>`).join("")}</div>`).join("")}</div>`;
}

screens.life = async () => {
  const x = await api("life_page");
  title("Your life");
  if (!x) return `<div class="pad">${pageHead({ title: "Your life" })}${stEmpty("", "No career yet.", "Your life starts with your first job.")}</div>`;
  const K = keep("life", { view: "lines" });
  const sub = [x.age, x.status, x.town].filter((v) => v != null && v !== "").join(" · ");
  const out = x.out ? `<div class="panel lf-out" role="status">${rich(x.out.text)}</div>` : "";
  const view = stSwitch('class="small" aria-label="Show your weeks as"', [["lines", "Lines"], ["table", "Table"]], K.view, { act: "lfview" });
  return `<div class="pad lf">
    ${pageHead({ kicker: esc(x.title || "Your life"), title: esc(x.name), sub: esc(sub), goto: gotoFor("life") })}
    ${out}
    <section class="panel lf-p"><h2>How you are <small>you know yourself</small></h2>${lfReadings(x.readings)}</section>
    <div class="lf-two">
      <section class="panel lf-p"><h2>This week <small>your evenings</small></h2>${lfWeek(x)}</section>
      <section class="panel lf-p"><div class="lf-ph"><h2>Your weeks <small>the last year, as each Sunday left you</small></h2>${(x.weeks || []).length ? view : ""}</div>${lfWeeks(x, K.view)}</section>
    </div>
    <section class="panel lf-p"><h2>Your people <small>${esc((x.people && x.people.status) || "")}</small></h2>${lfPeople(x.people)}</section>
    <div class="lf-three">
      <section class="panel lf-p"><h2>Coming up</h2>${lfComing(x.coming || [])}</section>
      <section class="panel lf-p"><h2>Your health</h2>${lfHealth(x)}</section>
      ${lfProgram(x.program)}
    </div>
    <section class="panel lf-p"><h2>Your life <small>newest first</small></h2>${lfTimeline(x.timeline || [])}</section>
  </div>`;
};
GOTO.life = () => [["Calendar", "calendar"], ["Your people's mail", "inbox", { key: "Your people" }], ["Job market", "market"]];

// Home's strip: your energy, tonight, your next night at home and the way
// to send yourself home tonight; the page a click away.
function lifeStrip(s) {
  if (!s) return "";
  const btn = s.free ? '<button type="button" class="st-btn small glass" data-act="lfhome">Go home tonight</button>' : "";
  const out = s.out ? `<span class="lf-sd lf-sout">${rich(s.out.text)}</span>` : "";
  return `<section class="panel lf-strip" aria-label="You">
    <span class="lf-se"><small>Energy</small><b class="${s.low ? "lf-low" : ""}">${esc(s.energy_words)}</b>${lfBar(s.energy, s.low)}</span>
    <span class="lf-sd"><small>Tonight</small><b>${esc(s.tonight.words)}</b></span>
    <span class="lf-sd"><small>Next night at home</small><b>${esc(s.next_home ? s.next_home.when : "")}</b></span>
    ${out}<span class="lf-sgap"></span>${btn}${linkTo("life", {}, "Your life ›", "link")}</section>`;
}

Object.assign(CORE_MORE, {
  // Your staff takes tonight's work: you go home (lane CL1's command).
  lfhome: async (el) => {
    try {
      const r = await api("home_tonight");
      toast(r.text);
      refresh(el);
    } catch (e) { toast(e.message || String(e)); }
  },
  lfview: (el) => { keep("life", {}).view = el.dataset.v; refresh(el); },
});
