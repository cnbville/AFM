// Sending a coach to talk for you (delegation step 5): the order sheet with
// the usual choices filled in, his text message with Yes and No, and the
// coaches you have out. And sending one to find out what other schools
// offered (step 6): who knows whom, and what he heard. The game decides what
// he finds (`world/front_office/errands.rs`, `asking.rs`).
"use strict";

Object.assign(CRUMBS, { errands: "Coaches out" });
GOTO.errands = () => [["Recruiting board", "recruit_board"], ["Transfer portal", "portal_desk"], ["Squad", "roster"], ["Your staff", "people_staff"]];

// ---------- the order ----------
const erK = (x) => Math.round(x / 1000);

function erCoach(c, on) {
  return `<button type="button" class="er-coach" data-er="coach" data-v="${c.id}" aria-pressed="${on}"><span><b>${esc(c.name)}</b> <small>${esc(c.role)}</small><p>${esc(c.why)}</p></span><span class="ho-reads">${c.reads.map(hoRead).join("")}</span></button>`;
}

// Opens the order for one man. Resolves once it is sent or closed.
async function erSheet(id) {
  let x;
  try { x = await api("errand_sheet", { id }); } catch (e) { return toast(e.message || String(e)); }
  if (x.why) return toast(x.why);
  const open = (rows) => rows.find((r) => !r.why) || rows[0];
  const pick = {
    coach: x.coaches[0].id, goal: open(x.goals).k, how: open(x.hows).k, walk: "0", all: false,
    limit: x.money ? erK(x.money.usual) : null,
    may: new Set(x.words.filter((w) => w.on).map((w) => w.k)),
  };
  const o = document.createElement("div");
  o.className = "overlay er-overlay";
  const choice = (key, label, rows) => stSwitch(`aria-label="${label}"`, rows.map((r) => [r.k, esc(r.t), { off: !!r.why, tip: r.why || "" }]), pick[key], (v) => `data-er="${key}" data-v="${v}"`);
  const shut = (rows) => rows.filter((r) => r.why).map((r) => `<p>${esc(r.t)}: ${esc(r.why)}</p>`).join("");
  const draw = () => {
    const shown = pick.all ? x.coaches : x.coaches.slice(0, 3);
    const how = x.hows.find((h) => h.k === pick.how);
    const money = x.money && pick.goal !== "visit";
    o.innerHTML = `<form class="box er" role="dialog" aria-modal="true" aria-label="Send a coach to ${esc(x.name)}">
      <header><span class="st-label">Send a coach</span><h2>${esc(x.name)} <small class="muted">${esc(x.pos)}</small></h2></header>
      <section class="er-part"><span class="st-label">Who goes</span><div class="er-coaches">${shown.map((c) => erCoach(c, c.id === pick.coach)).join("")}</div>
        ${x.coaches.length > shown.length ? `<div><button type="button" class="st-btn small glass" data-er="all">All ${x.coaches.length} coaches</button></div>` : ""}</section>
      <section class="er-part"><span class="st-label">What for</span>${choice("goal", "What for", x.goals)}${shut(x.goals)}</section>
      <section class="er-part"><span class="st-label">How</span>${choice("how", "How he talks to him", x.hows)}${how && how.back ? `<p>He texts you by ${esc(how.back)}.</p>` : ""}${shut(x.hows)}</section>
      ${money ? `<section class="er-part"><span class="st-label">Your limit</span><div class="er-money"><label>$<input name="limit" type="number" min="0" step="1" required value="${pick.limit}" aria-label="Your limit, thousands a year">K a year</label></div>
        <p>${x.money.now > 0 ? `He has ${money2(x.money.now)} from you now. ` : ""}${x.money.room != null ? `Your budget has ${money2(x.money.room)} for him at most. ` : ""}He tries to get it done for less.</p>${x.heard ? erHeard(x.heard) : ""}</section>` : ""}
      ${x.words.length && pick.goal !== "visit" ? `<section class="er-part"><span class="st-label">What he may promise</span><div class="er-words">${x.words.map((w) => stToggle(`data-er="may" data-v="${esc(w.k)}"`, pick.may.has(w.k), esc(w.t))).join("")}</div><p>Anything you leave off, he can't promise. ${esc(x.yours)}</p></section>` : `<section class="er-part"><p>${esc(x.yours)}</p></section>`}
      ${money ? `<section class="er-part"><span class="st-label">If that isn't enough</span>${stSwitch('aria-label="If that isn\'t enough"', [["0", "Text me what he wants"], ["1", "Walk away"]], pick.walk, (v) => `data-er="walk" data-v="${v}"`)}</section>` : ""}
      <div class="er-foot"><button type="button" class="st-btn glass" data-er="close">Cancel</button><button type="submit" class="st-btn primary" ${how && how.why ? "disabled" : ""}>Send him</button></div></form>`;
  };
  draw();
  document.body.appendChild(o);
  const keys = (ev) => { if (ev.key === "Escape") { ev.preventDefault(); end(); } };
  const end = () => { o.remove(); document.removeEventListener("keydown", keys, true); };
  document.addEventListener("keydown", keys, true);
  o.addEventListener("mousedown", (ev) => { if (ev.target === o) end(); });
  o.addEventListener("input", (ev) => { if (ev.target.name === "limit") pick.limit = ev.target.value; });
  o.addEventListener("click", (ev) => {
    const b = ev.target.closest("[data-er]");
    if (!b || b.disabled) return;
    const { er, v } = b.dataset;
    if (er === "close") return end();
    if (er === "all") pick.all = true;
    else if (er === "coach") pick.coach = Number(v);
    else if (er === "may") { if (!pick.may.delete(v)) pick.may.add(v); }
    else pick[er] = v;
    const box = o.querySelector(".box"), at = box.scrollTop;
    draw();
    o.querySelector(".box").scrollTop = at;
    const again = o.querySelector(`[data-er="${er}"]${v != null ? `[data-v="${CSS.escape(v)}"]` : ""}`);
    if (again) again.focus({ preventScroll: true });
  });
  o.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const go1 = o.querySelector("[type=submit]");
    go1.disabled = true;
    const visit = pick.goal === "visit";
    try {
      const r = await api("errand_send", {
        id, coach: pick.coach, goal: pick.goal, how: pick.how, walk: pick.walk === "1",
        limit: x.money && !visit ? Number(pick.limit) * 1000 : null,
        may: visit ? [] : [...pick.may],
      });
      end();
      toast(r.text);
      peekForget();
      S.status = null;
      refresh();
    } catch (e) { go1.disabled = false; toast(e.message || String(e)); }
  });
  o.querySelector(".er-coach").focus();
}
const money2 = (v) => esc(money(v));

// ---------- what others offered him ----------
// What a coach last heard: a school a line, the highest first.
function erHeard(h) {
  const names = (l) => l.map((k) => teamLink(k)).join(", ");
  const rows = h.rows.map((r) => `<div><dt>${teamLink(r.school)}<small>${esc(r.sure)}, from ${esc(r.from)}</small></dt><dd>${esc(r.range)}</dd></div>`).join("");
  const notes = [
    h.doubted ? `${esc(h.doubted.who)} ${esc(h.doubted.say)} ${teamLink(h.doubted.school)} offered ${esc(h.doubted.money)}. ${esc(h.coach)} doesn't believe it.` : "",
    h.silent.length ? `Nothing heard about ${names(h.silent)}.` : "",
    h.knows.length ? `${names(h.knows)} ${h.knows.length === 1 ? "knows" : "know"} you are asking, and may pay more.` : "",
  ].filter(Boolean);
  const age = h.days < 1 ? "today" : h.days === 1 ? "yesterday" : `${h.days} days ago`;
  return `<div class="er-heard"><p>${esc(h.coach)} asked around ${age}.</p>${rows ? `<dl class="er-terms">${rows}</dl>` : ""}${notes.map((n) => `<p>${n}</p>`).join("")}</div>`;
}
// The panel on a recruit's and a transfer's file.
function erAsked(f) {
  const x = f.asked;
  if (!x) return "";
  const ask = `<button type="button" class="st-btn small ${x.last ? "glass" : "primary"}" data-act="erask" data-id="${f.id}"${x.why ? ` disabled title="${esc(x.why)}"` : ""}>${x.last ? "Ask around again" : "Find out"}</button>`;
  return `<div class="panel er-asked" id="er-asked"><h2>What others offered him <small>a year, as your coaches heard it</small></h2>${x.last ? erHeard(x.last) : `<p class="er-note">${esc(x.why || "Send a coach to ask the people around him and the coaches he knows. It takes a few hours.")}</p>`}<div>${ask}</div></div>`;
}
CORE_MORE.erask = (b) => erAsk(Number(b.dataset.id));

// Opens the errand for one man: who asks around, and when he is back.
async function erAsk(id) {
  let x;
  try { x = await api("ask_sheet", { id }); } catch (e) { return toast(e.message || String(e)); }
  if (x.why) return toast(x.why);
  let coach = x.coaches[0].id, all = false;
  const o = document.createElement("div");
  o.className = "overlay er-overlay";
  const draw = () => {
    const shown = all ? x.coaches : x.coaches.slice(0, 3);
    o.innerHTML = `<form class="box er" role="dialog" aria-modal="true" aria-label="Find out what others offered ${esc(x.name)}">
      <header><span class="st-label">Find out what others offered</span><h2>${esc(x.name)} <small class="muted">${esc(x.pos)}</small></h2></header>
      <section class="er-part"><span class="st-label">Who asks around</span><div class="er-coaches">${shown.map((c) => erCoach({ ...c, why: c.why ? `${c.why[0].toUpperCase()}${c.why.slice(1)}.` : "Knows nobody around him or at these schools." }, c.id === coach)).join("")}</div>
        ${x.coaches.length > shown.length ? `<div><button type="button" class="st-btn small glass" data-er="all">All ${x.coaches.length} coaches</button></div>` : ""}</section>
      <section class="er-part"><span class="st-label">He asks about</span><p class="er-schools">${esc(x.schools.join(", "))}${x.more ? `, and not the other ${x.more}` : ""}</p></section>
      <section class="er-part"><p>He texts you by ${esc(x.back)}.</p><p>A poor negotiator can bring home an offer nobody made, or let a school hear that you want him. Then it may pay more.</p></section>
      ${x.last ? `<section class="er-part"><span class="st-label">What you have now</span>${erHeard(x.last)}</section>` : ""}
      <div class="er-foot"><button type="button" class="st-btn glass" data-er="close">Cancel</button><button type="submit" class="st-btn primary">Send him</button></div></form>`;
  };
  draw();
  document.body.appendChild(o);
  const keys = (ev) => { if (ev.key === "Escape") { ev.preventDefault(); end(); } };
  const end = () => { o.remove(); document.removeEventListener("keydown", keys, true); };
  document.addEventListener("keydown", keys, true);
  o.addEventListener("mousedown", (ev) => { if (ev.target === o) end(); });
  o.addEventListener("click", (ev) => {
    const b = ev.target.closest("[data-er]");
    if (!b) return;
    if (b.dataset.er === "close") return end();
    if (b.dataset.er === "all") all = true;
    else coach = Number(b.dataset.v);
    const at = o.querySelector(".box").scrollTop;
    draw();
    o.querySelector(".box").scrollTop = at;
    o.querySelector(`.er-coach[data-v="${coach}"]`).focus({ preventScroll: true });
  });
  o.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const go1 = o.querySelector("[type=submit]");
    go1.disabled = true;
    try {
      const r = await api("ask_send", { id, coach });
      end();
      toast(r.text);
      peekForget();
      S.status = null;
      refresh();
    } catch (e) { go1.disabled = false; toast(e.message || String(e)); }
  });
  o.querySelector(".er-coach").focus();
}

// ---------- his text message ----------
// It pops up over any screen while it waits. "Look first" puts it away so
// you can open his page; Continue and Coaches out bring it back.
const ER_POP = { el: null, key: "", later: "" };
const erKey = (m) => `${m.id}|${m.body}|${m.answers[0][0]}`;

function erShut() {
  if (ER_POP.el) ER_POP.el.remove();
  ER_POP.el = null;
  ER_POP.key = "";
}
function erPop(force) {
  const m = S.status && S.status.message;
  if (!m || outside(S.route)) return erShut();
  const key = erKey(m);
  if (force) ER_POP.later = "";
  if (ER_POP.later === key || ER_POP.key === key) return;
  erShut();
  const o = document.createElement("div");
  o.className = "overlay er-text-overlay";
  const terms = m.lines.length ? `<dl class="er-terms">${m.lines.map((l) => `<div class="${l.new ? "new" : ""}"><dt>${esc(l.k)}${l.sub ? `<small>${esc(l.sub)}</small>` : ""}</dt><dd>${esc(l.v)}</dd></div>`).join("")}</dl>` : "";
  const last = m.answers.length - 1;
  o.innerHTML = `<div class="box er-text" role="dialog" aria-modal="true" tabindex="-1" aria-label="Text message from ${esc(m.from)}">
    <div class="er-from"><span class="st-label">Text message</span><b>${esc(m.from)}</b><small>About ${esc(m.player.name)}, ${esc(m.player.pos)} · ${esc(m.when)}</small></div>
    <p class="er-bubble">${esc(m.body)}</p>${terms}
    ${m.promises ? '<p class="er-note">Say yes and the promises are yours. They go on your promises list.</p>' : ""}
    <div class="er-answers">${[...m.answers].reverse().map(([k, t], n) => `<button type="button" class="st-btn ${n === last ? "primary" : "glass"}" data-erans="${esc(k)}">${esc(t)}</button>`).join("")}</div>
    <button type="button" class="st-btn small glass er-later" data-erans="later">Look at his page first${m.more ? ` (${m.more} more waiting)` : ""}</button></div>`;
  o.addEventListener("click", async (ev) => {
    const b = ev.target.closest("[data-erans]");
    if (!b || o.dataset.busy) return;
    if (b.dataset.erans === "later") {
      ER_POP.later = key;
      erShut();
      toast("His message waits under Coaches out.");
      return go("player", { id: m.player.id });
    }
    o.dataset.busy = "1";
    try {
      const r = await api("errand_answer", { id: m.id, answer: b.dataset.erans });
      toast(r.text);
      peekForget();
      erShut();
      // The next message shows once the page has its new status.
      S.status = null;
      refresh();
    } catch (e) {
      delete o.dataset.busy;
      toast(e.message || String(e));
    }
  });
  document.body.appendChild(o);
  ER_POP.el = o;
  ER_POP.key = key;
  // Never on Yes: a second press of the key for Continue would say it.
  o.querySelector(".er-text").focus();
}

// ---------- the coaches you have out ----------
screens.errands = async () => {
  const x = await api("errands");
  title("Coaches out", `${x.out.length}`);
  const man = { k: "player", t: "Player", l: true, f: (r) => playerLink(r.player.id, r.player.name), v: (r) => r.player.name };
  const pos = { k: "pos", t: "Pos", l: true, f: (r) => esc(r.player.pos), v: (r) => r.player.pos };
  const coach = { k: "coach", t: "Coach", l: true };
  const goal = { k: "goal", t: "What for", l: true };
  const out = [
    man, pos, coach, goal,
    { k: "how", t: "How", l: true },
    { k: "back", t: "Where it stands", l: true, wrap: true, f: (r) => (r.state === "waiting" ? "<b>Waiting for your answer</b>" : `Texts you by ${esc(r.back)}`), v: (r) => (r.state === "waiting" ? 0 : 1) },
    { k: "act", t: "", f: (r) => (r.state === "waiting" ? `<button class="st-btn small primary" data-act="erread" data-id="${r.id}">Read it</button>` : `<button class="st-btn small glass" data-act="erhome" data-id="${r.id}">Call him back</button>`), v: () => 0 },
  ];
  const done = [
    man, pos, coach, goal,
    { k: "sent", t: "Sent", l: true },
    { k: "text", t: "How it went", l: true, wrap: true, f: (r) => `<span class="er-tone ${r.tone}">${esc(r.text)}</span>` },
  ];
  const none = stEmpty("", "No coach is out.", "Open a recruit, a transfer or a player of yours and pick “Send a coach to talk to him”.", { label: "Open the recruiting board", screen: "recruit_board" });
  return `<div class="pad">${pageHead({ kicker: "They never say yes without you", title: "Coaches out", sub: "Who is talking to whom for you, and how the last talks went.", goto: gotoFor("errands", {}, x) })}
    <section class="panel"><h2>Out now <small>${x.out.length}</small></h2>${x.out.length ? table("er-out", out, x.out, { tools: false, pin: 1 }) : none}</section>
    ${x.done.length ? `<section class="panel"><h2>Back home <small>${x.done.length}</small></h2>${table("er-done", done, x.done, { tools: false, pin: 1 })}</section>` : ""}</div>`;
};

Object.assign(CORE_MORE, {
  erread: (el, ev) => { if (ev) ev.stopPropagation(); return erPop(true); },
  erhome: (el, ev) => { if (ev) ev.stopPropagation(); return moveDo("errand_answer", { id: Number(el.dataset.id), answer: "home" }); },
});
