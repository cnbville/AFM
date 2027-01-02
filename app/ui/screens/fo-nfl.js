// Front office screens: the NFL desk (lane 10). Your front office's home,
// the cap sheet by year, expiring deals with tags and tenders, the
// negotiation room, free agency, the trade desk and roster moves (the cut
// to 53 until the final cuts, then the 53 day by day and injured reserve;
// the practice squad, the waiver wire). Every number is the league's or
// your staff's read; a player's hidden wants never show.
"use strict";

Object.assign(CRUMBS, {
  fo_office: "Front office", fo_cap: "Cap sheet", fo_expiring: "Deals and tags", fo_talk: "Negotiation",
  fo_market: "Free agency", fo_trades: "Trades", fo_moves: "Roster moves",
});

// ---------- small pieces ----------
const foM = (v) => (v == null ? "-" : Math.abs(v) < 500 ? "$0" : money(v));
const foPct = (v) => Math.round((v || 0) * 100) + "%";
// Where each desk screen leads (lane 9's "Go to" line under the head).
GOTO.fo_office = () => [["Cap sheet", "fo_cap"], ["Deals and tags", "fo_expiring"], ["Free agency", "fo_market"], ["Trades", "fo_trades"], ["Roster moves", "fo_moves"], ["Staff", "staff"], ["Money mail", "inbox", { key: "Money" }]];
GOTO.fo_cap = () => [["Squad", "roster"], ["Free agency", "fo_market"], ["Trades", "fo_trades"], ["Draft board", "draftboard"]];
GOTO.fo_expiring = () => [["Front office", "fo_office"], ["Cap sheet", "fo_cap"], ["Free agency", "fo_market"], ["Squad", "roster"]];
GOTO.fo_talk = (a) => [["Player page", "player", { id: a.id }], ["Deals and tags", "fo_expiring"], ["Free agency", "fo_market"], ["Cap sheet", "fo_cap"]];
GOTO.fo_market = () => [["Front office", "fo_office"], ["Cap sheet", "fo_cap"], ["Deals and tags", "fo_expiring"], ["Squad", "roster"], ["Depth chart", "depth"]];
GOTO.fo_trades = () => {
  const tr = foTrade();
  return [["Trade finder", "fo_finder", { pick: true }], ["Front office", "fo_office"], ["Cap sheet", "fo_cap"], ["Trade history", "tradelog"], tr.team != null ? ["Their club", "team", { kind: "nfl", id: tr.team }] : null, ["Squad", "roster"]];
};
GOTO.fo_moves = () => [["Front office", "fo_office"], ["Depth chart", "depth"], ["Squad", "roster"], ["Cap sheet", "fo_cap"]];
// What your staff did in your name (sanity check J10): the list the morning
// letter reads, newest first, each move with its reason and the door to the
// screen where you can still act. Drawn under "Who runs what" at every seat.
function foActs(acts) {
  const rows = (acts || []).map((a) => `<div class="item"><span class="when">${esc(a.date)}<br><small>${esc(a.duty)}</small></span><span>${a.id ? `<a class="link" data-go="player" data-id="${a.id}">${esc(a.what)}</a>` : esc(a.what)}<br><small class="sub">${esc(a.why)}${a.screen ? ` · <a class="link" data-go="${esc(a.screen)}">${esc(a.door)}</a>` : ""}</small></span></div>`).join("");
  return `<div class="panel"><h2>What your staff did lately <small>every move in your name, with its reason</small></h2><div class="items fo-log">${rows || stEmpty("", "Nothing yet", "When your staff acts on a duty you handed over, it is written here and in your morning letter.")}</div></div>`;
}

function foHead(team, title, sub, extra = "") {
  if (team) setColors(team.colors);
  return `<div class="fo-head">${team ? mark(team, 48) : ""}<div><div class="st-label">${team ? esc(team.name) : ""}</div><div class="h1">${esc(title)}</div>${sub ? `<div class="sub">${sub}</div>` : ""}</div>${extra}</div>${gotoFor(S.route.screen, S.route.args)}`;
}
function foBtn(fo, text, data = {}, cls = "glass") {
  return `<button class="st-btn small ${cls}" data-act="fo" data-fo="${fo}"${Object.entries(data).map(([k, v]) => ` data-${k}="${esc(v)}"`).join("")}>${esc(text)}</button>`;
}
// Who runs a duty; with your staff, a move you make yourself still stands (SC6).
function foOwner(key, owner, label) {
  const note = owner === "staff" ? `<small class="muted fo-ownernote">${label ? esc(label) + ": y" : "Y"}our staff runs it; a move you make yourself stands.</small>` : label ? `<small class="muted fo-ownernote">${esc(label)}</small>` : "";
  return `${note}${typeof hoDutyLink === "function" ? hoDutyLink(key) : ""}${stSwitch(`class="small${owner === "you" ? " mine" : ""}" title="Who decides this for your club" aria-label="Who decides"`, [["you", "You"], ["staff", "Your staff"]], owner, (o) => `data-act="fo" data-fo="owner" data-duty="${key}" data-owner="${o}"`)}`;
}
// Where a pick should fall in its draft, as numbers where words don't fit: #3–8.
const foFalls = (p) => `#${p.falls[0]}${p.falls[1] > p.falls[0] ? `–${p.falls[1]}` : ""}`;
function foPick(p) {
  return `<span class="fo-pick ${p.comp ? "comp" : ""}" title="${esc(p.text)} · ${esc(p.place)} · ${p.points} point${p.points === 1 ? "" : "s"} on your chart">${mark(p.from, 18)}<b>${p.year} R${p.round}</b>${p.own ? "" : `<small>${esc(p.from.name.split(" ").pop())}</small>`}${p.comp ? "<small>comp</small>" : ""}</span>`;
}
const foKindWords = { ReSign: "Re-signing", Extension: "Extension", FreeAgent: "Free agent", OfferSheet: "Offer sheet" };
const foStateWords = { Open: "Talking", Standing: "Offer on the table", Agreed: "Agreed", Signed: "Signed", Broken: "Talks broken off", Gone: "Gone" };
function foTalkChip(t) {
  if (!t) return '<span class="muted">-</span>';
  const cls = { Agreed: "good", Signed: "good", Standing: "gold", Broken: "live" }[t.state] || "";
  return `<span class="st-pill ${cls}">${esc(foStateWords[t.state] || t.state)}</span>`;
}

// ---------- Front office home ----------
screens.fo_office = async () => {
  const x = await api("fo_office");
  const c = x.cap || {};
  const r = x.roster || {};
  const alerts = [
    x.expiring ? [`${x.expiring} expiring deal${x.expiring === 1 ? "" : "s"}`, "Re-sign, tag, tender or let them walk", "fo_expiring"] : null,
    ...x.finder.map((f) => [foRequestStatus(f), f.name, "fo_finder", f.id]),
    x.calls ? [`${x.calls} trade call${x.calls === 1 ? "" : "s"} waiting`, "Other clubs want an answer", "fo_trades"] : null,
    x.talks ? [`${x.talks} open talk${x.talks === 1 ? "" : "s"}`, "Agents waiting on your next offer", "fo_market"] : null,
  ].filter(Boolean);
  const duties = x.duties.map((d) => `<tr><td class="l"><b>${esc(d.name)}</b></td><td class="l wrap fo-staffdoes">${esc(d.staff)}</td><td>${foOwner(d.key, d.owner)}</td></tr>`).join("");
  const ahead = x.ahead.map((e) => `<div class="item cal"><span class="when">${esc(e.date)}<br><small>${e.in === 0 ? "today" : "in " + e.in + " d"}</small></span><span><a class="link" data-go="${e.screen}">${esc(e.text)}</a></span></div>`).join("") || stEmpty("", "No dates left this league year.");
  const log = x.log.map((m) => `<div class="item"><span class="when">${esc(m.date)}</span><span>${m.id ? `<a class="link" data-go="player" data-id="${m.id}">${esc(m.text)}</a>` : esc(m.text)}</span></div>`).join("") || stEmpty("", "Nothing yet.", "Every move you make is written here.");
  return `<div class="pad fo">
    ${foHead(x.team, "Front office", "You are the head coach and general manager. Each duty is yours or your staff's: whatever you hand over, the person hired for it decides by his own judgment, and whatever you keep waits for you.")}
    <div class="st-tiles fo-tiles">
      <div><b class="${c.room < 0 ? "neg" : ""}">${foM(c.room)}</b><small>cap room this year${c.reserve ? ` · your cap manager would keep ${foM(c.reserve)} of it for the season` : ""}</small></div>
      <div><b>${foM(c.cap)}</b><small>salary cap${c.carryover ? ` + ${foM(c.carryover)} carried over` : ""}</small></div>
      <div><b>${foM(c.dead)}</b><small>dead money${c.voids ? ` · <span class="neg">${foM(c.voids)} more at the league year</span> as void years void` : ""}</small></div>
      <div><b>${foM(c.next_room)}</b><small>room next year so far</small></div>
      <div><b>${r.on ?? "-"}<span class="fo-of">/${r.limit ?? ""}</span></b><small>on the roster</small></div>
      <div><b>${r.squad ?? "-"}<span class="fo-of">/${r.squad_limit ?? ""}</span></b><small>practice squad · ${r.reserve ?? 0} on reserve</small></div>
    </div>
    ${alerts.length ? `<div class="fo-alerts">${alerts.map(([t, s, g, id]) => `<button class="st-banner" data-go="${g}"${id != null ? ` data-id="${id}"` : ""}><span class="st-mark" style="background:var(--gold);color:#000">!</span><span><b>${esc(t)}</b><small>${esc(s)}</small></span></button>`).join("")}</div>` : ""}
    <div class="grid2">
      <div style="display:grid;gap:18px">
        <div class="panel"><h2>Who handles what <small title="Your own attribute: each point signs a man for 2% less">${linkTo("coachdev", {}, `Your Negotiation ${x.gm ? x.gm.negotiating : "-"}/20`)}</small></h2>
          ${stTable("", `<tr><th class="l">Duty</th><th class="l">What your staff does with it</th><th>Decides</th></tr>`, duties)}</div>
        ${foActs(x.report)}
      </div>
      <div style="display:grid;gap:18px">
        <div class="panel"><h2>The league year ahead</h2><div class="items">${ahead}</div></div>
        <div class="panel"><h2>Your moves</h2><div class="items fo-log">${log}</div></div>
      </div>
    </div>
  </div>`;
};

// ---------- Cap sheet ----------
screens.fo_cap = async (a) => {
  const x = await api("fo_cap");
  const yrs = x.years;
  // A link from his contract, the Squad or the cap board marks his row (the
  // arrow keys go on from it) and brings it into view.
  const him = a && a.id != null ? x.rows.find((r) => r.id === a.id) : null;
  if (him) {
    him.cls = "kbd";
    setTimeout(() => { const tr = document.querySelector('st-table[data-key="fo_cap"] tr.kbd'); if (tr) tr.scrollIntoView({ block: "nearest" }); }, 30);
  }
  const book = x.books.map((b) => {
    const used = Math.min(1, (b.committed + b.dead) / (b.cap + (b.carryover || 0)));
    const dead = b.dead / (b.cap + (b.carryover || 0));
    return `<div class="fo-book"><div class="st-label">${b.year}</div><b class="${b.room < 0 ? "neg" : ""}">${foM(b.room)}</b><small>room</small>
      <div class="fo-bar"><i style="width:${Math.max(0, (used - dead) * 100)}%"></i><i class="dead" style="width:${dead * 100}%"></i></div>
      <small>${foM(b.committed)} committed · ${b.contracts} deals${b.dead ? ` · ${foM(b.dead)} dead` : ""}</small><small class="muted">cap ${foM(b.cap)}${b.carryover ? ` + ${foM(b.carryover)} carried over` : ""}${b.reserve ? ` · ${foM(b.reserve)} kept for the season` : ""}</small>${b.voids ? `<small class="neg" title="Deals that ran out still spread bonus over void years: when the new league year voids them, what's left lands on this year's cap">${foM(b.voids)} more lands at the league year (void years)</small>` : ""}</div>`;
  }).join("");
  const hit = (h) => (h == null ? '<span class="muted">-</span>' : h.void ? `<span class="fo-void" title="A void year: only the bonus spread lands here">${foM(h.hit)}</span>` : `<span title="Base ${foM(h.base)} · bonus ${foM(h.bonus)} · roster and workout ${foM(h.roster)}${h.gtd ? " · guaranteed " + foM(h.gtd) : ""}" class="${h.gtd >= h.base && h.base > 0 ? "fo-gtd" : ""}">${foM(h.hit)}</span>`);
  const cols = [
    { k: "name", t: "Player", l: true, f: (r) => `${playerLink(r.id, r.name, "Contract")}${r.no_trade ? ' <span class="st-pill" title="No-trade clause">NTC</span>' : ""}` },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    ...yrs.map((y, k) => ({ k: "y" + y, t: String(y), div: k === 0, v: (r) => (r.hits[k] ? r.hits[k].hit : -1), f: (r) => hit(r.hits[k]) })),
    { k: "kind", t: "Deal", l: true, div: true, f: (r) => `${esc(r.kind)}${r.ending ? ' <span class="st-pill gold">Ends</span>' : ""}` },
    { k: "apy", t: "A year", f: (r) => `<span title="${r.years_left} more years · ${foM(r.gtd_left)} still guaranteed">${foM(r.apy)}</span>` },
    { k: "gtd_left", t: "Gtd left", tip: "Pay still guaranteed from this league year on", f: (r) => (r.gtd_left ? foM(r.gtd_left) : '<span class="muted">-</span>') },
    { k: "dead", t: "Dead if cut", div: true, v: (r) => r.cut.dead, f: (r) => foM(r.cut.dead) },
    { k: "saves", t: "Saves", tip: "Cap room a release frees this year", v: (r) => r.cut.saves, f: (r) => `<span class="${r.cut.saves < 0 ? "neg" : "pos"}">${foM(r.cut.saves)}</span>` },
    { k: "act", t: "", f: (r) => (r.where === "Practice squad" ? `<span class="muted">Squad</span>` : foBtn("capmove", "Contract moves", { id: r.id, name: r.name, cut: r.pay_cut_why || "", voids: x.voids_ok ? 1 : 0, re: r.can_restructure ? 1 : 0, last: r.last_year ? 1 : 0, dead: r.cut.dead, saves: r.cut.saves, dj: r.cut.dead_june1, dj2: r.cut.dead_june1_next, sj: r.cut.saves_june1, june1: x.after_june1 ? 0 : 2 - x.june1_used, split: x.after_june1 ? 1 : 0 })) },
  ];
  const dead = x.dead.map((d) => `<tr><td class="l">${d.year}</td><td class="l">${playerLink(d.id, d.name)}</td><td class="l">${esc(d.why)}</td><td>${foM(d.amount)}</td></tr>`).join("") || `<tr><td class="l" colspan="4">${stEmpty("", "No dead money on the books.")}</td></tr>`;
  const picks = x.picks.map(foPick).join("") || '<span class="muted">No picks.</span>';
  return `<div class="film"><div class="pad fo">
    ${foHead(x.team, "Cap sheet", `Every contract's cap number for five league years, with what a release costs and saves today. ${x.top51 ? "<b>The rule of 51 is on:</b> until the first game only the 51 biggest cap numbers count. " : ""}${x.after_june1 ? "After 1 June a release splits its dead money over two years by itself." : `Post-June 1 designations used: ${x.june1_used} of 2.`}`, foOwner("cap", x.owner))}
    <div class="fo-books">${book}</div>
    <div class="fo-legend"><span><i class="fo-gtd">Underlined</i> fully guaranteed</span><span><i class="fo-void">In italics</i> a void year: only the bonus spread</span><span><i class="neg">In red</i> a release costs room</span><span>Hover a cap number for its parts.</span></div>
    ${table("fo_cap", cols, x.rows, { sort: "y" + yrs[0], groups: [{ t: "", span: 4 }, { t: "Cap number by league year", span: yrs.length, div: true }, { t: "The deal", span: 3, div: true }, { t: `Released today${x.after_june1 ? " (split)" : ""}`, span: 3, div: true }] })}
    <div class="grid2">
      <div class="panel"><h2>Dead money <small>charge by charge</small></h2>${stTable("", `<tr><th class="l">Year</th><th class="l">Player</th><th class="l">Why</th><th>Amount</th></tr>`, dead)}</div>
      <div class="panel"><h2>Your draft picks <small>the next three drafts</small></h2><div class="fo-picks">${picks}</div></div>
    </div>
  </div></div>`;
};

// ---------- Deals and tags ----------
screens.fo_expiring = async () => {
  const x = await api("fo_expiring");
  const act = (r) => {
    const b = [];
    if (r.talk && r.talk.state !== "Signed") b.push(foBtn("talk", "Talks", { id: r.id }, "primary"));
    else if (r.status_fa === "Unrestricted" || r.extend || r.status_fa === "Rights held") b.push(foBtn("talk", r.extend ? "Extend" : "Re-sign", { id: r.id }, "primary"));
    if (r.tags && x.window) b.push(foBtn("tag", "Tag", { id: r.id, name: r.name, f: r.tags.franchise, x: r.tags.exclusive, t: r.tags.transition }));
    if (r.tenders && x.before_league_year) b.push(foBtn("tender", "Tender", { id: r.id, name: r.name, a: r.tenders.first, b: r.tenders.second, c: r.tenders.original, drafted: r.tenders.drafted || 0 }));
    if (r.erfa != null && x.before_league_year) b.push(foBtn("erfa", "Tender (ERFA)", { id: r.id, name: r.name, p: r.erfa }));
    if (r.tagged) b.push(foBtn("rescind", x.before_league_year ? "Withdraw" : "Take back", { id: r.id, name: r.name, before: x.before_league_year ? 1 : 0, what: /tag/i.test(r.tagged) ? "tag" : "tender" }));
    if (r.option) b.push(stSwitch('class="small" aria-label="The option"', [[1, "Pick up"], [0, "Decline"]], r.option_choice == null ? null : r.option_choice ? 1 : 0, (v) => `data-act="fo" data-fo="option" data-id="${r.id}" data-take="${v}"`));
    if (r.sheet) b.push(stSwitch('class="small" aria-label="The offer sheet"', [[1, "Match"], [0, "Let him go"]], r.sheet.choice == null ? null : r.sheet.choice ? 1 : 0, (v) => `data-act="fo" data-fo="sheet" data-id="${r.id}" data-m="${v}"`));
    return b.join(" ");
  };
  const what = (r) => {
    if (r.sheet) return `<b>Offer sheet</b> from ${teamLink(r.sheet.team)}: ${r.sheet.years} ${r.sheet.years === 1 ? "yr" : "yrs"} at ${foM(r.sheet.apy)} · until ${esc(r.sheet.until)}`;
    if (r.tagged) return `<b>${esc(r.tagged)}</b>`;
    if (r.option) return `Fifth-year option: ${foM(r.option_price)}${r.option_choice == null ? " · <span class=\"gold\">undecided</span>" : r.option_choice ? " · picking it up" : " · declining"}`;
    if (r.extend) return `Through ${r.through}`;
    if (r.tags) return `<span title="Exclusive ${foM(r.tags.exclusive)} · transition ${foM(r.tags.transition)}">Tag ${foM(r.tags.franchise)}</span>`;
    if (r.tenders) return `<span title="Second round ${foM(r.tenders.second)} · ${r.tenders.drafted ? "original round" : "right of first refusal"} ${foM(r.tenders.original)}">Tenders from ${foM(r.tenders.original)}</span>`;
    if (r.erfa != null) return `Exclusive rights: a minimum tender ${foM(r.erfa)} keeps him`;
    return "";
  };
  const cols = [
    { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "accrued", t: "Seasons", tip: "Accrued seasons, last season's counted" },
    { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "market", t: "His market", div: true, tip: "Your cap manager's read of what he'd get a year", v: (r) => r.market[0], f: (r) => `${foM(r.market[0])}-${foM(r.market[1])}` },
    { k: "apy", t: "Now a year", f: (r) => foM(r.apy) },
    { k: "what", t: "Where it stands", l: true, div: true, wrap: true, v: (r) => r.order, f: (r) => `${what(r)} ${r.talk ? foTalkChip(r.talk) : ""}` },
    { k: "act", t: "", l: true, f: act },
  ];
  return `<div class="film"><div class="pad fo">
    ${foHead(x.team, "Deals and tags", `Players whose deals end at the new league year (${esc(x.league_year)}), rookies with a fifth-year option, and stars due an extension. ${x.window ? `<b>The tag window is open until ${esc(x.deadline)}.</b>` : `The tag window runs ${esc(x.window_open)} to ${esc(x.deadline)}.`} ${x.one_tag ? "One tag a club a year." : "A franchise and a transition tag a club a year."} Undecided options are declined on ${esc(x.option_deadline)}. Cap room ${foM(x.room)}.`, `${foOwner("contracts", x.owner, "Contracts")}${foOwner("tags", x.owner_tags, "Tags")}`)}
    ${table("fo_exp", cols, x.rows, { groupBy: (r) => r.group, empty: "Nobody's deal is running out, and no option or extension is due." })}
  </div></div>`;
};

// ---------- The negotiation room ----------
function foDraft(t) {
  // The offer you're writing: kept per player until you send it.
  return keep("fodraft:" + t.id, (() => {
    const a = (t.talk && (t.talk.offer || t.talk.ask)) || null;
    const base = a ? { ...a } : { years: 3, apy: Math.max(t.minimum, t.market[0]), gtd: 0.3, bonus: 0.15, void_years: 0, incentives: 0, no_trade: false, start: false, ramp: 0.06, low_first: false, option_bonus: false };
    return { years: base.years, apy: base.apy, gtd: base.gtd, bonus: base.bonus, void_years: base.void_years || 0, incentives: base.incentives || 0, no_trade: !!base.no_trade, start: !!base.start, ramp: base.ramp ?? 0.06, low_first: !!base.low_first, option_bonus: !!base.option_bonus };
  })());
}
screens.fo_talk = async (a) => {
  const t = await api("fo_talk", { id: a.id });
  setColors(t.team ? t.team.colors : null);
  const d = foDraft(t);
  let pv = null;
  try { pv = await api("fo_preview", { id: t.id, ...d }); } catch (e) { pv = null; }
  const ag = t.agent;
  const ask = t.talk && t.talk.ask;
  const ay = aiYours("fo:" + t.id);
  const lines = (t.lines || []).map((l) => `<div class="fo-line ${l.ours ? "ours" : "theirs"}"><small>${esc(l.date)} · ${l.ours ? "You" : ag ? esc(ag.name) : "His agent"}</small><div>${esc(l.text)}</div>${l.ours ? `<div class="ai-heard">${ay(l)}</div>` : ""}</div>`).join("") || stEmpty("", "No talks yet.", "Your first offer opens them.");
  const yearsRows = pv ? pv.years.map((y) => `<tr class="${y.void ? "fo-voidrow" : ""}"><td class="l">${y.year}${y.void ? ' <span class="st-pill">void</span>' : ""}</td><td>${foM(y.base)}</td><td>${foM(y.bonus)}</td><td>${foM(y.other)}</td><td><b>${foM(y.hit)}</b></td><td class="muted">${foPct(y.share)}</td><td>${foM(y.gtd + y.injury)}</td><td class="${y.room != null && y.room < 0 ? "neg" : "muted"}">${y.room != null ? foM(y.room) : ""}</td></tr>`).join("") : "";
  const live = t.kind != null;
  const answer = S.keep.foanswer && S.keep.foanswer.id === t.id ? S.keep.foanswer.a : null;
  return `<div class="hero small"><div class="art"></div><div class="st-outline">${esc(t.pos)}</div><div class="copy">
    <div class="st-label" style="color:rgba(255,255,255,.7)">${esc(foKindWords[t.kind] || "No talks possible")} · ${t.team ? teamLink(t.team) : "Free agent"}</div>
    <h1>${playerLink(t.id, t.name)}</h1>
    <div class="meta"><span>Age <b>${t.age}</b></span><span>${t.accrued} accrued seasons</span><span>Rating ${range(t.ovr, null, { p: t.id, k: "ovr" })}</span>${t.contract ? `<span>${esc(t.contract.kind)}, ${foM(t.contract.apy)} a year through ${t.contract.through}</span>` : ""}</div></div></div>
    <div class="pad fo"><p class="sub">${esc(t.kind_words)}</p>
    ${answer ? `<div class="fo-answer ${answer.verdict}"><div class="st-label">${esc({ Signed: "Deal", Agreed: "Agreed", Standing: "On the table", Counter: "Counter", Broken: "Talks ended", Lowball: "Insulted" }[answer.verdict] || answer.verdict)} · ${esc(answer.gap)}</div><b>${esc(answer.text)}</b>${answer.claim ? `<div>${esc(answer.claim)}</div><small>${esc(answer.read || "")}</small>` : ""}${answer.gap === "Pay cut" && answer.number != null && t.pay_cut && !t.pay_cut.why ? `<div class="st-actions">${foBtn("paycut", "Ask at his number", { id: t.id, name: t.name, amount: answer.number, g: answer.guaranteed || 0 })}</div>` : ""}</div>` : ""}
    <div class="grid2">
      <div class="panel"><h2>Your offer <small>${t.voids_ok ? "void years allowed in this era" : "no void years in this era"}</small></h2>
        <div class="fo-form">
          <label>Years${stMenu('data-fo-d="years"', [1, 2, 3, 4, 5, 6, 7], d.years)}</label>
          <label>New money a year ($M)<input type="number" step="0.25" min="0" data-fo-d="apy" value="${(d.apy / 1e6).toFixed(2)}"></label>
          <label>Guaranteed (of the total)<input type="range" min="0" max="100" step="5" data-fo-d="gtd" value="${Math.round(d.gtd * 100)}"><b>${foPct(d.gtd)}</b></label>
          <label>Signing bonus (part of it)<input type="range" min="0" max="${Math.round(d.gtd * 100)}" step="5" data-fo-d="bonus" value="${Math.round(Math.min(d.bonus, d.gtd) * 100)}"><b>${foPct(Math.min(d.bonus, d.gtd))}</b></label>
          ${t.voids_ok ? `<label>Void years${stMenu('data-fo-d="void_years"', [0, 1, 2, 3, 4], d.void_years)}</label>` : ""}
          <label>Shape${stMenu('data-fo-d="ramp"', [[0, "Even"], [0.06, "Rising (6% a year)"], [0.15, "Back-loaded (15%)"], [0.25, "Steeply back-loaded (25%)"]], (v) => Math.abs(v - d.ramp) < 0.001)}</label>
          <label>Incentives a year ($M)<input type="number" step="0.25" min="0" data-fo-d="incentives" value="${(d.incentives / 1e6).toFixed(2)}"></label>
          <label class="fo-check" title="${t.kind === "Extension" ? "Real extensions turn most of this year's salary into bonus, so the cap spreads it over the new deal" : "Real deals keep year one low: a big bonus and a base near the minimum"}"><input type="checkbox" data-fo-d="low_first" ${d.low_first ? "checked" : ""}> ${t.kind === "Extension" ? "This year's salary into bonus, down to the minimum" : "Year one's base at the minimum"}</label>
          ${t.kind === "Extension" && t.option_ok && d.years >= 2 ? `<label class="fo-check" title="Next year's salary is paid as a bonus when that league year opens, so the cap spreads it over the rest of the deal. Later years count more. If you trade him first, his new club pays it"><input type="checkbox" data-fo-d="option_bonus" ${d.option_bonus ? "checked" : ""}> Option bonus next year, his salary down to the minimum</label>` : ""}
          <label class="fo-check"><input type="checkbox" data-fo-d="no_trade" ${d.no_trade ? "checked" : ""}> No-trade clause</label>
          <label class="fo-check"><input type="checkbox" data-fo-d="start" ${d.start ? "checked" : ""}> Promise him a starting job</label>
        </div>
        ${pv ? `<div class="st-tiles"><div><b>${foM(pv.total)}</b><small>total</small></div><div><b>${foM(pv.guaranteed)}</b><small>guaranteed</small></div><div><b>${foM(pv.bonus)}</b><small>signing bonus</small></div><div><b>${foM(pv.first_cash)}</b><small>cash in year one</small></div></div>
        ${stTable("", `<tr><th class="l">Year</th><th>Base</th><th>Bonus</th><th>Roster etc.</th><th>Cap number</th><th>Of cap</th><th>Guaranteed</th><th title="Your cap room once this deal is on the books">Room after</th></tr>`, yearsRows)}
        ${pv.over ? `<div class="fo-warn">Year one is ${foM(pv.over)} over your cap room. A bigger signing bonus, a back-loaded shape${t.voids_ok ? " or void years" : ""} lower it; so does clearing room on the cap sheet.</div>` : ""}` : ""}
        <div class="st-actions">${live ? foBtn("offer", "Make the offer", { id: t.id }, "primary") : ""} ${ask ? foBtn("meet", "Write in his ask", { id: t.id }) : ""} ${t.can_visit ? foBtn("visit", "Bring him in for a visit", { id: t.id }) : ""} ${t.pay_cut && !t.pay_cut.why ? foBtn("paycut", "Ask for a pay cut", { id: t.id, name: t.name }) : ""} ${aiCallBtn(t, t.agent ? "Call his agent" : "Call him")}</div>
        ${t.pay_cut && t.pay_cut.why ? `<small class="sub">No pay cut to ask for: ${esc(t.pay_cut.why)}</small>` : ""}
        <small class="sub">Minimum for his seasons ${foM(t.minimum)} · cap ${foM(t.cap)} · your room ${foM(t.room)} this year, ${foM(t.room_next)} next.</small>
      </div>
      <div style="display:grid;gap:18px">
        ${aiSayBox(t, "fo:" + t.id, { wrap: "panel", hand: true, preset: { cmd: "fo_say", args: { desk: "contract", id: t.id }, limit: 400 }, words: { title: t.agent ? "Say it to his agent" : "Say it to him", ph: `Type your offer and your reasons. It goes on a call, where ${pronoun(t.agent).he} answers.`, foot: "The boxes on the left still work.", btn: "Call and say it" } })}
        <div class="panel"><h2>What you know <small title="Your own attribute: each point signs a man for 2% less">${linkTo("coachdev", {}, `Your Negotiation ${t.negotiating}/20`)}</small></h2>
          <div class="kv"><dt>His market</dt><dd>${foM(t.market[0])} to ${foM(t.market[1])} a year <small class="sub">· your cap manager's read</small></dd>
          ${ask ? `<dt>His agent asks</dt><dd><b>${ask.years} ${ask.years === 1 ? "yr" : "yrs"}, ${foM(ask.apy)} a year</b>, ${foPct(ask.gtd)} guaranteed${ask.start ? ", a starting job" : ""}</dd>` : ""}
          ${t.talk ? `<dt>The talks</dt><dd>${foTalkChip(t.talk)} <span class="fo-patience" title="How much patience his side has left"><i style="width:${Math.round(t.talk.patience * 100)}%"></i></span></dd>` : ""}
          <dt>What he wants</dt><dd>${t.wants ? esc(t.wants) : '<span class="muted">A visit, or a few rounds of talks, would tell you.</span>'}</dd></div>${cdOnHim(t.archetype, t.id)}</div>
        <div class="panel"><h2>His agent</h2>${ag ? `<div class="kv"><dt>Agent</dt><dd><b>${esc(ag.name)}</b>, ${esc(ag.agency)}</dd><dt>Agency</dt><dd>${esc(ag.size)}, ${ag.clients} client${ag.clients === 1 ? "" : "s"}</dd><dt>With your club</dt><dd>${esc(ag.history)}</dd></div>` : '<div class="sub">He represents himself.</div>'}</div>
        <div class="panel"><h2>The talks</h2><div class="fo-lines">${lines}</div></div>
      </div>
    </div>
  </div>`;
};

// ---------- Free agency ----------
screens.fo_market = async () => {
  const f = keep("fomarket", { pos: "", street: false, mine: false });
  const x = await api("fo_free_agents", { pos: f.pos || undefined, street: f.street });
  let rows = x.rows;
  if (f.mine) rows = rows.filter((r) => r.talk);
  const status = (r) => {
    if (r.agreed) {
      const a = r.agreed;
      const tip = a.verbal ? `A verbal agreement from the negotiating window: he signs when the league year opens unless a clearly better offer sways him.` : `He likes this offer and decides by ${a.until}. A clearly better one can still sway him.`;
      const who = a.mine ? "you" : a.team.name;
      return `<span class="st-pill ${a.mine ? "good" : ""}" title="${esc(tip)}">${a.verbal ? `Verbal: ${esc(who)}` : `Leaning to ${esc(who)}`}</span>${a.verbal ? "" : ` <small class="muted">by ${esc(a.by)}</small>`}`;
    }
    if (r.kind === "OfferSheet") return `<span class="st-pill">Restricted (${esc(r.rfa || "")})</span>`;
    if (!r.kind) return `<span class="muted" title="Released: he is free now, and his market opens with every other club's on ${esc(x.league_year)}">Released · talks from ${esc(x.league_year_short)}</span>`;
    if (r.kind === "ReSign") return '<span class="muted">Yours until the league year</span>';
    return '<span class="muted">No deal yet</span>';
  };
  const cols = [
    { k: "name", t: "Player", l: true, f: (r) => `${playerLink(r.id, r.name)}${r.visited ? ' <span class="st-pill" title="He visited your building">Visited</span>' : ""}` },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "accrued", t: "Seasons" },
    { k: "ovr", t: "Rating", tip: "The league's public read", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "former", t: "Last club", l: true, div: true, v: (r) => (r.former ? r.former.name : ""), f: (r) => (r.former ? teamLink(r.former) : '<span class="muted">-</span>') },
    { k: "market", t: "His market", v: (r) => r.market[0], f: (r) => `${foM(r.market[0])}-${foM(r.market[1])}` },
    { k: "status", t: "Market", l: true, v: (r) => (r.agreed ? 1 : 0), f: status },
    { k: "talk", t: "Your talks", l: true, div: true, v: (r) => (r.talk ? 1 : 0), f: (r) => foTalkChip(r.talk) },
    { k: "act", t: "", f: (r) => `${r.can_visit ? foBtn("visit", "Bring him in", { id: r.id }) + " " : ""}${r.kind ? foBtn("talk", r.talk ? "Talks" : "Make an offer", { id: r.id }, r.talk ? "glass" : "primary") : ""}` },
  ];
  const posSeg = stSwitch('aria-label="Position"', [["", "All"], ...x.positions], f.pos || "", { act: "fo", fo: "mpos" });
  return `<div class="film"><div class="pad fo">
    ${foHead(x.team, "Free agency", `<b>${esc(x.phase)}.</b> The negotiating window opens ${esc(x.opens)}; the league year ${esc(x.league_year)}. Your offers sit beside every other club's, and each player takes the one that fits what he wants. Room ${foM(x.room)} · roster ${x.roster} of ${x.limit}.`, foOwner("free_agency", x.owner))}
    <div class="filters">${posSeg}${stToggle('data-act="fo" data-fo="mstreet"', f.street, "Include the street")}${stToggle('data-act="fo" data-fo="mmine"', f.mine, "Your talks only")}</div>
    ${table("fo_market", cols, rows, { sort: "market", empty: "Nobody on the market fits.", none: stFiltered("fo_market", "Nobody on the market matches.", [f.pos && esc((x.positions.find((p) => p[0] === f.pos) || [f.pos, f.pos])[1]), f.mine && "Your talks only"], () => Object.assign(f, { pos: "", mine: false })) })}
  </div></div>`;
};

// ---------- Trades (NFL-003): two club boards side by side ----------
// Your club on the left, theirs on the right, each with its cap, what goes
// from it, its draft picks and its players; the tray under both. Both cap
// panels and the stop under them come from one reader (`fo_trade_books`),
// the one the league's rules read, this year and next.
function foTrade() {
  const tr = keep("fotrade", { team: null, give: [], givePicks: [], get: [], getPicks: [], cond: null, answer: null, request: null });
  tr.tab ||= "build";
  tr.yr ||= { give: null, get: null };
  tr.q ||= { give: "", get: "" };
  tr.pos ||= { give: "", get: "" };
  return tr;
}
function foRequestStatus(s) {
  if (s.closing) return "Trade agreed · closing";
  const offers = `${s.offers} offer${s.offers === 1 ? "" : "s"}`;
  if (s.waiting) return s.replies_at ? `Replies due ${s.replies_at}` : `${offers} · ${s.waiting} pending`;
  return s.offers ? `${offers} to review` : "No offers left";
}

// The league request is independent of the two clubs' manual trade package.
function foRequest(x, tr, give) {
  const open = x.finder.map((f) => `<div class="panel fo-request">
    <div><h2>Trade proposals for ${playerLink(f.id, f.name)}</h2><div class="sub">${esc(foRequestStatus(f))}</div></div>
    ${foBtn("shop", f.closing ? "View closing" : "Review proposals", { id: f.id }, "primary")}</div>`).join("");
  // A man with a request open has his own panel above.
  const why = (r) => (x.finder.some((f) => f.id === r.id) ? "Already on the trade finder" : r.unavailable);
  const choice = tr.request ?? (give.length === 1 ? give[0].id : null);
  const player = x.roster.find((r) => r.id === choice && !why(r));
  const options = x.roster.map((r) => [r.id, `${r.pos} · ${r.name}`, { off: !!why(r), tip: why(r) }]);
  const menu = stMenu('data-fo-request aria-label="Player to shop"', [["", "Choose a player…"], ...options], player?.id ?? "");
  return `${open}<div class="panel fo-request">
    <div><h2>Trade finder</h2><div class="sub">Ask all ${x.teams.length} clubs for players, picks or both. ${x.reply_time ? `Replies by ${esc(x.reply_time)}.` : "Clubs answer immediately today."} Buyers can discuss an extension. Going public costs player trust.</div></div>
    <div class="st-actions">${menu}
      ${player ? foBtn("shop", "Set terms", { id: player.id }) : foBtn("finder", "Browse roster")}
      ${tfBtn("league", "Request proposals", { id: player?.id ?? "" }, "primary", !player)}
    </div></div>`;
}
const foPickKey = (p) => `${p.year}:${p.round}:${p.orig}:${p.comp ? 1 : 0}`;
const foUp = (t) => String(t || "").replace(/^./, (c) => c.toUpperCase());
const foPickOf = (k) => { const [year, round, orig, comp] = k.split(":").map(Number); return { year, round, orig, comp: comp === 1 }; };
// A pick a condition can sit on: after round one, in a later draft than the season the trade counts for (`deals::check`).
const foCondPick = (k) => { const p = foPickOf(k), yr = foBooksLast?.[0]?.counts; return p.round > 1 && (!yr || p.year > yr); };
// The package as the game reads it, for its books, the GM's answer and the trade.
function foTradeArgs(tr) {
  return {
    team: tr.team, give_players: tr.give, get_players: tr.get,
    give_picks: tr.givePicks.map(foPickOf), get_picks: tr.getPicks.map(foPickOf),
    conditional: tr.cond && tr.cond.pick && tr.cond.player ? { ...foPickOf(tr.cond.pick), kind: tr.cond.kind, n: tr.cond.n || 8, player: tr.cond.player } : null,
  };
}
const foMs = (v) => (v == null ? "-" : Math.abs(v) < 500 ? "$0" : money(v, { sign: true }));
const foRead = (r) => (r && r.ovr ? esc(rpair(r.ovr)) : '<span class="fo-ttag blue" title="Nobody on your staff has seen him">Not seen</span>');
function foTags(r) {
  return `${r.unavailable ? `<span class="fo-ttag bad" title="${esc(r.unavailable)}">${r.out ? "Hurt" : "Not now"}</span>` : ""}${r.no_trade ? '<span class="fo-ttag" title="No-trade clause: he must waive it to be traded">NTC</span>' : ""}${r.block ? '<span class="fo-ttag gold" title="On your trading block">Block</span>' : ""}`;
}
// Both clubs' books, the last ones read, for the breakdown.
let foBooksLast = null;

// The cap head: what counts against what, the three figures and next year's line.
function foCap(b) {
  if (!b) return "";
  const n = b.next;
  const cls = (v) => (v > 500 ? " up" : v < -500 ? " neg" : "");
  const limit = b.capped
    ? `<b>${foM(b.committed)}</b> counting of <b>${foM(b.limit)}</b><div class="fo-bar"><i style="width:${b.limit > 0 ? Math.min(100, (b.committed / b.limit) * 100).toFixed(1) : 0}%"></i></div>`
    : `<b>${foM(b.committed)}</b> paid in ${b.year}<br>No salary cap this year`;
  const figs = b.capped
    ? [["Cap room now", b.room_after + b.change, ""], ["Room change", -b.change, "sign"], ["After trade", b.room_after, ""]]
    : [["Payroll now", b.committed, ""], ["Change", b.change, "sign"], ["After trade", b.committed_after, ""]];
  const fig = figs.map(([l, v, s]) => `<span><span class="st-label">${l}</span><b class="${s ? cls(b.capped ? v : 0) : v < -500 ? " neg" : ""}">${s ? foMs(v) : foM(v)}</b></span>`).join("");
  const nowN = n.room_after + n.change;
  const note = b.lifted ? '<span class="fo-ttag blue">Cap off · sandbox</span>' : !b.capped ? "<span>The league stops no trade this year.</span>" : "";
  return `<div class="fo-tlimit">${limit}</div>`
    + `<button class="fo-tfig" data-act="fo" data-fo="tbooks" title="The cap breakdown, both clubs, this year and next">${fig}<i aria-hidden="true">›</i></button>`
    + `<div class="fo-tnext"><span class="fo-tyr">${n.year}</span><span>Room <b>${foM(nowN)}</b></span><span>Change <b class="${cls(-n.change)}">${foMs(-n.change)}</b></span><span>After <b class="${n.room_after < -500 ? "neg" : ""}">${foM(n.room_after)}</b></span>${note ? `<span class="fo-tfill"></span>${note}` : ""}</div>`;
}
// What goes from one club: one man in full, a pick or two as tickets, or chips.
function foStrip(side, players, picks, pts) {
  const x = (data) => `<button class="fo-tx" data-act="fo" data-fo="tdrop" data-side="${side}" ${data} aria-label="Take it out">×</button>`;
  let body;
  if (!players.length && !picks.length) body = '<div class="fo-tnone">Pick players or picks below</div>';
  else if (players.length === 1 && !picks.length) {
    const r = players[0];
    body = `<div class="fo-tward"><span class="fce-slot fce-card" data-face-id="${r.id}"></span><div><b>${playerLink(r.id, r.name)}</b><small>${esc(r.pos)} · ${r.age} · ${foRead(r)} · ${foM(r.hit)} cap hit${r.through ? ` · Through ${r.through}` : ""}</small></div>${x(`data-id="${r.id}"`)}</div>`;
  } else if (!players.length && picks.length <= 2) {
    body = picks.map((p) => `<div class="fo-tslot"><b>R${p.round}</b><span>${p.year} Draft${p.own ? "" : ` <small>${esc(p.from.name)}</small>`}${p.comp ? " <small>comp</small>" : ""}<small>${esc(p.place)} · ${p.points} pts</small></span>${x(`data-k="${foPickKey(p)}"`)}</div>`).join("");
  } else {
    body = players.map((r) => `<span class="fo-tchip"><span class="fce-slot fce-card" data-face-id="${r.id}"></span>${esc(r.name)}<small>${esc(r.pos)} · ${foM(r.hit)}</small>${x(`data-id="${r.id}"`)}</span>`).join("")
      + picks.map((p) => `<span class="fo-tchip" title="${esc(p.text)} · ${esc(p.place)}"><b>R${p.round}</b>${p.year} · ${p.points}${p.comp ? " · comp" : ""}${x(`data-k="${foPickKey(p)}"`)}</span>`).join("");
  }
  return `<div class="fo-tstrip${players.length + picks.length > 2 || (players.length && picks.length) ? " many" : ""}"><div class="fo-tside"><span class="st-label">${side === "give" ? "You give" : "You get"}</span><strong>${Math.round(pts)} pts</strong></div>${body}</div>`;
}
// A club's picks by draft, as tickets: its own mark, or the club it came from.
function foStubs(side, list, sel, tr) {
  const years = [...new Set(list.map((p) => p.year))].sort((a, b) => a - b);
  if (!years.length) return `<div class="fo-tdraft"><div class="fo-tline"><h3>Draft picks</h3></div><span class="muted">No picks to trade.</span></div>`;
  const y = years.includes(tr.yr[side]) ? tr.yr[side] : years[0];
  const row = list.filter((p) => p.year === y).sort((a, b) => a.round - b.round || a.comp - b.comp);
  const stubs = row.map((p) => {
    const k = foPickKey(p);
    const on = sel.includes(k);
    return `<button class="fo-tstub${on ? " on" : ""}" data-act="fo" data-fo="tpick" data-side="${side}" data-k="${k}" aria-pressed="${on}" title="${esc(p.text)} · ${esc(p.place)} · ${p.points} point${p.points === 1 ? "" : "s"} on your chart">${mark(p.from, 22)}<b>R${p.round}</b><small>${p.comp ? '<i>Comp</i> ' : ""}${foFalls(p)}</small><small>${p.points} pts</small></button>`;
  }).join("");
  const count = years.map((yy) => [yy, `${yy}`, { badge: sel.filter((k) => k.startsWith(`${yy}:`)).length || "" }]);
  return `<div class="fo-tdraft"><div class="fo-tline"><h3>Draft picks</h3>${stSwitch('class="small" aria-label="Draft"', count, y, (v) => `data-act="fo" data-fo="tyear" data-side="${side}" data-y="${v}"`)}</div><div class="fo-tstubs" style="--fo-n:${Math.max(4, Math.min(row.length, 8))}">${stubs}</div></div>`;
}
// A club's players as cards, filtered by name and position where you are.
function foCards(side, rows, sel, tr) {
  const pos = [...new Set(rows.map((r) => r.pos))].sort();
  const list = rows.slice().sort((a, b) => b.points - a.points || mid(b.ovr) - mid(a.ovr));
  const q = (tr.q[side] || "").toLowerCase();
  const cards = list.map((r) => {
    const on = sel.includes(r.id);
    const hide = (q && !r.name.toLowerCase().includes(q)) || (tr.pos[side] && r.pos !== tr.pos[side]);
    return `<div class="fo-tcard${on ? " on" : ""}${r.unavailable && !on ? " off" : ""}" data-act="fo" data-fo="tpl" data-side="${side}" data-id="${r.id}" data-n="${esc(r.name.toLowerCase())}" data-pos="${esc(r.pos)}"${r.unavailable ? ` data-off="${esc(r.unavailable)}" title="${esc(r.unavailable)}"` : ""}${hide ? " hidden" : ""}>
      <span class="fce-slot fce-card" data-face-id="${r.id}"></span>
      <div><b>${playerLink(r.id, r.name)}</b><small>${esc(r.pos)} · ${r.age} · ${foRead(r)}${foTags(r)}<em>${foM(r.hit)} · ${r.points} pts</em></small></div>
      <span class="fo-tplus" aria-hidden="true">${on ? "✓" : "+"}</span></div>`;
  }).join("");
  return `<div class="fo-tplayers"><div class="fo-tline"><h3>Players</h3><input class="fo-tsearch" type="search" placeholder="Search players" aria-label="Search players" data-fo-q="${side}" value="${esc(tr.q[side] || "")}">${stMenu(`data-fo-pos="${side}" aria-label="Position"`, [["", "All positions"], ...pos.map((p) => [p, p])], tr.pos[side] || "")}</div>
    <div class="fo-tgrid">${cards || stEmpty("", "Nobody to trade.", "A man on injured reserve or out of contract can't be traded.")}</div></div>`;
}
function foBoard(side, team, sub, books, rows, picks, sel, selPicks, tr, pts, name) {
  const c = (team && team.colors) || ["#555", "#333"];
  return `<section class="panel fo-tboard" style="--fo-tm:${esc(c[0])}">
    <div class="fo-tclub"><div class="fo-tname">${mark(team, 40)}<div>${name || `<h2>${esc(team.name)}</h2>`}<small>${sub}</small></div></div>${foCap(books)}</div>
    ${foStrip(side, rows.filter((r) => sel.includes(r.id)), picks.filter((p) => selPicks.includes(foPickKey(p))), pts)}
    ${foStubs(side, picks, selPicks, tr)}
    ${foCards(side, rows, sel, tr)}
  </section>`;
}
// The GM's answer above the tray: a yes, a counter with the pick he wants, or a no.
function foAnswer(ans, other, later) {
  if (!ans) return "";
  const kind = ans.accept ? "yes" : ans.counter ? "counter" : "no";
  const gm = other ? `${esc(other.team.gm)}, ${esc(other.team.name)} GM · ` : "";
  const act = ans.accept ? foBtn("tpropose", later ? "Agree the trade" : "Make the trade", {}, "primary")
    : ans.counter ? `${ans.counter.map(foPick).join(" ")} ${foBtn("taddcounter", "Add it", {}, "primary")}` : "";
  return `<div class="fo-tans ${kind}">${other ? mark(other.team, 34) : ""}<div><q>${esc(ans.text)}</q><small>${gm}Your chart: you give ${ans.points[0]}, you get ${ans.points[1]}.</small></div><span class="fo-tfill"></span>${act}</div>`;
}
// A condition on one of your picks: it moves up a round on what a man you get does.
function foCondRow(tr, x, getP) {
  if (!tr.cond) return "";
  const picks = x.picks.filter((p) => tr.givePicks.includes(foPickKey(p)) && foCondPick(foPickKey(p)));
  const kinds = [["games", "plays in"], ["starts", "starts"], ["pro_bowl", "makes the Pro Bowl"], ["snaps", "plays"]];
  const n = tr.cond.kind === "pro_bowl" ? "" : `<input type="number" min="1" max="${tr.cond.kind === "snaps" ? 100 : 17}" data-fo-cond="n" value="${tr.cond.n || 8}" aria-label="How many"> ${tr.cond.kind === "snaps" ? "% of the snaps" : "games"}`;
  return `<div class="panel fo-tcond"><b>Condition</b>${stMenu('data-fo-cond="pick" aria-label="The pick"', picks.map((p) => [foPickKey(p), foUp(p.text)]), tr.cond.pick)} moves up a round if ${stMenu('data-fo-cond="player" aria-label="Who"', getP.map((r) => [r.id, r.name]), tr.cond.player)} ${stMenu('data-fo-cond="kind" aria-label="On what"', kinds, tr.cond.kind)} ${n}<span class="fo-tfill"></span><button class="fo-tquiet" data-act="fo" data-fo="tuncond">Remove condition</button></div>`;
}
function foTray(x, tr, other, givePts, getPts, stop, giveP, getP) {
  const empty = !(tr.give.length || tr.givePicks.length) || !(tr.get.length || tr.getPicks.length);
  const why = empty ? "Put something on each side first." : "";
  // A trade that waits can go over your cap: you have until then to make room.
  const over = x.later && !stop && !empty ? foBooksLast?.[0]?.over : 0;
  const canCond = tr.givePicks.some(foCondPick) && getP.length;
  // Their call for a man you're giving is still open: what it offered, beside what you ask.
  const call = (x.calls || []).find((c) => !c.answered && c.team.ref.id === tr.team && c.player && tr.give.includes(c.player.id));
  const offered = call ? call.picks.reduce((a, p) => a + p.points, 0) : 0;
  const called = !call ? "" : Math.round(getPts) < offered ? `<span class="fo-tstop warn">Less than their call offered (${offered} pts)</span>` : `<span class="muted">Their call offered ${offered} pts</span>`;
  const dis = (w) => (w ? ` disabled title="${esc(w)}"` : "");
  return `<div class="panel fo-ttray"><div class="fo-tbal"><span class="st-label">Your chart</span><b>${Math.round(givePts)} given</b><span aria-hidden="true">⇄</span><b>${Math.round(getPts)} received</b></div>
    <button class="fo-tquiet fo-tsep" data-act="fo" data-fo="tbooks">Cap breakdown</button>
    ${called}${stop ? `<span class="fo-tstop">${esc(stop)}</span>` : ""}${over ? `<span class="fo-tstop warn">${foM(over)} over your ${foBooksLast[0].counts} cap. Make room by ${esc(x.later.short)}.</span>` : ""}<span class="fo-tfill"></span>
    ${tr.cond ? "" : `<button class="fo-tquiet" data-act="fo" data-fo="tcond"${dis(canCond ? "" : "Give a pick after round one in a later draft, and get a player first.")}>+ Set condition</button>`}
    <button class="fo-tquiet" data-act="fo" data-fo="tclear">Clear</button>
    ${other ? aiCallBtn(other, "Call their GM", tr.get.length ? { id: tr.get[0] } : {}) : ""}
    <button class="st-btn small glass" data-act="fo" data-fo="teval"${dis(why)}>Ask their GM</button>
    <button class="st-btn small primary" data-act="fo" data-fo="tpropose"${dis(why || stop)}>${x.later ? "Agree the trade" : "Make the trade"}</button></div>`;
}
// Calls: other clubs' offers for your men, waiting and answered.
function foCalls(x) {
  const gmOf = (t) => (x.teams.find((o) => o.ref.id === t.ref.id) || {}).gm;
  const card = (c) => {
    const p = c.player;
    return `<div class="fo-tcall${c.answered ? " done" : ""}">${mark(c.team, 40)}<div><b>${teamLink(c.team)}</b><small>${gmOf(c.team) ? `GM ${esc(gmOf(c.team))} · ` : ""}${c.answered ? `called ${esc(c.date)}, answered` : `answer by ${esc(c.until)}`}</small></div>
      <div class="fo-tfor">${p ? `<span class="fce-slot fce-card" data-face-id="${p.id}"></span><div><b>${playerLink(p.id, p.name)}</b><small>${esc(p.pos)} · ${p.age} · ${foRead(p)}</small></div>` : ""}<span class="fo-tfill"></span><span class="fo-picks">${c.picks.map(foPick).join("")}</span></div>
      <div class="st-actions">${c.answered ? "" : `${foBtn("call", "Accept", { k: c.k, yes: 1 }, "primary")}${p ? foBtn("tcounter", "Counter", { team: c.team.ref.id, id: p.id, picks: c.picks.map(foPickKey).join(",") }) : ""}<button class="fo-tquiet" data-act="fo" data-fo="call" data-k="${c.k}" data-yes="0">Turn down</button>`}</div></div>`;
  };
  const wait = x.calls.filter((c) => !c.answered), done = x.calls.filter((c) => c.answered);
  return `<div class="fo-tlist"><div class="fo-tline"><h2>Calls waiting</h2><small class="muted">Clubs that want one of your players. Counter opens Build a trade with their offer in it. An unanswered call lapses on its date.</small></div>
    ${wait.map(card).join("") || stEmpty("", "No calls waiting.", "Clubs call during their own trade windows. Putting a man on the block brings more calls.")}
    ${done.length ? `<div class="fo-tline"><h3>Answered</h3></div>${done.map(card).join("")}` : ""}</div>`;
}
// Trades agreed for the new league year: yours, with the way out of them, then the league's.
function foAgreed(x) {
  const side = (label, s) => `<div class="fo-tdeal"><span class="st-label">${label}</span>${s.players.map((p) => `<span class="fo-tchip"><span class="fce-slot fce-card" data-face-id="${p.id}"></span>${playerLink(p.id, p.name)}<small>${esc(p.pos)} · ${p.age}</small></span>`).join("")}${s.picks.map(foPick).join("")}${s.players.length + s.picks.length ? "" : '<span class="muted">Nothing</span>'}</div>`;
  const terms = (h) => (h.terms.length ? `<small>${h.terms.map((t) => `${esc(t)}.`).join(" ")}</small>` : "");
  const mine = x.agreed.mine.map((h) => `<div class="fo-tcall">${mark(h.team, 40)}<div><b>${teamLink(h.team)}</b><small>GM ${esc(h.gm)} · agreed ${esc(h.date)}</small>${terms(h)}</div>
      <div class="fo-tdeals">${side("You give", h.give)}${side("You get", h.get)}</div>
      <div class="st-actions">${foBtn("tbackout", "Back out", { id: h.id })}</div>
      ${h.finding ? `<span class="fo-tstop warn">Your doctors found something on ${esc(h.finding)}. You can walk away and nobody holds it against you.</span>` : ""}</div>`).join("");
  const league = x.agreed.league.map((h) => `<div class="fo-tcall">${mark(h.from, 40)}<div><b>${teamLink(h.from)} and ${teamLink(h.team)}</b><small>agreed ${esc(h.date)}</small>${terms(h)}</div>
      <div class="fo-tdeals">${side(`${esc(h.from.name)} give`, h.give)}${side(`${esc(h.team.name)} give`, h.get)}</div><span></span></div>`).join("");
  const when = x.later ? `Official ${x.later.days === 0 ? "today at 4 PM ET" : `on ${esc(x.later.date)}`}.` : "";
  return `<div class="fo-tlist"><div class="fo-tline"><h2>Your agreed trades</h2><small class="muted">${when} Until then either club can back out, and a trade is off if a player gets hurt or a club can't fit it under the cap.</small></div>
    ${x.agreed.short ? `<div class="panel fo-tbanner"><b>You are ${foM(x.agreed.short)} over your ${x.later ? x.later.year : ""} cap with these on the books.</b><small>Make room before they become official, or the league turns them down in the order you agreed them. </small><a class="st-btn small glass" data-go="fo_cap">Open the cap sheet</a></div>` : ""}
    ${mine || stEmpty("", "Nothing agreed yet.", "Build a trade, answer a call or shop a player. What you agree waits here.")}
    <div class="fo-tline"><h2>Around the league</h2></div>
    ${league || stEmpty("", "No other club has agreed a trade.", "Most are agreed in the two weeks before the new league year.")}</div>`;
}
function foBlock(x, tr, giveP) {
  const rows = x.block.map((r) => `<div class="fo-tcard flat"><span class="fce-slot fce-card" data-face-id="${r.id}"></span><div><b>${playerLink(r.id, r.name)}</b><small>${esc(r.pos)} · ${r.age} · ${foRead(r)}</small></div><span class="st-actions">${foBtn("shop", "Shop him", { id: r.id, name: r.name })}<button class="fo-tquiet" data-act="fo" data-fo="block" data-id="${r.id}" data-on="0">Take off</button></span></div>`).join("");
  return `<div class="fo-ttwo"><div class="fo-tlist">${foRequest(x, tr, giveP)}</div>
    <div class="panel fo-tlist"><div class="fo-tline"><h2>On the block</h2><small class="muted">Buyers in each window treat them as available</small></div>
      ${rows || stEmpty("", "Nobody on the block.", "Put a player on the block below.")}
      ${stMenu('data-fo-blockadd aria-label="Put a player on the block"', [["", "Put a player on the block…"], ...x.roster.filter((r) => !r.block).map((r) => [r.id, `${r.pos} ${r.name}`, { off: !!r.unavailable, tip: r.unavailable }])])}</div></div>`;
}
function foHistory(x) {
  const made = x.made.map((m) => `<div class="fo-thist"><span>${esc(m.date)}</span><span>${esc(m.text)}</span></div>`).join("");
  const conds = x.conditionals.map((c) => `<div class="fo-tconds">${foPick(c.pick)}<div><b>${esc(foUp(c.pick.text))}</b><small>${esc(c.cond)}${c.player ? ` (${esc(c.player)})` : ""}</small></div><span class="fo-ttag${c.from_me ? "" : " gold"}">${c.from_me ? "Yours" : "Theirs"}</span></div>`).join("");
  return `<div class="fo-ttwo"><div class="panel fo-tlist"><h2>Trades you made</h2>${made || stEmpty("", "No trades yet.", "Trades your club makes, by you or your staff, are written here.")}</div>
    <div class="panel fo-tlist"><h2>Conditional picks on the books</h2>${conds || stEmpty("", "None on the books.", "A pick with a condition shows here until it is settled after the season.")}${conds ? '<small class="muted">Settled after the season. A met condition moves the pick up a round.</small>' : ""}</div></div>`;
}
// The cap breakdown: both clubs, this year and next, from the same books.
function foBreakdown() {
  const bs = foBooksLast;
  if (!bs) return;
  const line = (a, b, cls = "") => `<div class="fo-tmoney ${cls}"><span>${a}</span><b>${b}</b></div>`;
  const agreed = (y) => (Math.abs(y.agreed) > 500 ? line("Trades and signings already agreed", foMs(y.agreed), "sub") : "");
  const club = (b) => {
    const n = b.next;
    const kept = b.kept_paid + b.kept_bonus;
    const off = b.change - b.taken_on - kept;
    const now = b.capped
      ? `${line(b.carryover > 500 ? `Cap, with ${foM(b.carryover)} carried over` : "Cap", foM(b.limit))}${line("Counting today", foM(b.committed))}${line("Room now", foM(b.room))}${agreed(b)}`
      : `${line("Paid this year so far and to come", foM(b.committed))}`;
    const moves = `${b.taken_on > 500 ? line("Coming in: pay still to come", foMs(b.taken_on), "sub") : ""}${b.kept_paid > 500 ? line("Going out: already paid them", foMs(b.kept_paid), "sub") : ""}${b.kept_bonus > 500 ? line("Going out: their bonus, kept", foMs(b.kept_bonus), "sub") : ""}${Math.abs(off) > 500 ? line("Off your count (men going out, the top 51)", foMs(off), "sub") : ""}`;
    const after = b.capped ? `${line("Counting after the trade", foM(b.committed_after))}${line("Room after the trade", foM(b.room_after), "total")}` : line("Paid after the trade", foM(b.committed_after), "total");
    return `<div class="fo-tbreak"><div class="fo-tname">${mark(b.team, 30)}<h3>${esc(b.team.name)}</h3>${b.lifted ? '<span class="fo-ttag blue">Cap off · sandbox</span>' : ""}</div>
      <h4>${b.year} league year</h4>${now}${moves}${after}
      <h4>${n.year} league year</h4>${line(n.carryover > 500 ? `Projected cap, with ${foM(n.carryover)} carried over` : "Projected cap", foM(n.limit))}${line("Counting today", foM(n.committed))}${agreed(n)}${Math.abs(n.change) > 500 ? line("The trade", foMs(n.change), "sub") : ""}${n.kept_bonus > 500 ? line("Of it, bonus kept for men going out", foM(n.kept_bonus), "sub") : ""}${line("Room after the trade", foM(n.room_after), "total")}</div>`;
  };
  const o = document.createElement("div");
  o.className = "overlay";
  o.innerHTML = `<div class="box fo-tsheet" role="dialog" aria-modal="true" aria-label="Cap breakdown"><div class="fo-tline"><h2>Cap breakdown</h2><span class="fo-tfill"></span><button class="st-btn small glass" data-close>Close</button></div>
    <div class="fo-ttwo">${bs.map(club).join("")}</div>
    <p class="muted">The buyer takes on what is still to come of each man's pay; the seller keeps what it has paid him and what is left of his signing bonus. Before the first game only the 51 biggest cap hits count, so a man coming in can push another off the count. Next year's cap is the league's projection; the room a club has left when the regular season ends is added to it then. ${bs.some((b) => !b.capped) ? "In a year with no cap the league stops no trade." : ""}</p></div>`;
  document.body.appendChild(o);
  const keys = (ev) => { if (ev.key === "Escape") { ev.preventDefault(); end(); } };
  const end = () => { o.remove(); document.removeEventListener("keydown", keys, true); };
  document.addEventListener("keydown", keys, true);
  o.addEventListener("mousedown", (ev) => { if (ev.target === o) end(); });
  o.querySelector("[data-close]").addEventListener("click", end);
  o.querySelector("[data-close]").focus();
}
screens.fo_trades = async (a = {}) => {
  const x = await api("fo_trades");
  const tr = foTrade();
  // Opened on a club or a player (minor bug 71): "Trade for him", a club's
  // menu, the cap board's "Trade now". Read once, so later picks stand.
  if (a.team != null || a.get || a.give) {
    const t = a.team != null ? Number(a.team) : tr.team;
    // A player named here starts his own package: the last man's is not
    // carried over.
    if (a.get || a.give) Object.assign(tr, { give: [], givePicks: [], get: [], getPicks: [], cond: null, answer: null, request: null });
    else if (t !== tr.team) Object.assign(tr, { get: [], getPicks: [], cond: null, answer: null });
    tr.team = t;
    for (const id of a.get || []) if (!tr.get.includes(Number(id))) tr.get.push(Number(id));
    if (a.give) tr.request = null;
    for (const id of a.give || []) if (!tr.give.includes(Number(id))) tr.give.push(Number(id));
    tr.tab = "build";
    delete a.team; delete a.get; delete a.give;
  }
  if (a.tab) { tr.tab = a.tab; delete a.tab; }
  if (tr.team == null && x.teams.length) tr.team = x.teams[0].ref.id;
  const other = tr.team != null ? await api("fo_trade_team", { team: tr.team }) : null;
  // A man who has left the list since (injured reserve, a trade, a release)
  // comes out of the package you were building.
  tr.give = tr.give.filter((id) => x.roster.some((r) => r.id === id));
  if (other) tr.get = tr.get.filter((id) => other.rows.some((r) => r.id === id));
  tr.givePicks = tr.givePicks.filter((k) => x.picks.some((p) => foPickKey(p) === k));
  if (other) tr.getPicks = tr.getPicks.filter((k) => other.picks.some((p) => foPickKey(p) === k));
  const pts = (list, sel) => list.filter((p) => sel.includes(foPickKey(p))).reduce((s, p) => s + (p.points || 0), 0);
  const giveP = x.roster.filter((r) => tr.give.includes(r.id));
  const getP = other ? other.rows.filter((r) => tr.get.includes(r.id)) : [];
  const givePts = giveP.reduce((s, r) => s + r.points, 0) + pts(x.picks, tr.givePicks);
  const getPts = getP.reduce((s, r) => s + r.points, 0) + (other ? pts(other.picks, tr.getPicks) : 0);
  // Both clubs' cap with the package as it stands, and what stops it.
  let books = null;
  if (other) books = await api("fo_trade_books", foTradeArgs(tr)).catch(() => null);
  foBooksLast = books ? books.books : null;
  const both = (tr.give.length || tr.givePicks.length) && (tr.get.length || tr.getPicks.length);
  const stop = both && books ? books.stop : null;
  tr.later = x.later;
  const pending = x.agreed.mine.length;
  const agreed = x.later || pending ? [["agreed", "Agreed", { badge: pending || "" }]] : [];
  const tab = ["build", "calls", ...agreed.map((t) => t[0]), "block", "history"].includes(tr.tab) ? tr.tab : "build";
  const waiting = x.calls.filter((c) => !c.answered).length;
  setColors(x.team.colors);
  const head = `<div class="fo-thead"><div class="h1">Trades</div>${stTabs('aria-label="Trades"', [["build", "Build a trade"], ["calls", "Calls", { badge: waiting || "" }], ...agreed, ["block", "Trading block"], ["history", "History"]], tab, (v) => `data-act="fo" data-fo="ttab" data-t="${v}"`)}<span class="fo-tfill"></span>
    <small>${x.later ? `Official ${esc(x.later.short)}` : `Deadline ${esc(x.deadline)} · 4 PM ET`}</small>${foOwner("trades", x.owner)}<button class="fo-tquiet fo-tfind" data-act="fo" data-fo="finder">Trade finder ›</button></div>${gotoFor(S.route.screen, S.route.args)}`;
  let body = "";
  if (tab === "build") {
    const name = stMenu('data-fo-team aria-label="Trade with"', x.teams.map((t) => [t.ref.id, t.name]), tr.team);
    body = `${x.later ? `<div class="panel fo-tbanner"><b>A trade you agree now becomes official on ${esc(x.later.date)}.</b><small>That is the first day of the new league year. Until then either club can back out. It counts on the ${x.later.year} cap.</small></div>` : ""}
      <div class="fo-tpair">
        ${foBoard("give", x.team, "Your club · points on your chart", books && books.books[0], x.roster, x.picks, tr.give, tr.givePicks, tr, givePts)}
        ${other ? foBoard("get", other.team, `${esc(other.team.mode[0].toUpperCase() + other.team.mode.slice(1))} · GM ${esc(other.team.gm)}`, books && books.books[1], other.rows, other.picks, tr.get, tr.getPicks, tr, getPts, `<h2>${name}</h2>`) : ""}
      </div>
      <div class="fo-tbottom">${foAnswer(tr.answer, other, x.later)}${foCondRow(tr, x, getP)}${foTray(x, tr, other, givePts, getPts, stop, giveP, getP)}
      ${other ? aiSayBox(other.say ? { say: { ...other.say, args: { ...other.say.args, ...(tr.get.length ? { id: tr.get[0] } : {}) } } } : other, "fo-trade", { wrap: "panel", hand: true, preset: { cmd: "fo_say", args: { desk: "trade", club: tr.team }, limit: 400 }, words: { title: "Say it to their GM", ph: "Say what you want from their GM, and why. It goes on a call, where he answers.", foot: "The boards above still work.", btn: "Call and say it" } }) : ""}</div>`;
  } else if (tab === "calls") body = foCalls(x);
  else if (tab === "agreed") body = foAgreed(x);
  else if (tab === "block") body = foBlock(x, tr, giveP);
  else body = foHistory(x);
  return `<div class="film"><div class="pad fo fo-trades">${head}${body}</div></div>`;
};
// ---------- Roster moves: the cut, the 53, the squad, reserve, the wire ----------
// A button whose move isn't open for him today: greyed, with why.
const foOff = (text, why) => `<button class="st-btn small glass" disabled title="${esc(why)}">${esc(text)}</button>`;
// The 53 from the final cuts to the end of the season: every move lands
// today, with today's cost, and the game asks before each.
function foSeason53(x) {
  const c = (r) => r.cut || {};
  const cols = [
    { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name, "Contract") },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "class", t: "Exp", l: true, v: (r) => classRank(r.class) },
    { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "out", t: "Health", l: true, v: (r) => r.out, f: (r) => (r.out ? `<span class="dot bad"></span>Out ${r.out} wk` : '<span class="muted">Healthy</span>') },
    { k: "hit", t: "Cap hit", div: true, f: (r) => foM(r.hit) },
    { k: "dead", t: "Dead now", tip: "Dead money on this year's cap if you release him today", v: (r) => c(r).dead || 0, f: (r) => foM(c(r).dead) },
    { k: "next", t: "Next year", tip: "Dead money a release today leaves on next year's cap", v: (r) => c(r).next || 0, f: (r) => (c(r).next ? foM(c(r).next) : '<span class="muted">-</span>') },
    { k: "settle", t: "Settlement", tip: "What a hurt player is owed if you release him today: his pay for the weeks he is expected to miss", v: (r) => c(r).settle || 0, f: (r) => (c(r).settle ? foM(c(r).settle) : '<span class="muted">-</span>') },
    { k: "saves", t: "Saves", tip: "Cap room a release today frees this year, before a settlement", v: (r) => c(r).saves || 0, f: (r) => `<span class="${c(r).saves < 0 ? "neg" : "pos"}">${foM(c(r).saves)}</span>` },
    { k: "waivers", t: "Leaves by", l: true, div: true, tip: "Waivers: any club can claim him and his contract until 4 PM ET the next day. Free agent: he can sign anywhere at once.", v: (r) => (r.waivers ? "Waivers" : "Free agent"), f: (r) => (r.waivers ? "Waivers" : "Free agent") },
    { k: "act", t: "", l: true, f: (r) => `<span class="fo-rowacts">${foBtn("letgo", "Release", { id: r.id })}${r.squad.ok ? foBtn("tosquad", "To the squad", { id: r.id }) : foOff("To the squad", r.squad.t)}${r.ir.ok ? foBtn("irput", "Injured reserve", { id: r.id }) : r.out ? foOff("Injured reserve", r.ir.t) : ""}</span>` },
  ];
  const coming = x.coming.length ? `<p class="sub">On waivers, back to your squad if no club claims him: ${x.coming.map((r) => playerLink(r.id, r.name)).join(", ")}.</p>` : "";
  return `<p class="sub"><b>${x.rows.length} of ${x.limit}</b> on the 53 · ${x.squad} of ${x.squad_limit} on the squad · ${x.reserve.length} on injured reserve · cap room <b class="${x.room < 0 ? "neg" : ""}">${foM(x.room)}</b>. The final cuts are made: a move lands today, at the cost shown.${x.deadline ? ` Players with four seasons skip waivers until the trade deadline (${esc(x.deadline)}).` : " Since the trade deadline every player released goes through waivers."}${x.squad + x.coming.length >= x.squad_limit ? " Your squad is full: release a squad player before you send one down." : ""}</p>${coming}
    ${table("fo_53", cols, x.rows, { pin: 2, groupBy: (r) => r.pos, groups: [{ t: "", span: 6 }, { t: "Released today", span: 5, div: true }, { t: "Moves", span: 2, div: true }], empty: "Nobody on your roster." })}`;
}
// Your men on reserve: who can come back, and the returns you have left.
function foReserve(x) {
  const c = (r) => r.cut || {};
  const cols = [
    { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "age", t: "Age" },
    { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
    { k: "list", t: "List", l: true, tip: "PUP: the physically unable to perform list. Coming off it uses no return.", v: (r) => (r.pup ? "PUP" : "Injured reserve"), f: (r) => (r.pup ? "PUP" : "Injured reserve") },
    { k: "out", t: "Back in", l: true, v: (r) => (r.over ? 99 : r.out), f: (r) => (r.over ? '<span class="muted">Out for the season</span>' : r.out ? `${r.out} week${r.out === 1 ? "" : "s"}` : '<span class="st-pill good">Healed</span>') },
    { k: "hit", t: "Cap hit", div: true, f: (r) => foM(r.hit) },
    { k: "dead", t: "Dead if released", v: (r) => c(r).dead || 0, f: (r) => foM(c(r).dead) },
    { k: "settle", t: "Settlement", tip: "What a hurt player is owed if you release him today: his pay for the weeks he is expected to miss", v: (r) => c(r).settle || 0, f: (r) => (c(r).settle ? foM(c(r).settle) : '<span class="muted">-</span>') },
    { k: "act", t: "", l: true, div: true, f: (r) => `<span class="fo-rowacts">${r.back.ok ? foBtn("irback", "Bring him back", { id: r.id }, "primary") : foOff("Bring him back", r.back.t)}${foBtn("letgo", "Release", { id: r.id })}</span>` },
  ];
  return `<p class="sub">A player on injured reserve frees his spot on the 53 and still counts on the cap. ${x.returns ? `<b>${x.returns_left} of ${x.returns}</b> returns left this season · ` : ""}${x.rows.length} of ${x.limit} on the 53.</p>
    <div class="filters">${foOwner("injured_reserve", x.ir_owner)}</div>
    ${table("fo_ir", cols, x.reserve, { sort: "hit", empty: "Nobody on injured reserve." })}`;
}
screens.fo_moves = async () => {
  const tab = keep("fomoves", { t: "" });
  // The final cuts turn the page over: until then the cut to plan, from
  // then to the end of the season the roster you change by the day.
  const x53 = await api("fo_cutdown");
  const tabs = x53.season ? ["The 53", "Practice squad", "Injured reserve", "Waiver wire"] : ["Cut to 53", "Practice squad", "Waiver wire"];
  if (!tabs.includes(tab.t)) tab.t = tabs[0];
  let body = "";
  let team = x53.team;
  if (tab.t === "The 53") body = foSeason53(x53);
  else if (tab.t === "Injured reserve") body = foReserve(x53);
  else if (tab.t === "Cut to 53") {
    const x = x53;
    const final = (r) => r.plan || r.staff;
    const n = (k) => x.rows.filter((r) => final(r) === k).length;
    // The staff's call is a choice of its own, picked until you make one.
    const seg = (r) => stSwitch('class="small" aria-label="Cutdown plan"', [["", "Staff", { tip: "The staff's call" }], ["keep", "53"], ["squad", "Squad", r.squad_ok ? {} : { off: true, tip: "Too many seasons for the squad" }], ["release", "Cut"]], r.plan || "", (k) => `data-act="fo" data-fo="plan" data-id="${r.id}" data-cut="${k}"`);
    const cols = [
      { k: "rank", t: "#", tip: "Your staff's ranking from camp, the preseason tape and how he works every day", v: (r) => -r.rank, f: (r) => r.rank },
      { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
      { k: "pos", t: "Pos", l: true },
      { k: "age", t: "Age" },
      { k: "class", t: "Exp", l: true, v: (r) => classRank(r.class) },
      { k: "round", t: "Drafted", v: (r) => r.round || 99, f: (r) => (r.round ? esc(r.draft || "R" + r.round) : '<span class="muted">Undrafted</span>') },
      { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
      { k: "hit", t: "Cap hit", div: true, f: (r) => foM(r.hit) },
      { k: "dead", t: "Dead if cut", f: (r) => foM(r.dead) },
      { k: "staff", t: "Staff says", l: true, div: true, f: (r) => `<span class="st-pill ${r.staff === "keep" ? "good" : r.staff === "squad" ? "gold" : ""}"${r.staff_why ? ` title="${esc(r.staff_why)}"` : ""}>${{ keep: "53", squad: "Squad", release: "Cut" }[r.staff]}</span>` },
      { k: "plan", t: "Your call", l: true, v: (r) => r.plan || "", f: seg },
    ];
    body = `<p class="sub">Cutdown day is ${esc(x.date)}${x.in >= 0 ? ` (in ${x.in} day${x.in === 1 ? "" : "s"})` : ""}. Your call stands; every player you leave to the staff goes where their ranking puts him. <b>${n("keep")} of ${x.limit}</b> on the 53 · <b>${n("squad")} of ${x.squad_limit}</b> on the squad · ${n("release")} cut.</p>
      <div class="filters">${foOwner("cutdown", x.owner)}</div>
      ${table("fo_cut", cols, x.rows, { pin: 2, groupBy: (r) => r.pos, empty: "Nobody under contract for the season yet." })}`;
  } else if (tab.t === "Practice squad") {
    const x = await api("fo_squad");
    team = x.team;
    const sq = x.squad.map((r) => `<tr><td class="l">${playerLink(r.id, r.name)}</td><td class="l">${esc(r.pos)}</td><td>${r.age}</td><td>${range(r.ovr, null, { p: r.id, k: "ovr" })}</td><td>${r.elevations}</td><td>${x.protect ? `<label class="fo-check"><input type="checkbox" data-fo-protect="${r.id}" ${r.protected ? "checked" : ""}> Protect</label>` : ""}</td><td><span class="fo-rowacts">${foBtn("signup", "Sign to the 53", { id: r.id })}${foBtn("letgo", "Release", { id: r.id })}</span></td></tr>`).join("") || `<tr><td class="l" colspan="7">${stEmpty("", "Nobody on the squad.")}</td></tr>`;
    const st = x.street.map((r) => `<tr><td class="l">${playerLink(r.id, r.name)}</td><td class="l">${esc(r.pos)}</td><td>${r.age}</td><td>${range(r.ovr, null, { p: r.id, k: "ovr" })}</td><td class="l">${r.team ? teamLink(r.team) : '<span class="muted">Unsigned</span>'}</td><td>${x.open ? foBtn("signsquad", "Sign", { id: r.id }) : ""}</td></tr>`).join("");
    body = `<p class="sub">${x.squad.length} of ${x.limit} on the squad · roster ${x.roster} of ${x.roster_limit}. ${x.protect ? `Protect up to ${x.protect} a week: other clubs can sign the rest to their 53.` : ""} ${x.open ? "" : "Squads are formed at cutdown."}</p>
      <div class="filters">${foOwner("practice_squad", x.owner)}</div>
      <div class="grid2"><div class="panel"><h2>Your squad</h2>${stTable("", `<tr><th class="l">Player</th><th class="l">Pos</th><th>Age</th><th>Rating</th><th title="Game-day elevations this season">Elev.</th><th></th><th></th></tr>`, sq)}</div>
      <div class="panel"><h2>Eligible on the street <small>the league's read</small></h2>${stTable("", `<tr><th class="l">Player</th><th class="l">Pos</th><th>Age</th><th>Rating</th><th class="l"></th><th></th></tr>`, st)}</div></div>`;
  } else {
    const x = await api("fo_wire");
    team = x.team;
    const cols = [
      { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
      { k: "pos", t: "Pos", l: true },
      { k: "age", t: "Age" },
      { k: "ovr", t: "Rating", v: (r) => mid(r.ovr), f: (r) => range(r.ovr, null, { p: r.id, k: "ovr" }) },
      { k: "from", t: "Waived by", l: true, div: true, v: (r) => (r.from ? r.from.name : ""), f: (r) => (r.from ? teamLink(r.from) : "") },
      { k: "hit", t: "Cap hit", f: (r) => foM(r.hit) },
      { k: "through", t: "Through" },
      { k: "act", t: "", f: (r) => foBtn("claim", r.claimed ? "Withdraw claim" : "Claim him", { id: r.id, on: r.claimed ? 0 : 1 }, r.claimed ? "glass" : "primary") },
    ];
    body = `<p class="sub">Players stay on the wire until 4 PM ET the next day. Claims go in the league's order (worst record first): you are <b>${x.place ? "#" + x.place : "-"}</b>. A claim takes over his contract. Roster ${x.roster} of ${x.limit} · room ${foM(x.room)}.</p>
      <div class="filters">${foOwner("waivers", x.owner)}</div>${table("fo_wire", cols, x.rows, { sort: "ovr", empty: "Nobody is on waivers today." })}`;
  }
  return `<div class="film"><div class="pad fo">${foHead(team, "Roster moves", "")}
    ${stTabs("", tabs, tab.t, (t) => `data-act="fo" data-fo="mtab" data-t="${t}"`)}
    ${body}</div></div>`;
};

// ---------- actions ----------
// Restructure or release one of your players, from the cap sheet, his page
// or a menu (minor bug 62): `cap` is the game's numbers for him today.
async function foCapMove(kind, id, name, cap) {
  const c = cap || {};
  if (kind === "restructure") {
    // A deal in its last year has only void years to spread a bonus over.
    const v = await foChoose(`Restructure ${name}`, "His base salary above the minimum becomes a signing bonus spread over the years left: room now, more on later caps.", [
      ...(c.last ? [] : [{ v: "0", t: "Over the years left", s: "No void years." }]),
      ...(c.voids ? [{ v: "2", t: "Add two void years", s: "Spreads it further; the leftover lands on the cap when the deal voids." }] : []),
    ]);
    if (v != null) await foDo("fo_restructure", { id, voids: Number(v) });
    return;
  }
  // Only before 1 June is there a way to choose; the game asks either way,
  // with the cost.
  const split = c.june1 > 0 && (c.dj2 > 0 || c.dj !== c.dead);
  if (!split) { await foDo("fo_release", { id, june1: false }); return; }
  const v = await foChoose(`Release ${name}`, "Every later year's bonus spread lands on the cap, with any guaranteed pay he's owed.", [
    { v: "now", t: `Release now · ${foM(c.dead)} dead, ${c.saves >= 0 ? "saves" : "costs"} ${foM(Math.abs(c.saves || 0))}` },
    { v: "june1", t: `Post-June 1 designation · ${foM(c.dj)} dead now, ${foM(c.dj2)} next year`, s: `Saves ${foM(c.sj)} this year once 1 June passes. ${c.june1} of 2 left this year.` },
  ]);
  if (v) await foDo("fo_release", { id, june1: v === "june1" });
}
function foRedraw() { render($(".view") && $(".view").scrollTop); }
async function foDo(cmd, args, ok) {
  try {
    const r = await api(cmd, args);
    if (r && r.text) toast(r.text);
    else if (ok) toast(ok);
    // The hover card's moves are stale after a move.
    if (typeof peekForget === "function") peekForget();
    S.status = null;
    foRedraw();
    return r;
  } catch (e) {
    toast(e.message || String(e));
    // A no or a refusal changed nothing: a switch or a box clicked on the
    // way shows what holds again.
    foRedraw();
    return null;
  }
}
// A pay cut from a contract menu: the same offer a talk makes. You pick the
// lower number, see what it does to your cap (in college, your money),
// confirm, and he answers at once. `start` fills the boxes.
async function foPayCut(id, name, start = {}) {
  let v;
  try { v = await api("pay_cut", { id }); } catch (e) { toast(e.message || String(e)); return; }
  if (v.why) { toast(v.why); return; }
  const who = v.name || name, pro = v.level === "pro", per = pro ? 1e6 : 1000;
  const box = (key, label) => `<label class="fc-moneyin"><span class="fc-pot">${esc(label)}</span>$<input type="number" min="0" step="any" name="${key}" value="${start[key] ? Math.ceil(Math.round(start[key]) / 1000) / (per / 1000) : ""}"${key === "amount" ? " required" : ""}>${pro ? "M" : "k a year"}</label>`;
  const sub = pro
    ? `He makes ${foM(v.now)} for ${v.year}${v.had > 0.5 ? `, ${foM(v.had)} of it already paid` : ""}. The league's minimum keeps the year at ${foM(v.floor)} or more. ${v.agent ? `His agent, ${v.agent}, answers at once.` : "He answers at once."}`
    : `He makes ${foM(v.now)} a year. A cut changes what he's paid from next 1 July. He answers at once.`;
  const boxes = pro ? box("amount", "New pay this year") + box("guaranteed", "Guaranteed") + box("incentives", "He can earn back") : box("amount", "New pay");
  const { f, answer } = dialog(`<b>Ask ${esc(who)} to take a pay cut</b><small class="sub">${esc(sub)}</small>
    <div class="fc-nilbox">${boxes}</div><div class="fo-cutafter" aria-live="polite"></div>
    ${pro ? `<small class="sub">Guaranteed is salary made sure of what's still to come. He earns money back on this season's incentives.</small>` : ""}`,
    "Ask him", () => read());
  const read = () => {
    const a = {};
    for (const i of f.querySelectorAll("input")) if (i.value !== "") a[i.name] = Math.round(Number(i.value) * per);
    return a;
  };
  const out = f.querySelector(".fo-cutafter"), send = f.querySelector("[type=submit]");
  let seq = 0;
  // What the number in the boxes does, read by the game as you type.
  const show = async () => {
    const mine = ++seq, a = read();
    if (a.amount == null) { out.innerHTML = ""; send.disabled = false; return; }
    let x;
    try { x = await api("pay_cut", { id, ...a }); } catch (e) { x = { bad: e.message || String(e) }; }
    if (mine !== seq) return;
    send.disabled = !!(x.bad || x.why);
    const b = x.after;
    if (!b) { out.innerHTML = `<small class="sub word">${esc(x.bad || x.why || "")}</small>`; return; }
    const line = (label, from, to) => `<dt>${esc(label)}</dt><dd>${foM(from)} now, <b>${foM(to)}</b> after</dd>`;
    const rows = pro
      ? line(`His ${x.year} cap number`, b.hit, b.hit_after) + line("Your cap room", b.room, b.room_after)
      : line(b.coll ? "Revenue share left" : "NIL money left", b.left, b.left_after) + (b.coll && foM(b.coll[0]) !== foM(b.coll[1]) ? line("Collective money left", b.coll[0], b.coll[1]) : "");
    const note = !pro ? "" : !x.capped ? "There is no salary cap this year." : b.hit - b.hit_after > 0.5 && b.room_after - b.room < 0.5 ? "He isn't one of your 51 biggest cap numbers, so your room doesn't move until the season." : "";
    out.innerHTML = `<dl class="kv">${rows}</dl>${note ? `<small class="sub">${esc(note)}</small>` : ""}`;
  };
  f.addEventListener("input", show);
  f.elements.amount.focus();
  show();
  const a = await answer;
  if (!a || a.amount == null) return;
  let r;
  // The game asks first, with what it costs (lane A1).
  try { r = await api("pay_cut_ask", { id, ...a }); } catch (e) { toast(e.message || String(e)); return; }
  peekForget();
  S.status = null;
  if (pro) {
    // The answer shows where his contract answers do.
    S.keep.foanswer = { id, a: { verdict: r.verdict, gap: "Pay cut", text: r.text, number: r.number, guaranteed: r.guaranteed } };
    if (S.route.screen === "fo_talk" && S.route.args && Number(S.route.args.id) === id) foRedraw();
    else go("fo_talk", { id });
    return;
  }
  refresh();
  const counter = r.number != null;
  const d = dialog(`<b>${esc(who)}'s answer</b>${r.answer ? fcAnswer(r.answer) : `<small class="sub">${esc(r.text)}</small>`}`, counter ? "Ask at his number" : "OK", () => true);
  if (!counter) d.f.querySelector("[data-dlg=no]").remove();
  d.f.querySelector("[type=submit]").focus();
  if ((await d.answer) && counter) await foPayCut(id, who, { amount: r.number });
}
function foChoose(title, note, options) {
  const first = options.findIndex((o) => !o.off);
  const { f, answer } = dialog(`<b>${esc(title)}</b>${note ? `<small class="sub">${esc(note)}</small>` : ""}<div class="fo-choices">${options.map((o, k) => `<label class="fo-choice${o.off ? " off" : ""}"><input type="radio" name="c" value="${esc(o.v)}" ${o.off ? "disabled" : k === first ? "checked" : ""}><span><b>${esc(o.t)}</b>${o.s ? `<small>${esc(o.s)}</small>` : ""}</span></label>`).join("")}</div>`, "Confirm", (f) => f.elements.c.value);
  f.querySelector("[type=submit]").focus();
  return answer;
}
document.addEventListener("click", async (ev) => {
  const el = ev.target.closest("[data-act=fo]");
  if (!el) return;
  // A name on a trade card opens his page; the card's own click picks him.
  if (el.dataset.fo === "tpl" && ev.target.closest("a")) return;
  const d = el.dataset;
  const id = d.id != null ? Number(d.id) : undefined;
  // Its control says it is busy while the game works on it (`acting`).
  await acting(el, ev, async () => {
    switch (d.fo) {
      case "owner": await foDo("fo_set_owner", { duty: d.duty, owner: d.owner }, d.owner === "you" ? "You decide this now." : "Your staff has it now."); break;
      case "talk": go("fo_talk", { id }); break;
      case "tag": {
        const v = await foChoose(`Tag ${d.name}`, "The tag is a one-year deal, fully guaranteed, and counts on your cap the day it's placed.", [
          { v: "franchise", t: `Franchise tag · ${foM(Number(d.f))}`, s: "Other clubs may sign him to an offer sheet; you can match or take two first-round picks." },
          { v: "exclusive", t: `Exclusive franchise tag · ${foM(Number(d.x))}`, s: "Nobody else may talk to him. Priced from this year's top five at his position." },
          { v: "transition", t: `Transition tag · ${foM(Number(d.t))}`, s: "You keep the right to match any offer, with no picks if you don't." },
        ]);
        if (v) await foDo("fo_tag", { id, kind: v });
        break;
      }
      case "tender": {
        const v = await foChoose(`Tender ${d.name}`, "A restricted free agent's tender: a one-year offer. Another club may sign him to an offer sheet; you match or take the pick it names.", [
          { v: "first", t: `First-round tender · ${foM(Number(d.a))}` },
          { v: "second", t: `Second-round tender · ${foM(Number(d.b))}` },
          { v: Number(d.drafted) ? "original" : "rofr", t: `${Number(d.drafted) ? `Original round (round ${d.drafted})` : "Right of first refusal"} · ${foM(Number(d.c))}` },
        ]);
        if (v) await foDo("fo_tender", { id, level: v });
        break;
      }
      // The game asks first, with the price (lane A1).
      case "erfa": await foDo("fo_tender", { id, level: "erfa" }); break;
      case "rescind":
        if (d.before === "1") await foDo("fo_rescind", { id });
        else await foDo("fo_rescind", { id });
        break;
      // A plan that lands later asks when you file it, and its answer says
      // when it lands (lane L6).
      case "option": await foDo("fo_option", { id, take: d.take === "1" }); break;
      case "sheet": await foDo("fo_sheet", { id, match: d.m === "1" }); break;
      case "capmove": {
        const opts = [];
        if (Number(d.re) && !Number(d.last)) opts.push({ v: "re0", t: "Restructure over the years left", s: "His base above the minimum becomes a signing bonus spread over his deal: room now, more on later caps." });
        if (Number(d.re) && Number(d.voids)) opts.push({ v: "re2", t: "Restructure with two void years", s: "Spreads it further; what's left lands on the cap the year the deal voids." });
        opts.push({ v: "now", t: `Release him now · ${foM(Number(d.dead))} dead, ${Number(d.saves) >= 0 ? "saves" : "costs"} ${foM(Math.abs(Number(d.saves)))}`, s: `${Number(d.split) ? "This year's share of his bonus lands now, the rest next year" : "Every later year's bonus spread lands on this year's cap"}, with any guaranteed pay he's owed.` });
        if (Number(d.june1) > 0 && (Number(d.dj2) > 0 || Number(d.dj) !== Number(d.dead))) opts.push({ v: "june1", t: `Release with a post-June 1 designation · ${foM(Number(d.dj))} dead now, ${foM(Number(d.dj2))} next year`, s: `Saves ${foM(Number(d.sj))} once 1 June passes. ${d.june1} of 2 left this year.` });
        // A pay cut, or why there is none to ask. A release on its own needs
        // no reason beside it.
        if (!d.cut || opts.length > 1) opts.splice(opts.findIndex((o) => o.v === "now"), 0, { v: "cut", t: "Ask him to take a pay cut", s: d.cut || "You name the new number and see what it does to your cap. He may say no.", off: !!d.cut });
        // A release is all there is: the game asks, with the cost.
        const v = opts.length === 1 ? "now" : await foChoose(d.name, "", opts);
        if (v === "cut") await foPayCut(id, d.name);
        else if (v === "re0" || v === "re2") await foDo("fo_restructure", { id, voids: v === "re2" ? 2 : 0 });
        else if (v === "now" || v === "june1") await foDo("fo_release", { id, june1: v === "june1" });
        break;
      }
      case "restructure": {
        const v = await foChoose(`Restructure ${d.name}`, "His base salary above the minimum becomes a signing bonus spread over the years left: room now, more on later caps.", [
          { v: "0", t: "Over the years left", s: "No void years." },
          ...(Number(d.voids) ? [{ v: "2", t: "Add two void years", s: "Spreads it further; the leftover lands on the cap when the deal voids." }] : []),
        ]);
        if (v != null) await foDo("fo_restructure", { id, voids: Number(v) });
        break;
      }
      case "release": {
        const after = Number(d.dj2) > 0 || Number(d.dj) !== Number(d.dead);
        const v = await foChoose(`Release ${d.name}`, "Every later year's bonus spread lands on the cap, with any guaranteed pay he's owed.", [
          { v: "now", t: `Release now · ${foM(Number(d.dead))} dead, saves ${foM(Number(d.saves))}` },
          ...(after ? [{ v: "june1", t: `Post-June 1 designation · ${foM(Number(d.dj))} dead now, ${foM(Number(d.dj2))} next year`, s: `Saves ${foM(Number(d.sj))} this year once 1 June passes. Two a year.` }] : []),
        ]);
        if (v) await foDo("fo_release", { id, june1: v === "june1" });
        break;
      }
      case "offer": {
        const dr = keep("fodraft:" + id, {});
        try {
          const t = await api("fo_offer", { id, ...dr });
          S.keep.foanswer = { id, a: t.answer };
          S.status = null;
          foRedraw();
        } catch (e) { toast(e.message || String(e)); }
        break;
      }
      case "paycut": await foPayCut(id, d.name, { amount: Number(d.amount) || 0, guaranteed: Number(d.g) || 0 }); break;
      case "meet": {
        const t = await api("fo_talk", { id });
        if (t.talk && t.talk.ask) Object.assign(keep("fodraft:" + id, {}), { ...t.talk.ask });
        foRedraw();
        break;
      }
      case "visit": await foDo("fo_visit", { id }); break;
      case "mpos": keep("fomarket", {}).pos = d.v; foRedraw(); break;
      case "mstreet": { const f = keep("fomarket", {}); f.street = !f.street; foRedraw(); break; }
      case "mmine": { const f = keep("fomarket", {}); f.mine = !f.mine; foRedraw(); break; }
      case "mtab": keep("fomoves", {}).t = d.t; foRedraw(); break;
      case "plan": await foDo("fo_plan", { id, cut: d.cut || null }); break;
      // Roster moves in season: each asks first, with today's cost.
      case "letgo": await foDo("fo_release", { id, june1: false }); break;
      case "tosquad": await foDo("fo_to_squad", { id }); break;
      case "irput": await foDo("ir_place", { id }); break;
      case "irback": await foDo("ir_back", { id }); break;
      case "signup": await foDo("fo_sign_up", { id }); break;
      case "signsquad": await foDo("fo_sign_squad", { id }); break;
      case "claim": await foDo("fo_claim", { id, on: d.on === "1" }); break;
      case "tbackout": await foDo("fo_trade_backout", { id: Number(d.id) }); break;
      case "call": await foDo("fo_call", { k: Number(d.k), yes: d.yes === "1" }); break;
      case "block": await foDo("fo_block", { id, on: d.on === "1" }, "Off the block."); break;
      case "shop": go("fo_finder", { id }); break;
      case "finder": go("fo_finder", { pick: true }); break;
      case "ttab": foTrade().tab = d.t; foRedraw(); break;
      case "tyear": foTrade().yr[d.side] = Number(d.y); foRedraw(); break;
      case "tbooks": foBreakdown(); break;
      case "tpl":
      case "tpick":
      case "tdrop": {
        const tr = foTrade();
        if (d.fo === "tpl" && d.off && !el.classList.contains("on")) { toast(d.off); break; }
        const pick = d.k != null;
        const list = d.side === "give" ? (pick ? tr.givePicks : tr.give) : pick ? tr.getPicks : tr.get;
        const v = pick ? d.k : id;
        const k = list.indexOf(v);
        if (k >= 0) list.splice(k, 1);
        else if (d.fo !== "tdrop") list.push(v);
        if (d.side === "give" && !pick) tr.request = null;
        // A condition reads a pick you still give and a man you still get.
        if (tr.cond && (!tr.givePicks.includes(tr.cond.pick) || !tr.get.includes(tr.cond.player))) tr.cond = null;
        tr.answer = null;
        foRedraw();
        break;
      }
      case "tcond": {
        const tr = foTrade();
        const pick = tr.givePicks.find(foCondPick);
        if (pick && tr.get.length) tr.cond = { kind: "games", n: 8, pick, player: tr.get[0] };
        tr.answer = null;
        foRedraw();
        break;
      }
      case "tuncond": Object.assign(foTrade(), { cond: null, answer: null }); foRedraw(); break;
      // Counter a club's call: Build a trade with their offer in it.
      case "tcounter":
        Object.assign(foTrade(), { tab: "build", team: Number(d.team), give: [id], givePicks: [], get: [], getPicks: (d.picks || "").split(",").filter(Boolean), cond: null, answer: null, request: null });
        foRedraw();
        break;
      case "tclear": Object.assign(foTrade(), { request: null, give: [], givePicks: [], get: [], getPicks: [], cond: null, answer: null }); foRedraw(); break;
      case "teval":
      case "tpropose": {
        const tr = foTrade();
        try {
          const a = await api(d.fo === "teval" ? "fo_trade_eval" : "fo_trade_propose", foTradeArgs(tr));
          tr.answer = a;
          if (d.fo === "tpropose" && a.accept) {
            toast(tr.later ? `Trade agreed. Official on ${tr.later.date}.` : "Trade made.");
            if (tr.later) tr.tab = "agreed";
            Object.assign(tr, { give: [], givePicks: [], get: [], getPicks: [], cond: null, answer: null });
            S.status = null;
          }
          foRedraw();
        } catch (e) { toast(e.message || String(e)); }
        break;
      }
      case "taddcounter": {
        const tr = foTrade();
        for (const p of (tr.answer && tr.answer.counter) || []) if (!tr.givePicks.includes(foPickKey(p))) tr.givePicks.push(foPickKey(p));
        tr.answer = null;
        foRedraw();
        break;
      }
    }
  });
});
document.addEventListener("change", async (ev) => {
  const t = ev.target;
  const dd = t.dataset;
  if (dd.foD) {
    const id = S.route.args.id;
    const dr = keep("fodraft:" + id, {});
    const v = t.type === "checkbox" ? t.checked : Number(t.value);
    dr[dd.foD] = dd.foD === "apy" || dd.foD === "incentives" ? v * 1e6 : dd.foD === "gtd" || dd.foD === "bonus" ? v / 100 : v;
    if (dr.bonus > dr.gtd) dr.bonus = dr.gtd;
    foRedraw();
  } else if (dd.foRequest !== undefined) {
    foTrade().request = t.value === "" ? "" : Number(t.value);
    foRedraw();
  } else if (dd.foPos !== undefined) {
    foTrade().pos[dd.foPos] = t.value;
    foRedraw();
  } else if (dd.foTeam !== undefined) {
    Object.assign(foTrade(), { team: Number(t.value), get: [], getPicks: [], cond: null, answer: null });
    foTrade().yr.get = null;
    foRedraw();
  } else if (dd.foCond) {
    const tr = foTrade();
    if (tr.cond) tr.cond[dd.foCond] = dd.foCond === "n" || dd.foCond === "player" ? Number(t.value) : t.value;
    if (tr.cond && !tr.cond.pick) {
      const s = document.querySelector("[data-fo-cond=pick]");
      tr.cond.pick = s ? s.value : tr.givePicks[0];
    }
    tr.answer = null;
    foRedraw();
  } else if (dd.foBlockadd !== undefined && t.value) {
    await foDo("fo_block", { id: Number(t.value), on: true }, "On the block: buyers will call.");
  } else if (dd.foProtect) {
    await foDo("fo_protect", { id: Number(dd.foProtect), on: t.checked });
  }
});
// The trade boards' name search filters the cards where you are, without a redraw.
document.addEventListener("input", (ev) => {
  const t = ev.target;
  const side = t.dataset && t.dataset.foQ;
  if (!side) return;
  const tr = foTrade();
  tr.q[side] = t.value;
  const q = t.value.trim().toLowerCase();
  const grid = t.closest(".fo-tplayers");
  for (const c of grid ? grid.querySelectorAll(".fo-tcard") : []) c.hidden = (q && !c.dataset.n.includes(q)) || (tr.pos[side] && c.dataset.pos !== tr.pos[side]);
});
