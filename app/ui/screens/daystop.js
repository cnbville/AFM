// The section stop's card (the six-part day, docs/design/day-sections.md
// topic 5; layout B, agreed 2026-11-05): each Continue stops at a section's
// first minute (5 AM, 8 AM, 1 PM, 4 PM, 7 PM, 10 PM, your local time) or at
// a live moment inside it. The card drops in under the top bar's date, over
// the screen you are on: what came since the last stop, what you're doing
// now and what's due before the next stop. A click anywhere closes it.
// Continue's second gear, Next for you (lane T2), stands at the first stop
// where something is yours and the card says what; a stop with nothing of
// yours says so and names the next thing that is (`dsYours`).
// Each stop is a place in your building (mentoring day lane CD3,
// docs/design/coach-day.md): where you are, who is around and what they
// noticed about your men, each with a check-in (`dsHere`). A coach calling
// you back who is on the line now has his button (`dsCaller`). The date in the
// top bar opens a closed card again while the clock stands at its stop.
"use strict";

// The six sections of your day, by the hour each starts.
const DS_SECTIONS = [5, 8, 13, 16, 19, 22].map((h) => clockText(h * 60));
const DS_X = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>';

function dsRail(c) {
  const at = c.section;
  const rail = DS_SECTIONS.map((s, i) => `<span class="${i < at ? "past" : i === at ? "now" : ""}">${c.mark && c.mark.sec === i ? `<em style="left:${c.mark.pct}%"></em>` : ""}</span>`).join("");
  const hours = DS_SECTIONS.map((s, i) => (i === at ? `<span><b>${s}</b></span>` : `<span>${s}</span>`)).join("");
  const mark = c.mark ? `<span class="ds-mark"><i></i>${esc(c.mark.label)}</span>` : "";
  return `<div class="ds-day" aria-label="Your day in six sections"><div class="ds-dtop"><span class="st-label">Your day</span>${mark}</div><div class="ds-rail">${rail}</div><div class="ds-hours">${hours}</div></div>`;
}

function dsGo(r) {
  if (!r.go) return "<span></span>";
  if (r.go.mail) return `<button class="ds-go link" data-act="openmail" data-id="${esc(r.go.mail)}">${esc(r.go.label)} ›</button>`;
  return `<a class="ds-go link" data-go="${esc(r.go.screen)}" data-args='${esc(JSON.stringify(r.go.args || {}))}'>${esc(r.go.label)} ›</a>`;
}

// The week's plan with parts still to check: its door, and your staff's way
// out of it (the plan lever on Home, one week).
function dsPlanDoors() {
  return `<div class="ds-doors"><button class="st-btn small glass" data-go="plans" data-args='{"tab":"Call sheet"}'>Open the call sheet</button><button class="ds-go" data-act="dsplanstaff" title="It goes in as your staff drew it, and nothing stops for it again this week">Leave it to my staff this week</button></div>`;
}

// What is yours at this stop (lane T2): after Next for you, what stopped
// it and how far it played; at a stop with nothing of yours, that nothing
// needs you and the next thing that is yours, with the gear one click away.
function dsYours(c) {
  if (c.gear) {
    const why = c.gear.why || [];
    const rows = why.slice(0, 4).map((w) => `<li>${rich(w)}</li>`).join("");
    const more = why.length > 4 ? `<li class="ds-ymore">And ${why.length - 4} more of yours at this stop.</li>` : "";
    return `<div class="ds-yours"><div class="ds-yh"><span class="st-label">Next for you · stopped for</span><small>${esc(c.gear.played)}</small></div><ul>${rows}${more}</ul>${c.plan ? dsPlanDoors() : ""}</div>`;
  }
  // Continue at the same stop says it too.
  if (c.plan) return `<div class="ds-yours"><p class="ds-v">${esc(c.plan.text)}</p>${dsPlanDoors()}</div>`;
  // Where you are takes the quiet line's place (`dsHere`).
  if (!c.quiet || c.here) return "";
  const n = c.quiet.next;
  const next = n ? ` Next for you, ${esc(n.when)}: ${rich(n.what)}.` : ` Nothing of yours is set in the next ${esc(c.quiet.horizon)}.`;
  return `<div class="ds-yours quiet"><p class="ds-v"><b>${esc(c.quiet.text)}</b>${next}</p><button class="st-btn small glass" data-act="foryou" title="Play on to the next thing that is yours (Shift+Space)">${icon("ffwd")}<span>Next for you</span></button></div>`;
}

// "Strength coach Mike Barnes" as the list of who is around starts it.
const dsUp = (s) => (s ? s.charAt(0).toUpperCase() + s.slice(1) : "");

// Where you are (mentoring day lane CD3): the place, who is around and up to
// three moments, each a sign with who told you and a check-in, a short
// talk there at no talk hour that ends when you leave the stop (lane CD2).
// A close man's hard moment you haven't been there for is yours: Next for
// you stops for it. At a stop with nothing else of yours this takes the
// quiet line's place, with Next for you and the next thing that is yours.
function dsHere(c) {
  const h = c.here;
  if (!h) return "";
  const around = (h.around || []).map(dsUp).map(esc).join(" · ");
  const rows = (h.moments || []).map((m) => {
    const kind = m.hard ? " hard" : m.good ? " good" : "";
    const act = m.checked
      ? `<span class="ds-mdone">You stopped for him</span>`
      : `<button class="ds-go" data-act="dscheckin" data-id="${esc(m.id)}" title="A short talk with him here, at no talk hour">Check in ›</button>`;
    // A lift he skipped with no excuse goes to your office, under your rules.
    const rule = m.rules ? `<button class="ds-go" data-act="dsrulecase" data-id="${esc(m.id)}" title="Take his skipped lift up under your team rules, in your office">Team rules ›</button>` : "";
    return `<li class="ds-m${kind}${m.yours ? " yours" : ""}"><i aria-hidden="true"></i><span class="ds-mx">${rich(m.sign)}${m.from ? ` <small>${rich(dsUp(m.from))}</small>` : ""}</span>${rule ? `<span class="ds-acts">${rule}${act}</span>` : act}</li>`;
  }).join("");
  const q = c.quiet;
  const btn = q ? `<button class="st-btn small glass" data-act="foryou" title="Play on to the next thing that is yours (Shift+Space)">${icon("ffwd")}<span>Next for you</span></button>` : "";
  const next = !q ? "" : q.next
    ? `<p class="ds-hnext">Next for you, ${esc(q.next.when)}: ${rich(q.next.what)}.</p>`
    : `<p class="ds-hnext">Nothing of yours is set in the next ${esc(q.horizon)}.</p>`;
  return `<div class="ds-here${q ? " quiet" : ""}">
    <div class="ds-hh"><div><span class="st-label">Where you are</span><p class="ds-v"><b>${esc(h.place)}</b>${around ? `<span class="ds-around">${around}</span>` : ""}</p></div>${btn}</div>
    ${rows ? `<ul class="ds-ms">${rows}</ul>` : ""}${next}
  </div>`;
}

// What missing a coach's call back means, in one line (Ground, GR14).
const callMissed = (c) => (c.again ? "Miss him and he tries once more at his next free hour." : "Miss him and he won't call again.");

// A coach calling you back, on the line at this stop: take the call, which
// plays as a talk, or go on and miss him.
function dsCaller(c) {
  const p = c.caller;
  if (!p) return "";
  return `<div class="ds-here ds-caller"><div class="ds-hh"><div><span class="st-label">On the line now</span><p class="ds-v"><b>${esc(p.name)}</b><span class="ds-around">${esc(p.where)} · ${esc(p.level)} with you</span></p><p class="ds-hnext">He's returning your call. ${callMissed(p)}</p></div><button class="st-btn small primary" data-act="takecall" data-id="${p.id}">Take the call</button></div></div>`;
}

function dsCard(c) {
  const rows = c.items.map((r) => `<div class="ds-row${r.mine ? " mine" : ""}${r.dl ? " dl" : ""}"><span class="ds-t">${esc(r.t)}</span><span class="ds-k">${esc(r.k)}</span><span class="ds-x">${rich(r.x)}</span>${dsGo(r)}</div>`).join("");
  const none = `<div class="ds-row"><span class="ds-t"></span><span class="ds-k"></span><span class="ds-x">Nothing new for you since ${esc(c.since)}.</span><span></span></div>`;
  // Two tiles under the list (layout A, Cain 2026-11-06): one label size and one text size.
  const due = c.due.length
    ? `<div class="ds-dues">${c.due.map((d) => `<div class="ds-d${d.tag ? " dl" : ""}"><b>${esc(d.when)}</b><span>${rich(d.what)}${d.tag ? ` <em>· ${esc(d.tag)}</em>` : ""}</span></div>`).join("")}</div>`
    : `<p class="ds-v quiet">${esc(c.due_none)}</p>`;
  const next = c.next ? `<div class="ds-next"><span class="st-label">Next · ${esc(c.next.when)}</span><p class="ds-v">${rich(c.next.what)}</p></div>` : "";
  const links = `<div class="ds-links"><a class="gochip" data-go="inbox">Inbox</a><a class="gochip" data-go="news">News</a><a class="gochip" data-go="calendar">Today, hour by hour</a><span class="ds-hint">Click anywhere to close · the date opens it again</span></div>`;
  const head = c.live ? `Live · ${esc(c.live)}` : c.gear ? `Next for you · ${esc(c.stop)}` : `Section stop · ${esc(c.stop)} to ${esc(c.next_stop)}`;
  return `<section class="ds-card" aria-label="Since ${esc(c.since)}">
    <button class="ds-close" data-ds="close" aria-label="Close">${DS_X}</button>
    <header class="ds-head">
      <div class="ds-clock"><div class="st-label"><i></i>${head}</div><h2>${esc(c.stop)} <small>${esc(c.date)}</small></h2></div>
      ${dsRail(c)}
    </header>
    ${dsYours(c)}
    ${dsCaller(c)}
    ${dsHere(c)}
    <div class="ds-since"><div class="ds-sh"><b>Since ${esc(c.since)}</b><small>${c.items.length + (c.more || 0)} new · in clock order</small></div><div class="ds-rows">${rows || none}</div>${c.more ? `<div class="ds-more">And ${c.more} more on the calendar and in the news.</div>` : ""}</div>
    <div class="ds-tiles">
      <div class="ds-tile now"><span class="st-label">Now · ${esc(c.stop)}</span><p class="ds-v">${rich(c.now)}</p></div>
      <div class="ds-tile"><span class="st-label">Due before ${esc(c.next_stop)}${c.due.length ? ` · ${c.due.length}` : ""}</span>${due}${next}</div>
    </div>
    ${links}
  </section>`;
}

// Shows a stop's card; it stays up while the screen under it draws again.
function dsShow(card) {
  S.stopCard = card || null;
  dsDraw();
}

// Puts the card back after the frame draws (app.js render).
function dsDraw() {
  const main = $(".main");
  if (!main) return;
  main.querySelectorAll(".ds-drop, .ds-scrim").forEach((el) => el.remove());
  const d = $(".topbar .datebox");
  if (d) d.classList.toggle("ds-on", !!S.stopCard);
  if (!S.stopCard) return;
  // The date opens it again once closed, while the clock stands here.
  S.lastStop = S.stopCard;
  main.insertAdjacentHTML("beforeend", `<div class="ds-scrim" data-ds="close"></div><div class="ds-drop" role="dialog" aria-label="Section stop"><span class="ds-notch"></span>${dsCard(S.stopCard)}</div>`);
  // The notch points at the date, wherever the buttons beside it leave it.
  const drop = main.querySelector(".ds-drop");
  const notch = drop && drop.querySelector(".ds-notch");
  if (d && notch) {
    const db = d.getBoundingClientRect();
    const right = drop.getBoundingClientRect().right - (db.left + db.width / 2) - 7;
    if (right > 20) notch.style.right = `${Math.round(right)}px`;
  }
}

function dsClose() {
  S.stopCard = null;
  dsDraw();
}

// The date in the top bar: closes the card, or opens this stop's card again
// with where you are drawn afresh (a man you stopped for since says so).
// Once the clock has moved, the card is gone with its stop.
async function dsAgain() {
  if (S.stopCard) { dsClose(); return; }
  const card = S.lastStop;
  if (!card) { toast("No stop card yet: Continue opens one at the next stop."); return; }
  const r = await api("stop_here");
  if (r.at !== card.at) { S.lastStop = null; toast("The clock has moved on since that stop."); return; }
  card.here = r.here;
  card.caller = r.caller;
  dsShow(card);
}

Object.assign(CORE_MORE, {
  // A skipped lift taken up under your team rules: his meeting opens.
  dsrulecase: (el) => ppGoScene(api("people_rule_case", { id: Number(el.dataset.id) })),
  // Stop for a man's moment (lane CD2): the talk opens where you are.
  dscheckin: (el) => ppGoScene(api("people_check_in", { id: Number(el.dataset.id) })),
  dsplanstaff: () => {
    if (S.lastStop) delete S.lastStop.plan;
    return leverSet("plan", "week", "The plan: left to your staff this week.");
  },
  // Take a coach's call back while he's on the line: a head coach's call
  // opens as a talk, anyone else's is the contact itself.
  takecall: async (el) => {
    el.disabled = true;
    try {
      const r = await api("ground_take", { id: Number(el.dataset.id) });
      if (r.scene != null) { go("people_scene", { id: r.scene }); return; }
      toast(r.said);
    } catch (e) { toast(e.message); }
    render();
  },
  stopcard: async () => { try { await dsAgain(); } catch (e) { toast(e.message); } },
});

// A click anywhere closes it: the cross, the dimmed screen, a link in it
// (which then opens its screen), or anywhere outside it.
document.addEventListener("click", (ev) => {
  if (!S.stopCard) return;
  if (ev.target.closest("[data-act=continue], [data-act=foryou], [data-act=stopcard]")) return;
  const inside = ev.target.closest(".ds-drop");
  if (inside && !ev.target.closest("[data-ds=close], a, button")) return;
  dsClose();
}, true);
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && S.stopCard) dsClose();
});
