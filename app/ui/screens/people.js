// Lane screens: people (docs/final-build/plan.md). Registers screens.<name>.
"use strict";
/* Lane 6 · people (final build): section 6 on your side.
 *
 *   people         The people hub: what waits for you (meetings, calls,
 *                  press), your week's hours, the room, your boss, the
 *                  takeover file, your rules, your network, league
 *                  discipline and the log of everything said.
 *   people_scene   A meeting, talk, press conference or call as a scene in
 *                  a calm room in your team's colours (screens topic 8): who
 *                  is in the room on the left, the conversation in the
 *                  middle, your moves on the right. A move takes two steps:
 *                  pick it (and its tone, in a one-on-one), read what your
 *                  staff expects and how sure they are, then say it.
 *   people_cast    A person around a team (a boss, a booster, a reporter, a
 *                  trainer): who they are, what people say about them, your
 *                  standing with them, your meetings.
 *   people_staff   Your staff (update 2, board 17): your read of each of
 *                  them (screens/ratings.js), who runs what, the deals,
 *                  raises and letting a coach go, and hiring: the openings
 *                  and the candidates, interviews and offers.
 *   Player page    A "People" tab: his mood and its reasons, his trust in
 *                  you, who's in his ear, his ties, your line to his
 *                  position coach, and Talk.
 */

I.people = '<circle cx="8" cy="8" r="3"/><circle cx="16.5" cy="9" r="2.5"/><path d="M2.5 19c.6-3.6 2.8-5.5 5.5-5.5s4.9 1.9 5.5 5.5M14 14.2c.8-.4 1.6-.6 2.5-.6 2.3 0 4.2 1.6 4.8 4.9"/>';
I.talk = '<path d="M4 5h16v10H9l-5 4z"/>';
// One sidebar line for your staff (people_staff in nav.js): the office lists
// them and runs deals and hiring; the plain staff list stays for other teams
// and links from here.
Object.assign(CRUMBS, { people: "People", people_scene: "Meeting", people_cast: "Person", people_staff: "Your staff" });

const PP_TONES = [["calm", "Calm"], ["warm", "Warm"], ["firm", "Firm"], ["fiery", "Fiery"]];
const PP_TONE_CODE = { calm: 0, warm: 1, firm: 2, fiery: 3 };
const ppCap = (t) => String(t || "").replace(/^./, (c) => c.toUpperCase());
const ppHours = (h) => (h == null ? "" : `${Math.round(h * 10) / 10} h`);
// Where a promise stands, as a tag (sanity check J5): behind, owed and
// broken in the live colour, kept in gold, waiting, paused and closed quiet.
const PP_WORD_CLS = { behind: "due", owed: "due", broken: "due", kept: "gold", on_track: "", missed: "", paused: "soft", waiting: "soft", closed: "soft" };
// Out of a closed talk: your people, or the job market while you have no
// team (People needs one).
function ppBack() {
  const people = S.status && S.status.mine;
  return `<button type="button" class="st-btn small glass" data-nav="${people ? "people" : "home"}">${people ? "Back to People" : "Back to the job market"}</button>`;
}

function ppWordTag(p) {
  const s = p.state || (p.quiet ? "closed" : p.kept === true ? "kept" : p.kept === false ? "broken" : "waiting");
  return `<span class="tag ${PP_WORD_CLS[s] ?? "soft"}">${esc(p.stateName || ppCap(s.replace("_", " ")))}</span>`;
}
// One open promise on the ledger: where it stands and why, the test it is
// judged by, the plan setting that keeps it, and the days it is read and
// judged.
function ppWordRow(p) {
  const reads = p.read ? [`read ${p.read}`, p.next ? `next read ${p.next}` : ""] : [p.next ? `first read ${p.next}` : ""];
  const days = ppCap([...reads, `judged ${p.due}`].filter(Boolean).join(" · "));
  const plan = p.plan
    ? `<br><span class="small">${esc(p.plan.kept_by)}</span> ${p.plan.off ? '<span class="tag soft">Setting off</span> ' : ""}<a class="link small" data-act="ppplan" data-i="${p.index}" data-off="${p.plan.off ? "" : "1"}">${p.plan.off ? "Turn it back on" : "Turn it off"}</a>`
    : "";
  // Your own words beside a promise you built (custom promises PW1), and the
  // real reason your staff found since: tell him (and his family, when they
  // heard it) before it breaks, and each weighs it when it does.
  const said = p.words ? `<br><span class="small">You said: \u201c${esc(p.words)}\u201d</span>` : "";
  const r = p.reason;
  const tell = r
    ? `<br><span class="small muted">Your staff found: ${esc(r.words.join("; "))}.</span>${r.him ? ' <span class="tag soft">He knows why</span>' : ` <a class="link small" data-act="pptell" data-i="${p.index}" data-family="">Tell him why</a>`}${r.family === true ? ' <span class="tag soft">His family knows why</span>' : r.family === false ? ` <a class="link small" data-act="pptell" data-i="${p.index}" data-family="1">Tell his family why</a>` : ""}`
    : "";
  return `<div class="item pp-word"><span class="when">${ppWordTag(p)}</span><span>${rich(p.who)}: ${esc(p.what)}${p.public ? ' <span class="tag key">In public</span>' : ""}${p.portal ? ' <span class="tag key" title="Still yours until he lands">In the portal</span>' : ""}${said}${p.why ? `<br><span class="small muted">${esc(p.why)}</span>` : ""}${p.test ? `<br><span class="small">${esc(p.test)}</span>` : ""}${plan}${tell}<br><span class="small muted">${esc(days)}</span></span></div>`;
}
// Plans you told a player: short of a promise, but he counts on them, and one
// you don't do costs you some of his trust.
function ppPlanRow(p, named) {
  const what = p.what ? esc(named ? p.what : ppCap(p.what)) : `\u201c${esc(p.words)}\u201d`;
  const said = p.what && p.words ? `<br><span class="small">You said: \u201c${esc(p.words)}\u201d</span>` : "";
  const days = `Told ${p.men > 1 ? "them" : "him"} ${esc(p.made)}${p.due ? ` · ${p.state === "kept" || p.state === "broken" || p.state === "closed" ? "was due" : "due"} ${esc(p.due)}` : ""}`;
  return `<div class="item pp-word"><span class="when">${ppWordTag(p)}</span><span>${named && p.who ? `${rich(p.who)}: ` : ""}${what}${said}<br><span class="small muted">${days}</span></span></div>`;
}
function ppMoodDot(v) {
  const c = v > 0.35 ? "var(--good)" : v > 0.1 ? "color-mix(in oklab, var(--good) 55%, var(--fg3))" : v > -0.15 ? "var(--fg3)" : v > -0.4 ? "color-mix(in oklab, var(--live) 55%, var(--fg3))" : "var(--live)";
  return `<i class="pp-dot" style="background:${c}"></i>`;
}
function ppWho(list) {
  return (list || []).filter((x) => x.link).map((x) => `<span class="pp-who">${rich(x.link)}${x.pos ? ` <small>${esc(x.pos)}</small>` : x.role ? ` <small>${esc(ppCap(x.role))}</small>` : ""}</span>`).join("");
}
// The hand-off button names what happens (hand-off projections): a man on
// your staff, a standard, or a skip.
const ppHandLabel = (s) => (s.hand && s.hand.label) || "Hand to your staff";
const ppHandCls = (s) => (s.hand && s.hand.tone === "skip" ? "ho-skip" : "");
function ppSceneCard(s, opts = {}) {
  const when = s.withStaff ? `<span class="tag soft">With your staff · ${esc(s.dateText)}</span>` : s.today ? '<span class="tag due">Today</span>' : s.late ? '<span class="tag due">Waiting</span>' : `<span class="tag soft">${esc(s.dateText)}</span>`;
  const state = s.done ? (s.handed ? `<span class="tag soft">Handed to ${esc(s.handed)}</span>` : '<span class="tag gold">Held</span>') : when;
  const out = s.done && s.outcome && s.outcome.length ? `<div class="pp-out">${s.outcome.slice(0, 2).map((o) => `<p>${rich(o)}</p>`).join("")}</div>` : "";
  const hold = s.today || s.late || s.opened ? `<button class="st-btn small primary" data-act="ppopen" data-id="${s.id}">${s.opened ? "Go back in" : s.stops ? "Hold it" : "Take it"}</button>` : "";
  const acts = s.done || opts.noActs ? "" : s.withStaff ? `<div class="pp-acts">${hold}</div>` : `<div class="pp-acts">${hold}<button class="st-btn small glass ${ppHandCls(s)}" data-act="pphand" data-id="${s.id}" title="See what you give up and what you get first">${esc(ppHandLabel(s))}</button></div>`;
  return `<article class="pp-card ${s.today ? "now" : ""} ${s.done ? "done" : ""}" data-act="ppopen" data-id="${s.id}">
    <div class="pp-card-top"><span class="st-label">${esc(s.kindName)}</span>${state}</div>
    <h3>${rich(s.title)}</h3>
    <div class="pp-card-meta">${s.place ? `<span>${esc(s.place)}</span>` : ""}${!s.today && !s.done ? "" : `<span>${esc(s.dateText)}</span>`}</div>
    ${s.who && s.who.length ? `<div class="pp-whos">${ppWho(s.who)}</div>` : ""}${out}${acts}</article>`;
}

// ---------- the hub ----------
const PP_TABS_ALL = ["Agenda", "Takeover", "Room", "Rules", "Boss", "Network", "League", "Log"];
screens.people = async (a) => {
  const x = await api("people_agenda");
  if (x.none) return `<div class="pad">${pageHead({ title: "People" })}${stEmpty("", "You need a job first.")}</div>`;
  const list = PP_TABS_ALL.filter((t) => t !== "Takeover" || x.takeover);
  const tab = tabOf("pptab", list, a);
  title("People", tab);
  const waiting = x.waiting.filter((s) => s.today || s.late).length;
  const tabList = list.map((t) => (t === "Agenda" && waiting ? { name: t, badge: waiting } : t));
  let body = "";
  if (tab === "Agenda") body = ppAgenda(x);
  else if (tab === "Takeover") body = await ppTakeover();
  else if (tab === "Room") body = await ppRoom();
  else if (tab === "Rules") body = await ppRules();
  else if (tab === "Boss") body = await ppBoss();
  else if (tab === "Network") body = await ppNetwork();
  else if (tab === "League") body = await ppLeague();
  else body = await ppLog();
  const hrs = x.hours;
  const pct = hrs.week ? Math.max(0, Math.min(100, (hrs.left / hrs.week) * 100)) : 0;
  const sub = `${esc(x.date)} · the room is <b>${esc(x.mood.words.toLowerCase())}</b> · ${rich(x.boss.link)}: ${esc(x.boss.words.toLowerCase())}`;
  const actions = `<div class="pp-week" title="Hours for people this week, beyond film and the game plan. They refill on Monday."><span class="st-label">Your week</span><b>${ppHours(hrs.left)}</b><small>of ${ppHours(hrs.week)} left</small><span class="pp-bar"><i style="width:${pct}%"></i></span></div>
    ${x.run ? `<button class="st-btn small glass" data-act="ppteamtalk" title="Talk to the whole team (half an hour, once a week)">${icon("talk")} Team talk</button>` : ""}`;
  return `<div class="pad">${pageHead({ kicker: rich(x.team.link), title: "People", sub, actions, goto: gotoFor("people", a, x) })}${pageTabs(tabs("pptab", tabList, tab))}<div class="tabbody">${body}</div></div>`;
};
GOTO.people = () => [["Your staff", "people_staff"], ["Squad", "roster"], ["Inbox", "inbox", { key: "Your people" }], ["Calendar", "calendar"], ["Your profile", "you"]];

// How a goal stands: a good or a special year you didn't have is no miss
// (lane PB3), so it never reads red.
function ppGoalTag(g, open = "") {
  if (g.met === true) return '<span class="tag gold">Met</span>';
  if (g.met === false) return g.stretch ? '<span class="tag soft">Not this year</span>' : '<span class="tag due">Missed</span>';
  return open ? `<span class="tag soft">${open}</span>` : "";
}

// Where someone stands with you (`folk::holds`): who holds the better hand,
// what counts for him, against him, and what else is true, in words.
function ppStand(s, titleText, sub, good, bad) {
  if (!s || !s.hand) return "";
  const list = (t, xs) => (xs.length ? `<div><div class="st-label">${esc(t)}</div><ul class="pp-rep">${xs.map((x) => `<li>${esc(x)}</li>`).join("")}</ul></div>` : "");
  return `<section class="panel"><h2>${esc(titleText)} <small>${esc(sub)}</small></h2><p>${esc(s.hand)}${s.keep ? ` ${esc(s.keep)}` : ""}</p>${list(good, s.good)}${list(bad, s.bad)}${list("Also true", s.facts)}</section>`;
}
// What's between you and one of your men: his asks, his word to you and how
// you left things in your talks.
function ppBetween(rows) {
  return rows.map((m) => `<div class="item"><span class="when">${m.date ? esc(m.date) : "He's waiting"}</span><span>${m.good == null ? "" : `<span class="delta ${m.good ? "up" : "down"}">${m.good ? "▲" : "▼"}</span> `}${esc(m.words)}</span></div>`).join("");
}
// A coach on your staff, on his page (the Profile tab).
function ppCoachHolds(h) {
  if (!h) return { stand: "", between: "" };
  const promises = (h.promises || []).map((q) => `<div class="item"><span class="when">${esc(q.due)}</span><span>${esc(ppCap(q.what))} ${ppWordTag(q)}${q.why ? `<br><span class="small muted">${esc(q.why)}</span>` : ""}</span></div>`).join("");
  const between = ppBetween(h.between || []);
  return { stand: ppStand(h, "What he holds", "as your athletic director and your network read it", "What helps his hand", "What weakens it"),
    between: `<section class="panel"><h2>Between you</h2>${promises ? `<div class="st-label">Your promises to him</div><div class="items">${promises}</div>` : ""}${between ? `<div class="st-label">His asks, his word and your talks</div><div class="items">${between}</div>` : ""}${promises || between ? "" : stEmpty("", "Nothing open between you.", "A promise to him, something he asks for or a talk that went badly shows here.")}</section>` };
}
// What you're waiting on (`world::waiting_on`): who owes you an answer, on
// what, and by when, the soonest first.
function waitsHtml(list, n) {
  if (!list.length) return stEmpty("", "Nobody owes you an answer.", "An offer you make, a number you set or a question you send waits here until it's answered.");
  return `<div class="items">${list.slice(0, n).map((r) => `<div class="item"><span class="when">${r.by ? esc(r.by) : "No day set"}</span><span>${rich(r.who)}: ${rich(r.what)}${r.since ? `<br><span class="small muted">Since ${esc(r.since)}</span>` : ""}</span></div>`).join("")}</div>${list.length > n ? `<p class="small muted">And ${list.length - n} more. ${linkTo("people", { tab: "Agenda" }, "All of them")}</p>` : ""}`;
}
function ppAgenda(x) {
  const now = x.waiting.filter((s) => s.today || s.late);
  const ahead = x.waiting.filter((s) => !s.today && !s.late);
  const waiting = now.length
    ? `<div class="pp-cards">${now.map((s) => ppSceneCard(s)).join("")}</div>`
    : stEmpty("", "Nothing is waiting for you today.", "Your door is open: talk to a player from his page, or call a team talk.");
  const later = ahead.length ? `<section class="panel"><h2>On the calendar <small>${ahead.length} set</small></h2><div class="pp-cards slim">${ahead.map((s) => ppSceneCard(s)).join("")}</div></section>` : "";
  const theirs = x.withStaff || [];
  const staffed = theirs.length ? `<section class="panel"><h2>With your staff <small>${theirs.length}, in your first month</small></h2><div class="items">${theirs.map((s) => `<div class="item"><span class="when">${esc(s.date)}</span><span><a class="link" data-act="ppopen" data-id="${s.id}">${esc(plainText(s.title))}</a></span></div>`).join("")}</div><p class="small muted">They hold each on its day and tell you in the staff note. Open one on its day to take it yourself.</p></section>` : "";
  const recent = x.recent.length ? `<div class="pp-cards slim">${x.recent.map((s) => ppSceneCard(s, { noActs: true })).join("")}</div>` : stEmpty("", "No meetings yet.");
  const goals = x.goals.length
    ? `<div class="items">${x.goals.map((g) => `<div class="item"><span class="when">${g.season}</span><span>${esc(g.words)} ${ppGoalTag(g)}</span></div>`).join("")}</div>`
    : stEmpty("", "No goals set yet: your boss sets them before the season.");
  // The ledger (sanity check J5): every open promise with where it stands,
  // behind or owed first; the closed ones fold below.
  const closed = (x.closed || []).length
    ? `<details class="pp-closed"><summary>Closed <small>${x.closed.length}</small></summary><div class="items">${x.closed.map((p) => `<div class="item"><span class="when">${ppWordTag(p)}</span><span>${rich(p.who)}: ${esc(p.what)}${p.public ? ' <span class="tag key">In public</span>' : ""}<br><span class="small muted">Made ${esc(p.made)} · judged ${esc(p.due)}</span></span></div>`).join("")}</div></details>`
    : "";
  const promises = x.promises.length
    ? `<div class="items">${x.promises.map(ppWordRow).join("")}</div>${closed}`
    : closed
      ? `${stEmpty("", "Nothing open: every promise you made here has been judged.")}${closed}`
      : stEmpty("", "You haven't promised anyone anything.", "Every promise you make lands here, with where it stands.");
  const due = x.due.length ? `<div class="items">${x.due.map((d) => `<div class="item"><span class="when">${esc(d.date)}</span><span>${rich(d.text)}</span></div>`).join("")}</div>` : stEmpty("", "Nothing dated ahead.");
  const log = x.log.length ? `<div class="items">${x.log.map((e) => `<div class="item"><span class="when">${esc(e.date || "")}</span><span><b>${rich(e.source)}</b> ${rich(e.text)}</span></div>`).join("")}</div>` : stEmpty("", "Nothing said yet.");
  return `<div class="grid2">
    <div class="col"><section class="panel"><h2>Waiting for you <small>${now.length || ""}</small></h2>${waiting}</section><section class="panel"><h2>You're waiting on <small>${(x.waitingOn || []).length || ""}</small></h2>${waitsHtml(x.waitingOn || [], 40)}</section>${later}${staffed}
      <section class="panel"><h2>Lately <small>what came of it</small></h2>${recent}</section></div>
    <div class="col">
      <section class="panel"><h2>Your boss <small>${esc(x.boss.title)}</small></h2><p class="bigline">${rich(x.boss.link)}</p><p class="muted">${esc(x.boss.words)}</p>${x.run ? goals : '<p class="muted small">The team’s goals are his. Yours is the job he gave you.</p>'}<div class="pp-acts"><button class="st-btn small glass" data-act="ppbossmeet">${x.run ? "Ask for a meeting" : "Ask him for a word"}</button><a class="link small" data-act="pptabgo" data-t="Boss">The full file</a></div></section>
      <section class="panel"><h2>Promises <small>the ledger${x.promises.length ? ` · ${x.promises.length} open` : ""}</small></h2>${promises}</section>
      ${(x.plans || []).length ? `<section class="panel"><h2>Plans they count on <small>what you told them you mean to do; not promises, but a broken one costs trust</small></h2><div class="items">${x.plans.map((p) => ppPlanRow(p, true)).join("")}</div></section>` : ""}
      <section class="panel"><h2>Coming up</h2>${due}</section>
      <section class="panel"><h2>What was said <small><a class="link" data-act="pptabgo" data-t="Log">All of it</a></small></h2>${log}</section>
    </div></div>`;
}

async function ppTakeover() {
  const t = await api("people_takeover");
  if (t.none) return stEmpty("", "No takeover on file.");
  const meet = t.meetings.map((s) => ppSceneCard(s)).join("");
  const risks = t.risks.length
    ? table("pp-risks", [{ k: "link", t: "Player", l: true, f: (r) => rich(r.link), v: (r) => plainText(r.link) }, { k: "pos", t: "Pos" }, { k: "why", t: "Why your staff worries", l: true, wrap: true }], t.risks, { tools: false })
    : stEmpty("", "Your staff hasn't flagged anyone yet.");
  const claims = t.claims.length
    ? `<div class="items">${t.claims.map((c) => `<div class="item"><span class="when">${esc(c.by)}</span><span>${rich(c.link)} ${t.checked ? `<span class="tag ${c.dir === "oversold" ? "due" : "gold"}">${esc(c.dir)}</span>` : '<span class="tag soft">to check after spring</span>'}</span></div>`).join("")}</div>`
    : stEmpty("", "No claims to check.");
  const staff = `<div class="kv"><dt>Kept</dt><dd>${t.kept.map(rich).join(", ") || "—"}</dd><dt>Let go</dt><dd>${t.letGo.map(rich).join(", ") || "—"}</dd></div>`;
  return `<div class="grid2"><div class="col"><section class="panel"><h2>Your first two weeks <small>since ${esc(t.started || "")}</small></h2><div class="pp-cards">${meet}</div></section></div>
    <div class="col"><section class="panel"><h2>The job</h2><div class="kv">${t.team ? `<dt>Team</dt><dd>${rich(t.team.link)}</dd>` : ""}${t.old ? `<dt>You replaced</dt><dd>${rich(t.old)}</dd>` : ""}<dt>How the hire read</dt><dd>${esc(ppCap(t.fit))}</dd>${t.window ? `<dt>Transfer window</dt><dd>Your players may enter the portal ${esc(t.window.open)} to ${esc(t.window.close)}</dd>` : ""}</div></section>
      <section class="panel"><h2>Who might leave <small>your staff's read</small></h2>${risks}</section>
      <section class="panel"><h2>The old staff</h2>${staff}</section>
      <section class="panel"><h2>Claims to check <small>what the holdovers told you</small></h2>${claims}</section></div></div>`;
}

async function ppRoom() {
  const r = await api("people_room");
  const cols = [
    { k: "link", t: "Player", l: true, f: (x) => `${rich(x.link)}${x.captain ? ' <span class="tag gold" title="Captain">C</span>' : ""}${x.council ? ' <span class="tag key" title="Leadership council">Council</span>' : ""}${x.out ? ' <span class="tag due">Sitting</span>' : ""}`, v: (x) => plainText(x.link) },
    { k: "pos", t: "Pos" },
    { k: "age", t: "Age" },
    { k: "mood", t: "Mood", l: true, f: (x) => `${ppMoodDot(x.mood)} ${esc(x.moodWords)}`, v: (x) => x.mood },
    { k: "why", t: "What your staff hears", l: true, wrap: true, f: (x) => esc(ppCap(x.why)) },
    { k: "trust", t: "Trust in you", l: true, f: (x) => (x.trust == null ? '<span class="muted">Not yet</span>' : esc(ppTrust(x.trust))), v: (x) => x.trust ?? -1 },
    { k: "friends", t: "Close friends", tip: "Close friends on the roster" },
    { k: "line", t: "Your line to his coach", l: true, f: (x) => esc(x.line ? ppCap(x.line) : "") },
    { k: "talk", t: "", f: (x) => `<button class="st-btn small glass" data-act="pptalkmenu" data-id="${x.id}">Talk</button>`, v: () => 0 },
  ];
  // A meeting with one position room (group talks, item 9): once a week each,
  // half an hour, the room's position coach at the board.
  const rooms = ["Quarterbacks", "Running backs", "Receivers", "Offensive line", "Defensive line", "Linebackers", "Defensive backs", "Specialists"];
  const meet = `<p class="muted small">Meet a position room: ${r.rooms.map((k) => `<a class="link" data-act="pppositionmeet" data-g="${k}">${rooms[k]}</a>`).join(" · ")}</p>`;
  return `<section class="panel"><h2>The room <small>${esc(r.mood.words)}${r.mood.why ? ` (${esc(r.mood.why)})` : ""} · ${ppHours(r.hours)} left this week</small></h2>${meet}${table("pp-room", cols, r.rows, { sort: "mood", empty: "No players." })}</section>`;
}
function ppTrust(t) {
  return t >= 0.8 ? "Would run through a wall for you" : t >= 0.65 ? "Trusts you" : t >= 0.5 ? "Buying in" : t >= 0.38 ? "Waiting to see" : t >= 0.25 ? "Doubts you" : "Has stopped listening";
}

async function ppRules() {
  const r = await api("people_rules");
  if (r.none) return "";
  // Who sits: a date where there is one, else what ends it, and the way to
  // end it where the call is yours.
  const outRow = (o) => `<div class="item"><span class="when">${o.through ? `to ${esc(o.through)}` : "No end date"}</span><span>${rich(o.link)}: ${esc(o.why)}${o.until ? `, ${esc(o.until)}` : ""}${o.portal ? ' <span class="tag key" title="Still yours until he lands">In the portal</span>' : ""}${o.back ? ` <a class="link small" data-act="ppreinstate" data-id="${o.id}">Reinstate&nbsp;him</a>` : ""}${r.run && o.scene != null ? ` <a class="link small" data-act="ppopen" data-id="${o.scene}">Rule&nbsp;on&nbsp;it</a>` : ""}</span></div>`;
  const out = r.out.length ? `<div class="items">${r.out.map(outRow).join("")}</div>` : stEmpty("", "Nobody is sitting.");
  if (!r.run) {
    return `<div class="grid2"><div class="col"><section class="panel"><h2>The team’s rules</h2><p>${esc(r.headCoach)} sets the rules, runs the council and rules on every case. Your men live by them.</p><div class="pp-acts"><button class="st-btn small glass" data-act="ppbossmeet">Ask him for a word</button></div></section></div><div class="col"><section class="panel"><h2>Sitting now</h2>${out}</section></div></div>`;
  }
  const levels = [[0, "Off"], [1, "Lenient"], [2, "Firm"], [3, "Strict"]];
  // The grades rule has its own settings (talk direction TD13).
  const gradeLevels = [[0, "Off"], [1, "Practice"], [2, "Practice and games"]];
  const g = r.grades;
  const cards = r.kinds.map((k) => {
    const grades = k.key === "grades";
    const sw = stSwitch(`aria-label="${esc(k.name)}"`, grades ? gradeLevels : levels, grades ? g.setting : k.strict, (v) => `data-act="pprule" data-k="${k.key}" data-v="${v}"`);
    const who = grades && g.setting ? `<div class="small">Who decides who sits ${stSwitch('aria-label="Who decides who sits"', [[0, "Academic support"], [1, "You"]], g.you ? 1 : 0, (v) => `data-act="ppgradesyou" data-v="${v}"`)}</div>` : "";
    return `<div class="pp-rule ${k.strict ? "on" : ""}"><div><b>${esc(k.name)}</b><p class="muted small">${esc(k.about)}</p>${k.now ? `<p class="small">${esc(k.now)}</p>` : ""}${who}</div>${sw}</div>`;
  }).join("");
  const gradeRows = (rows, sit) => rows.map((x) => `<div class="item"><span class="when">${sit ? `since ${esc(x.since)}` : "Flagged"}</span><span>${rich(x.link)}${x.how ? `: ${esc(x.how)}` : ""}${g.you ? ` <a class="link small" data-act="ppgradepull" data-id="${x.id}" data-sit="${sit ? 0 : 1}">${sit ? "Back to practice" : "Sit him"}</a>` : ""}</span></div>`).join("");
  const gradesPanel = g.setting
    ? `<section class="panel"><h2>Behind in class <small>${g.inTerm ? "the weekly grade check" : "school is out"}</small></h2>${g.held.length || g.flagged.length ? `<div class="items">${gradeRows(g.held, true)}${gradeRows(g.flagged, false)}</div>` : stEmpty("", "Nobody is behind in class.", g.inTerm ? "Academic support checks every Monday." : "The first grade check is when classes start.")}</section>`
    : "";
  const rit = r.ritualsOn ? `<section class="panel"><h2>Rookie rituals</h2><p class="muted small">Carrying pads, the haircut, the rookie dinner. Within limits keeps it a rite of passage; the veterans' call risks a bill or a story.</p>${stSwitch('aria-label="Rookie rituals"', [[0, "Banned"], [1, "Within limits"], [2, "The veterans' call"]], r.rituals, { act: "pprituals" })}</section>` : "";
  const council = r.council.length ? `<div class="items">${r.council.map((c) => `<div class="item"><span class="when">Council</span><span>${rich(c.link)} <a class="link small" data-act="ppcouncil" data-id="${c.id}" data-off="1">Remove</a></span></div>`).join("")}</div>` : stEmpty("", "No council.", "Name players from the Room tab or in a one-on-one; the council can decide cases you hand it.");
  // A case still waiting for your ruling stands over the ones you made.
  const waiting = r.waiting.length ? `<div class="pp-cards slim">${r.waiting.map((s) => ppSceneCard(s)).join("")}</div>` : "";
  const rulings = r.rulings.length
    ? table("pp-rulings", [{ k: "date", t: "Date", l: true }, { k: "who", t: "Player", l: true, f: (x) => rich(x.who), v: (x) => plainText(x.who) }, { k: "rule", t: "What for", l: true, wrap: true }, { k: "response", t: "What you did", l: true, wrap: true, f: (x) => `${esc(x.response)}${x.captaincy_back != null ? ` <a class="link small" data-act="ppcaptaincy" data-id="${x.captaincy_back}">Give it&nbsp;back</a>` : ""}` }, { k: "star", t: "Starter", f: (x) => (x.star ? "Yes" : "") }], r.rulings, { tools: false, pin: 2 })
    : waiting ? "" : stEmpty("", "No rulings yet.", "The room watches the first few closely: a star treated softer than a walk-on is noticed.");
  const t = r.trouble;
  const tw = t < 0.92 ? "Your book keeps trouble down" : t > 1.08 ? "A loose book: more trouble than usual" : "About the usual trouble";
  return `<div class="grid2"><div class="col"><section class="panel"><h2>Your rules <small>${esc(tw)}</small></h2><div class="pp-rules">${cards}</div></section></div>
    <div class="col">${rit}${gradesPanel}<section class="panel"><h2>Leadership council <a class="link small" data-act="ppcouncilmeet">Meet them</a></h2>${council}</section><section class="panel"><h2>Sitting now</h2>${out}</section><section class="panel"><h2>Your rulings <small>${r.waiting.length ? `${r.waiting.length} to make` : "for consistency"}</small></h2>${waiting}${rulings}</section></div></div>`;
}

async function ppBoss() {
  const b = await api("people_boss");
  if (b.none) return "";
  if (!b.run) return ppHeadCoach(b);
  const goals = b.goals.length
    ? b.goals.map((g) => `<h3 class="pp-h3">${g.season}</h3><div class="items">${g.rows.map((r) => `<div class="item"><span class="when">${esc(r.dealWords[0])}</span><span>${esc(r.words)} ${ppGoalTag(r, r.now ? "On track" : "Not yet")}${r.dealWords[1] ? `<br><span class="small muted">${esc(r.dealWords[1])}</span>` : ""}${r.stretch ? `<br><span class="small muted">${esc(r.tier)}: a miss costs you nothing</span>` : ""}</span></div>`).join("")}${g.dropped.map((d) => `<div class="item"><span class="when">Dropped</span><span><s>${esc(d)}</s><br><span class="small muted">He took it off when you asked for time</span></span></div>`).join("")}</div>`).join("")
    : stEmpty("", "No goals yet.");
  const asks = b.asks.length ? `<div class="items">${b.asks.map((a) => `<div class="item"><span class="when">${esc(a.date)}</span><span><b>${esc(a.what)}</b> ${a.granted ? '<span class="tag gold">Yes</span>' : '<span class="tag due">No</span>'}<br><span class="muted">${rich(a.words)}</span></span></div>`).join("")}</div>` : stEmpty("", "You haven't asked for anything.");
  const meet = b.meetings.length ? `<div class="pp-cards slim">${b.meetings.map((s) => ppSceneCard(s, { noActs: s.done })).join("")}</div>` : stEmpty("", "No meetings yet.");
  const others = b.others.length ? `<div class="items">${b.others.map((o) => `<div class="item"><span class="when">${esc(o.title)}</span><span>${rich(o.link)}${o.trust ? ` · <span class="muted">${esc(o.trust)}</span>` : ""}</span></div>`).join("")}</div>` : "";
  const P = pronoun(b.boss);
  return `<div class="grid2"><div class="col">${ppCastCard(b.boss, `<div class="pp-acts"><button class="st-btn small primary" data-act="ppbossmeet" ${b.canRequest ? "" : `disabled title="You saw ${P.him} less than a month ago"`}>Ask for a meeting</button>${ydDoor(b.deal)}</div>`)}
      <section class="panel"><h2>Goals</h2>${goals}</section></div>
    <div class="col">${ppStand(b.stand, "Where your job stands", "as your staff would tell you", "What holds it", "What puts it at risk")}<section class="panel"><h2>What you've asked for</h2>${asks}</section><section class="panel"><h2>Meetings</h2>${meet}</section>${others ? `<section class="panel"><h2>Above and around ${P.him}</h2>${others}</section>` : ""}</div></div>`;
}
// An assistant answers to his head coach: who he is, where you stand with
// him, what your job covers, and a word with him.
function ppHeadCoach(b) {
  const c = b.boss;
  return `<div class="grid2"><div class="col"><section class="panel pp-person"><div class="pp-person-top">${face({ name: c.name, colors: null }, 64)}<div><div class="st-label">${esc(c.title)}</div><p class="bigline">${rich(c.link)}</p><p class="muted small">${c.age} · in the job, ${sinceYear(c.since)} · ${rich(b.team.link)}</p></div></div>
      <div class="kv"><dt>Where you stand</dt><dd>${esc(c.trust.words)}</dd><dt>Your job covers</dt><dd>${esc(b.controls)}</dd></div>
      <div class="pp-acts"><button class="st-btn small primary" data-act="ppbossmeet">Ask him for a word</button>${ydDoor(b.deal)}</div></section></div>
    <div class="col"><section class="panel"><h2>Whose call it is</h2><p>The staff, the team’s rules, discipline, the press and the people above are his. If you see something you’d do differently, tell him.</p></section></div></div>`;
}
function ppCastCard(c, extra = "") {
  const rep = (c.reputation || []).map((r) => `<li>${esc(r)}</li>`).join("");
  return `<section class="panel pp-person"><div class="pp-person-top">${face({ name: c.name, colors: null }, 64)}<div><div class="st-label">${esc(c.title)}</div><p class="bigline">${rich(c.link)}</p><p class="muted small">${c.age} · in the job since ${c.since}${c.team ? ` · ${rich(c.team.link)}` : ""}</p></div></div>
    <div class="kv"><dt>Where you stand</dt><dd>${c.trust ? esc(c.trust.words) : "You haven't met"}</dd></div>
    <div><div class="st-label">What people say</div><ul class="pp-rep">${rep}</ul></div>${extra}</section>`;
}

async function ppNetwork() {
  const [n, po] = await Promise.all([api("people_contacts"), api("l5_place_options").catch(() => null)]);
  const cols = [
    { k: "link", t: "Who", l: true, f: (x) => rich(x.link), v: (x) => plainText(x.link) },
    { k: "now", t: "Now", l: true, f: (x) => rich(x.now), v: (x) => plainText(x.now) },
    { k: "how", t: "How you know him", l: true, wrap: true },
    { k: "warmth", t: "Tie", l: true, f: (x) => esc(x.warmthWords), v: (x) => x.warmth },
    { k: "last", t: "Last talked", l: true, f: (x) => esc(x.last || "—"), v: (x) => x.last || "" },
    { k: "record", t: "His word", l: true, tip: "Tips he sent you that have settled, and how many held up.", f: (x) => (x.record ? esc(x.record) : '<span class="muted">—</span>'), v: (x) => x.record || "" },
    { k: "balance", t: "Favours", tip: "Plus: he owes you. Minus: you owe him.", f: (x) => (x.balance > 0 ? `<span class="delta up">+${x.balance}</span>` : x.balance < 0 ? `<span class="delta down">${x.balance}</span>` : "") },
    { k: "reach", t: "", f: (x) => x.coach == null ? "" : `<span class="hrg-acts"><button class="st-btn small glass" data-act="ppreach" data-id="${x.coach}" ${x.recent >= 3 ? 'title="You\'ve called him a lot this month"' : ""}>Reach out</button>${n.run ? `<button class="st-btn small glass" data-act="hrhire" data-id="${x.coach}" title="Interview him or make an offer for a job you have open">Hire</button>` : ""}</span>`, v: () => 0 },
  ];
  const ledger = n.ledger.length ? `<div class="items">${n.ledger.map((f) => `<div class="item"><span class="when">${esc(f.date)}</span><span>${f.asked ? "You asked" : "He asked"}: ${rich(f.words)} · ${rich(f.who)}</span></div>`).join("")}</div>` : stEmpty("", "No favours either way yet.");
  const interest = n.interest.length ? `<div class="items">${n.interest.map((i) => `<div class="item"><span class="when">${i.year}</span><span>${rich(i.team)}: ${rich(i.words)}</span></div>`).join("")}</div>` : stEmpty("", "Nobody has asked about you.", "Win, and they will.");
  // Tips from people you know (lane 5, SK35 and C14).
  const tips = n.tips.length
    ? `<div class="items l5-tips">${n.tips.map((t) => `<div class="item"><span class="when">${esc(t.date)}</span><span><span class="l5-say"><b>${rich(t.from)}</b> sent tape on ${rich(t.player)}: “${esc(t.claim)}.”</span>${t.lines.length ? `<span class="l5-lines">${t.lines.map(esc).join(" ")}</span>` : ""}<span class="l5-st ${t.status === "Held up" ? "up" : t.status === "Missed" ? "down" : ""}">${esc(t.status)}</span></span></div>`).join("")}</div>`
    : stEmpty("", "No tips yet.", "People you’re warm with send tape on kids they swear by.");
  // Placing a player you can't keep with a friend (C16).
  const place = po && po.players.length && po.friends.length
    ? `<div class="l5-place">${stMenu('class="l5-pl" aria-label="Player"', po.players.map((p) => [p.id, `${plainText(p.link)}, ${p.pos}`]))}${stMenu('class="l5-fr" aria-label="Friend"', po.friends.map((f) => [f.coach, `${plainText(f.link)}, ${f.at}${f.sent ? ` · ${f.sent} sent` : ""}`]))}<button class="st-btn small" data-act="l5place">Place him</button></div><p class="muted small">${esc(po.note)}</p>`
    : stEmpty("", `${esc(po ? po.note : "")}${po && po.players.length && !po.friends.length ? " Nobody you're warm with is at the right level." : ""}`);
  const road = `<div class="kv"><dt>Clinic talks</dt><dd>${n.clinics}</dd><dt>All-star games</dt><dd>${n.allstar.map((a) => `${a.year} ${esc(a.game)}`).join(", ") || "—"}</dd></div>`;
  return `<div class="grid2"><div class="col"><section class="panel"><h2>Your network <small>${n.rows.length} people · ${ppHours(n.hours)} left this week</small></h2>${table("pp-net", cols, n.rows, { sort: "warmth", empty: "Your network is empty." })}</section></div>
    <div class="col"><section class="panel"><h2>Tips from people you know</h2>${tips}</section><section class="panel"><h2>Place a player with a friend</h2>${place}</section><section class="panel"><h2>The favour ledger</h2>${ledger}</section><section class="panel"><h2>Who has asked about you</h2>${interest}</section><section class="panel"><h2>On the road</h2>${road}</section></div></div>`;
}

async function ppLeague() {
  const l = await api("people_league");
  const years = l.years.length
    ? table("pp-lyears", [{ k: "year", t: "Year", l: true }, { k: "nflFines", t: "NFL fines" }, { k: "nflSuspensions", t: "Suspensions for hits" }, { k: "targeting", t: "Targeting ejections" }, { k: "hsEjections", t: "High school ejections" }], l.years, { tools: false })
    : stEmpty("", "No season on record yet.");
  const recent = l.recent.length
    ? table("pp-lfines", [{ k: "date", t: "Date", l: true }, { k: "who", t: "Player", l: true, f: (x) => rich(x.who), v: (x) => plainText(x.who) }, { k: "level", t: "Level" }, { k: "what", t: "For", l: true, wrap: true }, { k: "amount", t: "Fine", f: (x) => esc(x.amount || "") }, { k: "games", t: "Games", f: (x) => (x.games ? x.games : "") }, { k: "appealed", t: "Appeal", l: true, f: (x) => (x.appealed ? (x.reduced ? "Reduced" : "Upheld") : "") }], l.recent, { pin: 2 })
    : stEmpty("", "No fines or ejections yet.");
  const cases = l.cases.length
    ? table("pp-lcases", [{ k: "who", t: "Player", l: true, f: (x) => rich(x.who), v: (x) => plainText(x.who) }, { k: "what", t: "Case", l: true, wrap: true }, { k: "opened", t: "Opened", l: true }, { k: "step", t: "Where it stands", l: true }, { k: "outcome", t: "Outcome", l: true, wrap: true, f: (x) => esc(x.outcome || "") }], l.cases, {})
    : stEmpty("", "No cases in the courts.");
  return `<section class="panel"><h2>League discipline <small>fines, ejections and suspensions on the real scale</small></h2>${years}</section><section class="panel"><h2>This season's rulings</h2>${recent}</section><section class="panel"><h2>In the courts and appeals</h2>${cases}</section>`;
}

async function ppLog() {
  const k = keep("pplog", { topic: "" });
  const l = await api("people_log", { topic: k.topic });
  const seg = stSwitch('aria-label="Topic"', [["", "Everything"], ...l.topics.map((t) => [t, esc(ppCap(t))])], k.topic || "", { act: "pplogtopic" });
  const rows = l.rows.length ? `<div class="items">${l.rows.map((e) => `<div class="item"><span class="when">${esc(e.date || "")}</span><span><b>${rich(e.source)}</b> ${rich(e.text)}${e.angle ? `<br><span class="muted small">${rich(e.angle)}</span>` : ""}${e.check ? `<br><span class="tag key">${esc(e.check)}</span>` : ""}</span></div>`).join("")}</div>` : stFiltered("pplog", "Nothing on this topic yet.", [k.topic && esc(ppCap(k.topic))], () => { k.topic = ""; }) || stEmpty("", "Nothing yet.");
  return `<section class="panel"><h2>Everything said <small>the people log</small></h2>${seg}${rows}</section>`;
}

// ---------- the scene ----------
screens.people_scene = async (a) => {
  const s = await api("people_scene", { id: a.id });
  // Ground's school visit has its own page (lane S3, board 3).
  if (s.ground && s.ground.kind === "school_visit" && !s.future && typeof gvScene === "function") {
    setColors((S.status && S.status.mine && S.status.mine.colors) || ["#2b3140", "#11141b"]);
    return gvScene(s);
  }
  // The calm month's page of the men who may leave (screens/calm.js).
  if (s.leavers) return cmPage(s);
  const lead = (s.who || [])[0];
  const pp = lead && lead.kind === "player" ? await api("people_player", { id: lead.id }).catch(() => null) : null;
  const cast = lead && lead.kind === "cast" && lead.tok ? await api("people_cast", { tok: lead.tok }).catch(() => null) : null;
  title(plainText(s.title), s.kindName);
  const st = keep("ppscene:" + s.id, { pick: null, tone: null });
  if (st.pick != null && !st.turn && !s.picks.some((p) => p.code === st.pick || (s.kind === "OneOnOne" && Math.floor((p.code - 100) / 10) === Math.floor((st.pick - 100) / 10) && p.code >= 100 && p.code < 190))) st.pick = null;
  const colors = (S.status && S.status.mine && S.status.mine.colors) || ["#2b3140", "#11141b"];
  setColors(colors);
  // Live talks v3, lane N6: a talk with a person across from you draws as the conversation page.
  if (typeof cvWants === "function" && cvWants(s, lead)) return cvScene(s, lead, pp, cast, st);
  // A one-on-one and a timed interview room are face to face (lane 14, D1).
  if (s.face && !s.future && lead && lead.kind === "player" && typeof tkFaceToFace === "function") return tkFaceToFace(s, lead, pp, st);
  // The conversation. Under your lines: how a typed line was heard (live talks).
  const ay = aiYours("scene:" + s.id);
  const lines = s.lines.map((l) => {
    if (l.by === 0) return `<p class="pp-n">${rich(l.rich || l.text)}</p>`;
    const cls = l.by === 1 ? "you" : l.by === 2 ? "them" : "other";
    return `<div class="pp-say ${cls}"><b>${l.name_rich ? rich(l.name_rich) : esc(l.name)}</b><p>${rich(l.rich || l.text)}</p>${l.by === 1 ? `<div class="ai-heard">${ay(l)}</div>` : ""}${l.tell ? `<em class="pp-tell">${esc(l.tell)}</em>` : ""}</div>`;
  }).join("");
  const docs = s.docs.map((d) => `<section class="pp-doc"><h3>${esc(d.title)}</h3>${d.note ? `<p class="muted small">${rich(d.note)}</p>` : ""}${stTable("", `<tr>${d.cols.map((c, i) => `<th class="${i === 0 || i === d.cols.length - 1 ? "l" : "l"}">${esc(c)}</th>`).join("")}</tr>`, `${d.rows.map((r) => `<tr>${r.cells.map((c) => `<td class="l wrap">${rich(c)}</td>`).join("")}</tr>`).join("")}`)}</section>`).join("");
  const outcome = s.done
    ? `<section class="pp-end"><div class="st-label">${s.handed ? `Handed to ${esc(s.handed)}` : "How it went"}</div>${(s.outcome.length ? s.outcome_rich || s.outcome : ["It's done."]).map((o) => `<p>${rich(o)}</p>`).join("")}<div class="pp-acts">${s.next ? `<button class="st-btn small primary" data-act="ppopen" data-id="${s.next.id}">Next: ${esc(plainText(s.next.title))}</button>` : ""}${ppBack()}</div></section>`
    : "";
  // Your moves.
  let moves = "";
  if (s.future) {
    moves = `<aside class="pp-moves"><div class="st-label">On the calendar</div><p class="pp-quote">${esc(s.dateText)}${s.place ? ` · ${esc(s.place)}` : ""}</p><p class="muted small">${s.withStaff ? "Your staff holds it that day and tells you in the staff note. Open it that morning to take it yourself." : "It opens that morning, and Continue stops for it. Can't make it? Your staff will hold it the way they would and tell you how it went."}</p>
      <div class="pp-movefoot">${s.canMoveUp ? `<button class="st-btn small primary" data-act="ppmoveup" data-id="${s.id}" title="Call him in today: same meeting, same reason, same man who asked">Call him in today</button>` : ""}<button class="st-btn small glass ${ppHandCls(s)}" data-act="pphand" data-id="${s.id}" title="See what you give up and what you get first">${esc(ppHandLabel(s))}</button></div></aside>`;
  } else if (!s.done) {
    const talk = s.kind === "OneOnOne";
    const chosen = st.pick != null ? s.picks.find((p) => p.code === st.pick) || s.picks.find((p) => talk && p.code >= 100 && p.code < 190 && Math.floor((p.code - 100) / 10) === Math.floor((st.pick - 100) / 10)) : null;
    const list = s.picks.map((p) => {
      const on = chosen && chosen.code === p.code;
      return `<button class="pp-move ${on ? "on" : ""} ${p.code === 900 ? "end" : ""}" data-act="pppick" data-id="${s.id}" data-code="${p.code}" data-tone="${esc(p.tone)}"><span class="pp-mv">${esc(p.mv)}${p.code === 900 ? "" : ` <i class="pp-tone ${esc(p.tone)}">${esc(p.tone)}</i>`}</span><span class="pp-lab">${rich(p.label)}</span></button>`;
    }).join("");
    let confirm = "";
    if (chosen) {
      const code = talk && chosen.code >= 100 && chosen.code < 190 ? chosen.code - (chosen.code % 10) + PP_TONE_CODE[st.tone || chosen.tone] : chosen.code;
      let expect = null;
      if (talk && chosen.code !== 900) expect = await api("people_expect", { id: s.id, code }).catch(() => null);
      const tones = talk && chosen.code >= 100 && chosen.code < 190 ? `<div class="pp-tones"><span class="st-label">Tone</span>${stSwitch('class="block" aria-label="Tone"', PP_TONES, st.tone || chosen.tone, (v) => `data-act="pptone" data-id="${s.id}" data-v="${v}"`)}</div>` : "";
      const read = expect ? `<div class="pp-read"><div class="st-label">${rich(expect.who)} · ${esc(expect.sure)}</div><p>${esc(expect.what)}</p></div>` : chosen.hint ? `<div class="pp-read"><div class="st-label">What it tends to do</div><p>${esc(chosen.hint)}</p></div>` : "";
      confirm = `<div class="pp-confirm"><p class="pp-quote">${rich(chosen.label)}</p>${tones}${read}<div class="pp-acts"><button class="st-btn small primary" data-act="ppsay" data-id="${s.id}" data-code="${code}">${chosen.code === 900 ? "End it" : "Say it"}</button><button class="st-btn small glass" data-act="ppunpick" data-id="${s.id}">Something else</button></div></div>`;
    }
    moves = `<aside class="pp-moves"><div class="st-label">Your move</div>${confirm || `<div class="pp-movelist">${list || stEmpty("", "Waiting on them.")}</div>`}
      ${aiSayBox(s, "scene:" + s.id, { preset: { cmd: "people_say", args: { id: s.id }, limit: 400 }, log: "scene:" + s.id, words: { ph: "Type what you'd say. The moves above still work.", foot: "The moves above still work." } })}
      <div class="pp-movefoot"><button class="st-btn small glass ${ppHandCls(s)}" data-act="pphand" data-id="${s.id}" title="See what you give up and what you get first">${esc(ppHandLabel(s))}</button><span class="muted small">${ppHours(s.hours)} left this week</span></div></aside>`;
  }
  // Who's in the room.
  const side = ppSide(s, lead, pp, cast);
  return `<div class="pp-room" style="--c1:${colors[0]};--c2:${colors[1] || colors[0]}">
    <header class="pp-roomhead"><div class="st-label">${esc(s.kindName)} · ${esc(s.dateText)}${s.place ? ` · ${esc(s.place)}` : ""}</div><h1>${rich(s.title_rich || s.title)}</h1>${s.team ? `<div class="pp-roomteam">${rich(s.team.link)}</div>` : ""}${ppCase(s)}</header>
    <div class="pp-stage ${s.done ? "done" : ""}">${side}<main class="pp-talk">${lines}${docs}${outcome}</main>${moves}</div></div>`;
};
GOTO.people_scene = () => [["People", "people"], ["Inbox", "inbox"], ["Calendar", "calendar"]];

// A compliance meeting's way back to its case, once you know of one.
const ppCase = (s) => (s.case == null ? "" : `<div class="pp-roomteam">${linkTo("compliance_case", { id: s.case }, "Open the case")}</div>`);

function ppSide(s, lead, pp, cast) {
  const others = (s.who || []).slice(1);
  const room = others.length ? `<div class="pp-sidesec"><div class="st-label">Also in the room</div>${others.map((o) => `<div class="pp-person-row">${face({ name: plainText(o.link), man: o.kind === "player" ? o.id : undefined }, 30)}<span>${rich(o.link)}${o.pos ? ` <small>${esc(o.pos)}</small>` : o.role ? `<small> ${esc(ppCap(o.role))}</small>` : ""}</span></div>`).join("")}</div>` : "";
  if (!lead) return `<aside class="pp-side">${room || '<div class="muted small">The room is yours.</div>'}</aside>`;
  const name = plainText(lead.link);
  let head = `<div class="pp-sidehead">${face({ name, man: lead.kind === "player" ? lead.id : undefined }, 84)}<div><p class="bigline">${rich(lead.link)}</p><p class="muted small">${esc(lead.pos || ppCap(lead.role || ""))}</p></div></div>`;
  let body = "";
  if (pp) {
    const t = keep("ppside", { t: "Now" });
    const list = ["Now", "File", "With you", "In his ear"];
    if (!list.includes(t.t)) t.t = "Now";
    const tabsHtml = stTabs('aria-label="About him"', list, t.t, { act: "ppsidetab" });
    let inner = "";
    if (t.t === "Now") {
      inner = `<p class="pp-mood">${ppMoodDot(pp.mood.value)} ${esc(pp.mood.words)}</p>${pp.staffSays ? `<p class="small"><span class="st-label">Your staff thinks</span><br>${esc(pp.staffSays)}</p>` : ""}${pp.reasons.length ? `<div class="items">${pp.reasons.slice(0, 6).map((r) => `<div class="item"><span class="when">${esc(r.date)}</span><span><span class="delta ${r.up ? "up" : "down"}">${r.up ? "▲" : "▼"}</span> ${esc(ppCap(r.why))}</span></div>`).join("")}</div>` : ""}${pp.out ? `<p class="small"><span class="tag due">Sitting</span> ${esc(pp.out)}</p>` : ""}${pp.life ? `<p class="small"><span class="st-label">At home</span><br>${esc(ppCap(pp.life))}</p>` : ""}`;
    } else if (t.t === "File") {
      inner = `<div class="kv">${pp.trust ? `<dt>Trust</dt><dd>${esc(pp.trust.words)}</dd>` : ""}${pp.mentor ? `<dt>Mentor</dt><dd>${rich(pp.mentor)}</dd>` : ""}${pp.case ? `<dt>A case</dt><dd>${esc(pp.case)}</dd>` : ""}${pp.line ? `<dt>Your line</dt><dd>${esc(ppCap(pp.line))}</dd>` : ""}</div><p><a class="link" data-go="player" data-id="${lead.id}">His full page</a></p>`;
    } else if (t.t === "With you") {
      inner = pp.promises.length ? `<div class="items">${pp.promises.map((p) => `<div class="item"><span class="when">${esc(p.due)}</span><span>${esc(ppCap(p.what))} ${ppWordTag(p)}${p.why ? `<br><span class="small muted">${esc(p.why)}</span>` : ""}</span></div>`).join("")}</div>` : '<div class="muted small">No promises between you.</div>';
      if ((pp.plans || []).length) inner += `<div class="st-label">Plans he counts on</div><div class="items">${pp.plans.map((p) => ppPlanRow(p)).join("")}</div>`;
    } else {
      inner = pp.ear.length ? `<div class="items">${pp.ear.map((e) => `<div class="item"><span class="when">${esc(e.sure)}</span><span>${rich(e.who)}<br><span class="muted small">${esc(e.what)}</span></span></div>`).join("")}</div>` : '<div class="muted small">Nobody your staff knows of.</div>';
    }
    body = tabsHtml + `<div class="pp-sidebody">${inner}</div>`;
  } else if (cast) {
    body = `<div class="kv"><dt>Where you stand</dt><dd>${cast.trust ? esc(cast.trust.words) : "New to you"}</dd></div><div><div class="st-label">What people say</div><ul class="pp-rep">${(cast.reputation || []).map((r) => `<li>${esc(r)}</li>`).join("")}</ul></div>${cast.booster ? `<p class="small muted">${esc(cast.booster.business)}${cast.booster.gift ? `. ${esc(cast.booster.gift)}` : ""}</p>` : ""}${cast.reporter ? `<p class="small muted">${esc(cast.reporter.outlet)} · ${esc(cast.reporter.beat)} · ${esc(cast.reporter.lean)}</p>` : ""}`;
  }
  return `<aside class="pp-side">${head}${body}${room}</aside>`;
}

// ---------- a person around a team ----------
screens.people_cast = async (a) => {
  const c = await api("people_cast", { tok: a.tok });
  title(c.name, c.title);
  const P = pronoun(c);
  const b = c.booster
    ? `<section class="panel"><h2>The booster</h2><div class="kv"><dt>Business</dt><dd>${esc(c.booster.business)}</dd>${c.booster.gift ? `<dt>Has given</dt><dd>${esc(c.booster.gift)}</dd>` : ""}${c.booster.yearly ? `<dt>A year now</dt><dd>${esc(c.booster.yearly)}</dd>` : ""}<dt>Close to</dt><dd>${esc(c.booster.closeTo)}</dd><dt>What ${P.he} wants</dt><dd>${c.booster.wants.map(esc).join("; ") || `Nothing ${P.hes} said`}</dd>${c.booster.loyalOld ? `<dt>${P.His} loyalty</dt><dd>Close to the coach you replaced</dd>` : ""}</div></section>`
    : "";
  const r = c.reporter
    ? `<section class="panel"><h2>The reporter</h2><div class="kv"><dt>Outlet</dt><dd>${esc(c.reporter.outlet)}${c.reporter.national ? " (national)" : ""}</dd><dt>Beat</dt><dd>${esc(ppCap(c.reporter.beat))}</dd><dt>Lean</dt><dd>${esc(c.reporter.lean)}</dd><dt>${P.His} reports</dt><dd>${esc(c.reporter.accuracy)}</dd><dt>Who talks to ${P.him}</dt><dd>${c.reporter.sources.map(esc).join(", ") || "—"}</dd>${c.reporter.leaks ? `<dt>Careful</dt><dd>What's said in the building reaches ${P.him}</dd>` : ""}</div></section>`
    : "";
  const scenes = c.scenes.length ? `<div class="pp-cards slim">${c.scenes.map((s) => ppSceneCard(s, { noActs: s.done })).join("")}</div>` : stEmpty("", "You haven't met yet.");
  const log = c.log.length ? `<div class="items">${c.log.map((e) => `<div class="item"><span class="when">${esc(e.date || "")}</span><span>${rich(e.text)}</span></div>`).join("")}</div>` : "";
  return `<div class="pad">${pageHead({ kicker: `${esc(c.title)} · ${rich(c.team.link)}`, title: esc(c.name), sub: `${c.age} · ${c.years ? `${c.years} year${c.years === 1 ? "" : "s"} in the job` : "New in the job"}`, goto: gotoFor("people_cast", a, c) })}
    <div class="grid2"><div class="col">${ppCastCard(c)}${b}${r}</div><div class="col"><section class="panel"><h2>Your meetings</h2>${scenes}</section>${log ? `<section class="panel"><h2>What's on file</h2>${log}</section>` : ""}</div></div></div>`;
};
GOTO.people_cast = (a, c) => [["People", "people"], c && c.team ? ["Their team", "team", { kind: c.team.kind, id: c.team.id }] : null];

// ---------- your staff (update 2, board 17) ----------
// Quality and Jobs and hand-offs are drawn by screens/ratings.js; Contracts
// is the office's deals, raises and letting a coach go; Hiring the openings
// and the candidates.
const PS_TABS = ["Quality", "Jobs and hand-offs", "Contracts", "Hiring", "Coaches to watch"];
screens.people_staff = async (a) => {
  const x = await api("people_staff");
  if (x.none) return `<div class="pad">${pageHead({ title: "Your staff" })}${stEmpty("", "You need a job first.")}</div>`;
  // A summer coach still answers December offers while Ground is locked.
  let retention = "";
  if (S.status?.ground_winter === "locked" && (S.status.ground_retention || GS.said)) {
    const man = a?.man ?? a?.id;
    const offer = await api("ground_carousel", man == null ? {} : {man:Number(man)});
    GS.faces = [];
    if (GS.said) { retention = `<div class="gs-said">${esc(GS.said)}</div>`; GS.said = ""; }
    if (offer?.courted?.state === "waiting") retention += `<div class="gs">${gsWarning(offer)}</div>`;
  }
  // The office's old tab names still open where they lived.
  const was = { "Your staff": "Contracts", "Support staff": "Contracts" }[a && a.tab];
  // Hiring is the head coach's: an assistant sees the staff and can tell
  // him what he thinks.
  const psTabs = x.run ? PS_TABS : PS_TABS.filter((t) => t !== "Hiring");
  const tab = tabOf("pstab", psTabs, was ? { ...a, tab: was } : a);
  const psName = x.run ? "Your staff" : "The staff";
  title(psName, tab);
  let body = "";
  if (tab === "Quality") {
    body = await rrQuality();
  } else if (tab === "Jobs and hand-offs") {
    body = await rrJobs();
  } else if (tab === "Contracts") {
    const reads = await rrReads();
    const main = (r) => { const q = reads.get(r.coach); return q && q.reads[0] ? q.reads[0] : null; };
    const cols = [
      { k: "link", t: "Coach", l: true, f: (r) => `${rich(r.link)}${pmvTag(r.planned)}${r.climber ? ' <span class="tag key" title="Wants a bigger job">Climber</span>' : ""}${r.leave ? ` <span class="tag due" title="${esc(r.leave)}">On leave</span>` : ""}`, v: (r) => plainText(r.link) },
      { k: "role", t: "Role", l: true },
      { k: "age", t: "Age" },
      { k: "read", t: "Your read", l: true, tip: "Your read of his main job on the hidden 1 to 20 scale, from his work for you", f: (r) => { const q = main(r); return q && q.now ? `<span class="sl rr-inl">${rrBar(q, reads.get(r.coach).who)}<small class="sub">${esc(q.label)}</small></span>` : '<span class="sub">Not seen</span>'; }, v: (r) => { const q = main(r); return q && q.now ? q.now[0] + q.now[1] : -1; } },
      { k: "cameUp", t: "Came up", l: true, hide: true },
      { k: "salary", t: "Salary", f: (r) => esc(r.salary || "—") },
      { k: "through", t: "Through" },
      { k: "buyout", t: "Buyout", tip: "The share of the rest of his deal owed if you let him go" },
      { k: "owed", t: "Owed if fired", tip: "Paid by the month until his deal would have ended; the pay of a new job comes off it", f: (r) => esc(r.owed || "—") },
      { k: "exit", t: "Owes if he leaves", tip: "What your school gets if another one hires him away. Nothing if he leaves to be a head coach", hide: true, f: (r) => esc(r.exit || "—") },
      { k: "trust", t: "With you", l: true, f: (r) => esc(r.trust || "New") },
      { k: "family", t: "At home", l: true, wrap: true, hide: true },
      { k: "act", t: "", f: (r) => `<button class="st-btn small glass" data-act="ppraise" data-id="${r.coach}">Raise</button> <button class="st-btn small glass" data-act="ppfire" data-id="${r.coach}" data-name="${esc(plainText(r.link))}">Let go</button> ${pmvBtn(r)}`, v: () => 0 },
    ];
    if (!x.run) cols.pop();
    // Graduate assistants, analysts and quality control (C36): year to
    // year, so letting one go owes nothing and opens the post.
    const jcols = [
      { k: "link", t: "Coach", l: true, f: (r) => `${rich(r.link)}${pmvTag(r.planned)}`, v: (r) => plainText(r.link) },
      { k: "post", t: "Post", l: true },
      { k: "room", t: "Room", l: true },
      { k: "age", t: "Age" },
      { k: "since", t: "Since" },
      { k: "ends", t: "Through", tip: "A graduate assistant's two years end after this season", f: (r) => esc(r.ends || "Year to year"), v: (r) => r.ends || 9999 },
      { k: "salary", t: "Pay", f: (r) => esc(r.salary || "—") },
      { k: "potential", t: "Potential", l: true, wrap: true, hide: true },
      { k: "trust", t: "With you", l: true, f: (r) => esc(r.trust || "New") },
      { k: "act", t: "", f: (r) => `<button class="st-btn small glass" data-act="ppraise" data-id="${r.coach}">Raise</button> <button class="st-btn small glass" data-act="ppfire" data-junior="1" data-id="${r.coach}" data-name="${esc(plainText(r.link))}">Let go</button> ${pmvBtn(r)}`, v: () => 0 },
    ];
    if (!x.run) jcols.pop();
    const jopen = x.run ? (x.juniorPosts || []).filter((p) => p.open > 0) : [];
    const jhead = x.level === "nfl" ? "Quality control" : "Graduate assistants and analysts";
    const juniors = (x.juniorPosts || []).length ? `<section class="panel"><h2>${jhead} <small>${x.juniors.length} · year to year${jopen.length ? ` · open: ${jopen.map((p) => `${p.open} ${esc(p.name.toLowerCase())}`).join(", ")} <a class="link" data-act="tab" data-key="pstab" data-t="Hiring">fill ›</a>` : ""}</small></h2>${table("ps-juniors", jcols, x.juniors, { empty: "Nobody in these posts.", tools: false })}</section>` : "";
    // A high school's staff (coaching careers gap 4): teachers who coach
    // for a stipend, the coordinators coaches of the world.
    const hsCols = [
      { k: "name", t: "Coach", l: true, f: (r) => (r.link ? rich(r.link) : esc(r.name)), v: (r) => r.name },
      { k: "job", t: "Job", l: true },
      { k: "age", t: "Age" },
      { k: "since", t: "Since" },
      { k: "subject", t: "Teaches", l: true, f: (r) => esc(r.subject || "Walk-on coach"), v: (r) => r.subject || "" },
      { k: "read", t: "Your read", tip: "Your read of his teaching on the hidden 1 to 20 scale, from his work for you", f: (r) => `${r.read[0]}–${r.read[1]}`, v: (r) => r.read[0] + r.read[1] },
      { k: "stipend", t: "Stipend" },
      { k: "act", t: "", f: (r) => `<button class="st-btn small glass" data-act="pphsgo" data-slot="${r.slot}">Let go</button>`, v: () => 0 },
    ];
    const st = x.stipends;
    const hsOpen = x.openings.length ? ` · open: ${x.openings.map((o) => esc(o.name.toLowerCase())).join(", ")} <a class="link" data-act="tab" data-key="pstab" data-t="Hiring">fill ›</a>` : "";
    const hsPanel = x.level === "hs" ? `<section class="panel"><h2>Your high school staff <small>${st ? `${st.used} of ${st.paid} stipends` : x.hs.length}${hsOpen}</small></h2>${table("ps-hs", hsCols, x.hs, { empty: "Nobody on your staff: every stipend is open.", tools: false })}</section>` : "";
    const whose = x.run ? "" : `<p class="muted">Hiring, pay and letting a coach go are ${esc(x.headCoach)}’s calls. Your job covers ${esc(x.controls)}.</p>`;
    body = whose + hsPanel + (x.level === "hs" ? "" : `<section class="panel"><h2>${x.run ? "Your assistants" : "The staff"} <small>${x.rows.length}${x.owed ? ` · still owed to coaches ${x.run ? "you let go" : "let go"}: ${esc(x.owed)}` : ""}</small></h2>${table("ps-staff", cols, x.rows, { empty: "No assistants." })}</section>`) + `
      ${juniors}<section class="panel"><h2>Support staff and the rest of the building</h2>${table("ps-support", [{ k: "title", t: "Job", l: true }, { k: "name", t: "Name", l: true, f: (r) => (r.link ? rich(r.link) : esc(r.name)) }, { k: "age", t: "Age" }, { k: "since", t: "Since" }, { k: "subject", t: "Teaches", l: true, f: (r) => esc(r.subject || "") }, { k: "pay", t: "Pay" }], x.support, { tools: false, empty: "Nobody on file." })}</section>`;
  } else if (tab === "Hiring") {
    body = x.level === "hs" ? await hrHsSearch(x) : await hrSearch(x);
  } else {
    body = await hrWatch();
  }
  const act = `${linkTo("people", {}, "Meetings ›")}${x.run ? '<button class="st-btn small primary" data-act="tab" data-key="pstab" data-t="Hiring">Find a coach</button>' : '<button class="st-btn small primary" data-act="ppbossmeet">Ask your head coach for a word</button>'}`;
  return `<div class="pad sl rr">${pageHead({ kicker: `${rich(x.team.link)}${S.status && S.status.today ? ` · ${esc(S.status.today)}` : ""}`, title: psName, actions: act, goto: gotoFor("people_staff", a, x) })}${retention}${tabs("pstab", psTabs, tab)}<div class="tabbody">${body}</div></div>`;
};
GOTO.people_staff = () => [["People", "people"], ["Planned moves", "planned"], ["Network", "people", { tab: "Network" }], ["Your profile", "you"]];
{
  const was = GOTO.staff;
  GOTO.staff = (a, d) => [...(was ? was(a, d) : []), ["Your staff", "people_staff"], ["People", "people"]];
}

// ---------- the player page's People tab ----------
playerTab("People", {
  draw: async (p) => {
    const x = await api("people_player", { id: p.id });
    const reasons = x.reasons.length ? `<div class="items">${x.reasons.map((r) => `<div class="item"><span class="when">${esc(r.date)}</span><span><span class="delta ${r.up ? "up" : "down"}">${r.up ? "▲" : "▼"}</span> ${esc(ppCap(r.why))}</span></div>`).join("")}</div>` : stEmpty("", "Nothing dated: his mood is his role, the team and his life.");
    const ties = x.ties.length ? `<div class="items">${x.ties.map((t) => `<div class="item"><span class="when">${esc(ppCap(t.words))}</span><span>${rich(t.link)}</span></div>`).join("")}</div>` : stEmpty("", "No close ties on file.");
    const ear = x.ear.length ? `<div class="items">${x.ear.map((e) => `<div class="item"><span class="when">${esc(e.sure)}</span><span>${rich(e.who)}: <span class="muted">${esc(e.what)}</span></span></div>`).join("")}</div>` : stEmpty("", "Nobody your staff knows of.");
    const lines = [["", "No line"], ["level", "Keep him level"], ["push", "Push him"], ["watch", "Tell me if he's slipping"]];
    const cur = x.line === "keep him level" ? "level" : x.line === "push him" ? "push" : x.line === "tell me if he's slipping" ? "watch" : "";
    const mine = x.mine
      ? `<section class="panel"><h2>Talk to him <small>an hour · ${ppHours(x.hours)} left this week</small></h2><div class="pp-subjects">${x.subjects.map((s) => `<button class="st-btn small glass" data-act="pptalk" data-id="${p.id}" data-s="${s.key}">${esc(s.name)}</button>`).join("")}</div>
        <div><div class="st-label">Your line to his position coach</div>${stSwitch('aria-label="Your line to his position coach"', lines.map(([v, t]) => [v, esc(t)]), cur, (v) => `data-act="ppline" data-id="${p.id}" data-v="${v}"`)}</div></section>`
      : "";
    // His coaches (coach and player bonds): the stage in words, never a
    // number, and the moments that built it, newest first.
    const bonds = (x.bonds || []).length
      ? `${x.bondSays ? `<p class="small"><span class="st-label">Your staff says</span><br>${esc(x.bondSays)}</p>` : ""}<div class="items">${x.bonds.map((b) => `<div class="item"><span class="when">${esc(b.step)}</span><span>${rich(b.who)} <span class="muted">· ${esc(b.role)} · ${esc(b.met)}</span><br><span class="small muted">${esc(b.sign)}</span>${b.moments.length ? `<br><span class="small">${b.moments.map((m) => `${esc(m.date)}: ${esc(m.what)}`).join("<br>")}</span>` : ""}</span></div>`).join("")}</div>`
      : stEmpty("", "No coach close to him yet.");
    const promises = x.promises.length ? `<div class="items">${x.promises.map((q) => `<div class="item"><span class="when">${esc(q.due)}</span><span>${esc(ppCap(q.what))} ${ppWordTag(q)}${q.why ? `<br><span class="small muted">${esc(q.why)}</span>` : ""}${q.test ? `<br><span class="small">${esc(q.test)}</span>` : ""}</span></div>`).join("")}</div>` : "";
    const between = x.stand ? ppBetween(x.stand.between || []) : "";
    const stand = x.stand ? `${ppStand(x.stand, "What he holds", "as his position coach would tell you", "What helps his hand", "What weakens it")}${between ? `<section class="panel"><h2>Between you</h2><div class="items">${between}</div></section>` : ""}` : "";
    return `<div class="grid2"><div class="col"><section class="panel"><h2>How he is</h2><p class="pp-mood">${ppMoodDot(x.mood.value)} ${esc(x.mood.words)}${x.trust ? ` · <span class="muted">${esc(x.trust.words)}</span>` : ""}</p>${x.staffSays ? `<p class="small"><span class="st-label">Your staff thinks</span><br>${esc(x.staffSays)}</p>` : ""}${reasons}${x.out ? `<p><span class="tag due">Sitting</span> ${esc(x.out)}</p>` : ""}${x.life ? `<p><span class="st-label">At home</span><br>${esc(ppCap(x.life))}</p>` : ""}${x.case ? `<p><span class="st-label">A case</span><br>${esc(x.case)}</p>` : ""}</section>${stand}${mine}</div>
      <div class="col"><section class="panel"><h2>His coaches</h2>${bonds}</section><section class="panel"><h2>In his ear</h2>${ear}</section><section class="panel"><h2>Close ties</h2>${x.mentor ? `<p class="small">Mentor: ${rich(x.mentor)}</p>` : ""}${ties}</section>${promises ? `<section class="panel"><h2>Promises to him</h2>${promises}</section>` : ""}${(x.plans || []).length ? `<section class="panel"><h2>Plans he counts on <small>what you told him you mean to do; not promises, but a broken one costs trust</small></h2><div class="items">${x.plans.map((q) => ppPlanRow(q)).join("")}</div></section>` : ""}</div></div>`;
  },
});

// ---------- actions ----------
async function ppGoScene(p) {
  try {
    const r = await p;
    if (r && r.scene != null) go("people_scene", { id: r.scene });
  } catch (e) { toast(e.message); }
}
Object.assign(CORE_MORE, {
  ppopen: (el, ev) => { if (ev && ev.target.closest("[data-act]") !== el) return; go("people_scene", { id: Number(el.dataset.id) }); },
  pphand: (el, ev) => handOff(el, ev),
  ppmoveup: async (el) => {
    el.disabled = true;
    try {
      await api("people_move_up", { id: Number(el.dataset.id) });
      go("people_scene", { id: Number(el.dataset.id) });
    } catch (e) { el.disabled = false; toast(e.message); }
  },
  pppick: (el) => { const st = keep("ppscene:" + el.dataset.id, {}); st.pick = Number(el.dataset.code); st.tone = el.dataset.tone; refresh(el); },
  ppunpick: (el) => { const st = keep("ppscene:" + el.dataset.id, {}); st.pick = null; st.tone = null; refresh(el); },
  pptone: (el) => { const st = keep("ppscene:" + el.dataset.id, {}); st.tone = el.dataset.v; refresh(el); },
  ppsay: async (el) => {
    const id = Number(el.dataset.id);
    el.disabled = true;
    try {
      const r = await api("people_answer", { id, code: Number(el.dataset.code) });
      const st = keep("ppscene:" + id, {});
      st.pick = null;
      st.tone = null;
      // A finished meeting leaves the pins under Continue.
      if (r.done) S.status = await api("status");
      refresh(el);
    } catch (e) { toast(e.message); el.disabled = false; }
  },
  ppsidetab: (el) => { keep("ppside", { t: "Now" }).t = el.dataset.v; refresh(el); },
  pptabgo: (el) => { keep("pptab", {}).t = el.dataset.t; go("people", { tab: el.dataset.t }, false); },
  ppteamtalk: () => ppGoScene(api("people_team_talk")),
  ppbossmeet: () => ppGoScene(api("people_boss_meeting")),
  ppcouncilmeet: () => ppGoScene(api("people_council_meet")),
  pppositionmeet: (el) => ppGoScene(api("people_position_meet", { group: Number(el.dataset.g) })),
  pptalk: (el) => ppGoScene(api("people_talk", { id: Number(el.dataset.id), subject: el.dataset.s })),
  pptalkmenu: (el, ev) => {
    if (ev) ev.stopPropagation();
    const subs = [["role", "His role"], ["usage", "His touches"], ["money", "His money"], ["behavior", "His behavior"], ["life", "Life away from football"], ["team", "The team"], ["future", "His future"]];
    menuAt(el, `<div class="st-label">Talk to him about</div>${subs.map(([k, t]) => `<div class="mrow" data-s="${k}">${esc(t)}</div>`).join("")}`, (e) => {
      const r = e.target.closest("[data-s]");
      if (!r) return;
      closeMenu();
      return ppGoScene(api("people_talk", { id: Number(el.dataset.id), subject: r.dataset.s }));
    });
  },
  ppline: async (el) => { try { await api("people_line", { id: Number(el.dataset.id), line: el.dataset.v }); refresh(el); } catch (e) { toast(e.message); } },
  // The plan setting that keeps a promise: off, your staff stops keeping it
  // and warns you before each game; back on, it keeps it again.
  pptell: async (el) => { try { const r = await api("people_promise_tell", { index: Number(el.dataset.i), family: el.dataset.family === "1" }); toast(r.told); refresh(el); } catch (e) { toast(e.message); } },
  ppplan: async (el) => { try { await api("people_promise_plan", { index: Number(el.dataset.i), off: el.dataset.off === "1" }); refresh(el); } catch (e) { toast(e.message); } },
  pprule: async (el) => { try { await api("people_rules_set", { key: el.dataset.k, strict: Number(el.dataset.v) }); refresh(el); } catch (e) { toast(e.message); } },
  ppgradesyou: async (el) => { try { await api("people_rules_set", { gradesYou: el.dataset.v === "1" }); refresh(el); } catch (e) { toast(e.message); } },
  ppgradepull: async (el) => { try { await api("people_rules_set", { pull: Number(el.dataset.id), sit: el.dataset.sit === "1" }); refresh(el); } catch (e) { toast(e.message); } },
  ppcaptaincy: async (el) => { try { const r = await api("people_captaincy_back", { id: Number(el.dataset.id) }); toast(r.said); refresh(el); } catch (e) { toast(e.message); } },
  ppreinstate: async (el) => { try { const r = await api("people_reinstate", { id: Number(el.dataset.id) }); toast(r.said); refresh(el); } catch (e) { toast(e.message); } },
  pprituals: async (el) => { try { await api("people_rules_set", { rituals: Number(el.dataset.v) }); refresh(el); } catch (e) { toast(e.message); } },
  ppcouncil: async (el) => {
    try {
      const r = await api("people_rules");
      const ids = r.council.map((c) => c.id).filter((id) => id !== Number(el.dataset.id));
      if (!el.dataset.off) ids.push(Number(el.dataset.id));
      await api("people_council", { ids });
      refresh(el);
    } catch (e) { toast(e.message); }
  },
  pplogtopic: (el) => { keep("pplog", {}).topic = el.dataset.v; refresh(el); },
  l5place: async (el) => {
    const box = el.closest(".l5-place");
    const id = Number(box.querySelector(".l5-pl").value);
    const coach = Number(box.querySelector(".l5-fr").value);
    try { const x = await api("l5_place", { id, coach }); toast(plainText(x.text)); refresh(el); } catch (e) { toast(e.message); }
  },
  ppreach: (el, ev) => {
    if (ev) ev.stopPropagation();
    const how = [["text", "Text him", "a few minutes"], ["call", "Call him", "half an hour"], ["lunch", "Take him to lunch", "two and a half hours, nearby only"]];
    const why = [["catchup", "Just to catch up"], ["name", "Ask for a name for your staff"], ["grapevine", "The grapevine: hot seats and jobs"]];
    menuAt(el, `<div class="st-label">How</div>${how.map(([k, t, n]) => `<label class="mrow"><input type="radio" name="pphow" value="${k}" ${k === "call" ? "checked" : ""}> ${esc(t)} <small class="muted">${esc(n)}</small></label>`).join("")}<div class="st-label">Why</div>${why.map(([k, t]) => `<div class="mrow" data-why="${k}">${esc(t)}</div>`).join("")}`, async (e) => {
      const r = e.target.closest("[data-why]");
      if (!r) return;
      const m = e.target.closest(".popmenu");
      const h = m && m.querySelector("input[name=pphow]:checked");
      closeMenu();
      try { const x = await api("people_reach", { coach: Number(el.dataset.id), how: h ? h.value : "call", why: r.dataset.why }); toast(plainText(x.text)); refresh(el); } catch (err) { toast(err.message); }
    });
  },
  ppraise: (el, ev) => {
    if (ev) ev.stopPropagation();
    menuAt(el, `<div class="st-label">A raise</div>${[[0.05, "5%"], [0.1, "10%"], [0.15, "15%"], [0.25, "25%: keep him from leaving"]].map(([v, t]) => `<div class="mrow" data-v="${v}">${esc(t)}</div>`).join("")}`, async (e) => {
      const r = e.target.closest("[data-v]");
      if (!r) return;
      closeMenu();
      try { const x = await api("people_raise", { coach: Number(el.dataset.id), share: Number(r.dataset.v) }); toast(plainText(x.text)); refresh(el); } catch (err) { toast(err.message); }
    });
  },
  // Calling him in moves nothing: the meeting's answer asks first (lane A1).
  ppfire: (el) => ppGoScene(api("people_fire", { coach: Number(el.dataset.id) })),
  pphsgo: async (el) => {
    try { const r = await api("people_hs_let_go", { slot: Number(el.dataset.slot) }); toast(plainText(r.text)); refresh(el); } catch (e) { toast(e.message); }
  },
  pprole: (el) => { keep("pshire", {}).role = el.dataset.v; keep("hrfilter", { page: 0 }).page = 0; refresh(el); },
  ppinterview: (el) => ppGoScene(api("people_interview", { coach: Number(el.dataset.id), role: el.dataset.role })),
});
