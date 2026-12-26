// NFL Ground (docs/design/nfl-ground.md, section 10): an NFL club's draft
// and scouting year in one sidebar section, laid out as Cain's own mock-ups
// lay it out. The screens whose rules are built are here: This week, Schools
// & visits with the campus visit and the day at a school (lane NF3), My pool
// and Team needs (lane NF2), and the star that puts a man in your pool from
// any list (Draft data, Find prospects). Every number is the game's; the
// sidebar's open needs and counts come from here too (nav.js, `nflgSide`).
"use strict";

// The sidebar icon Team needs adds: a gap to fill.
Object.assign(I, {
  needs: '<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8 12h8M12 8v8"/>',
});
Object.assign(CRUMBS, { nfl_week: "This week", nfl_schools: "Schools & visits", nfl_pool: "My pool", nfl_needs: "Team needs" });
GOTO.nfl_week = () => [["Schools & visits", "nfl_schools"], ["My pool", "nfl_pool"], ["Team needs", "nfl_needs"], ["Department", "scouting"], ["Calendar", "calendar"]];
GOTO.nfl_schools = () => [["This week", "nfl_week"], ["My pool", "nfl_pool"], ["Find prospects", "find_prospects"], ["Film room", "film"]];
GOTO.nfl_pool = () => [["Find prospects", "find_prospects"], ["Draft data", "draftclass"], ["Team needs", "nfl_needs"], ["My draft board", "draftboard"]];
GOTO.nfl_needs = () => [["My pool", "nfl_pool"], ["Find prospects", "find_prospects"], ["Depth chart", "depth"], ["Cap sheet", "fo_cap"]];

// ---------- the sidebar's side and the star ----------
// Read once a game day, and again after a change to your pools: your open
// jobs, the men in your pools and the names from your days not yet answered.
const NG = { day: null, side: { needs: [], men: 0, leads: 0 }, ids: new Set(), loading: null };
function nflgSide() {
  if (S.status && seatKind() === "nfl" && NG.day !== S.status.today && !NG.loading) ngLoad();
  return NG.side;
}
function ngLoad() {
  NG.day = S.status && S.status.today;
  NG.loading = (async () => {
    const [jobs, pools, leads] = await Promise.all([api("team_jobs").catch(() => null), api("pools").catch(() => null), api("school_leads").catch(() => null)]);
    NG.side = {
      needs: jobs ? jobs.jobs.filter((j) => j.open).slice(0, 6).map((j) => ({ key: j.key, pos: j.pos, words: j.words })) : NG.side.needs,
      men: pools ? pools.men : NG.side.men,
      leads: leads ? leads.rows.filter((l) => !l.done).length : NG.side.leads,
    };
    if (pools) NG.ids = new Set(pools.ids || []);
    NG.loading = null;
    const navs = $(".side .navs");
    if (navs) navs.innerHTML = navHtml();
  })();
  return NG.loading;
}
// The men in your pools, for the stars on a list about to draw.
async function ngIds() {
  if (seatKind() !== "nfl") return;
  try { NG.ids = new Set((await api("pools")).ids || []); } catch (e) { /* the stars read as they were */ }
}
// The star on any list of prospects: gold when he is in one of your pools.
function ngStar(id, name) {
  if (id == null || seatKind() !== "nfl") return "";
  const on = NG.ids.has(id);
  const t = on ? `${name || "He"} is in your pool: take him out` : `Add ${name || "him"} to your pool`;
  return `<button type="button" class="ng-star" data-act="ngstar" data-id="${id}" data-name="${esc(name || "")}" aria-pressed="${on}" title="${esc(t)}" aria-label="${esc(t)}">★</button>`;
}
function ngStarPaint(id) {
  const on = NG.ids.has(id);
  document.querySelectorAll(`.ng-star[data-id="${id}"]`).forEach((b) => {
    const t = on ? `${b.dataset.name || "He"} is in your pool: take him out` : `Add ${b.dataset.name || "him"} to your pool`;
    b.setAttribute("aria-pressed", String(on));
    b.title = t;
    b.setAttribute("aria-label", t);
  });
}

// ---------- small parts ----------
const ngPanel = (head, body, cls = "") => `<section class="ng-panel ${cls}">${head ? `<div class="ng-ph">${head}</div>` : ""}${body}</section>`;
const ngH = (t, right = "") => `<h2>${t}</h2>${right ? `<div class="ng-right">${right}</div>` : ""}`;
const ngTile = (k, v, sub = "") => `<div class="ng-tile"><span class="ng-k">${esc(k)}</span><b>${v}</b>${sub ? `<small>${sub}</small>` : ""}</div>`;
const ngHours = (h) => `${numText(Math.max(0, Math.round(h * 10) / 10), h % 1 ? 1 : 0)}h`;
const ngMen = (n, one = "man", many = "men") => `${numText(n)} ${n === 1 ? one : many}`;
const ngWho = (p, sub = "") => `<div class="ng-who">${face(p, 34)}<div><b>${esc(p.name)}</b><small>${sub || `${esc(p.pos || "")}${p.school ? " · " + esc(p.school) : ""}`}</small></div></div>`;
const ngFail = (label, e) => stError("small", label, "This didn't load.", e && e.message ? e.message : String(e || ""), '<button class="st-btn small glass" data-act="ngagain">Try again</button>');
// A call that may fail on its own without taking the page down.
const ngTry = (p) => p.then((v) => ({ v }), (e) => ({ e }));
const ngNotHere = (t) => `<div class="pad">${pageHead({ title: t, sub: "NFL Ground is an NFL club's: the draft and the scouting year." })}</div>`;
async function ngDo(cmd, args, after) {
  try {
    const r = await api(cmd, args);
    if (r && r.text && !r.undo) toast(plainText(r.text));
    if (after) after(r);
    ngLoad();
    refresh();
    return r;
  } catch (e) { toast(e.message || String(e)); return null; }
}

// ---------- This week ----------
screens.nfl_week = async () => {
  if (seatKind() !== "nfl") return ngNotHere("This week");
  const [sch, day, leads, jobs, dept] = await Promise.all([api("schools"), ngTry(api("school_day")), ngTry(api("school_leads")), ngTry(api("team_jobs")), ngTry(api("scouting"))]);
  if (sch.team && sch.team.colors) setColors(sch.team.colors);
  title("This week", "NFL Ground");
  const h = sch.hours || { left: 0, week: 0 };
  const people = dept.v ? dept.v.people : [];
  const free = people.filter((p) => !p.assignment).length;
  const booked = sch.booked || [];
  const live = day.v && day.v.live ? day.v : null;
  const tiles = `<div class="ng-tiles">${ngTile("Your time", `${ngHours(h.left)} / ${ngHours(h.week)}`, "left of your week")}${ngTile("Staff free", dept.v ? `${free} / ${people.length}` : "—", "on their own judgment")}${ngTile("Days booked", numText(booked.length + (live && !booked.some((d) => d.when.day === live.when.day) ? 1 : 0)), "at a school")}</div>`;
  const dayRow = (d) => `<div class="ng-row"><div class="ng-who">${mark(d.team, 30)}<div><b>${esc(d.team.name)}</b><small>${esc(d.when.date)} · ${d.plan.length} ${d.plan.length === 1 ? "stop" : "stops"}</small></div></div><span class="st-pill">${ngHours(d.minutes / 60)}</span>${linkTo("nfl_schools", { school: d.school }, "Open", "st-btn small glass")}</div>`;
  const personal = live
    ? `<div class="ng-row ng-live"><div class="ng-who">${mark(live.team, 30)}<div><b>Today at ${esc(live.team.name)}</b><small>${ngHours(live.left / 60)} of the day left · ${live.made.length} ${live.made.length === 1 ? "stop" : "stops"} made</small></div></div><button class="st-btn small primary" data-act="ngday">Go on with the day</button></div>` + booked.filter((d) => d.when.day !== live.when.day).map(dayRow).join("")
    : booked.map(dayRow).join("");
  const assigned = people.filter((p) => p.assignment);
  const scouts = !dept.v ? ngFail("Scout assignments", dept.e)
    : assigned.length ? assigned.map((p) => `<div class="ng-row"><div><b>${esc(p.name)}</b><small>${esc(p.job)} · ${esc(p.assignment)}</small></div>${linkTo("scouting", {}, "Change", "ng-link")}</div>`).join("")
    : stEmpty("small", "Nobody is on an assignment.", "Your scouts work their areas on their own judgment until you give one a man, a school or a position.", { label: "Assign a scout", screen: "scouting" });
  const meeting = ngPanel(ngH("Monday meeting", `<span class="st-pill">${esc(sch.year)} draft</span>`), `${tiles}
    <div class="ng-sub">Personal work</div>${personal || stEmpty("small", "No day out booked.", "A day at a school takes up to six hours of your week.", { label: "Plan a day at a school", screen: "nfl_schools" })}
    <div class="ng-sub">Scout assignments</div>${scouts}`);
  const days = dept.v ? (dept.v.days || []).slice(0, 8) : [];
  const returned = ngPanel(ngH("Work returned", linkTo("scouting", {}, "All reports ›", "ng-link")), !dept.v ? ngFail("Work returned", dept.e)
    : days.length ? days.map((x) => `<div class="ng-row"><span class="ng-date">${esc(x.date)}</span><span><b>${esc(x.who)}</b>${x.player ? ` saw ${scName(x.player.id, x.player.name)}` : ""}</span></div>`).join("")
    : stEmpty("small", "Nothing back yet.", "Your scouts' days show here as they file them."));
  const open = leads.v ? leads.v.rows.filter((l) => !l.done) : [];
  const first = open[0];
  const question = ngPanel(ngH("Next question", open.length ? `<span class="st-pill">${open.length} open</span>` : ""), !leads.v ? ngFail("Names from your days", leads.e)
    : first ? `${ngWho(first, `${esc(first.pos)} · ${esc(first.school || "")}`)}<p class="ng-said">${esc(first.reason)}${first.by ? ` <small>${esc(first.by.name)}, ${esc(first.by.role)}</small>` : ""}</p>
      <div class="st-actions">${ngLeadActs(first)}</div>${open.length > 1 ? `<div class="ng-more">${open.slice(1, 6).map((l) => `<span>${scName(l.id, l.name)} <small>${esc(l.pos)}</small></span>`).join("")}</div>` : ""}`
    : stEmpty("small", "No open names.", "A man who jumps out at you on a day at a school, or whom a coach there brings up, comes here.", { label: "Schools & visits", screen: "nfl_schools" }));
  const still = jobs.v ? jobs.v.jobs.filter((j) => j.open) : [];
  const stillOpen = ngPanel(ngH("Still open", linkTo("nfl_needs", {}, "Team needs ›", "ng-link")), !jobs.v ? ngFail("Open jobs", jobs.e)
    : still.length ? still.slice(0, 8).map((j) => `<div class="ng-row">${linkTo("nfl_needs", { job: j.key }, esc(j.words), "ng-link")}<span class="st-pill">${numText(j.pooled)} in pool</span></div>`).join("") + (still.length > 8 ? `<div class="ng-row">${linkTo("nfl_needs", {}, `${numText(still.length - 8)} more on Team needs ›`, "ng-link")}</div>` : "")
    : stEmpty("small", "Every job is filled.", "A job opens when nobody good enough has it next fall."));
  return `<div class="pad ng">${pageHead({ kicker: "NFL Ground", title: "This week", sub: "Your own time, your days on the road and your staff's assignments.", actions: linkTo("find_prospects", {}, "Find prospects", "st-btn small glass"), goto: gotoFor("nfl_week") })}
    <div class="ng-cols"><div class="ng-col">${meeting}${returned}</div><div class="ng-col">${question}${stillOpen}</div></div></div>`;
};
// What you do about a name from a day: file him, put him in your pool, or let him go.
const ngLeadActs = (l) => l.done ? `<span class="st-pill">${{ file: "Filed", pool: "In your pool", drop: "Let go" }[l.done] || ""}</span>`
  : `<button class="st-btn small primary" data-act="nglead" data-id="${l.id}" data-do="file">File him</button><button class="st-btn small glass" data-act="nglead" data-id="${l.id}" data-do="pool">Into my pool</button><button class="st-btn small glass" data-act="nglead" data-id="${l.id}" data-do="drop">Let him go</button>`;

// ---------- Schools & visits ----------
// The schools with men on your lists for the coming draft, on the map and
// in a list; one school's card; your days; and the day you are on.
// The stops a new plan starts with: the open ones in the game's order, as
// many as fit in the day.
function ngFit(stops, day) {
  let left = day;
  return stops.filter((t) => !t.closed && t.minutes <= left && (left -= t.minutes) >= 0).map((t) => t.stop);
}
function ngMap(rows, sel, st) {
  const land = US_STATES.map(([id, , , , , d]) => `<path class="ng-st${rows.some((r) => r.place.st === id) ? " has" : ""}${st === id ? " on" : ""}" d="${d}"><title>${esc(STATE_NAMES[id] || id)}</title></path>`).join("");
  const dots = rows.map((r) => {
    const [x, y] = usProject(r.place.at[0], r.place.at[1], r.place.st);
    const on = r.school === sel;
    const big = r.in_pools ? 6 : r.ranked ? 4.5 : 3.5;
    return `<circle class="ng-dot${on ? " on" : ""}${r.in_pools ? " pool" : ""}" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${on ? big + 2 : big}" data-act="ngsch" data-s="${r.school}"><title>${esc(r.team.name)}: ${ngMen(r.men)} you could see</title></circle>`;
  }).join("");
  return `<svg class="ng-map" viewBox="0 0 ${US_MAP.w} ${US_MAP.h}" role="img" aria-label="The schools on your lists">${land}${dots}</svg>`;
}
screens.nfl_schools = async (a = {}) => {
  if (seatKind() !== "nfl") return ngNotHere("Schools & visits");
  const k = keep("ng-sch", { sel: null, st: "", map: false });
  if (a.school != null) k.sel = Number(a.school);
  const [x, day] = await Promise.all([api("schools"), ngTry(api("school_day"))]);
  if (x.team && x.team.colors) setColors(x.team.colors);
  title("Schools & visits", "NFL Ground");
  const head = pageHead({ kicker: "NFL Ground", title: "Schools & visits", sub: `The schools with men on your lists for the ${esc(x.year)} draft, and your own days on campus.`, actions: linkTo("find_prospects", {}, "Find prospects", "st-btn small glass"), goto: gotoFor("nfl_schools") });
  const live = day.v && day.v.live ? day.v : null;
  if (live && !k.map) {
    const here = await ngTry(api("school", { school: live.school }));
    const acts = `<button class="st-btn small glass" data-act="ngmap" data-on="1">The map</button><button class="st-btn small glass" data-act="ngwho">Ask who else is here</button><button class="st-btn small primary" data-act="ngleave">Leave campus</button>`;
    return `<div class="pad ng">${pageHead({ kicker: "NFL Ground · Schools & visits", title: esc(live.team.name), sub: `Your day on campus · ${esc(live.when.date)}`, actions: acts, goto: gotoFor("nfl_schools") })}${ngDayPage(live, here.v)}</div>`;
  }
  const today = live ? ngPanel("", `<div class="ng-line"><span><b>You are at ${esc(live.team.name)} today.</b> <small>${ngHours(live.left / 60)} of the day left</small></span><button class="st-btn small primary" data-act="ngmap" data-on="0">Back to your day</button></div>`, "ng-today") : "";
  if (!x.rows.length) {
    return `<div class="pad ng">${head}${today}${ngPanel("", stEmpty("", "No school has a man on your lists yet.", "A school shows here once a man there is in your club's files, your pools, on your board or on your roster for the coming draft. Star men in Find prospects or Draft data to start.", { label: "Find prospects", screen: "find_prospects" }))}</div>`;
  }
  const states = [...new Set(x.rows.map((r) => r.place.st))].sort();
  if (k.st && !states.includes(k.st)) k.st = "";
  const rows = x.rows.filter((r) => !k.st || r.place.st === k.st);
  if (!x.rows.some((r) => r.school === k.sel)) k.sel = (rows[0] || x.rows[0]).school;
  const y = await ngTry(api("school", { school: k.sel }));
  const filter = stMenu('data-ngm="ngstate" aria-label="State"', [["", "All states"], ...states.map((s) => [s, STATE_NAMES[s] || s])], k.st);
  const list = stTable('class="ng-tbl"', `<tr><th class="l">School</th><th class="l">Standing</th><th title="Men on your lists there for the coming draft">Men</th><th title="On the public board">Ranked</th><th title="In one of your pools">Pools</th></tr>`,
    rows.map((r) => `<tr class="${r.school === k.sel ? "on" : ""}"><td class="l"><button class="ng-name" data-act="ngsch" data-s="${r.school}">${mark(r.team, 22)}<span><b>${esc(r.team.name)}</b><small>${esc(r.place.city)}, ${esc(r.place.st)}</small></span></button></td><td class="l">${esc(r.standing.level)}</td><td>${numText(r.men)}</td><td>${numText(r.ranked)}</td><td>${r.in_pools ? numText(r.in_pools) : "—"}</td></tr>`).join(""),
    { pin: 1, find: false, cols: false, noun: ["school", "schools"] });
  const mapPanel = ngPanel(`<h2>The map</h2><div class="ng-right">${filter}</div>`, `${ngMap(x.rows, k.sel, k.st)}<div class="ng-line"><small>${ngMen(x.rows.length, "school", "schools")} · ${ngMen(x.booked.length, "day", "days")} booked · gold: a man in your pool</small>${linkTo("nfl_week", {}, "This week ›", "ng-link")}</div>`);
  const daysPanel = ngPanel(ngH("Your days", `<span class="st-pill">${ngHours(x.hours.left)} left this week</span>`), x.booked.length
    ? x.booked.map((d) => `<div class="ng-row"><div class="ng-who">${mark(d.team, 26)}<div><b>${esc(d.team.name)}</b><small>${esc(d.when.date)} · ${ngHours(d.minutes / 60)}</small></div></div><button class="st-btn small glass" data-act="ngcancel" data-day="${d.when.day}" data-name="${esc(d.team.name)}">Stay home</button></div>`).join("")
    : stEmpty("small", "No day booked.", x.why_not_today ? `Not today: ${esc(x.why_not_today)}` : "Pick a school and press Visit school."));
  const card = y.e ? ngPanel("", ngFail("The school", y.e)) : ngSchool(y.v, x);
  const camp = y.v ? ngPanel(ngH("From campus", `<span class="st-pill">${esc(x.year)} class</span>`), y.v.men.length
    ? `<div class="ng-grid">${y.v.men.map((m) => `<div class="ng-man${m.pools.length ? " pool" : ""}">${face(m, 34)}<div>${scName(m.id, m.name)}<small>${esc(m.pos)}${m.public ? ` · #${m.public}` : ""}${m.tape_only ? " · tape only" : ""}</small></div>${ngStar(m.id, m.name)}</div>`).join("")}</div>`
    : stEmpty("small", "Nobody there is on your lists.")) : "";
  return `<div class="pad ng">${head}${today}<div class="ng-cols"><div class="ng-col">${mapPanel}${camp}${ngPanel(ngH("Schools", `<small>${ngMen(rows.length, "school", "schools")}</small>`), list)}</div><div class="ng-col">${card}${daysPanel}</div></div></div>`;
};
function ngSchool(s, x) {
  const yours = s.yours.filter((d) => d.state === "over");
  const plan = s.yours.find((d) => d.state === "planned");
  const visit = x.days.length
    ? `<button class="st-btn small primary" data-act="ngvisit" data-s="${s.school}">${plan ? "Change the day" : "Visit school"}</button>`
    : `<button class="st-btn small glass" disabled title="${esc(x.why_not_today || "No open day ahead")}">Visit school</button>`;
  const past = yours.length ? yours.map((d) => `<details class="ng-day"><summary><b>${esc(d.when.date)}</b> · ${d.made.length} ${d.made.length === 1 ? "stop" : "stops"}</summary>${d.made.map(ngMade).join("")}</details>`).join("") : '<small class="ng-dim">You haven\'t been yet.</small>';
  const leads = s.leads.length ? s.leads.map((l) => `<div class="ng-row">${ngWho(l, `${esc(l.pos)} · ${esc(l.reason)}`)}<div class="st-actions">${ngLeadActs(l)}</div></div>`).join("") : "";
  return ngPanel(ngH(esc(s.team.name), `<span class="st-pill">${esc(s.place.line)}</span>`), `<small class="ng-dim">${esc(s.place.city)}, ${esc(STATE_NAMES[s.place.st] || s.place.st)}</small>
    <div class="ng-tiles">${ngTile("Your standing", esc(s.standing.level), `${numText(s.standing.points)} of 100`)}${ngTile("You could see", numText(s.men.length), "men on your lists")}${ngTile("Clubs been", numText(s.been.length), `${numText(s.not_been.length)} not yet`)}</div>
    <p class="ng-said">${esc([].concat(s.standing.why).join(" "))}</p>
    <div class="st-actions">${visit}${plan ? `<span class="st-pill gold">Booked ${esc(plan.when.date)}</span>` : ""}</div>
    <div class="ng-sub">The day's stops</div><div class="ng-stops">${s.stops.map((t) => `<div class="ng-stop${t.closed ? " shut" : ""}"><b>${esc(t.name)}</b><small>${t.minutes} min · ${esc(t.closed || t.tells)}</small></div>`).join("")}</div>
    <div class="ng-sub">Your days here</div>${past}
    ${leads ? `<div class="ng-sub">Names you came away with</div>${leads}` : ""}`);
}
const ngMade = (m) => `<div class="ng-made"><b>${esc(m.name)}</b>${m.notes.length ? m.notes.map((n) => `<p class="${n.warn ? "warn" : ""}">${n.id != null && n.name ? scName(n.id, n.name) + ": " : ""}${esc(n.text)}</p>`).join("") : '<p class="ng-dim">Nothing new.</p>'}</div>`;
// The day you are on, as the approved "A day at a school": your stops in
// one list (made, still open, shut), the man you didn't come for, the
// school's card with your standing, and who you can see today.
const NG_STEPS = ["Stranger", "Known", "Trusted", "Home"];
function ngDayPage(d, s) {
  const used = d.made.reduce((n, m) => n + m.minutes, 0);
  const all = used + d.left;
  const made = d.made.map((m) => `<div class="ng-step done"><span class="ng-tick" aria-label="Made">✓</span><div><b>${esc(m.name)}</b><small>${esc(m.tells)}</small></div><div class="ng-heard">${m.notes.length ? m.notes.map((n) => `<p class="${n.warn ? "warn" : ""}">${n.id != null && n.name ? scName(n.id, n.name) + ": " : ""}${esc(n.text)}</p>`).join("") : '<p class="ng-dim">Nothing new.</p>'}</div><span class="ng-min">${ngMins(m.minutes)}</span></div>`).join("");
  const open = d.stops.map((t) => `<div class="ng-step${t.closed ? " shut" : ""}"><button type="button" class="ng-tick" data-act="ngstop" data-stop="${t.stop}" ${t.closed ? `disabled title="${esc(t.closed)}"` : `title="Go to ${esc(t.name)}"`} aria-label="Go to ${esc(t.name)}"></button><div><b>${esc(t.name)}</b><small>${esc(t.tells)}</small></div><div class="ng-heard">${t.closed ? `<p class="ng-dim">${esc(t.closed)}</p>` : `<p class="ng-dim">${t.planned ? "On your plan." : "Not on your plan."}</p>`}</div><span class="ng-min">${ngMins(t.minutes)}</span></div>`).join("");
  const skip = d.skipped ? `<small class="ng-dim">What you skip, ${esc(d.skipped.who)} asks about on his call${d.skipped.when ? ` on ${esc(d.skipped.when.date)}` : ""}.</small>` : '<small class="ng-dim">What you skip, your area scout asks about on his own call.</small>';
  const day = ngPanel(ngH("Your day", `<span class="st-pill">${ngHours(used / 60)} of ${ngHours(all / 60)} used</span>`), `<div class="ng-steps">${made}${open}</div>${skip}`);
  const lead = d.leads.find((l) => !l.done) || d.leads[0];
  const man = lead ? ngPanel(ngH("The man you didn't come for", `<span class="st-pill gold">${lead.by ? esc(lead.by.role) : "Your eye"}</span>`), `${ngWho(lead, `${esc(lead.pos)} · ${esc(lead.school || d.team.name)}`)}<p class="ng-said">${esc(lead.reason)}</p>${lead.by ? `<small class="ng-dim">${esc(lead.by.name)}, ${esc(lead.by.role)}</small>` : ""}<div class="st-actions">${ngLeadActs(lead)}</div>`) : "";
  const lv = Math.max(0, NG_STEPS.indexOf(d.standing.level));
  const bar = `<div class="ng-steps4">${NG_STEPS.map((n, i) => `<span class="${i < lv ? "past" : i === lv ? "on" : ""}"><i></i>${n}</span>`).join("")}</div>`;
  const men = s && s.men.length ? s.men.map((m) => `<div class="ng-row"><div class="ng-who">${face(m, 30)}<div>${scName(m.id, m.name)}<small>${esc(m.pos)}${m.public ? ` · #${numText(m.public)}` : ""}${m.tape_only ? " · tape only" : ""}</small></div></div><span class="ng-q">${esc(m.question || (m.read ? "No open question" : "Never seen"))}</span></div>`).join("") : '<small class="ng-dim">Nobody on your lists is here.</small>';
  const seen = d.seen_by_press.length ? `<p class="ng-said warn">Seen here for ${d.seen_by_press.map((p) => scName(p.id, p.name)).join(", ")}: the word may get out.</p>` : "";
  const card = ngPanel(ngH(esc(d.team.name), s ? `<span class="st-pill">${esc(s.place.line)}</span>` : ""), `${s ? `<small class="ng-dim">${esc(s.place.city)}, ${esc(STATE_NAMES[s.place.st] || s.place.st)}</small>` : ""}${bar}<p class="ng-said">${esc([].concat(d.standing.why).join(" "))}</p><div class="ng-sub">Who you can see today</div>${men}${seen}`);
  return `<div class="ng-cols"><div class="ng-col">${day}</div><div class="ng-col">${man}${card}</div></div>`;
}
const ngMins = (m) => (m >= 60 ? `${Math.floor(m / 60)}h${m % 60 ? ` ${m % 60}m` : ""}` : `${m}m`);
// The campus visit: the day, the stops and what they cost of your week.
async function ngVisit(school) {
  let s, x;
  try { [s, x] = await Promise.all([api("school", { school }), api("schools")]); } catch (e) { return toast(e.message || String(e)); }
  const plan = s.yours.find((d) => d.state === "planned");
  let picked = new Set(plan ? plan.plan : ngFit(s.stops, s.minutes));
  const days = x.days.map((d) => [String(d.day), d.date]);
  const dayNow = plan ? String(plan.when.day) : String(s.on.day);
  const stopsHtml = (stops) => stops.map((t) => `<button type="button" class="ng-stop pick" data-ngstop="${t.stop}" aria-pressed="${!t.closed && picked.has(t.stop)}" ${t.closed ? `disabled title="${esc(t.closed)}"` : ""}><b>${esc(t.name)}</b><small>${t.minutes} min · ${esc(t.closed || t.tells)}</small></button>`).join("");
  const sum = (stops) => stops.filter((t) => !t.closed && picked.has(t.stop)).reduce((n, t) => n + t.minutes, 0);
  const foot = (stops) => { const m = sum(stops); return `${ngHours(m / 60)} of the ${ngHours(s.minutes / 60)} day${m > s.minutes ? " (too long)" : ""} · the same of your week, ${ngHours(x.hours.left)} left`; };
  const html = `<b>Personal scouting</b><small class="sub">${esc(s.team.name)} · ${esc(s.place.city)}, ${esc(s.place.st)} · your standing: ${esc(s.standing.level)}</small>
    <label class="ng-field"><span>Day</span>${stMenu('data-ngday aria-label="Day"', days, days.some((d) => d[0] === dayNow) ? dayNow : days[0] && days[0][0])}</label>
    <div class="ng-field"><span>Stops</span><div class="ng-stops" data-ngstops>${stopsHtml(s.stops)}</div></div>
    <small class="sub" data-ngfoot>${foot(s.stops)}</small>`;
  const { f, answer } = dialog(html, `Visit ${s.team.name}`, (g) => ({ day: Number(g.querySelector("[data-ngday]").value), stops: [...picked] }));
  f.classList.add("ng-visit");
  let stops = s.stops;
  const wire = () => f.querySelectorAll("[data-ngstop]").forEach((b) => b.addEventListener("click", () => {
    const k = b.dataset.ngstop;
    if (picked.has(k)) picked.delete(k); else picked.add(k);
    b.setAttribute("aria-pressed", String(picked.has(k)));
    f.querySelector("[data-ngfoot]").textContent = foot(stops);
  }));
  wire();
  f.querySelector("[data-ngday]").addEventListener("change", async (ev) => {
    try { stops = (await api("school", { school, day: Number(ev.target.value) })).stops; } catch (e) { return toast(e.message || String(e)); }
    picked = new Set([...picked].filter((k) => stops.some((t) => t.stop === k && !t.closed)));
    f.querySelector("[data-ngstops]").innerHTML = stopsHtml(stops);
    f.querySelector("[data-ngfoot]").textContent = foot(stops);
    wire();
  });
  const got = await answer;
  if (!got) return;
  if (!got.stops.length) return toast("Pick at least one stop.");
  return ngDo("school_plan", { school, day: got.day, stops: got.stops });
}

// ---------- My pool ----------
screens.nfl_pool = async () => {
  if (seatKind() !== "nfl") return ngNotHere("My pool");
  const k = keep("ng-pool", { pool: null, sel: null, pos: "", q: "" });
  const x = await api("pools");
  if (x.team && x.team.colors) setColors(x.team.colors);
  NG.ids = new Set(x.ids || []);
  title("My pool", "NFL Ground");
  const newBtn = `<button class="st-btn small primary" data-act="ngpmake">New pool</button>`;
  if (!x.pools.length) {
    return `<div class="pad ng">${pageHead({ kicker: "NFL Ground", title: `${esc(x.team.name)} · Pool`, sub: "Your short list.", actions: newBtn, goto: gotoFor("nfl_pool") })}${ngPanel("", stEmpty("", "Your pool is empty.", "Press the star beside a man in Find prospects or Draft data and he goes in your first pool. Make more pools for a position, a round or the class after this one.", { label: "Find prospects", screen: "find_prospects" }))}</div>`;
  }
  if (!x.pools.some((p) => p.pool === k.pool)) k.pool = x.pools[0].pool;
  const y = await api("pool", { pool: k.pool });
  const all = y.rows;
  const poss = [...new Set(all.map((r) => r.pos))];
  if (k.pos && !poss.includes(k.pos)) k.pos = "";
  const q = k.q.trim().toLowerCase();
  const rows = all.filter((r) => (!k.pos || r.pos === k.pos) && (!q || `${r.name} ${r.school || ""} ${r.pos}`.toLowerCase().includes(q)));
  if (!all.some((r) => r.id === k.sel)) k.sel = all.length ? all[0].id : null;
  const job = (key) => y.jobs.find((j) => j.key === key);
  const prio = (r) => (r.luxury ? "Luxury" : r.jobs.length ? r.jobs.map((j) => (job(j) || { words: j }).words).join(", ") : "—");
  const staff = (r) => (r.board ? esc(r.board.grade_words) : r.read && r.read.role ? esc(r.read.role) : "—");
  const tbl = rows.length ? stTable('class="ng-tbl"', `<tr><th class="l">Prospect</th><th title="The public board's rank">Public</th><th class="l" title="Your board's grade, or your staff's read">Staff</th><th title="Looks in his file">Looks</th><th class="l" title="The open jobs he could fill">Priority</th><th title="His place on your draft board">My board</th><th>Pool</th></tr>`,
    rows.map((r) => `<tr class="${r.id === k.sel ? "on" : ""}"><td class="l"><button class="ng-name" data-act="ngpsel" data-id="${r.id}">${face(r, 30)}<span><b>${esc(r.name)}</b><small>${esc(r.pos)} · ${esc(r.school || "")}${r.coming ? "" : r.veteran ? " · veteran" : r.draft ? ` · ${r.draft} draft` : ""}</small></span></button></td><td>${r.public ? "#" + numText(r.public) : "—"}</td><td class="l">${staff(r)}</td><td>${numText((r.read && r.read.looks) || 0)}</td><td class="l">${esc(prio(r))}</td><td>${r.board ? numText(r.board.rank) : "—"}</td><td>${ngStar(r.id, r.name)}</td></tr>`).join(""),
    { pin: 1, find: false, cols: false, noun: ["prospect", "prospects"] })
    : stEmpty("", all.length ? "Nobody here matches." : "Nobody in this pool yet.", all.length ? "Clear the search or the position." : "Press the star beside a man in Find prospects or Draft data.", all.length ? { label: "Clear", act: "ngpclear" } : { label: "Find prospects", screen: "find_prospects" });
  const poolMenu = stMenu('data-ngm="ngpool" aria-label="Pool"', x.pools.map((p) => [String(p.pool), `${p.name} · ${p.n}`]), String(k.pool));
  const posMenu = stMenu('data-ngm="ngppos" aria-label="Position"', [["", "All positions"], ...poss.map((p) => [p, p])], k.pos);
  const left = ngPanel(`<h2>${ngMen(all.length, "prospect", "prospects")}</h2><div class="ng-right">${poolMenu}<button class="st-btn small glass" data-act="ngpmake">New pool</button></div>`,
    `<div class="ng-line"><input class="ng-in" data-ngq value="${esc(k.q)}" placeholder="Player, school or position" aria-label="Search the pool">${posMenu}</div>${tbl}
    <div class="ng-line"><span class="st-actions"><button class="st-btn small glass" data-act="ngpname">Rename</button><button class="st-btn small glass" data-act="ngpremove">Take this pool away</button></span>${linkTo("compare", {}, `Compare (${keep("cmp", { ids: [] }).ids.length}) ›`, "ng-link")}</div>`);
  const gone = y.gone.length ? ngPanel(ngH("Gone", `<button class="st-btn small glass" data-act="ngpgone">Clear them</button>`), y.gone.map((g) => `<div class="ng-row"><b>${g.id != null ? scName(g.id, g.name) : esc(g.name)}</b><small>${g.drafted ? `${esc(g.drafted.year)} round ${g.drafted.round}, pick ${g.drafted.pick} · ${esc(g.drafted.team.name)}${g.drafted.mine ? " (yours)" : ""}` : g.undrafted ? `Undrafted · ${esc(g.where || "")}` : esc(g.where || "Out of football")}</small></div>`).join("")) : "";
  const r = all.find((m) => m.id === k.sel);
  const side = r ? ngPoolMan(r, y, job) : ngPanel("", stEmpty("small", "Pick a man in the list."));
  const sub = `Your short list · ${ngMen(x.pools.length, "pool", "pools")} · ${ngMen(x.men)} in all`;
  return `<div class="pad ng">${pageHead({ kicker: "NFL Ground", title: `${esc(x.team.name)} · ${esc(y.name)}`, sub, actions: newBtn, goto: gotoFor("nfl_pool") })}<div class="ng-cols"><div class="ng-col">${left}${gone}</div><div class="ng-col">${side}</div></div></div>`;
};
function ngPoolMan(r, y, job) {
  const n = y.rows.length;
  const read = r.read && r.read.now ? rpair(r.read.now) : "Not seen";
  const then = r.then.read ? rpair(r.then.read) : "no read";
  const jobs = r.jobs.map((j) => job(j)).filter(Boolean);
  return ngPanel("", `<div class="ng-man big">${face(r, 64)}<div><span class="ng-k">${esc(r.pos)} · ${esc(r.school || "")}</span><h2>${esc(r.name)}</h2><small>${esc(r.ht)} · ${numText(r.wt)} lb · age ${esc(r.age)}</small></div></div>
    <div class="ng-tiles">${ngTile("Staff", r.board ? esc(r.board.grade_words) : esc((r.read && r.read.role) || "—"), r.board ? `No. ${numText(r.board.rank)} on your board` : "")}${ngTile("Public", r.public ? "#" + numText(r.public) : "—", "the public board")}${ngTile("In this pool", `${r.place} of ${n}`, "your order")}</div>
    <div class="st-actions">${ngStar(r.id, r.name)}<button class="st-btn small glass" data-act="ngpmove" data-id="${r.id}" data-to="${r.place - 1}" ${r.place <= 1 ? "disabled" : ""}>Move up</button><button class="st-btn small glass" data-act="ngpmove" data-id="${r.id}" data-to="${r.place + 1}" ${r.place >= n ? "disabled" : ""}>Move down</button>${stToggle(`data-act="ngplux" data-id="${r.id}" data-on="${r.luxury ? 0 : 1}"`, r.luxury, "A luxury")}</div>
    <div class="ng-sub">Your staff's read</div><p class="ng-said">Now ${esc(read)}${r.read && r.read.looks ? ` from ${ngMen(r.read.looks, "look", "looks")}` : ""} · ${esc(then)} on ${esc(r.then.date)}, the day he went in.${r.last ? ` Last look: ${esc(r.last.kind)} by ${esc(r.last.who)}, ${esc(r.last.date)}.` : ""}</p>
    <div class="ng-sub">Open jobs he could fill</div>${jobs.length ? jobs.map((j) => `<div class="ng-row">${linkTo("nfl_needs", { job: j.key }, esc(j.words), "ng-link")}</div>`).join("") : `<small class="ng-dim">${r.luxury ? "None: you want him anyway." : "None open at his position."}</small>`}
    ${r.pools.length ? `<div class="ng-sub">Also in</div><p class="ng-said">${r.pools.map((p) => esc(p.name)).join(", ")}</p>` : ""}
    ${r.note ? `<div class="ng-sub">Your note</div><p class="ng-said">${esc(r.note)}</p>` : ""}
    <div class="st-actions">${linkTo("scout", { id: r.id }, "Full file", "st-btn small glass")}<button class="st-btn small glass" data-act="ngcmp" data-id="${r.id}" data-name="${esc(r.name)}">Add to compare</button>${r.team && r.team.ref && r.team.ref.kind === "college" ? linkTo("nfl_schools", { school: r.team.ref.id }, esc(r.team.name) + " ›", "ng-link") : ""}</div>`);
}

// ---------- Team needs ----------
screens.nfl_needs = async (a = {}) => {
  if (seatKind() !== "nfl") return ngNotHere("Team needs");
  const k = keep("ng-needs", { sel: null });
  if (a.job) k.sel = a.job;
  const x = await api("team_jobs");
  if (x.team && x.team.colors) setColors(x.team.colors);
  title("Team needs", "NFL Ground");
  const head = pageHead({ kicker: "NFL Ground", title: "Team needs", sub: `Every job at ${esc(x.team.name)} for the ${esc(x.falls[0])} season, what it asks for and why. You decide when a job is filled.`, actions: linkTo("find_prospects", {}, "Find prospects", "st-btn small glass"), goto: gotoFor("nfl_needs") });
  if (!x.jobs.length) return `<div class="pad ng">${head}${ngPanel("", stEmpty("", "No jobs to read yet.", "The jobs come from your depth chart and contracts."))}</div>`;
  if (!x.jobs.some((j) => j.key === k.sel)) k.sel = (x.jobs.find((j) => j.open) || x.jobs[0]).key;
  const state = (j) => (j.yours ? (j.open ? "open" : "closed") : "chart");
  const menu = (j) => (x.can ? stMenu(`class="small" data-ngm="ngjob" data-key="${esc(j.key)}" aria-label="${esc(j.words)}"`, [["chart", j.chart ? "Open (depth chart)" : "Filled (depth chart)"], ["open", "Open"], ["closed", "Closed"]], state(j)) : `<span class="st-pill">${j.open ? "Open" : "Filled"}</span>`);
  const who = (m) => (m ? `${playerLink(m.id, m.name)} <small>${m.through ? `through ${m.through}` : ""}</small>` : '<span class="ng-dim">Nobody</span>');
  const tbl = stTable('class="ng-tbl"', `<tr><th class="l">Job</th><th class="l">Who has it</th><th title="How much it asks for, 0 to 100">Asks</th><th title="Men in your pools who play there">In pools</th><th class="l">Status</th></tr>`,
    x.jobs.map((j) => `<tr class="${j.key === k.sel ? "on" : ""}${j.open ? " open" : ""}"><td class="l"><button class="ng-name" data-act="ngjsel" data-key="${esc(j.key)}"><span><b>${esc(j.words)}</b><small>${esc(j.pos)}${j.behind ? " · behind the starters" : ""}${j.reworded ? " · your words" : ""}</small></span></button></td><td class="l">${who(j.men[0])}</td><td>${numText(j.asks)}</td><td>${numText(j.pooled)}</td><td class="l">${menu(j)}${j.worse ? ' <span class="st-pill gold" title="It asks for more than on the day you closed it">Asks more now</span>' : ""}</td></tr>`).join(""),
    { pin: 1, find: false, cols: false, noun: ["job", "jobs"] });
  const j = x.jobs.find((q) => q.key === k.sel);
  const side = ngPanel(ngH(esc(j.words), `<span class="st-pill${j.open ? " gold" : ""}">${j.open ? "Open" : "Filled"}</span>`), `
    <small class="ng-dim">${esc(j.pos)}${j.reworded ? ` · your staff calls it "${esc(j.staff_words)}"` : ""}${j.on ? ` · you set it on ${esc(j.on)}` : ""}</small>
    <div class="ng-tiles">${ngTile("Asks", numText(j.asks), "of 100")}${ngTile("Short from", esc(j.fall), "the first fall it is short")}${ngTile("In your pools", numText(j.pooled), "men who play there")}</div>
    <div class="ng-sub">Why</div><p class="ng-said">${esc(j.why)}</p>
    <div class="ng-sub">What to do</div><p class="ng-said">${esc(j.fix)}</p>
    <div class="ng-sub">Who has it</div>${ngJobMen(j, x.falls)}
    ${j.drafted ? `<p class="ng-said">Settled by ${playerLink(j.drafted.id, j.drafted.name)}, your pick.</p>` : ""}
    <div class="st-actions">${x.can ? `<button class="st-btn small glass" data-act="ngjwords" data-key="${esc(j.key)}" data-was="${esc(j.reworded ? j.words : "")}">Put it in your words</button>` : ""}${linkTo("find_prospects", {}, "Find a man for it", "st-btn small glass")}${linkTo("nfl_pool", {}, "My pool ›", "ng-link")}</div>
    ${x.can ? "" : `<small class="ng-dim">${esc(x.why_not || "Only the head coach changes the jobs.")}</small>`}`);
  const lux = ngPanel(ngH("Luxuries", "<small>men you want with no job open</small>"), x.luxury.length ? x.luxury.map((m) => `<div class="ng-row">${scName(m.id, m.name)}<small>${esc(m.pos)}</small></div>`).join("") : stEmpty("small", "None.", "Mark a man a luxury on My pool."));
  return `<div class="pad ng">${head}<div class="ng-cols"><div class="ng-col">${ngPanel(ngH("Roster review", `<small>${numText(x.open)} of ${numText(x.jobs.length)} open</small>`), tbl)}</div><div class="ng-col">${side}${lux}</div></div></div>`;
};

// Who has the job in each of the two falls it reads: one line when the
// same man has it both, "Nobody" for a fall nobody does.
function ngJobMen(j, falls) {
  const m = j.men;
  const one = (p) => (p ? `${playerLink(p.id, p.name)} <small>age ${esc(p.age)} · ${esc(rpair(p.read))}${p.through ? ` · signed through ${p.through}` : ""}</small>` : '<span class="ng-dim">Nobody</span>');
  if (m[0] && m[1] && m[0].id === m[1].id) return `<div class="ng-row"><span>${falls[0]} and ${falls[1]}</span><span>${one(m[0])}</span></div>`;
  return [0, 1].map((n) => `<div class="ng-row"><span>${falls[n]}</span><span>${one(m[n])}</span></div>`).join("");
}

// ---------- what a press does ----------
Object.assign(CORE_MORE, {
  ngagain: () => refresh(),
  ngday: () => { keep("ng-sch", {}).map = false; go("nfl_schools"); },
  ngstar: async (el) => {
    const id = Number(el.dataset.id);
    try {
      if (!NG.ids.has(id)) {
        const r = await api("pool_add", { id });
        toast(plainText(r.text));
        NG.ids.add(id);
      } else {
        const f = await api("pool_for", { id });
        const ins = f.pools.filter((p) => p.in);
        if (ins.length > 1 && !(await sure(`Take ${f.name} out of ${ins.length} pools?`, ins.map((p) => p.name).join(", "), "Take him out"))) return;
        for (const p of ins) await api("pool_take", { pool: p.pool, id });
        NG.ids.delete(id);
      }
    } catch (e) { return toast(e.message || String(e)); }
    ngStarPaint(id);
    ngLoad();
    if (S.route.screen === "nfl_pool") refresh();
  },
  ngmap: (el) => { keep("ng-sch", {}).map = el.dataset.on === "1"; refresh(); },
  ngsch: (el) => { keep("ng-sch", {}).sel = Number(el.dataset.s); refresh(el); },
  ngvisit: (el) => ngVisit(Number(el.dataset.s)),
  ngcancel: async (el) => { if (await sure(`Stay home from ${el.dataset.name}?`, "The day comes off your week.", "Stay home")) return ngDo("school_cancel", { day: Number(el.dataset.day) }); },
  ngstop: (el) => ngDo("school_stop", { stop: el.dataset.stop }),
  ngleave: async () => { if (await sure("Leave for the day?", "The stops you haven't made are off. Your area scout asks what you skipped on his own call.", "Leave")) return ngDo("school_leave", {}); },
  ngwho: async () => {
    try {
      const r = await api("school_who");
      toast(r.clubs.length ? `${r.text} ${r.clubs.map((c) => c.team.name).join(", ")}.` : r.text);
    } catch (e) { toast(e.message || String(e)); }
  },
  nglead: (el) => ngDo("school_lead", { id: Number(el.dataset.id), do: el.dataset.do }),
  ngpsel: (el) => { keep("ng-pool", {}).sel = Number(el.dataset.id); refresh(el); },
  ngpclear: (el) => { Object.assign(keep("ng-pool", {}), { q: "", pos: "" }); refresh(el); },
  ngpmake: async () => {
    const name = await ask("A new pool", { placeholder: "Edge rushers, Day 3 corners…", ok: "Make it" });
    if (name) return ngDo("pool_make", { name }, (r) => { if (r) keep("ng-pool", {}).pool = r.pool; });
  },
  ngpname: async () => {
    const k = keep("ng-pool", {});
    const name = await ask("Rename the pool", { ok: "Rename" });
    if (name) return ngDo("pool_name", { pool: k.pool, name });
  },
  ngpremove: async () => {
    const k = keep("ng-pool", {});
    if (await sure("Take this pool away?", "The men keep their files and your notes. You can undo it.", "Take it away")) return ngDo("pool_remove", { pool: k.pool }, () => { k.pool = null; });
  },
  ngpgone: () => ngDo("pool_clear", { pool: keep("ng-pool", {}).pool }),
  ngpmove: (el) => ngDo("pool_move", { pool: keep("ng-pool", {}).pool, id: Number(el.dataset.id), to: Number(el.dataset.to) }),
  ngplux: (el) => ngDo("pool_luxury", { id: Number(el.dataset.id), on: el.dataset.on === "1" }),
  ngcmp: (el) => { comparePick(Number(el.dataset.id), el.dataset.name); const navs = $(".side .navs"); if (navs) navs.innerHTML = navHtml(); },
  ngjsel: (el) => { keep("ng-needs", {}).sel = el.dataset.key; refresh(el); },
  ngjwords: async (el) => {
    const words = await ask("This job in your words", { value: el.dataset.was, ok: "Save", note: "Your words show on the job wherever it is listed." });
    if (words !== null) return ngDo("job_set", { key: el.dataset.key, words });
  },
});
document.addEventListener("change", (ev) => {
  const t = ev.target;
  const m = t instanceof Element ? t.closest("st-menu") : null;
  const act = m && m.dataset.ngm;
  if (!act) return;
  const v = m.value;
  if (act === "ngstate") { keep("ng-sch", {}).st = v; refresh(m); }
  if (act === "ngpool") { Object.assign(keep("ng-pool", {}), { pool: Number(v), sel: null }); refresh(m); }
  if (act === "ngppos") { keep("ng-pool", {}).pos = v; refresh(m); }
  if (act === "ngjob") ngDo("job_set", { key: m.dataset.key, open: v === "chart" ? null : v === "open" });
});
document.addEventListener("input", (ev) => {
  const t = ev.target;
  if (!t.matches || !t.matches("[data-ngq]")) return;
  clearTimeout(t._t);
  t._t = setTimeout(() => {
    keep("ng-pool", {}).q = t.value;
    refresh(t).then(() => { const n = document.querySelector("[data-ngq]"); if (n) { n.focus(); n.setSelectionRange(n.value.length, n.value.length); } });
  }, 220);
});
