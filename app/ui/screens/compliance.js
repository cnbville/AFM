/* Compliance (infractions lane IS1; docs/design/infractions.md IN4, IN14).
 * Your college's compliance office on three tabs:
 *
 *   The office   its director and staff, how much you back it, what it
 *                watches and what it has reported itself.
 *   Your risks   what waits for you, cases still open, breaks you know of
 *                that are not out, what earlier cases hold you to, and what
 *                the school's record would bring to a new case.
 *   The rules    the recruiting calendar's periods, how a case runs, and
 *                your era's rules in plain words.
 *
 *   compliance   { tab } opens a tab ("office", "risks", "rules").
 *
 * It reads `compliance` (lane_compliance.rs), which sends only what you
 * would know, and sets the backing with `compliance_back` (a big action:
 * it asks first). Press Box: raised panels, hairlines, monochrome bars; gold
 * only for what is yours now (today's period, a matter waiting for you),
 * amber only for what counts against you. Every class is cmpl- so the
 * app's global names never restyle it. */
"use strict";

I.compliance = '<path d="M12 3.5 5 6v5.5c0 4.3 2.9 7.6 7 9 4.1-1.4 7-4.7 7-9V6z"/><path d="m9 12 2.2 2.2L15.2 10"/>';
CRUMBS.compliance = "Compliance";
GOTO.compliance = () => [["Staff", "people_staff"], ["Calendar", "calendar"], ["Finances", "money"]];

const CMPL_TABS = [["office", "The office"], ["risks", "Your risks"], ["rules", "The rules"]];

screens.compliance = async (args) => {
  const x = await api("compliance", {});
  title("Compliance", x.program || "");
  if (x.none) return `<div class="pad cmpl"><section class="panel">${stEmpty("", esc(x.none))}</section></div>`;
  const K = keep("compliance", { tab: "office" });
  if (args && args.tab && args.tab !== K.arg) { K.tab = args.tab; K.arg = args.tab; }
  const tab = CMPL_TABS.some(([k]) => k === K.tab) ? K.tab : "office";
  const waits = x.waiting.length;
  const tabs = stTabs('aria-label="Compliance"', CMPL_TABS.map(([k, n]) => [k, n, { badge: k === "risks" && waits ? waits : null }]), tab, { act: "cmpltab" });
  const talk = x.head ? '<button type="button" class="st-btn small glass" data-act="cmpltalk">Talk to the director</button>' : "";
  const body = tab === "risks" ? cmplRisks(x) : tab === "rules" ? cmplRules(x) : cmplOffice(x);
  return `<div class="pad cmpl">${pageHead({ kicker: esc(x.program), title: "Compliance", actions: talk, goto: gotoFor("compliance", args, x) })}${tabs}${body}</div>`;
};

const cmplN = (n, one, many) => `${n} ${n === 1 ? one : many}`;
const cmplHead = (name, note) => `<div class="cmpl-ph"><h2>${name}</h2>${note ? `<small>${note}</small>` : ""}</div>`;

// ---------- the office ----------
function cmplOffice(x) {
  return `<div class="cmpl-two"><section class="panel cmpl-p">${cmplPeople(x)}</section><section class="panel cmpl-p">${cmplBacking(x)}</section></div>
    <section class="panel cmpl-p">${cmplHead("What it watches", "Of the breaks at your program, how many it finds itself inside a year")}${cmplWatch(x.watch)}</section>
    <section class="panel cmpl-p">${cmplHead("What it reported", "The school's own reports. A history of small ones counts for you in a bigger case")}${cmplReports(x.reports)}</section>`;
}

function cmplPeople(x) {
  const o = x.office;
  const st = o.standing;
  const where = st ? `${st.tied ? "Tied for " : ""}${ordinal(st.rank)} of ${st.of} in the ${esc(st.conference)} by size` : "";
  const line = (p, job) => `<div class="cmpl-man"><b>${esc(p.name)}</b><span>${job}</span><small>${p.age != null ? `${p.age}, ` : ""}here since ${p.since}</small></div>`;
  return `${cmplHead("The office", where)}
    <div class="cmpl-big"><b>${esc(o.strength)}</b><span>${cmplN(o.people, "person", "people")}</span></div>
    <div class="cmpl-men">${line(o.director, o.half ? "Director, half time" : "Director")}${o.staff.map((p) => line(p, "Compliance staff")).join("")}</div>`;
}

const CMPL_BACK = { lean: "Lean", standard: "Standard", full: "Full" };
function cmplBacking(x) {
  const o = x.office;
  const now = o.plans && o.plans.find((p) => p.now);
  const rows = (o.plans || []).map((p) => {
    const cost = p.extra > 0 ? `${money(p.extra)} more a year` : p.extra < 0 ? `${money(-p.extra)} less a year` : "In the budget";
    return `<div class="cmpl-plan${p.now ? " on" : ""}"><b>${CMPL_BACK[p.key]}</b><span>${cmplN(p.people, "person", "people")}</span><span>${esc(p.strength)}</span><span>Finds ${p.slips}% of mistakes</span><small>${esc(cost)}</small></div>`;
  }).join("");
  const pick = x.head
    ? stSwitch('aria-label="How much you back the office"', (o.plans || []).map((p) => [p.key, CMPL_BACK[p.key]]), now ? now.key : "", { act: "cmplback" })
    : '<p class="cmpl-dim">Your head coach decides how much the office gets.</p>';
  return `${cmplHead("How much you back it")}${pick}<div class="cmpl-plans">${rows}</div>
    <p class="cmpl-line">A stronger office teaches your staff the rules, so they make fewer mistakes, and finds more of what goes wrong before the NCAA does.</p>`;
}

function cmplWatch(rows) {
  const head = '<tr><th class="l">Break</th><th class="l">What it reads</th><th class="l">It finds</th></tr>';
  const body = rows.map((r) => `<tr><td class="l"><b>${esc(r.what)}</b></td><td class="l">${esc(r.how)}</td><td class="l" data-v="${r.share}"><span class="cmpl-share"><i class="cmpl-bar" aria-hidden="true"><u style="width:${Math.max(1, Math.min(100, r.share))}%"></u></i>${esc(r.often)}</span></td></tr>`).join("");
  return stTable('class="plain" data-key="complwatch"', head, body, { text: true, find: false, cols: false, pin: 1 });
}

function cmplReports(rows) {
  if (!rows.length) return stEmpty("small", "The office has reported nothing yet.", "A small slip goes to the NCAA the month the office finds it. Anything bigger waits for the head coach.");
  const head = '<tr><th class="l">Day</th><th class="l">Level</th><th class="l">What happened</th><th class="l">How it came out</th><th class="l">What came of it</th></tr>';
  // Each head coach's years under his name, yours first; no names when it
  // was all in your time.
  const named = rows.some((r) => r.under);
  let coach = null;
  const group = (r) => {
    const who = r.yours ? "you" : r.under && rich(r.under);
    if (!named || !who || coach === who) return "";
    coach = who;
    return `<tr class="group"><td colspan="5">Under ${who}</td></tr>`;
  };
  const body = rows.map((r) => `${group(r)}<tr><td class="l" data-v="${esc(r.day)}">${esc(r.when)}</td><td class="l cmpl-nowrap">${esc(r.grade)}</td><td class="l wrap"><b>${rich(r.who)}</b><br>${esc(r.what)}</td><td class="l wrap">${rich(r.found)}</td><td class="l wrap${r.open ? " cmpl-dim" : ""}">${esc(r.outcome)}</td></tr>`).join("");
  return stTable('class="plain" data-key="complreports"', head, body, { text: true, noun: ["report", "reports"], cols: false, pin: 1 });
}

// ---------- your risks ----------
function cmplRisks(x) {
  const wait = x.waiting.length
    ? `<section class="panel cmpl-p cmpl-now">${cmplHead("Waiting for you")}${x.waiting.map((s) => `<div class="cmpl-row"><span><b>${esc(s.title)}</b><small>${esc(s.when)}</small></span>${linkTo("people_scene", { id: s.scene }, s.due ? "Open it" : "See it", "st-btn small primary")}</div>`).join("")}</section>`
    : "";
  const open = x.open.length
    ? x.open.map((c) => `<div class="cmpl-item bad"><b>${esc(c.into)}</b><p>${esc(c.stands)}</p><small>${esc(c.forum)}${c.opened ? `, opened ${esc(c.opened)}` : ""}</small></div>`).join("")
    : stEmpty("small", "No case is open at the program.");
  return `${wait}<div class="cmpl-two">
      <section class="panel cmpl-p">${cmplHead("Open cases")}${open}</section>
      <section class="panel cmpl-p">${cmplHead("What holds you today", "From earlier cases")}${cmplLimits(x.limits)}</section>
    </div>
    <section class="panel cmpl-p">${cmplHead("What you know that isn't out", "Only what you did, or were told")}${cmplKnown(x.known)}</section>
    <section class="panel cmpl-p">${cmplHead("If a case opened today", "What the school's record would bring to it")}${cmplRecord(x.record)}</section>
    ${x.past.length ? `<section class="panel cmpl-p">${cmplHead("Decided cases", "The last ten years")}${x.past.map((c) => `<div class="cmpl-item"><b>${esc(c.into)}</b>${c.ruling ? `<p>${esc(c.ruling)}</p>` : ""}<small>${esc(c.forum)}, ${esc(c.when)}</small></div>`).join("")}</section>` : ""}`;
}

function cmplLimits(rows) {
  if (!rows.length) return stEmpty("small", "Nothing. No probation, bans or limits.");
  return rows.map((l) => `<div class="cmpl-row"><span><b>${rich(l.what)}</b><small>${esc(l.why)}</small></span><span class="cmpl-until">${l.until ? `Through ${esc(l.until)}` : ""}</span></div>`).join("");
}

function cmplKnown(rows) {
  if (!rows.length) return stEmpty("small", "You know of nothing the NCAA hasn't heard.", "The office brings you anything bigger than a slip as soon as it finds it.");
  return rows.map((k) => `<div class="cmpl-item bad"><b>${k.yours ? "You" : rich(k.who)}: ${esc(k.what)}</b>
      <p>${esc(k.rule)}, ${esc(k.grade)}. ${esc(k.when)} at ${esc(k.at)}.</p>
      <dl class="cmpl-dl"><dt>Who knows</dt><dd>${esc(k.knows)}, and you</dd><dt>How long</dt><dd>${esc(k.until)}</dd><dt>What it costs</dt><dd>${esc(k.costs)}</dd></dl></div>`).join("");
}

function cmplRecord(r) {
  const list = (name, v, cls, none) => `<div class="cmpl-side ${cls}"><h3>${name}</h3>${v.length ? `<ul>${v.map((t) => `<li>${esc(t)}</li>`).join("")}</ul>` : `<p class="cmpl-dim">${none}</p>`}</div>`;
  return `<div class="cmpl-three">${list("For the school", r.for, "", "Nothing yet")}${list("Against it", r.against, "bad", "Nothing")}${list("What would help", r.missing, "", "Nothing more: the record is as good as it gets")}</div>
    ${r.answers ? `<p class="cmpl-line">If someone on your staff breaks a rule and you knew nothing of it: <b>${esc(r.answers.charAt(0).toLowerCase() + r.answers.slice(1))}</b>. A head coach is held responsible unless you can show you taught the rules and watched.</p>` : ""}`;
}

// ---------- the rules ----------
function cmplRules(x) {
  const now = x.periods.find((p) => p.now);
  const rows = x.periods.map((p) => `<tr${p.now ? ' class="cmpl-today"' : ""}><td class="l"><b class="cmpl-per ${p.key}">${esc(p.name)}</b></td><td class="l">${rich(p.from)} to ${rich(p.to)}</td><td class="num">${p.days}</td><td class="l wrap">${esc(p.means)}</td></tr>`).join("");
  const today = now ? `${esc(now.name)} period today, ${now.left ? `${cmplN(now.left, "day", "days")} left` : "its last day"}` : "";
  const cal = stTable('class="plain" data-key="complperiods"', '<tr><th class="l">Period</th><th class="l">When</th><th class="num">Days</th><th class="l">What you may do</th></tr>', rows, { text: true, find: false, cols: false, pin: 1, sort: false });
  const groups = [];
  for (const r of x.rules) {
    const g = groups.find((v) => v.name === r.group) || (groups.push({ name: r.group, rows: [] }), groups[groups.length - 1]);
    g.rows.push(r);
  }
  const rule = (r) => `<details class="cmpl-rule"><summary><b>${esc(r.name)}</b>${r.new ? `<span class="cmpl-new">New since ${esc(r.new)}</span>` : ""}${r.idle != null ? `<span class="cmpl-new">Not enforced${r.idle ? ` since ${esc(r.idle)}` : ""}</span>` : ""}<small>${esc(r.what)}</small></summary>
      <dl class="cmpl-dl"><dt>What it costs</dt><dd>${esc(r.costs)}</dd><dt>Who it binds</dt><dd>${esc(capCap(r.binds))}</dd>${r.cite ? `<dt>The rule</dt><dd>${esc(r.cite)}</dd>` : ""}</dl></details>`;
  const coming = x.coming.length ? `<section class="panel cmpl-p">${cmplHead("On the table", "Changes the NCAA and the Commission are weighing")}${x.coming.map((c) => `<div class="cmpl-row"><span><b>${esc(c.name)}</b><small>${esc(c.what)}</small></span><span class="cmpl-until">${c.passed ? "In force" : "Not passed"}</span></div>`).join("")}</section>` : "";
  return `<section class="panel cmpl-p">${cmplHead("The recruiting calendar", today)}${cal}</section>
    <section class="panel cmpl-p">${cmplHead("The rules today", "Press one for what it costs")}${groups.map((g) => `<div class="cmpl-grp"><h3>${esc(g.name)}</h3>${g.rows.map(rule).join("")}</div>`).join("")}</section>
    <div class="cmpl-two"><section class="panel cmpl-p">${cmplHead("How a case runs")}<ol class="cmpl-steps">${x.runs.map((t) => `<li>${esc(t)}</li>`).join("")}</ol></section>${coming}</div>`;
}

Object.assign(CORE_MORE, {
  cmpltab: (el) => { keep("compliance", {}).tab = el.dataset.v; refresh(el); },
  // Backing the office hires or lets people go today: api() asks first.
  cmplback: async (el) => {
    if (el.getAttribute("aria-pressed") === "true") return;
    try {
      await api("compliance_back", { backing: el.dataset.v });
      toast(`Your compliance office is now ${CMPL_BACK[el.dataset.v].toLowerCase()}.`);
      refresh(el);
    } catch (e) { toast(e.message || String(e)); }
  },
  // A sit-down with your director, as from any other door.
  cmpltalk: async () => {
    try {
      const s = await api("people_sitdown", { compliance: true });
      go("people_scene", { id: s.id });
    } catch (e) { toast(e.message || String(e)); }
  },
});
