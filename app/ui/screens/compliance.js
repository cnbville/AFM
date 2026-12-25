/* Compliance (infractions lane IS1; docs/design/infractions.md IN4, IN14).
 * Your college's compliance office on four tabs:
 *
 *   The office   its director and staff, how much you back it, what it
 *                watches and what it has reported itself.
 *   Your risks   what waits for you, cases still open, breaks you know of
 *                that are not out, what earlier cases hold you to, and what
 *                the school's record would bring to a new case.
 *   Progress rate  the NCAA's Academic Progress Rate: its last ruling, the
 *                next one as it stands, the years behind it and who cost
 *                points (FBS and FCS).
 *   The rules    the recruiting calendar's periods, how a case runs, and
 *                your era's rules in plain words.
 *
 * A high school has no office and a club's reports by itself, so those
 * seats open on Where you stand (the risks tab's key): their cases, what
 * earlier rulings hold them to and what the association or the league
 * office asks. At every seat your own suspension stands above the tabs.
 *
 *   compliance   { tab } opens a tab ("office", "risks", "progress", "rules").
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
GOTO.compliance = () => [["Cases", "compliance_case"], ...(seatKind() === "hs" ? [["School office", "school"]] : []), ["Staff", "people_staff"], ["Calendar", "calendar"], ["Finances", "money"], ["Infractions elsewhere", "infractions"]];

const CMPL_TABS = {
  college: [["office", "The office"], ["risks", "Your risks"], ["progress", "Progress rate"], ["rules", "The rules"]],
  hs: [["risks", "Where you stand"], ["rules", "The rules"]],
  nfl: [["risks", "Where you stand"], ["office", "The office"], ["rules", "The rules"]],
};

screens.compliance = async (args) => {
  const x = await api("compliance", {});
  title("Compliance", x.program || "");
  if (x.none) return `<div class="pad cmpl"><section class="panel">${stEmpty("", esc(x.none))}</section></div>`;
  const K = keep("compliance", {});
  if (args && args.tab && args.tab !== K.arg) { K.tab = args.tab; K.arg = args.tab; }
  const list = CMPL_TABS[x.level].filter(([k]) => k !== "progress" || x.progress);
  const tab = list.some(([k]) => k === K.tab) ? K.tab : list[0][0];
  const waits = x.waiting.length;
  const tabs = stTabs('aria-label="Compliance"', list.map(([k, n]) => [k, n, { badge: k === "risks" && waits ? waits : null }]), tab, { act: "cmpltab" });
  const college = x.level === "college";
  const talk = college && x.head ? '<button type="button" class="st-btn small glass" data-act="cmpltalk">Talk to the director</button>' : "";
  const body = tab === "progress" ? cmplProgress(x.progress) : tab === "risks" ? (college ? cmplRisks(x) : cmplStand(x)) : tab === "rules" ? (college ? cmplRules(x) : cmplBook(x)) : college ? cmplOffice(x) : cmplClubOffice(x);
  return `<div class="pad cmpl">${pageHead({ kicker: esc(x.program), title: "Compliance", actions: talk, goto: gotoFor("compliance", args, x) })}${x.suspension.map(cmplSits).join("")}${tabs}${body}</div>`;
};

const cmplN = (n, one, many) => `${n} ${n === 1 ? one : many}`;
const cmplHead = (name, note) => `<div class="cmpl-ph"><h2>${name}</h2>${note ? `<small>${note}</small>` : ""}</div>`;

// ---------- your own suspension, at every seat ----------
function cmplSits(s) {
  const on = s.state === "now" || s.state === "ahead";
  const into = s.into ? (s.case != null ? linkTo("compliance_case", { id: s.case }, esc(s.into)) : esc(s.into)) : "";
  if (!on) {
    return `<section class="panel cmpl-p"><div class="cmpl-row cmpl-lone"><span><b>${esc(s.what)}</b><small>${esc(s.by)}${into ? `. ${into}` : ""}${s.waits ? `. ${esc(s.waits)}` : ""}</small></span><span class="cmpl-until">${s.state === "served" && s.back ? `Back since ${esc(s.back)}` : ""}</span></div></section>`;
  }
  const game = (g) => `${g.home ? "" : "at "}${teamChip(g.opp, 18)}`;
  const n = s.games.length;
  const strip = n
    ? `<ol class="cmpl-games">${s.games.map((g) => `<li class="${g.done ? "done" : ""}"><time datetime="${esc(g.day)}">${esc(g.when)}</time><span>${game(g)}</span><small>${g.done ? "Missed" : "Ahead"}</small></li>`).join("")}${s.next ? `<li class="back"><time datetime="${esc(s.next.day)}">${esc(s.next.when)}</time><span>${game(s.next)}</span><small>You're back</small></li>` : ""}</ol>`
    : `<p class="cmpl-dim">${s.back ? "None of your games on the schedule today falls inside it." : ""}</p>`;
  const facts = [
    ["Ruled by", esc(s.by)], into ? ["What for", into] : null, ["Since", esc(s.from)],
    s.back ? ["Back on", esc(s.back)] : null, s.appeal ? ["The appeal", esc(s.appeal)] : null,
    ["Your games", `${rich(s.who)} ${s.state === "ahead" ? "will have" : "has"} them. ${esc(s.record)}`],
    s.week ? ["The week", esc(s.week)] : null,
  ].filter(Boolean);
  if (s.state === "ahead") facts.find((f) => f[0] === "Since")[0] = "Starts";
  return `<section class="panel cmpl-p cmpl-sits" aria-label="Your suspension"><div class="cmpl-big"><b>${esc(s.what)}</b><span>${n ? `${cmplN(s.left, "game", "games")} to go` : ""}</span></div>${strip}
    <dl class="cmpl-dl cmpl-facts">${facts.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl></section>`;
}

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
    <div class="cmpl-big"><b>${o.strength ? esc(o.strength) : cmplN(o.people, "person", "people")}</b><span>${o.strength ? cmplN(o.people, "person", "people") : ""}</span></div>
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

function cmplReports(rows, level = "college") {
  const college = level === "college";
  if (!rows.length && !college) return stEmpty("small", level === "hs" ? "The school has reported nothing." : "The office has reported nothing.", level === "hs" ? "What your athletic office finds comes to you first, through your principal." : "It tells the league itself, whatever it finds.");
  if (!rows.length) return stEmpty("small", "The office has reported nothing yet.", "A small slip goes to the NCAA the month the office finds it. Anything bigger waits for the head coach.");
  const head = `<tr><th class="l">Day</th><th class="l">${college ? "Level" : "The rule"}</th><th class="l">What happened</th><th class="l">How it came out</th><th class="l">What came of it</th></tr>`;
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
  const body = rows.map((r) => `${group(r)}<tr><td class="l" data-v="${esc(r.day)}">${esc(r.when)}</td><td class="l cmpl-nowrap">${esc(college ? r.grade : r.rule)}</td><td class="l wrap"><b>${rich(r.who)}</b><br>${esc(r.what)}</td><td class="l wrap">${rich(r.found)}</td><td class="l wrap${r.open ? " cmpl-dim" : ""}">${r.case != null ? linkTo("compliance_case", { id: r.case }, esc(r.outcome)) : esc(r.outcome)}</td></tr>`).join("");
  return stTable('class="plain" data-key="complreports"', head, body, { text: true, noun: ["report", "reports"], cols: false, pin: 1 });
}

// ---------- your risks ----------
const cmplWaiting = (x) => (x.waiting.length
  ? `<section class="panel cmpl-p cmpl-now">${cmplHead("Waiting for you")}${x.waiting.map((s) => `<div class="cmpl-row"><span><b>${esc(s.title)}</b><small>${esc(s.when)}</small></span>${linkTo("people_scene", { id: s.scene }, s.due ? "Open it" : "See it", "st-btn small primary")}</div>`).join("")}</section>`
  : "");
const cmplOpen = (x, none) => (x.open.length
  ? x.open.map((c) => `<div class="cmpl-item bad"><b>${linkTo("compliance_case", { id: c.id }, esc(c.into))}</b><p>${esc(c.stands)}</p><small>${esc(c.forum)}${c.opened ? `, opened ${esc(c.opened)}` : ""}</small></div>`).join("")
  : stEmpty("small", none));
const cmplPast = (x) => (x.past.length
  ? `<section class="panel cmpl-p">${cmplHead("Decided cases", "The last ten years")}${x.past.map((c) => `<div class="cmpl-item"><b>${linkTo("compliance_case", { id: c.id }, esc(c.into))}</b>${c.ruling ? `<p>${esc(c.ruling)}</p>` : ""}<small>${esc(c.forum)}, ${esc(c.when)}</small></div>`).join("")}</section>`
  : "");

function cmplRisks(x) {
  return `${cmplWaiting(x)}<div class="cmpl-two">
      <section class="panel cmpl-p">${cmplHead("Open cases")}${cmplOpen(x, "No case is open at the program.")}</section>
      <section class="panel cmpl-p">${cmplHead("What holds you today", "From earlier cases and your players' grades")}${cmplLimits(x.limits)}</section>
    </div>
    <section class="panel cmpl-p">${cmplHead("What you know that isn't out", "Only what you did, or were told")}${cmplKnown(x.known)}</section>
    <section class="panel cmpl-p">${cmplHead("If a case opened today", "What the school's record would bring to it")}${cmplRecord(x.record)}</section>
    ${cmplPast(x)}`;
}

// Where you stand at a high school or a club: no record to weigh, and at a
// high school what the school reported itself (a club's is on The office).
function cmplStand(x) {
  const hs = x.level === "hs";
  const none = x.head ? (hs ? "No case is open at the school." : "The league isn't looking into the club.") : "None that is public. Your head coach hears of one first.";
  return `${cmplWaiting(x)}<div class="cmpl-two">
      <section class="panel cmpl-p">${cmplHead("Open cases")}${cmplOpen(x, none)}</section>
      <section class="panel cmpl-p">${cmplHead("What holds the team today", "From earlier rulings")}${cmplLimits(x.limits, hs ? "Nothing. No probation, bans or players ruled out." : "Nothing. No forfeited picks and nobody sitting.")}</section>
    </div>
    <section class="panel cmpl-p">${cmplHead("What you know that isn't out", "Only what you did, or were told")}${cmplKnown(x.known, hs ? "You know of nothing the association hasn't heard." : "You know of nothing the league hasn't heard.", hs ? "Your principal brings you what the athletic office finds." : "The club's office tells the league what it finds by itself.")}</section>
    ${hs ? `<section class="panel cmpl-p">${cmplHead("What the school reported", "Its own word to the association eases a ruling")}${cmplReports(x.reports, "hs")}</section>` : ""}${cmplPast(x)}`;
}

// A club's office: its people and its reports. It works for the club, so
// its size isn't yours to set.
function cmplClubOffice(x) {
  if (!x.office) return `<section class="panel cmpl-p">${stEmpty("small", "The club's compliance office isn't staffed yet.")}</section>`;
  return `<div class="cmpl-two"><section class="panel cmpl-p">${cmplPeople(x)}</section>
      <section class="panel cmpl-p">${cmplHead("What it does")}<ul class="cmpl-steps"><li>Checks the payroll and every contract before it goes to the league.</li><li>Teaches the staff the practice rules, the injury report and the gambling policy.</li><li>Tells the league what it finds right away. It doesn't ask you first.</li></ul><p class="cmpl-dim">The club sets its size, not the coach.</p></section></div>
    <section class="panel cmpl-p">${cmplHead("What it reported", "The club's own word to the league eases a ruling")}${cmplReports(x.reports, "nfl")}</section>`;
}

function cmplLimits(rows, none = "Nothing. No probation, bans or limits.") {
  if (!rows.length) return stEmpty("small", none);
  return rows.map((l) => `<div class="cmpl-row"><span><b>${rich(l.what)}</b><small>${esc(l.why)}</small></span><span class="cmpl-until">${l.until ? `Through ${esc(l.until)}` : ""}</span></div>`).join("");
}

// Who did it and what: your own act already starts with "You".
function cmplDid(k) {
  if (!k.yours) return `${rich(k.who)}: ${esc(k.what)}`;
  return /^You\b/.test(k.what) ? esc(k.what) : `You: ${esc(k.what)}`;
}

function cmplKnown(rows, none = "You know of nothing the NCAA hasn't heard.", why = "The office brings you anything bigger than a slip as soon as it finds it.") {
  if (!rows.length) return stEmpty("small", none, why);
  return rows.map((k) => `<div class="cmpl-item bad"><b>${cmplDid(k)}</b>
      <p>${esc(k.rule)}, ${esc(k.grade)}. ${esc(k.when)} at ${esc(k.at)}.</p>
      <dl class="cmpl-dl"><dt>Who knows</dt><dd>${k.knows === "Nobody else" ? "Only you" : `${esc(k.knows)}, and you`}</dd><dt>How long</dt><dd>${esc(k.until)}</dd><dt>What it costs</dt><dd>${esc(k.costs)}</dd></dl></div>`).join("");
}

function cmplRecord(r) {
  const list = (name, v, cls, none) => `<div class="cmpl-side ${cls}"><h3>${name}</h3>${v.length ? `<ul>${v.map((t) => `<li>${esc(t)}</li>`).join("")}</ul>` : `<p class="cmpl-dim">${none}</p>`}</div>`;
  return `<div class="cmpl-three">${list("For the school", r.for, "", "Nothing yet")}${list("Against it", r.against, "bad", "Nothing")}${list("What would help", r.missing, "", "Nothing more: the record is as good as it gets")}</div>
    ${r.answers ? `<p class="cmpl-line">If someone on your staff breaks a rule and you knew nothing of it: <b>${esc(r.answers.charAt(0).toLowerCase() + r.answers.slice(1))}</b>. A head coach is held responsible unless you can show you taught the rules and watched.</p>` : ""}`;
}

// ---------- the progress rate ----------
/* The NCAA's Academic Progress Rate (world/apr.rs): each scholarship man
 * earns a point a term for passing and one for coming back or graduating.
 * Under the line over four years costs practice time and the postseason. */
function cmplProgress(p) {
  const under = (v) => (v != null && v < p.line ? " cmpl-bad" : "");
  const rate = (v) => `<b class="${under(v).trim()}">${v}</b>`;
  const st = p.standing;
  const where = st ? `${st.tied ? "Tied for " : ""}${ordinal(st.rank)} of ${st.of} in the ${esc(st.conference)}, which averages ${st.average}` : "";
  const takes = (r) => (r.costs.length ? `<ul class="cmpl-steps">${r.costs.map((t) => `<li>${esc(t)}</li>`).join("")}</ul>` : `<p class="cmpl-line">No penalty.</p>`)
    + (r.relief ? `<p class="cmpl-dim">It keeps the postseason: ${esc(r.relief)}.</p>` : "");
  const last = p.last
    ? `<div class="cmpl-big">${rate(p.last.rate)}<span>For the ${p.last.season} season. The line is ${p.line}</span></div>${takes(p.last)}`
    : stEmpty("small", "The NCAA hasn't ruled on your program yet.", `It rules once three years are counted. Your first ruling can come in May ${p.first}.`);
  const n = p.next;
  const next = n
    ? `<div class="cmpl-big">${rate(n.four)}<span>${n.years < 4 ? `Over ${cmplN(n.years, "year", "years")}` : "Over four years"}. The last two average ${n.two}</span></div>${n.years < 3
      ? `<p class="cmpl-line">No penalty can come before three years are counted, in May ${p.first}.</p>`
      : `${takes(n.ruling)}${n.judged !== n.four && n.four < p.line ? `<p class="cmpl-dim">With ${n.years < 4 ? "three years counted" : "a squad this small"}, the NCAA reads the best your rate could be: ${n.judged}.</p>` : ""}`}`
    : stEmpty("small", "Nothing is counted for it yet.", "The first points go on the books when a term's grades are in.");
  const years = [...p.running.map((y) => ({ ...y, open: true })), ...p.years];
  const part = (v) => `<td data-v="${v[1] ? v[0] / v[1] : 0}">${v[0]} of ${v[1]}</td>`;
  const table = years.length
    ? stTable('class="plain" data-key="complrate"', '<tr><th class="l">Year</th><th>Rate</th><th>Passed</th><th>Came back or graduated</th><th>Points lost</th></tr>',
      years.map((y) => `<tr><td class="l">${esc(y.year)}${y.open ? ' <small class="cmpl-dim">so far</small>' : ""}</td><td class="${under(y.rate).trim()}">${y.rate}</td>${part(y.grades)}${part(y.back)}<td>${y.lost}</td></tr>`).join(""),
      { text: true, find: false, cols: false, pin: 1 })
    : stEmpty("small", "No year is counted yet.", "The count starts at the next term's census date.");
  const lost = p.lost.length
    ? stTable('class="plain" data-key="compllost"', '<tr><th class="l">Player</th><th class="l">Term</th><th class="l">What happened</th><th>Points</th></tr>',
      p.lost.map((l) => `<tr><td class="l"><b>${rich(l.who)}</b></td><td class="l" data-v="${l.sort}">${esc(l.when)}</td><td class="l wrap">${esc(l.why)}</td><td>${l.points}</td></tr>`).join(""),
      { text: true, noun: ["player", "players"], cols: false, pin: 1 })
    : stEmpty("small", "Nobody has cost the program a point.");
  const past = p.past.length ? `<section class="panel cmpl-p">${cmplHead("Earlier penalties")}${p.past.map((r) => `<div class="cmpl-item bad"><b>${r.season}, a rate of ${r.rate}</b><p>${r.costs.map(esc).join(" ")}</p></div>`).join("")}</section>` : "";
  const how = [
    `Every scholarship player can earn two points a term: one for passing, one for coming back or graduating. The rate is the share earned, out of 1,000.`,
    `Under ${p.line} over four years, the team loses the postseason, 4 of its 20 practice hours a week and a second day a week.`,
    `Under it again, the team loses spring practice, the spring game and half its winter hours too. Three clean years wipe that.`,
    `A player who transfers in good standing or signs as a pro costs nothing. One who fails, or leaves without his degree, does.`,
    `A last two years of 950 or better keeps a repeat team in the postseason.`,
  ];
  return `<div class="cmpl-two">
      <section class="panel cmpl-p">${cmplHead("The NCAA's last ruling", where)}${last}</section>
      <section class="panel cmpl-p">${cmplHead("The next one as it stands", `${esc(p.ruled_on)}, for the ${p.served} season`)}${next}</section>
    </div>
    <section class="panel cmpl-p">${cmplHead("Year by year", "The last four finished years count")}${table}</section>
    <section class="panel cmpl-p">${cmplHead("Who cost points")}${lost}</section>${past}
    <section class="panel cmpl-p">${cmplHead("How it works")}<ol class="cmpl-steps">${how.map((t) => `<li>${esc(t)}</li>`).join("")}</ol></section>`;
}

// ---------- the rules ----------
function cmplRules(x) {
  const now = x.periods.find((p) => p.now);
  const rows = x.periods.map((p) => `<tr${p.now ? ' class="cmpl-today"' : ""}><td class="l"><b class="cmpl-per ${p.key}">${esc(p.name)}</b></td><td class="l">${rich(p.from)} to ${rich(p.to)}</td><td class="num">${p.days}</td><td class="l wrap">${esc(p.means)}</td></tr>`).join("");
  const today = now ? `${esc(now.name)} period today, ${now.left ? `${cmplN(now.left, "day", "days")} left` : "its last day"}` : "";
  const cal = !x.periods.length ? stEmpty("small", "Your level has no recruiting calendar.", "Coaches may meet recruits and visit their schools on any day.") : stTable('class="plain" data-key="complperiods"', '<tr><th class="l">Period</th><th class="l">When</th><th class="num">Days</th><th class="l">What you may do</th></tr>', rows, { text: true, find: false, cols: false, pin: 1, sort: false });
  const coming = x.coming.length ? `<section class="panel cmpl-p">${cmplHead("On the table", "Changes the NCAA and the Commission are weighing")}${x.coming.map((c) => `<div class="cmpl-row"><span><b>${esc(c.name)}</b><small>${esc(c.what)}</small></span><span class="cmpl-until">${c.passed ? "In force" : "Not passed"}</span></div>`).join("")}</section>` : "";
  return `<section class="panel cmpl-p">${cmplHead("The recruiting calendar", today)}${cal}</section>
    ${cmplRuleBook(x)}
    <div class="cmpl-two">${cmplRuns(x)}${coming}</div>`;
}

// The rules at a high school or a club: how a case runs, then the state's
// own penalties beside the book.
function cmplBook(x) {
  const own = x.penalties ? `<section class="panel cmpl-p">${cmplHead("What your state hands out", "For recruiting a boy, or false papers to make him eligible")}<dl class="cmpl-dl cmpl-facts">${x.penalties.map((p) => `<dt>${esc(p.what)}</dt><dd>${esc(p.how)}</dd>`).join("")}</dl></section>` : "";
  return `<div class="cmpl-two">${own}${cmplRuns(x)}</div>${cmplRuleBook(x)}`;
}

const cmplRuns = (x) => `<section class="panel cmpl-p">${cmplHead("How a case runs")}<ol class="cmpl-steps">${x.runs.map((t) => `<li>${esc(t)}</li>`).join("")}</ol></section>`;

function cmplRuleBook(x) {
  const groups = [];
  for (const r of x.rules) {
    const g = groups.find((v) => v.name === r.group) || (groups.push({ name: r.group, rows: [] }), groups[groups.length - 1]);
    g.rows.push(r);
  }
  const rule = (r) => `<details class="cmpl-rule"><summary><b>${esc(r.name)}</b>${r.new ? `<span class="cmpl-new">New since ${esc(r.new)}</span>` : ""}${r.idle != null ? `<span class="cmpl-new">Not enforced${r.idle ? ` since ${esc(r.idle)}` : ""}</span>` : ""}<small>${esc(r.what)}</small></summary>
      <dl class="cmpl-dl"><dt>What it costs</dt><dd>${esc(r.costs)}</dd><dt>Who it binds</dt><dd>${esc(capCap(r.binds))}</dd>${r.cite ? `<dt>The rule</dt><dd>${esc(r.cite)}</dd>` : ""}</dl></details>`;
  return `<section class="panel cmpl-p">${cmplHead("The rules today", "Press one for what it costs")}${groups.map((g) => `<div class="cmpl-grp"><h3>${esc(g.name)}</h3>${g.rows.map(rule).join("")}</div>`).join("")}</section>`;
}

// ---------- the case (lane IS2) ----------
/* compliance_case { id }   one case at your program, school or club: where
 *                          it stands, its timeline, the allegations, the
 *                          people, your choices, the factors and the
 *                          penalties with where each one lands.
 * compliance_case {}       your cases, open ones first.
 * It reads `compliance_case` (lane_compliance/case_page.rs), which sends only
 * what you would know. Amber only for what counts against you; gold only
 * for what waits for you. */
CRUMBS.compliance_case = "Cases";
GOTO.compliance_case = () => [["Compliance", "compliance"], ...(seatKind() === "hs" ? [["School office", "school"]] : []), ["Inbox", "inbox"], ["Infractions elsewhere", "infractions"]];

screens.compliance_case = async (args) => {
  const id = args && args.id != null ? args.id : null;
  const x = await api("compliance_case", id != null ? { id } : {});
  if (x.none) { title("Cases"); return `<div class="pad cmpl"><section class="panel">${stEmpty("", esc(x.none))}</section></div>`; }
  if (id == null) return cmplCaseList(x, args);
  title(plainText(x.into), "Case");
  const st = x.state === "open" ? "Open" : x.state === "closed" ? "Closed" : "Decided";
  const facts = [["Who rules", esc(x.forum)], ["Opened", esc(x.opened || "")], x.decided ? ["Decided", esc(x.decided)] : null, x.grade ? ["Level", esc(x.grade)] : null, x.class ? ["Class", esc(x.class)] : null, x.path ? ["Path", esc(x.path)] : null].filter(Boolean);
  const head = `<section class="panel cmpl-p${x.state === "open" ? " cmpl-case-open" : ""}"><div class="cmpl-big"><b>${esc(x.stands)}</b><span>${st}</span></div>
    ${x.next ? `<p class="cmpl-line">${esc(x.next)}</p>` : ""}${x.ruling ? `<p class="cmpl-line"><b>The ruling:</b> ${rich(x.ruling)}</p>` : ""}${x.how ? `<p class="cmpl-dim">It came out when ${esc(x.how.charAt(0).toLowerCase() + x.how.slice(1))}.</p>` : ""}
    <dl class="cmpl-dl cmpl-facts">${facts.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl></section>`;
  const wait = x.meetings.filter((m) => m.waiting);
  const now = wait.length ? `<section class="panel cmpl-p cmpl-now">${cmplHead("Waiting for you")}${wait.map((m) => `<div class="cmpl-row"><span><b>${esc(m.title)}</b><small>${esc(m.when)}</small></span>${linkTo("people_scene", { id: m.scene }, m.due ? "Open it" : "See it", "st-btn small primary")}</div>`).join("")}</section>` : "";
  return `<div class="pad cmpl">${pageHead({ kicker: rich(x.at), title: esc(x.into), goto: gotoFor("compliance_case", args, x) })}${now}${head}
    <div class="cmpl-two"><section class="panel cmpl-p">${cmplHead("Timeline")}${cmplTimeline(x.timeline)}</section>
      <section class="panel cmpl-p">${cmplHead("Your choices", "What you did in it, and the meetings it brought you")}${cmplChoices(x)}</section></div>
    <section class="panel cmpl-p">${cmplHead("The allegations", x.allegations.decided ? "What was found" : x.allegations.rows.some((r) => r.firm) ? `What it charges, and how firm each one is as the ${x.level === "nfl" ? "club" : "school"}'s counsel reads the record` : "What it is looking into")}${cmplAlleged(x)}</section>
    <section class="panel cmpl-p">${cmplHead("The people")}${cmplPeopleCase(x.people, x.level, x.forum)}</section>
    ${x.factors ? `<section class="panel cmpl-p">${cmplHead("What the decision weighed")}<div class="cmpl-three"><div class="cmpl-side"><h3>For the school</h3>${x.factors.for.length ? `<ul>${x.factors.for.map((t) => `<li>${esc(t)}</li>`).join("")}</ul>` : '<p class="cmpl-dim">Nothing</p>'}</div><div class="cmpl-side bad"><h3>Against it</h3>${x.factors.against.length ? `<ul>${x.factors.against.map((t) => `<li>${esc(t)}</li>`).join("")}</ul>` : '<p class="cmpl-dim">Nothing</p>'}</div></div></section>` : ""}
    <section class="panel cmpl-p">${cmplHead("The penalties", "Each one and where it lands")}${cmplPenalties(x)}</section></div>`;
};

const CMPL_NO_CASE = {
  college: ["No case at your program you know of.", "A break your office finds comes to you through your director of compliance."],
  hs: ["No case at your school you know of.", "A break your athletic office finds comes to you through your principal."],
  nfl: ["No case at your club you know of.", "When the league asks about the club, your owner sits down with you."],
};

function cmplCaseList(x, args) {
  title("Cases", x.place || "");
  const body = x.cases.length
    ? x.cases.map((c) => `<div class="cmpl-row"><span><b>${linkTo("compliance_case", { id: c.id }, esc(c.into))}</b><small>${esc(c.forum)}${c.here ? "" : ` · ${esc(c.at)}`} · ${esc(c.when)}${c.grade ? ` · ${esc(c.grade)}` : ""}</small></span><span class="cmpl-until${c.state === "open" ? " cmpl-bad" : ""}">${esc(c.stands)}</span></div>`).join("")
    : stEmpty("small", ...CMPL_NO_CASE[x.level]);
  return `<div class="pad cmpl">${pageHead({ kicker: esc(x.place || ""), title: "Cases", goto: gotoFor("compliance_case", args, x) })}<section class="panel cmpl-p">${cmplHead("Your cases", "Open ones first")}${body}</section></div>`;
}

function cmplTimeline(rows) {
  if (!rows.length) return stEmpty("small", "Nothing on it yet.");
  return `<ol class="cmpl-time">${rows.map((r) => `<li class="${esc(r.kind)}"><time datetime="${esc(r.day)}">${esc(r.when)}</time><span>${rich(r.what)}</span></li>`).join("")}</ol>`;
}

function cmplChoices(x) {
  const made = x.choices.map((c) => `<div class="cmpl-row"><span><b>${esc(c.what)}</b><small>${rich(c.why)}</small></span></div>`).join("");
  const met = x.meetings.filter((m) => !m.waiting).map((m) => `<div class="cmpl-row"><span><b>${linkTo("people_scene", { id: m.scene }, esc(m.title))}</b><small>${m.outcome ? rich(m.outcome) : m.handed ? "Left to your staff" : ""}</small></span><span class="cmpl-until">${esc(m.when)}</span></div>`).join("");
  if (!made && !met) return stEmpty("small", x.here ? "Nothing yet." : "It ran before your time.", x.state === "open" && x.head ? "Each step that is yours comes to you as a meeting." : "");
  return `${made}${met}`;
}

function cmplAlleged(x) {
  const a = x.allegations;
  const kinds = a.kinds ? `<p class="cmpl-line">The notice of inquiry names <b>${esc(a.kinds.charAt(0).toLowerCase() + a.kinds.slice(1))}</b>. The allegations themselves come with the notice of allegations.</p>` : "";
  const rows = a.rows.map((r) => `<div class="cmpl-item${a.decided ? " bad" : ""}"><b>${cmplDid(r)}</b>
      <p>${esc(r.rule)}, ${esc(r.grade)}. ${esc(r.when)}${r.meant ? "" : ", a mistake"}${r.dollars ? `, ${esc(r.dollars)}` : ""}.</p>
      <dl class="cmpl-dl">${r.came ? `<dt>How it came out</dt><dd>${rich(r.came)}</dd>` : ""}${r.firm ? `<dt>How firm</dt><dd><b class="cmpl-firm ${esc(r.firm.word.toLowerCase().replace(/ /g, "-"))}">${esc(r.firm.word)}</b> ${esc(r.firm.note)}</dd>` : ""}</dl></div>`).join("");
  const unseen = !a.kinds && a.unseen ? `<p class="cmpl-dim">${cmplN(a.unseen, "more matter", "more matters")} you have not seen.</p>` : "";
  const charges = x.charges.length ? `<div class="cmpl-side bad"><h3>Charged beyond the acts</h3><ul>${x.charges.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></div>` : "";
  const none = !rows && !kinds ? stEmpty("small", x.state === "closed" ? "Nothing could be proven." : "Nothing you have seen.") : "";
  return `${kinds}${rows}${unseen}${charges}${none}`;
}

function cmplPeopleCase(p, level, forum) {
  const across = p.across.map((m) => `<div class="cmpl-man"><b>${esc(m.name)}</b><span>${esc(m.role)}</span><small></small></div>`).join("");
  const inv = p.involved.length ? `<div class="cmpl-grp"><h3>In it</h3>${p.involved.map((m) => `<div class="cmpl-row"><span><b>${rich(m.who)}</b><small>${esc(m.part.charAt(0).toUpperCase() + m.part.slice(1))}</small></span></div>`).join("")}</div>` : "";
  const you = p.you ? `<div class="cmpl-row"><span><b>You</b><small>Your interview${p.you.when ? `, ${esc(p.you.when)}` : ""}</small></span><span class="cmpl-until">${esc(p.you.said)}</span></div>` : "";
  const ivs = p.interviews.length
    ? `<div class="cmpl-grp"><h3>The interviews</h3>${you}${p.interviews.map((m) => `<div class="cmpl-row"><span><b>${rich(m.who)}</b><small>About ${esc(m.about)}: ${esc(m.part)}${m.inside ? ", still with you" : `, gone from the ${level === "nfl" ? "club" : level === "hs" ? "school" : "program"}`}</small></span><span class="cmpl-until${m.true ? "" : " cmpl-bad"}">${esc(m.said)}</span></div>`).join("")}</div>`
    : you ? `<div class="cmpl-grp"><h3>The interviews</h3>${you}<p class="cmpl-dim">Your men's answers are in the record once the ${forum === "The College Sports Commission" ? "finding" : "notice of allegations"} is in.</p></div>` : "";
  return `<div class="cmpl-men">${across}</div>${inv}${ivs}`;
}

const CMPL_PEN_STATE = { now: "Running", ahead: "Ahead", done: "Done" };
function cmplPenalties(x) {
  if (!x.penalties.length) {
    const why = x.state === "open" ? "None yet: it isn't decided." : x.state === "closed" ? "None: nothing was proven." : "None beyond a reprimand.";
    return stEmpty("small", why);
  }
  const head = '<tr><th class="l">Penalty</th><th class="l">Where it lands</th><th class="l">When</th><th class="l">Now</th></tr>';
  const body = x.penalties.map((p) => `<tr${p.state === "now" ? ' class="cmpl-running"' : ""}><td class="l wrap"><b>${rich(p.what)}</b></td><td class="l wrap">${rich(p.lands)}</td><td class="l cmpl-nowrap">${esc(p.when)}</td><td class="l">${CMPL_PEN_STATE[p.state] || ""}</td></tr>`).join("");
  return stTable('class="plain" data-key="complpenalties"', head, body, { text: true, find: false, cols: false, pin: 1, sort: false });
}

// ---------- the world's cases (lane IS3) ----------
/* infractions { level }   the Data section's page: every case out in the
 *                         open, by year, level, school and penalty. The
 *                         NCAA's, the Commission's and the courts' at the
 *                         colleges, the state associations' and the NFL
 *                         league office's rulings.
 * It reads `infractions_world` (lane_compliance/world_cases.rs), the same
 * for every seat. A row at your own place, or over a break of yours, opens
 * the case page. Your own rows carry the table's gold mark; a penalty still
 * running reads bright, one that is over dim. */
I.infractions = '<path d="M12 4v16M7 20h10M5 7h14"/><path d="M5 7l-3 7h6zM19 7l-3 7h6z"/>';
CRUMBS.infractions = "Infractions";
GOTO.infractions = (a, x) => [x.yours ? ["Your cases", "compliance_case"] : null, ["college", "hs", "nfl"].includes(seatKind()) ? ["Compliance", "compliance"] : null, ["News", "news"], ["History", "history"]];

const CMPL_LEVELS = [["college", "College"], ["nfl", "NFL"], ["hs", "High school"]];
const CMPL_SUBS = {
  college: "Every case out in the open: notices of allegations and what the NCAA, the Commission and the courts ruled. Investigations and Level III letters stay with the school.",
  nfl: "Every ruling the league office has made on a club or a player. What it is still looking into stays private until it rules.",
  hs: "Every ruling the state associations have made on a school. What they are still looking into stays private until they rule.",
};

screens.infractions = async (args) => {
  const K = keep("infractions", {});
  if (args && args.level && args.level !== K.arg) { Object.assign(K, { arg: args.level, level: args.level, rule: null, penalty: null, year: null, show: "" }); }
  const x = await api("infractions_world", { level: K.level || undefined, division: K.division || undefined, state: K.state || undefined, year: K.year ? Number(K.year) : undefined, rule: K.rule || undefined, penalty: K.penalty || undefined, running: K.show === "running" });
  title("Infractions", CMPL_LEVELS.find(([k]) => k === x.level)[1]);
  const pick = (k, list, cur, name) => stMenu(`data-act="cmplpick" data-k="${k}" aria-label="${name}"`, list, cur ?? "");
  const where = x.level === "college" ? pick("division", [["all", "All of college"], ...x.divisions.map((d) => [d, d])], x.division, "Division")
    : x.level === "hs" ? pick("state", [["all", "Every state"], ...x.states], x.state, "State") : "";
  const college = x.level === "college";
  // Only the colleges have a notice out before a ruling.
  const onWay = college && K.show === "open";
  const shows = [["", "Decided"], ["running", "Still running"], ...(college ? [["open", "On the way", { badge: String(x.open.length) }]] : [])];
  const more = x.any ? `${stSwitch('aria-label="Which cases"', shows, onWay ? "open" : x.running ? "running" : "", { act: "cmplshow" })}${pick("rule", [["", "Any rule"], ...x.rules.map((r) => [r, r])], x.rule, "Rule broken")}${onWay ? "" : pick("penalty", [["", "Any penalty"], ...x.penalties], x.penalty, "Penalty")}` : "";
  const bar = `<div class="tbar">${stSwitch('aria-label="Level"', CMPL_LEVELS, x.level, { act: "cmpllevel" })}${where}${more}<span class="tspace"></span></div>`;
  const page = onWay
    ? `<section class="panel cmpl-p">${cmplHead("On the way to a decision", "The notice of allegations is out. A decision takes months")}${cmplWorldOpen(x)}</section>`
    : `${cmplYears(x)}<section class="panel cmpl-p">${cmplHead(x.year ? `Decided in ${x.year}` : "Decided", x.rows.length < x.total ? `The newest ${x.rows.length}. Pick a year${x.level === "hs" ? " or a state" : ""} for the rest` : "")}${cmplWorldRows(x)}</section>`;
  return `<div class="pad cmpl">${pageHead({ kicker: "Data", title: "Infractions", sub: CMPL_SUBS[x.level], goto: gotoFor("infractions", args, x) })}${bar}${page}</div>`;
};

// Decided cases by year, each bar a way to its year.
function cmplYears(x) {
  if (x.years.length < 2) return "";
  const top = Math.max(...x.years.map((y) => y.n), 1);
  const bars = x.years.map((y) => `<button type="button" class="cmpl-yr${x.year === y.year ? " on" : ""}" data-act="cmplyear" data-v="${y.year}" aria-pressed="${x.year === y.year}" title="${y.year}: ${cmplN(y.n, "case", "cases")}"${y.n || x.year === y.year ? "" : " disabled"}><em>${y.n}</em><i aria-hidden="true" style="height:${Math.round((52 * y.n) / top)}px"></i><small>${y.year}</small></button>`).join("");
  return `<section class="panel cmpl-p"><div class="cmpl-ph"><h2>By year</h2><small>Press a year to see only its cases</small>${x.year ? '<button type="button" class="st-btn small glass" data-act="cmplyear" data-v="">Every year</button>' : ""}</div><div class="cmpl-yrs">${bars}</div></section>`;
}

const cmplInto = (r) => (r.page ? linkTo("compliance_case", { id: r.id }, esc(r.into)) : esc(r.into));
const cmplCharged = (r) => (r.charges.length ? `<br><small class="cmpl-dim">With ${esc(r.charges.join(", "))}</small>` : "");

const cmplClear = { label: "Clear the filters", act: "cmplclear" };
function cmplWorldOpen(x) {
  const rows = x.open;
  if (!rows.length) return x.rule ? stEmpty("", "No case matches these filters.", "", cmplClear) : stEmpty("", "No school here has a notice of allegations out.", "A case shows here the day its notice goes public.");
  const body = rows.map((r) => `<tr${r.mine ? ' class="mine"' : ""}><td class="l" data-v="${esc(r.team.name)}">${teamChip(r.team, 18)}</td><td class="l wrap"><b>${cmplInto(r)}</b>${cmplCharged(r)}</td><td class="l" data-v="${esc(r.day)}"><span class="cmpl-nowrap">${esc(r.when)}</span></td><td class="l wrap">${esc(r.stands)}</td></tr>`).join("");
  return stTable('class="plain" data-key="cmplopen"', '<tr><th class="l">School</th><th class="l">What for</th><th class="l">Notice</th><th class="l">Where it stands</th></tr>', body, { text: true, noun: ["case", "cases"], cols: false, pin: 1 });
}

function cmplWorldRows(x) {
  if (!x.rows.length) {
    if (x.year || x.rule || x.penalty || x.running) return stEmpty("", "No case matches these filters.", "", cmplClear);
    return stEmpty("", x.level === "hs" ? "No association has ruled on a school here yet." : x.level === "nfl" ? "The league office has made no ruling yet." : "No case has been decided here yet.", "A case shows here the day it is ruled on.");
  }
  const college = x.level === "college", hs = x.level === "hs";
  const near = (r) => (hs && x.state === "all" ? r.state : college && x.division === "all" ? r.division : "");
  const pens = (r) => (r.penalties.length ? r.penalties.map((p, i) => `<span class="${p.on ? "cmpl-on" : "cmpl-dim"}">${rich(i ? p.text : cmplCap(p.text))}</span>`).join(", ") : `<span class="cmpl-dim">${esc(r.none)}</span>`) + (r.appeal ? `<br><small class="cmpl-dim">${esc(r.appeal)}</small>` : "");
  const now = (r) => (r.aside ? "Set aside" : r.on ? "Running" : "Over");
  const head = `<tr><th class="l">${x.level === "nfl" ? "Club" : "School"}</th><th class="l">Decided</th><th class="l">What for</th>${college ? '<th class="l">Level</th>' : ""}<th class="l">Penalties</th><th class="l">How it came out</th><th class="l">Now</th></tr>`;
  const body = x.rows.map((r) => `<tr${r.mine ? ' class="mine"' : ""}><td class="l" data-v="${esc(r.team.name)}">${teamChip(r.team, 18)}${near(r) ? `<br><small class="cmpl-dim">${esc(near(r))}</small>` : ""}</td>
      <td class="l" data-v="${esc(r.day)}"><span class="cmpl-nowrap">${esc(r.when)}</span></td>
      <td class="l wrap"><b>${cmplInto(r)}</b>${cmplCharged(r)}</td>
      ${college ? `<td class="l wrap">${esc(r.grade || "")}${r.path ? `<br><small class="cmpl-dim">${esc(r.path)}</small>` : ""}</td>` : ""}
      <td class="l wrap">${pens(r)}</td><td class="l wrap cmpl-dim">${esc(r.how || "")}</td><td class="l${r.on ? "" : " cmpl-dim"}"><span class="cmpl-nowrap">${now(r)}</span></td></tr>`).join("");
  return stTable(`class="plain" data-key="cmplworld${x.level}"`, head, body, { text: true, noun: ["case", "cases"], total: x.total, cols: false, pin: 1 });
}
// The first letter up, a linked name's too.
const cmplCap = (t) => (t.startsWith("[[") ? t : t.charAt(0).toUpperCase() + t.slice(1));

document.addEventListener("change", (ev) => {
  const t = ev.target;
  if (!t.dataset || t.dataset.act !== "cmplpick") return;
  keep("infractions", {})[t.dataset.k] = t.value || null;
  refresh(t);
});

Object.assign(CORE_MORE, {
  // Another level has its own years, rules and penalties.
  cmpllevel: (el) => { Object.assign(keep("infractions", {}), { level: el.dataset.v, year: null, rule: null, penalty: null, show: "" }); refresh(el); },
  cmplshow: (el) => { keep("infractions", {}).show = el.dataset.v; refresh(el); },
  // The year picked again goes back to every year.
  cmplyear: (el) => { const K = keep("infractions", {}); K.year = String(K.year || "") === el.dataset.v ? null : el.dataset.v || null; refresh(el); },
  cmplclear: (el) => { const K = keep("infractions", {}); Object.assign(K, { year: null, rule: null, penalty: null, show: K.show === "open" ? "open" : "" }); refresh(el); },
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
