// Lane 18: finding and hiring coaches (the coaching update's C21-C61).
// Every coach's read from your side (a stranger's is the whole 1-20
// scale; film, talk, an interview and an honest word narrow it), his
// units' record, the talks and an offer with years, promises and results
// clauses; the Hiring search with filters and pages; coaches to watch.
// Class names carry the lane's "hrg-" prefix.

// A read on the hidden 1 to 20 scale: a bar and its range.
function hrBar(r, label) {
  const [lo, hi] = r;
  const m = (lo + hi) / 2;
  const tip = `Your read${label ? ` of his ${label.toLowerCase()}` : ""}: ${lo} to ${hi} on the hidden 1 to 20 scale. A narrow bar is a sure read.`;
  return `<span class="hrg-bar" title="${esc(tip)}"><span class="hrg-t"><i style="left:${((lo - 1) / 19) * 100}%;width:${Math.max(2, ((hi - lo) / 19) * 100)}%;background:${rateColor(m * 5)}"></i></span><b>${lo === hi ? lo : `${lo}-${hi}`}</b></span>`;
}

// The same read for a table cell: the range over a slim bar.
function hrMini(r, label) {
  const [lo, hi] = r;
  const tip = `Your read of his ${label}: ${lo} to ${hi} on the hidden 1 to 20 scale. A narrow bar is a sure read.`;
  return `<span class="hrg-mini" title="${esc(tip)}"><b>${lo === hi ? lo : `${lo}-${hi}`}</b><span class="hrg-t"><i style="left:${((lo - 1) / 19) * 100}%;width:${Math.max(4, ((hi - lo) / 19) * 100)}%;background:${rateColor(((lo + hi) / 2) * 5)}"></i></span></span>`;
}

// The coach page's Ratings tab for a coach who isn't on your staff (C24).
async function hrReadTab(id) {
  let x;
  try { x = await api("hiring_coach", { coach: id }); } catch (e) { return panelFailed(e); }
  return hrReadHtml(x);
}

function hrReadHtml(x) {
  const groups = ["Teaching", "Coaching", "Game day", "Recruiting"];
  const facetRows = groups.map((g) => {
    const rows = x.facets.filter((f) => f.group === g);
    return `<div class="hrg-fg"><span class="st-label">${esc(g)}</span>${rows.map((f) => `<div class="hrg-row"><span>${esc(f.label.replace(/^Teaching, /, ""))}</span>${hrBar(f.read, f.label)}</div>`).join("")}${g === "Coaching" ? `<div class="hrg-row"><span>Ambition</span>${hrBar(x.ambition, "ambition")}</div>` : ""}</div>`;
  }).join("");
  const spent = x.film + x.talked;
  const asked = x.asked.length
    ? `<div class="items">${x.asked.map((a) => `<div class="item"><span class="when">${esc(a.date)}</span><span><b>${esc(a.who)}</b>: “${esc(a.words)}” <small class="muted">${esc(a.straight)}, you think</small></span></div>`).join("")}</div>`
    : "";
  const sources = x.sources.length
    ? `<div class="hrg-src">${x.sources.map((s) => `<div class="hrg-srow"><span>${esc(s.label)} <small class="muted">${s.warm ? `tie ${s.warm}` : "a stranger to you"}</small></span>${s.asked ? `<small class="muted" title="One honest read a person: a year on, with another season behind him, there's more to ask.">Asked ${esc(s.asked)}</small>` : `<button class="st-btn small glass" data-act="hrsource" data-id="${x.coach}" data-src="${esc(s.code)}" title="Half an hour; you owe a favour">Ask for an honest read</button>`}</div>`).join("")}</div>`
    : stEmpty("", "Nobody you could call knows him.");
  const units = x.units.length
    ? table("hr-units", [{ k: "year", t: "Season" }, { k: "team", t: "Team", l: true, f: (r) => rich(r.team), v: (r) => plainText(r.team) }, { k: "side", t: "Side", l: true }, { k: "ppg", t: "Points", tip: "Points a game for an offense, allowed for a defense" }, { k: "rank", t: "Rank", l: true, f: (r) => esc(r.rank ? `${r.rank} ${r.pool ? `in ${r.pool}` : ""}` : "—") }], x.units, { tools: false })
    : stEmpty("", "He hasn't run a side in a season the game kept.");
  const rooms = x.rooms.length
    ? `<div class="items">${x.rooms.map((r) => `<div class="item"><span class="when">${esc(r.group)}</span><span>${esc(r.growth)} <small class="muted">· about ${r.seasons} season${r.seasons === 1 ? "" : "s"}${r.movedUp >= 1 ? ` · ${r.movedUp} moved up` : ""}</small></span></div>`).join("")}</div>`
    : stEmpty("", "No room of his has a record yet.");
  const talk = x.talk ? `<p class="hrg-talk">${esc(x.talk)}</p>${(x.log || []).length ? `<div class="items">${x.log.map((l) => `<div class="item"><span class="when">${esc(l.date)}</span><span>${rich(l.text)}</span></div>`).join("")}</div>` : ""}` : "";
  const jobs = x.yours
    ? stEmpty("", "He's on your staff.")
    : x.openings.length
      ? `<div class="hrg-jobs">${x.openings.map((o) => o.hs ? hrHsJob(x.coach, o) : `<div class="hrg-job"><span><b>${esc(o.name)}</b> <small class="muted">asks about ${esc(o.asks)}${o.outside ? " · outside the group he came up in" : ""}</small></span><span class="hrg-acts"><button class="st-btn small glass" data-act="ppinterview" data-id="${x.coach}" data-role="${o.key}">Interview</button><button class="st-btn small primary" data-act="hroffer" data-id="${x.coach}" data-role="${o.key}">Make an offer</button></span></div>`).join("")}</div>`
      : stEmpty("", "You have no open job.", "Let someone go first.");
  return `<div class="hrg"><div class="grid2"><div class="col"><section class="panel"><h2>Your read <small>on the hidden 1 to 20 scale · a stranger's is the whole scale</small></h2>${facetRows}
      <div class="hrg-pot"><span class="st-label">Potential</span><b>${esc(x.potential)}</b><small class="muted">${esc(x.sure)}</small></div></section></div>
    <div class="col"><section class="panel"><h2>Look into him <small>${spent ? `${hrHours(x.film)} on his film, ${hrHours(x.talked)} asking around` : "you haven't looked yet"} · ${hrHours(x.hoursLeft)} left this week</small></h2>
      <div class="hrg-acts"><button class="st-btn small primary" data-act="hrfilm" data-id="${x.coach}" title="Two hours of your week">Watch his film</button><button class="st-btn small glass" data-act="hraround" data-id="${x.coach}" title="An hour: his players, his colleagues">Ask around</button></div>
      <span class="st-label hrg-mt">People who know him</span>${sources}${asked ? `<span class="st-label hrg-mt">What you heard</span>${asked}` : ""}</section>
      ${headDoes(`<section class="panel"><h2>Hire him <small>${esc(x.now)}</small></h2>${talk}${jobs}</section>`)}
      <section class="panel"><h2>His units <small>points a game, ranked at his level</small></h2>${units}</section>
      <section class="panel"><h2>His rooms <small>how his players grew, from what you could see</small></h2>${rooms}</section></div></div></div>`;
}

// What a job on your high school staff is for him: the stipend, what he'd
// teach, or what stands in the way.
function hrHsWords(o) {
  if (o.hs.blocked) return o.hs.blocked;
  return `${o.hs.subject ? `teaches ${o.hs.subject}, ${o.hs.stipend} stipend` : `${o.hs.stipend} stipend, no classroom`}${o.outside ? " · outside the group he came up in" : ""}`;
}
// One of those jobs on his page. You recommend him, the principal hires.
function hrHsJob(coach, o) {
  const acts = o.hs.blocked ? "" : `<span class="hrg-acts"><button class="st-btn small glass" data-act="ppinterview" data-id="${coach}" data-role="${o.key}">Interview</button><button class="st-btn small primary" data-act="hroffer" data-id="${coach}" data-role="${o.key}">Recommend</button></span>`;
  return `<div class="hrg-job"><span><b>${esc(o.name)}</b> <small class="muted">${esc(hrHsWords(o))}</small></span>${acts}</div>`;
}

function hrHours(h) {
  const v = Math.round(h * 2) / 2;
  return `${v} hour${v === 1 ? "" : "s"}`;
}

// The offer (C31, C34, C46, C54): salary, years, promises, clauses.
async function hrOffer(coach, role) {
  let x;
  try { x = await api("hiring_coach", { coach }); } catch (e) { toast(e.message); return; }
  const job = x.openings.find((o) => o.key === role);
  if (!job) { toast("That job isn't open."); return; }
  // At a high school there are no terms to set: the district pays the job.
  if (job.hs) {
    try { const r = await api("hiring_offer", { coach, role }); toast(plainText(r.text)); refresh(); } catch (e) { toast(e.message); }
    return;
  }
  const prom = x.promises.map((p) => `<label class="hrg-chk"><input type="checkbox" name="pr" value="${esc(p.key)}"><span>${esc(p.name)}</span><small class="muted">${esc(p.believe)}</small></label>`).join("");
  const clauses = [["", "None"], ...x.clauses.map((c) => [`${c.mark}.${c.reward}`, c.words])];
  const html = `<b>Offer ${esc(x.name)} the ${esc(job.name.toLowerCase())} job</b>
    <small class="sub">He asks about ${esc(job.asks)}.${job.exit ? ` You also pay ${esc(job.exit)} to buy him out of the deal he signed with his last school.` : ""}${x.talk ? ` ${esc(x.talk)}` : ""}${job.outside ? " It's outside the group he came up in: an adaptable man minds less." : ""} A low offer brings a warning, not the end; a promise counts by how much he believes it.</small>
    <div class="hrg-form"><label>Salary a year<input name="salary" value="${Math.round(job.asksValue / 1000) * 1000}" autocomplete="off"></label>
    <label>Years${stMenu('name="years"', [1, 2, 3, 4, 5], 2)}</label></div>
    <span class="st-label">Promises <small>only what you control</small></span><div class="hrg-proms">${prom}</div>
    <span class="st-label">Results clauses <small>they reward results, never promise them</small></span><div class="hrg-form">${stMenu('name="c1" aria-label="First clause"', clauses)}${stMenu('name="c2" aria-label="Second clause"', clauses)}</div>`;
  const { answer } = dialog(html, "Make the offer", (f) => {
    const v = (n) => f.querySelector(`[name="${n}"]`).value;
    return {
      salary: Number(String(v("salary")).replace(/[^0-9.]/g, "")),
      years: Number(v("years")),
      promises: [...f.querySelectorAll("input[name=pr]:checked")].map((i) => i.value),
      clauses: [v("c1"), v("c2")].filter(Boolean).filter((c, i, a) => a.indexOf(c) === i).map((c) => { const [m, r] = c.split("."); return { mark: Number(m), reward: Number(r) }; }),
    };
  });
  const t = await answer;
  if (!t) return;
  if (!t.salary) { toast("That isn't a salary."); return; }
  try {
    const r = await api("hiring_offer", { coach, role, ...t });
    toast(plainText(r.text));
    refresh();
  } catch (e) { toast(e.message); }
}

// The Hiring search (C21, C26): filters, sorts and pages over every coach.
const HR_LEVELS = [["", "Every level"], ["nfl", "NFL"], ["fbs", "FBS"], ["fcs", "FCS"], ["d2", "Division II"], ["d3", "Division III"], ["naia", "NAIA"], ["juco", "Junior college"], ["hs", "High school"], ["other", "Other pro leagues"], ["none", "Out of work"]];
const HR_JOBS = [["", "Any job"], ["hc", "Head coaches"], ["coord", "Coordinators"], ["pc", "Position coaches"], ["junior", "GAs, analysts, quality control"], ["none", "Out of work"]];
const HR_GROUPS = [["", "Came up as anything"], ["qb", "Quarterbacks"], ["rb", "Running backs"], ["wr", "Receivers"], ["ol", "Offensive line"], ["dl", "Defensive line"], ["lb", "Linebackers"], ["db", "Defensive backs"], ["st", "Special teams"]];
const HR_SORTS = [["", "Reputation"], ["read", "Your read"], ["potential", "Potential (your read)"], ["age", "Youngest"], ["asks", "Cheapest ask"]];

// Graduate assistant, analyst and quality-control posts (C36): who could
// take an open one, a hire at the post's pay, or the room's coach bringing
// a young man he knows.
async function hrJuniors(x) {
  const posts = x.juniorPosts || [];
  if (!posts.length) return "";
  const J = keep("hrjunior", { post: "" });
  const seg = stSwitch('aria-label="Post"', posts.map((p) => [p.key, esc(p.name), { badge: `${p.posts - p.open} of ${p.posts}${p.open ? ", " + p.open + " open" : ""}` }]), J.post, { act: "hrjpost" });
  const head = `<h2>${x.level === "nfl" ? "Quality control" : "Graduate assistants and analysts"} <small>pick a post to see who could take it</small></h2>`;
  if (!J.post) return `<section class="panel hrg">${head}${seg}</section>`;
  let c;
  try { c = await api("people_junior_candidates", { post: J.post }); } catch (e) { return `<section class="panel hrg">${head}${seg}${panelFailed(e)}</section>`; }
  const pick = c.open ? `<button class="st-btn small glass" data-act="hrjpick" data-post="${c.post}">Let a position coach bring one in</button>` : "";
  const cols = [
    { k: "link", t: "Name", l: true, f: (r) => `<span class="hrg-two">${rich(r.link)}<small>${r.age}${r.tie ? ` · <span class="tag key">${esc(r.tie)}</span>` : ""}</small></span>`, v: (r) => plainText(r.link) },
    { k: "now", t: "Now", l: true, wrap: true, f: (r) => `<span class="hrg-two">${esc(r.now)}${r.played ? `<small>Played: ${esc(r.played)}</small>` : ""}</span>`, v: (r) => r.now },
    { k: "room", t: "Room", l: true },
    { k: "read", t: "Development", tip: "Your read on the hidden 1 to 20 scale", f: (r) => (r.read ? hrMini(r.read, "player development") : '<span class="sub">Not a coach yet</span>'), v: (r) => (r.read ? r.read[0] + r.read[1] : -1) },
    { k: "potential", t: "Potential", l: true, wrap: true },
    { k: "act", t: "", f: (r) => (r.takes ? `<button class="st-btn small primary" data-act="hrjhire" data-post="${c.post}" ${r.coach != null ? `data-coach="${r.coach}"` : `data-former="${r.former}"`} data-name="${esc(plainText(r.link))}" ${c.open ? "" : 'disabled title="No post is open: let someone go first"'}>Hire</button>` : '<span class="sub">Would stay where he is</span>'), v: () => 0 },
  ];
  return `<section class="panel hrg">${head}${seg}<p class="small">${esc(c.postName)}: ${c.open ? `${c.open} open` : "none open"}${c.pay ? ` · pays ${esc(c.pay)} a year` : ""} · a hire takes an hour, ${hrHours(c.hours)} left this week ${pick}</p>${table("hr-junior", cols, c.rows, { empty: "Nobody fits this post right now.", tools: false })}</section>`;
}

async function hrSearch(x) {
  const juniors = await hrJuniors(x);
  const roles = [...x.openings.map((o) => [o.key, o.name, true]), ["oc", "Offensive coordinator"], ["dc", "Defensive coordinator"], ["qb", "Quarterbacks coach"], ["rb", "Running backs coach"], ["wr", "Wide receivers coach"], ["ol", "Offensive line coach"], ["dl", "Defensive line coach"], ["lb", "Linebackers coach"], ["db", "Defensive backs coach"], ["st", "Special teams coordinator"]].filter((r, i, arr) => arr.findIndex((y) => y[0] === r[0]) === i);
  const k = keep("pshire", { role: x.openings[0] ? x.openings[0].key : "oc" });
  const F = keep("hrfilter", { page: 0 });
  const seg = stSwitch('aria-label="Role"', roles.map(([v, t, open]) => [v, esc(t), { badge: open ? "open" : null }]), k.role, { act: "pprole" });
  const c = await api("hiring_search", { role: k.role, ...F });
  const open = x.openings.some((o) => o.key === k.role);
  const sel = (key, list) => stMenu(`class="hrg-f" data-k="${key}" aria-label="${{ level: "Level", job: "Job", cameUp: "Came up with", sort: "Sort" }[key] || key}"`, list, F[key] || "");
  const num = (key, ph) => `<input class="hrg-num" data-k="${key}" value="${F[key] ?? ""}" placeholder="${ph}" inputmode="numeric" aria-label="${ph}">`;
  const chk = (key, t) => `<label class="hrg-tog"><input type="checkbox" class="hrg-f" data-k="${key}" ${F[key] ? "checked" : ""}>${esc(t)}</label>`;
  const filters = `<div class="hrg-filters">${sel("level", HR_LEVELS)}${sel("job", HR_JOBS)}${sel("cameUp", HR_GROUPS)}${num("ageMin", "Age from")}${num("ageMax", "to")}${num("repMin", "Reputation from")}${chk("known", "Known to you")}${chk("free", "Out of work")}<span class="hrg-sp"></span>${sel("sort", HR_SORTS)}</div>`;
  // Two lines a cell keep every column in view at 1280: who he is over his
  // age and roots, his job over his name in the game, the potential word
  // over the hours you've put in.
  const tags = (r) => `${r.outside ? ' <span class="tag" title="The job is outside the group he came up in">Outside his group</span>' : ""}${r.blocked ? ' <span class="tag due" title="His team can block a lateral move">Can be blocked</span>' : ""}${r.talk ? ` <span class="tag gold" title="${esc(r.talk)}">Talking</span>` : ""}`;
  const cols = [
    { k: "link", t: "Coach", l: true, f: (r) => `<span class="hrg-two">${rich(r.link)}<small>${r.age} · came up with the ${esc(r.cameUp)}${tags(r)}</small></span>`, v: (r) => plainText(r.link) },
    { k: "now", t: "Now", l: true, wrap: true, f: (r) => `<span class="hrg-two">${rich(r.now)}<small>${esc(cap(r.rep))}</small></span>`, v: (r) => plainText(r.now) },
    { k: "read", t: c.coord ? "Development, his side" : "Development", tip: "Your read on the hidden 1 to 20 scale", f: (r) => hrMini(r.read, "player development"), v: (r) => r.read[0] + r.read[1] },
    ...(c.coord ? [{ k: "scheme", t: "Scheme", f: (r) => hrMini(r.scheme, "scheme"), v: (r) => r.scheme[0] + r.scheme[1] }, { k: "adjustments", t: "Adjustments", f: (r) => hrMini(r.adjustments, "adjustments"), v: (r) => r.adjustments[0] + r.adjustments[1] }] : []),
    { k: "potential", t: "Potential", l: true, wrap: true, f: (r) => `<span class="hrg-two">${esc(r.potential)}${r.hours ? `<small>${r.hours} ${r.hours === 1 ? "hour" : "hours"} in</small>` : ""}</span>` },
    { k: "asks", t: "Asks", f: (r) => `<span class="hrg-two">${esc(r.asks)}${r.exit ? `<small>+ ${esc(r.exit)} buyout</small>` : ""}</span>`, v: (r) => r.asksValue, tip: "What he asks a year. A buyout is what you pay once, to the school he leaves or left in the last year, to get him out of his deal" },
    { k: "act", t: "", f: (r) => `<span class="hrg-acts"><button class="st-btn small glass" data-act="ppinterview" data-id="${r.coach}" data-role="${c.role}">Interview</button><button class="st-btn small primary" data-act="hroffer" data-id="${r.coach}" data-role="${c.role}" ${open ? "" : 'disabled title="The job isn\'t open on your staff: let someone go first"'}>Offer</button></span>`, v: () => 0 },
  ];
  const pager = c.pages > 1 ? `<div class="hrg-pager"><button class="st-btn small glass" data-act="hrpage" data-v="${c.page - 1}" ${c.page <= 0 ? "disabled" : ""}>Previous</button><span>Page ${c.page + 1} of ${c.pages}</span><button class="st-btn small glass" data-act="hrpage" data-v="${c.page + 1}" ${c.page + 1 >= c.pages ? "disabled" : ""}>Next</button></div>` : "";
  const picked = (key, list) => F[key] && (list.find((o) => String(o[0]) === String(F[key])) || [])[1];
  const on = [picked("level", HR_LEVELS), picked("job", HR_JOBS), picked("cameUp", HR_GROUPS), F.ageMin && `Age from ${esc(F.ageMin)}`, F.ageMax && `Age to ${esc(F.ageMax)}`, F.repMin && `Reputation from ${esc(F.repMin)}`, F.known && "Known to you", F.free && "Out of work"];
  const none = stFiltered("hiring", "Nobody matches these filters.", on, () => { for (const key of ["level", "job", "cameUp", "ageMin", "ageMax", "repMin", "known", "free"]) delete F[key]; F.page = 0; });
  return `${juniors}<section class="panel hrg"><h2>${esc(c.roleName)} <small>${numText(c.total)} coaches · ${open ? "any of them can be offered the job" : "the job isn't open: let someone go first, or keep him in mind"} · ${hrHours(c.hours)} left this week</small></h2>${seg}${filters}${table("hr-cand", cols, c.rows, { empty: "Nobody matches these filters.", none, tools: false })}${pager}</section>`;
}

// Your high school staff's openings (coaching careers gap 4): you
// recommend, the principal hires. An outside teacher needs an opening in
// his subject this year; a teacher in the building or a walk-on doesn't.
async function hrHsSearch(x) {
  if (!x.openings.length) {
    const st = x.stipends;
    return `<section class="panel hrg"><h2>Your high school staff</h2>${stEmpty("", "Every stipend is taken.", st ? `The school pays ${st.paid} coaching stipends. Let a man go to open one.` : "Let a man go to open a job.")}</section>`;
  }
  const k = keep("pshshire", { role: x.openings[0].key });
  if (!x.openings.some((o) => o.key === k.role)) k.role = x.openings[0].key;
  const seg = stSwitch('aria-label="Job"', x.openings.map((o) => [o.key, esc(o.name)]), k.role, { act: "hrhsrole" });
  let c;
  try { c = await api("people_hs_applicants", { role: k.role }); } catch (e) { return `<section class="panel hrg">${seg}${panelFailed(e)}</section>`; }
  const cols = [
    { k: "name", t: "Name", l: true, f: (r) => `<span class="hrg-two">${r.link ? rich(r.link) : esc(r.name)}<small>${r.age}</small></span>`, v: (r) => r.name },
    { k: "now", t: "Now", l: true, wrap: true },
    { k: "subject", t: "Teaches", l: true, f: (r) => esc(r.subject || "Doesn't teach"), v: (r) => r.subject || "" },
    { k: "read", t: "Development", tip: "Your read on the hidden 1 to 20 scale", f: (r) => `${r.read[0]}–${r.read[1]}`, v: (r) => r.read[0] + r.read[1] },
    { k: "stipend", t: "Stipend" },
    { k: "act", t: "", f: (r) => (r.blocked ? `<span class="sub">${esc(r.blocked)}</span>` : `<button class="st-btn small primary" data-act="hrhshire" data-role="${c.role}" data-who="${r.who}">Recommend</button>`), v: () => 0 },
  ];
  const subj = c.subjects.length ? `Teaching openings this year: ${c.subjects.map(esc).join(", ")}.` : "The school has no teaching openings left this year.";
  return `<section class="panel hrg"><h2>${esc(c.roleName)} <small>you recommend, the principal hires</small></h2>${seg}<p class="small">${subj}</p>${table("hr-hs", cols, c.rows, { empty: "Nobody has applied.", tools: false })}</section>`;
}

// Coaches to watch (C42).
const HR_WATCH_LEVELS = [["college", "College"], ["fbs", "FBS"], ["fcs", "FCS"], ["d2", "Division II"], ["d3", "Division III"], ["naia", "NAIA"], ["juco", "Junior college"], ["hs", "High schools"], ["nfl", "NFL"]];
async function hrWatch() {
  const W = keep("hrwatch", { level: "college", stat: "" });
  const x = await api("hiring_watch", { level: W.level, stat: W.stat });
  const seg = stSwitch('aria-label="Level"', HR_WATCH_LEVELS.map(([v, t]) => [v, esc(t)]), W.level, { act: "hrwl" });
  const stats = stMenu('class="hrg-ws" aria-label="Stat"', [["", "Every stat"], ...x.stats.map((s) => [s, cap(s)])], W.stat);
  const rows = table("hr-watch", [
    { k: "team", t: "Team", l: true, f: (r) => rich(r.team), v: (r) => plainText(r.team) },
    { k: "stat", t: "What stood out", l: true, f: (r) => esc(cap(r.stat)) },
    { k: "value", t: "A game", v: (r) => Number(r.value) },
    { k: "average", t: "Level average", v: (r) => Number(r.average) },
    { k: "rank", t: "Rank", l: true },
    { k: "pool", t: "Among", l: true, hide: true },
    { k: "coaches", t: "In charge", l: true, wrap: true, f: (r) => r.coaches.map((c) => `${rich(c.link)} <small class="muted">${esc(c.role)}</small>`).join(", "), v: (r) => r.coaches.length },
  ], x.rows, { empty: "No unit stood out, or the season's numbers aren't in yet.", none: stFiltered("hrwatch", "No unit stood out.", [W.stat && esc(cap(W.stat))], () => { W.stat = ""; }) });
  const rooms = x.rooms.length
    ? table("hr-rooms", [{ k: "link", t: "Coach", l: true, f: (r) => rich(r.link), v: (r) => plainText(r.link) }, { k: "now", t: "Now", l: true }, { k: "group", t: "Room", l: true }, { k: "growth", t: "His players", l: true }], x.rooms, { tools: false })
    : stEmpty("", "No room stands out yet.");
  return `<div class="hrg"><section class="panel"><h2>Units that stood out <small>${x.year} season, well above their level's average</small></h2><div class="hrg-filters">${seg}<span class="hrg-sp"></span>${stats}</div>${rows}</section>
    <section class="panel"><h2>Rooms that grow players <small>position coaches whose players grow well above the norm</small></h2>${rooms}</section></div>`;
}

// One call a press: a double click would spend the hours, or ask the same
// man, twice.
async function hrLook(el, cmd, extra) {
  if (el.disabled) return;
  el.disabled = true;
  try {
    const x = await api(cmd, { coach: Number(el.dataset.id), ...(extra || {}) });
    toast(plainText(x.text));
    refresh(el);
  } catch (e) { toast(e.message); } finally { el.disabled = false; }
}

// A coach page's or a network row's hire button (C23): his open jobs.
async function hrHireMenu(el) {
  const id = Number(el.dataset.id);
  let x;
  try { x = await api("hiring_coach", { coach: id }); } catch (e) { toast(e.message); return; }
  if (x.yours) { toast("He's on your staff."); return; }
  if (!x.openings.length) { toast("You have no open job. Let someone go first."); return; }
  menuAt(el, `<div class="st-label">Hire ${esc(x.name)}</div>${x.openings.map((o) => `<div class="mrow hrg-mrow"><span>${esc(o.name)} <small class="muted">${o.hs ? esc(hrHsWords(o)) : `asks about ${esc(o.asks)}`}</small></span>${o.hs && o.hs.blocked ? "" : `<span><a class="link small" data-hr="i" data-role="${o.key}">Interview</a> · <a class="link small" data-hr="o" data-role="${o.key}">${o.hs ? "Recommend" : "Offer"}</a></span>`}</div>`).join("")}${x.talk ? `<small class="sub">${esc(x.talk)}</small>` : ""}`, (e) => {
    const a = e.target.closest("[data-hr]");
    if (!a) return;
    closeMenu();
    if (a.dataset.hr === "i") return ppGoScene(api("people_interview", { coach: id, role: a.dataset.role }));
    return hrOffer(id, a.dataset.role);
  });
}

const HR_ROOMS = HR_GROUPS.filter((g) => g[0]);
Object.assign(CORE_MORE, {
  hrjpost: (el) => { const J = keep("hrjunior", { post: "" }); J.post = J.post === el.dataset.v ? "" : el.dataset.v; refresh(el); },
  hrjhire: async (el) => {
    const a = { post: el.dataset.post };
    if (el.dataset.coach != null) a.coach = Number(el.dataset.coach); else a.former = Number(el.dataset.former);
    try { const r = await api("people_junior_hire", a); toast(plainText(r.text)); refresh(el); } catch (e) { toast(e.message); }
  },
  hrjpick: (el, ev) => {
    if (ev) ev.stopPropagation();
    return moveMenu(el, "Which room?", HR_ROOMS, async (g) => {
      try { const r = await api("people_junior_pick", { post: el.dataset.post, group: g }); toast(plainText(r.text)); refresh(el); } catch (e) { toast(e.message); }
    });
  },
  hroffer: (el) => hrOffer(Number(el.dataset.id), el.dataset.role),
  hrhsrole: (el) => { keep("pshshire", {}).role = el.dataset.v; refresh(el); },
  hrhshire: async (el) => {
    try { const r = await api("people_hs_hire", { role: el.dataset.role, who: el.dataset.who }); toast(plainText(r.text)); refresh(el); } catch (e) { toast(e.message); }
  },
  hrfilm: (el) => hrLook(el, "hiring_film"),
  hraround: (el) => hrLook(el, "hiring_around"),
  hrsource: (el) => hrLook(el, "hiring_source", { source: el.dataset.src }),
  hrhire: (el, ev) => { if (ev) ev.stopPropagation(); return hrHireMenu(el); },
  hrpage: (el) => { keep("hrfilter", { page: 0 }).page = Math.max(0, Number(el.dataset.v)); refresh(el); },
  hrwl: (el) => { keep("hrwatch", { level: "college", stat: "" }).level = el.dataset.v; refresh(el); },
});

// The filters apply when they change (a number on Enter or when the field
// is left).
document.addEventListener("change", (ev) => {
  const el = ev.target;
  if (!el.classList) return;
  if (el.classList.contains("hrg-ws")) {
    keep("hrwatch", { level: "college", stat: "" }).stat = el.value;
    refresh(el);
    return;
  }
  if (!el.classList.contains("hrg-num") && !el.classList.contains("hrg-f")) return;
  const F = keep("hrfilter", { page: 0 });
  const v = el.type === "checkbox" ? el.checked : el.value.trim();
  F[el.dataset.k] = el.classList.contains("hrg-num") ? (v === "" ? undefined : Number(v)) : v;
  F.page = 0;
  refresh(el);
});
