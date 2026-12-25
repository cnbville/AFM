// Your own contract (coaching careers gap 3, docs/design/your-contract.md):
// the table a deal lies on, an offer's from another team or a new one at
// your own job, and what the job market's cards and the Contract tab of
// Your career show of a deal. The game sends every figure, every word he
// says and your read of him; nothing here works out what a deal costs him
// or how far he'd go.
//   yourdeal   {team?}: that team's offer; without one, the deal at your job

Object.assign(CRUMBS, { yourdeal: "Your contract" });
GOTO.yourdeal = (a) => (a && a.team
  ? [["Job market", "market"], ["Your contract today", "you", { tab: "Contract" }]]
  : [["Your contract today", "you", { tab: "Contract" }], ["Your boss", "people", { tab: "Boss" }], ["Job market", "market"]]);

const ydSay = (list) => esc((list || []).join(", "));
// A button that opens a page, for a row of buttons.
const ydGo = (screen, args, html, cls = "glass") => `<button class="st-btn ${cls}" data-go="${screen}" data-args='${esc(JSON.stringify(args))}'>${html}</button>`;
const ydMost = (v) => (v > 0 ? `Up to ${moneyFull(v)} a season` : "None");
// A sum as people type it: "$6.1m", "450k", "5,650,000". A bare number under
// a thousand is in the deal's own size: millions with a decimal point or
// beside a sum in the millions, else thousands. Null when it isn't a sum.
function ydSum(text, like) {
  const m = /^\$?\s*([\d.,]+)\s*(k|thousand|m|million)?$/i.exec(String(text).trim());
  const n = m ? Number(m[1].replace(/,/g, "")) : NaN;
  if (!Number.isFinite(n)) return null;
  const unit = (m[2] || "").toLowerCase();
  if (unit) return n * (unit[0] === "m" ? 1e6 : 1e3);
  if (n === 0 || n >= 1000) return n;
  return n * (m[1].includes(".") || like >= 1e6 ? 1e6 : 1e3);
}

// ---------- the draft of your ask ----------
// Kept while the table stands as it does: a round, a new last day or another
// table starts a new one, from what you asked for last.
function ydDraft(x) {
  const at = [x.home ? "home" : `${x.team.ref.kind}:${x.team.ref.id}`, x.until, x.rounds.length].join("|");
  let d = S.keep.yourdeal;
  if (!d || d.at !== at) d = S.keep.yourdeal = { at, terms: x.draft.terms, draft: x.draft, lead: x.lead || "", n: 0 };
  d.x = x;
  return d;
}
const ydRoot = (el) => el.closest(".ydeal");
const ydWho = (el) => { const t = ydRoot(el) && ydRoot(el).dataset.team; return t ? { team: JSON.parse(t) } : {}; };
// Drawn again from the top, where his answer stands.
const ydAgain = (el) => (el.closest(".beside") ? drawBeside(true) : render(0));

// ---------- the table ----------
function ydTerms(x, d) {
  const on = new Set(d.draft.changed.map((c) => c[0]));
  const head = `<tr><th class="l">Term</th><th class="l">On the table</th><th class="l">Usual</th>${x.home ? '<th class="l">Your deal now</th>' : ""}${x.can_ask ? '<th class="l">Your ask</th>' : ""}</tr>`;
  const ask = (t) => {
    if (!t.open) return `<span class="muted">${esc(t.fixed)}</span>`;
    const name = `aria-label="Your ask: ${esc(t.label)}"`;
    if (t.key === "salary") return `<input class="yd-sum" data-yd="salary" data-like="${t.now}" value="${moneyFull(d.terms.salary)}" autocomplete="off" spellcheck="false" ${name}>`;
    if (t.key === "bonuses") return `<span data-yd-most>${ydMost(d.draft.worth.bonuses)}</span><small>mark by mark, below</small>`;
    return stMenu(`class="small" data-yd="${t.key}" ${name}`, t.choices, d.terms[t.key]);
  };
  const rows = x.terms.map((t) => `<tr data-yd-row="${t.key}"${on.has(t.key) ? ' class="yd-on"' : ""}><td class="l wrap"><b>${esc(t.label)}</b><small>${esc(t.help)}</small></td>
      <td class="l wrap"><b>${esc(t.now_text)}</b>${t.low ? `<small class="yd-low">${esc(t.low)}</small>` : t.better ? '<small class="yd-good">Better than usual.</small>' : !t.open && !x.can_ask ? `<small>${esc(t.fixed)}</small>` : ""}</td>
      <td class="l wrap">${esc(t.usual_text)}</td>${x.home ? `<td class="l wrap">${esc(t.old_text || "")}</td>` : ""}${x.can_ask ? `<td class="l">${ask(t)}</td>` : ""}</tr>`).join("");
  return `<section class="panel"><h2>The deal <small>${esc(x.team.name)}, ${esc(x.role.toLowerCase())}</small></h2>${stTable('class="plain" data-key="yd-terms"', head, rows, { text: true, sort: false, find: false, cols: false })}</section>`;
}
function ydBonuses(x, d) {
  if (!x.bonuses.length) return "";
  const open = x.can_ask && x.terms.some((t) => t.key === "bonuses" && t.open);
  const rows = x.bonuses.map((b, i) => `<tr><td class="l wrap"><b>${esc(b.label)}</b>${b.rule ? `<small>${esc(b.rule)}</small>` : ""}</td><td class="num">${b.now ? moneyFull(b.now) : "Nothing"}</td><td class="num">${b.usual ? moneyFull(b.usual) : "Nothing"}</td><td class="l wrap">${esc(b.lately || "")}</td>${open ? `<td class="num"><input class="yd-sum" data-yd="bonuses" data-i="${i}" data-like="${Math.max(b.now, b.usual)}" value="${moneyFull(d.terms.bonuses[i])}" autocomplete="off" spellcheck="false" aria-label="Your ask: ${esc(b.label)}"></td>` : ""}</tr>`).join("");
  return `<section class="panel"><h2>Bonuses <small>what a season pays on top</small></h2>${stTable('class="plain" data-key="yd-bonuses"', `<tr><th class="l">For</th><th class="num">On the table</th><th class="num">Usual</th><th class="l">This team lately</th>${open ? '<th class="num">Your ask</th>' : ""}</tr>`, rows, { text: true, sort: false, find: false, cols: false })}
    ${x.bonuses.some((b) => b.ladder === 0) ? '<p class="sub">A deep run pays its biggest step, not every step on the way.</p>' : ""}</section>`;
}
// What he says, what you see while he says it, and your read of it.
function ydWords(x) {
  const r = x.rounds[x.rounds.length - 1];
  const P = pronoun(x.man);
  const pill = x.agreed ? '<span class="st-pill good">You have a deal</span>' : x.last ? `<span class="st-pill gold">${P.His} last number</span>` : "";
  const read = x.read
    ? `<small${x.read.agent ? "" : ` title="Your negotiating: ${x.negotiating} of 20"`}><b class="yd-whose">${x.read.agent ? `${esc(x.read.agent)}'s read` : "Your read"}</b> ${esc(x.read.text)} <span class="muted">${esc(cap(x.read.sure))}.</span></small>`
    : "";
  return `<section class="fo-answer ${x.agreed ? "Agreed" : x.last ? "Standing" : ""}"><div class="yd-speaks"><span>${rich(x.man.link)} · ${esc(x.man.title)}</span>${pill}</div>
    <b>“${esc(r ? r.said : x.opening)}”</b>${r && r.tell ? `<small>${esc(r.tell)}</small>` : ""}${read}</section>`;
}
// What a deal comes to, on the table and as you'd ask for it.
function ydWorth(x, d) {
  const now = x.worth, ask = d.draft.changed.length && x.can_ask ? d.draft.worth : null;
  const lines = [
    ["all", "All of it", "every season's pay"],
    ["sure", "Owed to you on the first day", "if they let you go"],
    ["fired", "Owed to you after a season", "if they let you go then"],
    ["leave", "Owed for you after a season", "if you leave; your next team pays it"],
    ["bonuses", "A season's bonuses at most", "on top of the pay"],
  ].filter(([k]) => now[k] || (ask && ask[k]));
  const sum = (v) => { const step = v < 1e5 ? 100 : 1000; return moneyFull(Math.round(v / step) * step); };
  return `<h2>What it comes to</h2><dl class="ctr-list yd-list">${lines.map(([k, t, note]) => `<div><dt>${t}<small>${note}</small></dt><dd>${sum(now[k])}${ask && sum(ask[k]) !== sum(now[k]) ? `<small class="yd-asked">Your ask: ${sum(ask[k])}</small>` : ""}</dd></div>`).join("")}</dl>`;
}
// Your ask as it stands, and what you can do with the table.
function ydMove(x, d) {
  const changed = d.draft.changed;
  const P = pronoun(x.man);
  if (!changed.some((c) => c[0] === d.lead)) d.lead = "";
  const asking = !x.can_ask ? "" : `<p class="sub">${changed.length ? `You'd ask for something else on: ${ydSay(changed.map((c) => c[1].toLowerCase()))}.` : "Change a term under Your ask, then put it to " + P.him + "."}</p>
    ${changed.length > 1 ? `<div class="yd-lead"><span class="st-label">What matters most to you</span>${stMenu('class="small" data-yd-lead aria-label="What matters most to you"', [["", "No one thing"], ...changed], d.lead)}<small class="sub">${P.He} gives on that first.</small></div>` : ""}
    <div class="st-actions"><button class="st-btn primary" data-act="ydask"${changed.length ? "" : " disabled"}>Make this ask</button>${x.agent ? `<button class="st-btn glass" data-act="ydfinish" title="Your agent does the talking from here. You still sign.">Let ${esc(x.agent.name)} finish it</button>` : ""}</div>`;
  const why = x.agreed ? "You two shook on it. It's yours once you sign." : x.can_ask ? "" : x.talks ? `${P.He} has nothing more to say across this table.` : "Nothing in this deal is up for talk.";
  const main = x.can_ask ? "glass" : "primary";
  const k = x.home ? "" : ` data-k="${x.k}"`;
  return `<h2>Your move</h2>${asking}${why ? `<p class="sub">${why}</p>` : ""}
    <div class="st-actions yd-end"><button class="st-btn ${main}" data-act="ydsign"${k}>${x.home ? "Sign it" : "Take the job"}</button>${x.leaves ? `<button class="st-btn glass" data-act="ydleave"${k}>${x.home ? (x.why === "tag" ? "Leave the job" : "Leave it unsigned") : "Turn it down"}</button>` : ""}</div>
    <small class="sub">${x.can_ask && changed.length ? "You sign what's on the table, not your ask. " : ""}${esc(x.if_nothing)}</small>`;
}
function ydRounds(x) {
  if (!x.rounds.length) return "";
  const him = pronoun(x.man);
  const rows = [...x.rounds].reverse().map((r) => `<div class="fo-line ours"><span><b>${r.agent && x.agent ? `${esc(x.agent.name)} asked for` : r.agent ? "Your agent asked for" : "You asked for"}</b> ${r.asked.length ? ydSay(r.asked) : "the same again"}.</span>${r.lead ? `<small>What matters most: ${esc(r.lead.toLowerCase())}</small>` : ""}</div>
    <div class="fo-line theirs"><span>“${esc(r.said)}”</span><small>${r.came.length ? `Came to ${ydSay(r.came)}.` : r.answer === "yes" ? "A deal." : `${him.He} didn't move.`}</small></div>`).join("");
  return `<section class="panel"><h2>What was said <small>the latest first</small></h2><div class="fo-lines">${rows}</div></section>`;
}
function ydJob(x) {
  const o = x.offer;
  if (!o) return "";
  return `<section class="panel"><h2>The job</h2><p>${esc(o.why)}</p>${o.starts ? `<p>You'd finish the school year first and start on ${esc(o.starts)}.</p>` : ""}<p class="sub">${esc(o.family)}</p>${(o.cases || []).length ? `<p><b>Rules cases you'd take over.</b> ${o.cases.map(esc).join(" ")}</p>` : ""}${[o.leaving, ...(o.owed || [])].filter(Boolean).map((t) => `<p class="sub">${esc(t)}</p>`).join("")}
    <div class="st-actions">${ydGo("jobpick", { index: x.k }, "What you'd walk into", "small glass")}</div></section>`;
}
function ydNoAgent(x) {
  if (x.agent) return "";
  return `<p class="sub">You do your own talking. ${linkTo("you", { tab: "Contract" }, "Find an agent ›")}</p>`;
}

screens.yourdeal = async (a) => {
  const x = await api("your_deal", a && a.team ? { team: a.team } : {});
  if (!x.open) return ydClosed(x, a || {});
  delete S.keep.ydgone;
  setColors(x.team.colors);
  title(x.home ? "Your new contract" : `${x.team.name} offer`);
  const d = ydDraft(x);
  const head = pageHead({ kicker: `${x.home ? "A new deal" : "A job offer"} · ${esc(x.line)}`, title: `${esc(x.role)}, ${teamLink(x.team)}`, sub: x.home ? "Read it, ask for what you want, and sign it when it's right." : "Everything in it is up for talk until one of you is done." });
  return `<div class="pad ydeal" data-team='${x.home ? "" : esc(JSON.stringify(x.team.ref))}'><div class="yd-head">${mark(x.team, 52)}<div class="yd-headcopy">${head}</div></div>${gotoFor("yourdeal", a)}
    ${ydWords(x)}
    <div class="yd-grid"><div class="yd-col">${ydTerms(x, d)}${ydBonuses(x, d)}${ydRounds(x)}</div>
      <div class="yd-col"><section class="panel" data-yd-move>${ydMove(x, d)}</section><section class="panel" data-yd-worth>${ydWorth(x, d)}</section>${x.agent ? ydAgentCard(x.agent) : ""}${ydNoAgent(x)}${ydJob(x)}</div></div></div>`;
};
// No table: the offer is gone, there is no new deal, or there is no job.
function ydClosed(x, a) {
  title(a.team ? "The offer" : "Your new contract");
  const last = a.team && S.keep.ydgone;
  const words = last ? `<section class="fo-answer Broken"><div class="yd-speaks"><span>${rich(last.link)} · ${esc(last.title)}</span></div><b>“${esc(last.said)}”</b>${last.tell ? `<small>${esc(last.tell)}</small>` : ""}</section>` : "";
  const none = x.gone
    ? stEmpty("", "That offer is gone.", last ? "They call the next name on their list." : "The day to answer it passed, or they went with someone else.", { label: "Open the job market", screen: "market" })
    : !x.job
      ? stEmpty("", "You have no job right now.", "The next one comes with a contract to talk about.", { label: "Open the job market", screen: "market" })
      : stEmpty("", "No new deal is on the table.", x.can_open ? "You can ask your boss to sit down about one." : esc(x.why_not || ""), x.can_open ? { label: "Ask for a new deal", act: "ydopen" } : { label: "Your contract today", screen: "you", args: { tab: "Contract" } });
  return `<div class="pad ydeal">${pageHead({ kicker: a.team ? "A job offer" : "A new deal", title: "Your contract" })}${gotoFor("yourdeal", a)}${words}${none}</div>`;
}

// ---------- your agent ----------
function ydAgentCard(g, more = "") {
  return `<section class="panel"><h2>Your agent</h2><div><b>${esc(g.name)}</b> <span class="muted">${esc(g.agency)}</span><p class="sub">${esc(g.known)}. ${esc(g.size)}, with ${numText(g.clients)} client${g.clients === 1 ? "" : "s"}.${g.old ? " Looked after you in your playing days." : ""}${g.since ? ` With you since ${esc(g.since)}.` : ""}</p></div>${more}</section>`;
}
function ydAgentList(x) {
  const rows = x.list.map((g) => `<tr><td class="l wrap"><b>${esc(g.name)}</b><small>${esc(g.agency)}</small></td><td class="l wrap">${esc(g.size)}<small>${numText(g.clients)} client${g.clients === 1 ? "" : "s"}</small></td><td class="l wrap">${esc(g.known)}${g.old ? "<small>Looked after you in your playing days.</small>" : ""}</td><td class="l wrap">${g.no ? `<small>${esc(g.no)}</small>` : `<button class="st-btn small glass" data-act="ydhire" data-id="${g.id}">Hire</button>`}</td></tr>`).join("");
  return `<section class="panel"><h2>Find an agent <small>${esc(x.fee)} of your pay</small></h2><p class="sub">An agent reads the man across the table for you, or does the talking when you ask. You always sign.</p>${stTable('class="plain" data-key="yd-agents"', '<tr><th class="l">Agent</th><th class="l">Agency</th><th class="l">What people say</th><th class="l"></th></tr>', rows, { text: true, sort: false, find: false, cols: false, empty: "Nobody is looking for a new client this year." })}</section>`;
}

// ---------- the Contract tab of Your career (core.js) ----------
const YD_OWED = "If they let you go";
const YD_BIG = ["Pay", "Runs through", "Length", YD_OWED, "If you leave"];
async function ydContract(y) {
  const c = y.deal;
  const out = S.status && S.status.seat && S.status.seat.out_of_work;
  const list = c && !c.agent && c.agents ? await api("your_agents") : null;
  let html = "";
  if (c && c.table) html += `<section class="panel warm"><h2>A new deal is on your table</h2><p>${esc(cap(c.table.line))}.</p><p class="sub">${c.table.agreed ? "You two shook on it. " : ""}${esc(c.table.if_nothing)}</p><div class="st-actions">${ydGo("yourdeal", {}, c.table.agreed ? "Sign it" : "Read it and answer", "primary")}</div></section>`;
  if (c && c.facts.length) {
    const big = c.facts.filter((f) => YD_BIG.includes(f.label)).slice(0, 4), rest = c.facts.filter((f) => !big.includes(f));
    html += `<div class="panel ctr-facts yd-facts-${big.length}">${big.map((f) => ctrFact(f.label, f.value, f.note)).join("")}</div>`;
    const more = rest.map((f) => `<div><dt>${esc(f.label)}</dt><dd>${esc(f.value)}<small>${esc(f.note)}</small></dd></div>`).join("");
    const ask = c.table ? "" : c.can_ask ? '<div class="st-actions"><button class="st-btn small glass" data-act="ydopen">Ask for a new deal</button></div>' : `<p class="sub">${esc(c.why_not || "")}</p>`;
    html += `<section class="panel"><h2>Your contract${c.facts.some((f) => f.label === YD_OWED) ? " <small>your boss reads it with your results: a big sum owed buys patience</small>" : ""}</h2>${more ? `<dl class="ctr-list yd-list">${more}</dl>` : ""}${ask}</section>`;
  } else html += stEmpty("", out ? "No contract while you have no job." : "No written contract.", out ? "The next job comes with one to talk about." : "");
  const b = c && c.bonuses;
  if (b && b.rows.length) {
    const state = (r) => (r.state === "paid" ? `<span class="st-pill good">Paid ${moneyFull(r.paid)}</span><small>${esc(r.on || "")}</small>` : r.state === "due" || r.state === "reached" ? `<span class="st-pill good">Reached</span><small>${r.state === "due" ? "The money is on its way." : "The bigger step pays."}</small>` : r.state === "gone" ? '<span class="muted">Out of reach</span>' : "Still open");
    const came = b.most > b.paid ? `Paid so far: ${moneyFull(b.paid)}. The season can pay ${moneyFull(b.most)} at most: a deep run pays its biggest step, not every step on the way.` : b.paid ? `The season paid ${moneyFull(b.paid)}.` : "The season paid no bonus.";
    html += `<section class="panel"><h2>${b.season} bonuses <small>${b.usual ? "what this job usually pays" : "written in your deal"}</small></h2>${stTable('class="plain" data-key="yd-season"', '<tr><th class="l">For</th><th class="num">Pays</th><th class="l">This season</th><th class="l">This team lately</th></tr>', b.rows.map((r) => `<tr><td class="l wrap"><b>${esc(r.label)}</b>${r.rule ? `<small>${esc(r.rule)}</small>` : ""}</td><td class="num">${moneyFull(r.pays)}</td><td class="l wrap">${state(r)}</td><td class="l wrap">${esc(r.lately || "")}</td></tr>`).join(""), { text: true, sort: false, find: false, cols: false })}<p class="sub">${came}</p></section>`;
  }
  if (c && c.agent) html += ydAgentCard(c.agent, '<div class="st-actions"><button class="st-btn small glass" data-act="yddrop">Let the agent go</button></div>');
  else if (list) html += ydAgentList(list);
  if (y.owed.length) html += `<section class="panel"><h2>What you're still owed</h2>${y.owed.map((t) => `<p class="sub">${esc(t)}</p>`).join("")}</section>`;
  if (y.exit) html += `<section class="panel"><h2>The deal you left</h2><p class="sub">${esc(y.exit)}</p></section>`;
  if (c && c.past.length) html += `<section class="panel"><h2>Deals behind you</h2>${stTable('class="plain" data-key="yd-past"', '<tr><th class="l">Job</th><th class="l">Signed</th><th class="l">Ended</th><th class="l">The deal</th><th class="num">Bonuses paid</th></tr>', c.past.map((p) => `<tr><td class="l wrap"><b>${esc(p.team)}</b><small>${esc(p.title)}</small></td><td class="l">${esc(p.signed)}</td><td class="l">${esc(p.ended)}</td><td class="l wrap">${esc(p.line)}</td><td class="num">${p.paid ? moneyFull(p.paid) : "None"}</td></tr>`).join(""), { text: true, sort: false, find: false, cols: false })}</section>`;
  return `<div class="ctr ydeal">${html}</div>`;
}

// The way to it from your boss's page (people.js).
const ydDoor = (d) => (!d ? "" : d.open ? ydGo("yourdeal", {}, "Read the new deal", "small glass") : d.can_ask ? '<button class="st-btn small glass" data-act="ydopen">Ask for a new deal</button>' : "");

// ---------- an offer's deal on its card in the job market (fo-school.js) ----------
function ydOffer(o) {
  const d = o.deal;
  if (!d) return "";
  return `<dl class="ctr-list yd-list">${d.facts.map((f) => `<div><dt>${esc(f.label)}</dt><dd>${esc(f.text)}</dd></div>`).join("")}</dl>${d.low.length ? `<p class="yd-low">${d.low.map(esc).join(" ")}</p>` : ""}${d.agreed ? '<p><span class="st-pill good">You have a deal</span></p>' : d.last ? '<p><span class="st-pill gold">Their last number</span></p>' : ""}`;
}

// ---------- actions ----------
async function ydSet(el) {
  const d = S.keep.yourdeal, root = ydRoot(el);
  if (!d || !root) return;
  if (el.matches("input")) {
    const i = el.dataset.i, was = i == null ? d.terms.salary : d.terms.bonuses[Number(i)];
    const v = ydSum(el.value, Number(el.dataset.like) || was);
    if (v == null) { el.value = moneyFull(was); toast('Type a sum, such as "$6.1m" or "450k".'); return; }
    d.terms = i == null ? { ...d.terms, salary: v } : { ...d.terms, bonuses: d.terms.bonuses.map((x, k) => (k === Number(i) ? v : x)) };
  } else {
    const v = el.value;
    d.terms = { ...d.terms, [el.dataset.yd]: v === "true" ? true : v === "false" ? false : Number(v) };
  }
  // The game hears it in the steps people talk in and says what it comes to.
  // A later change of yours has its own answer coming.
  const n = ++d.n;
  const r = await api("your_deal_weigh", { ...ydWho(el), terms: d.terms });
  if (d.n !== n || S.keep.yourdeal !== d) return;
  d.terms = r.terms;
  d.draft = r;
  const on = new Set(r.changed.map((c) => c[0]));
  for (const tr of root.querySelectorAll("[data-yd-row]")) tr.classList.toggle("yd-on", on.has(tr.dataset.ydRow));
  for (const box of root.querySelectorAll("input[data-yd]")) box.value = moneyFull(box.dataset.i == null ? d.terms.salary : d.terms.bonuses[Number(box.dataset.i)]);
  const most = root.querySelector("[data-yd-most]");
  if (most) most.textContent = ydMost(r.worth.bonuses);
  root.querySelector("[data-yd-move]").innerHTML = ydMove(d.x, d);
  root.querySelector("[data-yd-worth]").innerHTML = ydWorth(d.x, d);
}
document.addEventListener("change", async (ev) => {
  const el = ev.target instanceof Element ? ev.target.closest("[data-yd], [data-yd-lead]") : null;
  if (!el) return;
  if (el.dataset.ydLead !== undefined) { if (S.keep.yourdeal) S.keep.yourdeal.lead = el.value; return; }
  try { await ydSet(el); } catch (e) { toast(e.message); }
});
// A job begun or ended by it: Home, with no way back into the old one.
function ydHome(status, text) {
  S.status = status;
  toast(text);
  closeBeside();
  S.back = [];
  S.fwd = [];
  go("home", {}, false);
}
Object.assign(CORE_MORE, {
  ydask: async (el) => {
    const d = S.keep.yourdeal;
    if (!d) return;
    try {
      const r = await api("your_deal_ask", { ...ydWho(el), terms: d.terms, lead: d.lead || null });
      if (r.gone) S.keep.ydgone = { link: d.x.man.link, title: d.x.man.title, said: r.said, tell: r.tell };
      S.status = await api("status");
      await ydAgain(el);
    } catch (e) { toast(e.message); }
  },
  ydfinish: async (el) => {
    try {
      const r = await api("your_deal_finish", ydWho(el));
      S.status = r.status;
      toast(r.text);
      await ydAgain(el);
    } catch (e) { toast(e.message); }
  },
  // The game asks first, with the deal's terms and what signing ends.
  ydsign: async (el) => {
    try {
      if (el.dataset.k != null) {
        const r = await api("market_accept", { k: Number(el.dataset.k) });
        return ydHome(r.status, r.text);
      }
      const r = await api("your_deal_sign");
      S.status = r.status;
      toast(r.text);
      closeBeside();
      go("you", { tab: "Contract" });
    } catch (e) { toast(e.message); }
  },
  ydleave: async (el) => {
    try {
      if (el.dataset.k != null) {
        const r = await api("market_decline", { k: Number(el.dataset.k) });
        S.status = await api("status");
        toast(r.text);
        closeBeside();
        return go("market");
      }
      const r = await api("your_deal_leave");
      if (r.status.seat && r.status.seat.out_of_work) return ydHome(r.status, r.text);
      S.status = r.status;
      toast(r.text);
      closeBeside();
      go("you", { tab: "Contract" });
    } catch (e) { toast(e.message); }
  },
  // A new deal at your own job: asked for, or with another team's offer in
  // your hand.
  ydopen: async (el) => {
    try {
      const r = await api("your_deal_open");
      S.status = r.status;
      if (r.open) return go("yourdeal");
      toast(r.text);
      await refresh(el);
    } catch (e) { toast(e.message); }
  },
  ydshop: async (el) => {
    try {
      const r = await api("your_deal_shop", { k: Number(el.dataset.k) });
      S.status = r.status;
      if (r.open) return go("yourdeal");
      toast(r.text);
      await refresh(el);
    } catch (e) { toast(e.message); }
  },
  ydhire: async (el) => {
    try { toast((await api("your_agent_hire", { agent: Number(el.dataset.id) })).text); await refresh(el); } catch (e) { toast(e.message); }
  },
  yddrop: async (el) => {
    try { toast((await api("your_agent_drop")).text); await refresh(el); } catch (e) { toast(e.message); }
  },
});
