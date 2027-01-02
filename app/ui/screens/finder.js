// The trade finder (TF1-TF19): a league request or private calls. Six
// tabs on one line: Shop him (set up the shop and read the market), Offers
// (what came in, each with its expiry), Talks (counter with their picks,
// name a rival), Closing (owners, his new deal, the physical), Draft night
// (the war room's calls) and Move a contract (what it costs to move a
// deal nobody wants). The look is the approved v3 boards: monochrome, club
// colours only on club marks, gold the one accent.
"use strict";

CRUMBS.fo_finder = "Trade finder";
GOTO.fo_finder = () => [["Trades", "fo_trades"], ["Cap sheet", "fo_cap"], ["Front office", "fo_office"], ["Squad", "roster"]];

const tfDefaults = (id = null) => ({ id, tab: "shop", open: true, ask: "best", paydown: 0, agent: true, clubs: null, club: null, want: null, rival: null, bluff: false, dump: null, filter: "all", review: null, compare: null });
const tfState = () => keep("tf", tfDefaults());
// The counter on screen and the earlier offers, as the last view sent them.
let tfTicks = null, tfOpen = new Map();
const tfBtn = (k, text, data = {}, cls = "glass", dis = false) =>
  `<button class="st-btn small ${cls}" data-act="tf" data-tf="${k}"${Object.entries(data).map(([a, v]) => ` data-${a}="${esc(v)}"`).join("")}${dis ? " disabled" : ""}>${esc(text)}</button>`;
const tfBar = (v, max, o = {}) => `<div class="p3-bar ${o.cls || ""}"><i class="f ${o.f || ""}" style="width:${Math.max(0, Math.min(100, (v / Math.max(1, max)) * 100))}%"></i>${o.tick != null ? `<i class="${o.tk || "t"}" style="left:${Math.max(0, Math.min(100, (o.tick / Math.max(1, max)) * 100))}%"></i>` : ""}</div>`;
const tfSeg = (n, of) => `<span class="p3-seg">${Array.from({ length: of }, (_, i) => `<i class="${i < n ? "on" : ""}"></i>`).join("")}</span>`;
// A pick's key among the ticks, and a pick back from its key.
const tfKey = (p) => `${p.year}:${p.round}:${p.orig}:${p.comp ? 1 : 0}`;
const tfUnkey = (k) => { const [year, round, orig, comp] = k.split(":").map(Number); return { year, round, orig, comp: comp === 1 }; };
// The counter that asks for a package exactly as it stands.
const tfWantOf = (pk) => ({ picks: pk.picks.map((p) => tfUnkey(tfKey(p))), back: pk.back.map((p) => p.id), change: !!pk.change });
// Their better offer, kept open after you asked for less.
const tfEarlier = (o) => o.earlier
  ? `<div class="p3-note"><b>Their earlier offer is still open:</b> ${esc(o.earlier.text)} (${numText(o.earlier.worth)} pts). ${tfBtn("earlier", "Take it back", { club: o.club })}</div>` : "";
const tfPick = (p) => `<span class="p3-pk" title="${esc(p.text)} · ${esc(p.place)} · ${p.points} on your chart">${mark(p.from, 18)}<b>${p.year} R${p.round}</b><span>${p.own === false || !p.own ? esc(p.from.name.split(" ").pop()) : "yours"}${p.comp ? " · comp" : ""}</span></span>`;
const tfClub = (t, sub) => `<div class="p3-club">${mark(t, 28)}<div><b>${teamLink(t)}</b>${sub ? `<small>${esc(sub)}</small>` : ""}</div></div>`;
const tfPkg = (pk) => {
  if (!pk) return "";
  const chips = pk.picks.map((p) => tfPick(p) + (p.cond ? `<span class="p3-tag gold" title="${esc(p.cond)}">Conditional</span>` : "")).join("");
  const change = pk.change ? `<span class="p3-tag" title="${esc(pk.change.text)} · ${pk.change.points} on your chart">You add ${pk.change.year} R${pk.change.round}</span>` : "";
  const back = pk.back.map((r) => `<div class="t2" style="margin-top:6px">${playerLink(r.id, r.name)} · ${esc(r.pos)} · ${r.age} · ${range(r.ovr, null, { p: r.id, k: "ovr" })}</div>`).join("");
  const conds = pk.picks.filter((p) => p.cond).map((p) => `<div class="t3" style="margin-top:6px">${p.year} R${p.round} moves up a round ${esc(p.cond)}.</div>`).join("");
  return `<div class="p3-pks">${chips}${change}</div>${conds}${back}`;
};

screens.fo_finder = async (a = {}) => {
  const st = tfState();
  // `a.of` is who this page of the history is about (null: the list), so
  // going back to it shows him, not the last man you looked at.
  const pick = a.pick || a.of === null;
  const named = a.id ?? (a.of !== st.id ? a.of : null);
  const entering = named != null || pick || st.id == null;
  if (entering) {
    Object.assign(st, tfDefaults(named == null || pick ? null : Number(named)));
    delete a.id; delete a.pick; delete a.of;
  }
  const explicitTab = a.tab;
  if (a.tab) { st.tab = a.tab; delete a.tab; }
  a.of = st.id;
  if (st.id == null) return tfPicker();
  // A call that failed is the page's own error (pageFailed), not the picker.
  const x = await api("tf_view", { id: st.id, open: st.open, ask: st.ask, paydown: st.paydown, agent: st.agent, club: st.club, move: st.tab === "move", night: st.tab === "draft", want: st.want || undefined });
  const shop = x.shop;
  tfTicks = (x.talk && x.talk.counter) || null;
  tfOpen = new Map(((shop && shop.bids) || []).filter((b) => b.earlier).map((b) => [b.club, b.earlier]));
  if (shop && !shop.closed) {
    Object.assign(st, { open: shop.open, ask: shop.ask, agent: shop.agent, paydown: shop.paydown, clubs: shop.bids.map((b) => b.club) });
    if (entering && !explicitTab) st.tab = shop.closing && !shop.closing.result ? "closing" : "offers";
  }
  // He's gone: the shop's record and draft night stay, the rest needs a player of yours.
  if (x.player.mine === false && !["offers", "closing", "talks", "draft"].includes(st.tab)) st.tab = "closing";
  const tabs = [["shop", "Shop him"], ["offers", "Offers", shop ? shop.count.offers : 0], ["talks", "Talks"], ["closing", "Closing"], ["draft", "Draft night"], ["move", "Move a contract"]];
  const reviewing = st.tab === "offers" && !!shop;
  const tabline = stTabs(reviewing ? 'class="inline"' : "", tabs.map(([k, t, n]) => [k, t, { badge: n || null }]), st.tab, (k) => `data-act="tf" data-tf="tab" data-t="${k}"`);
  const p = x.player;
  const status = p.mine === false ? `<span class="gold">Traded to the ${esc(p.gone_to || "")}</span>` : p.wants_out ? '<span class="gold">Trade request</span>' : p.leverage.length ? `<span class="gold">${esc(p.leverage[0])}</span>` : "Under contract";
  const strip = `<div class="p3-strip"><div>${mark(p.team || x.team, 40)}<b class="nm">${playerLink(p.id, p.name)}</b><span class="sub"><span>${esc(p.pos)} · ${p.age}</span>${range(p.ovr, null, { p: p.id, k: "ovr" })}</span></div>
    <div><span class="lb">Cap hit ${x.later ? `in ${x.later.year}` : "this year"}</span><b>${foM(p.hit)}</b></div>
    <div><span class="lb">Signed through</span><b>${p.through ?? "-"}</b></div>
    <div><span class="lb">Worth to you</span><b class="${p.points < 0 ? "gold" : ""}">${p.points == null ? "-" : numText(p.points) + " pts"}</b></div>
    <div><span class="lb">Status</span><b>${status}</b></div>
    <div>${tfBtn("another", "Another player")}</div></div>`;
  const body = { shop: tfShop, offers: tfOffers, talks: tfTalks, closing: tfClosing, draft: tfDraft, move: tfMove }[st.tab](x, st);
  const team = x.team;
  if (reviewing) {
    setColors(team.colors);
    return `<div class="film"><div class="pad fo p3 p3-review">
      <header class="p3-review-head"><div class="h1">Trade finder</div>${tabline}
        <span class="t3">${x.later ? `Official from ${esc(x.later.short)}` : `Deadline · ${esc(x.deadline_short)}`}</span></header>
      ${strip}${body}${gotoFor(S.route.screen, S.route.args)}
    </div></div>`;
  }
  const sub = `${x.later ? `A trade agreed now becomes official on ${esc(x.later.date)}.` : `Trades close ${esc(x.deadline)}.`} Your staff prices picks at what real clubs trade them for, and a little higher in a draft where you have few left.`;
  return `<div class="film"><div class="pad fo p3">${foHead(team, "Trade finder", sub)}${tabline}${st.tab === "draft" ? "" : strip}${body}</div></div>`;
};

async function tfPicker() {
  const x = await api("fo_trades");
  const asked = new Set(x.finder.map((f) => f.id));
  const requests = x.finder.map((f) => `<tr><td>${playerLink(f.id, f.name)}</td><td>${esc(foRequestStatus(f))}</td><td>${tfBtn("pick", f.closing ? "View closing" : "Review proposals", { id: f.id }, "primary")}</td></tr>`).join("");
  const rows = x.roster.slice().sort((a, b) => b.points - a.points).map((r) => `<tr><td>${playerLink(r.id, r.name)}</td><td>${esc(r.pos)}</td><td>${r.age}</td><td>${range(r.ovr, null, { p: r.id, k: "ovr" })}</td><td class="num">${foM(r.hit)}</td><td class="num">${r.points}</td><td>${asked.has(r.id) ? tfBtn("pick", "Review proposals", { id: r.id }) : r.unavailable ? `<small>${esc(r.unavailable)}</small>` : tfBtn("pick", "Shop him", { id: r.id }, "primary")}</td></tr>`).join("");
  return `<div class="film"><div class="pad fo p3">${foHead(x.team, "Trade finder", `Pick the player you want to shop.${x.later ? ` A trade agreed now becomes official on ${esc(x.later.date)}.` : ""}`)}
    ${requests ? `<div class="panel"><h2>Your open requests</h2>${stTable('class="p3-t"', "<tr><th>Player</th><th>Where it stands</th><th></th></tr>", requests, { text: true })}</div>` : ""}
    <div class="panel"><h2>Your players <small>Choose the terms before you send a request.</small></h2>${stTable('class="p3-t"', `<tr><th>Player</th><th>Pos</th><th>Age</th><th>Rating</th><th class="num">Cap hit</th><th class="num">Worth to you</th><th></th></tr>`, rows, { text: true, empty: stEmpty("", "No players under contract to shop.") })}</div></div></div>`;
}

const tfAct = (left, note, right) => `<div class="p3-act">${left}<span class="grow">${note || ""}</span>${right}</div>`;

function tfShop(x, st) {
  const live = x.shop && !x.shop.closed;
  const reads = x.reads;
  if (st.clubs == null) st.clubs = reads.filter((r) => !r.pass).slice(0, 5).map((r) => r.club);
  const max = Math.max(x.ask_points * 1.4, ...reads.map((r) => r.high), 1);
  const rows = reads.map((r) => {
    const on = st.open || st.clubs.includes(r.club);
    const pass = r.pass ? `<small>${esc(r.pass)}</small>` : "";
    const band = r.pass === "Won't buy" ? "" : `<div class="p3-bar band" style="margin:2px 0 8px"><i class="f ${r.pass ? "dim" : ""}" style="left:${(100 * r.low) / max}%;width:${Math.max(2, (100 * (r.high - r.low)) / max)}%"></i>${x.ask_points ? `<i class="t" style="left:${(100 * x.ask_points) / max}%"></i>` : ""}</div>`;
    return `<tr class="${r.pass ? "dim" : ""}"><td class="tick"><input type="checkbox" aria-label="Contact ${esc(r.team.name)}" ${on ? "checked" : ""} ${st.open || live ? "disabled" : `data-act="tf" data-tf="club" data-club="${r.club}"`}></td>
      <td>${tfClub(r.team, "GM " + r.gm)}</td><td>${esc(r.mode)}${r.record ? `<small>${esc(r.record)} · playoff odds ${r.race}%</small>` : `<small>playoff odds ${r.race}%</small>`}</td><td>${esc(r.need)}</td><td class="num">${foM(r.room)}</td>
      <td>${r.fits ? "Yes" : '<span class="p3-tag gold">No room</span>'}</td>
      <td style="min-width:240px">${band}<b>${r.pass === "Won't buy" ? "Won't buy" : `${r.low} to ${r.high} pts`}</b>${pass}</td></tr>`;
  }).join("");
  const askSeg = stSwitch('aria-label="Your asking price"', [["best", "Best offers"], ["second", "A second"], ["first", "A first"], ["starter", "A starter back and a pick"]], st.ask, (k) => `data-act="tf" data-tf="ask" data-v="${k}"`);
  const pdSeg = stSwitch('aria-label="Pay part of his salary down"', x.paydowns.map((d) => [d.share, d.share === 0 ? "No" : d.share === 0.25 ? "A quarter" : "Half", { badge: d.share ? foM(d.amount) : null }]), (v) => Math.abs(st.paydown - v) < 0.01, (v) => `data-act="tf" data-tf="paydown" data-v="${v}"`);
  const reach = st.open ? reads.length : st.clubs.length;
  const lev = x.player.leverage;
  const levNote = lev.length ? `<div class="p3-note"><b>Clubs know your hand.</b> ${esc(lev.join(". "))}. Every GM has read it: expect offers below his worth to you.</div>` : "";
  const mode = stSwitch('aria-label="Clubs to contact"', [["1", "Whole league"], ["0", "Private calls"]], st.open ? "1" : "0", { act: "tf", tf: "mode" });
  const reply = x.deadline_day ? "Immediately" : st.open ? esc(x.reply_time) : "Within two days";
  const terms = { best: "Best offers", second: "A second", first: "A first", starter: "A starter and a pick" }[st.ask];
  const summary = `${st.open ? "Whole league" : "Private calls"} · ${terms}${st.paydown ? ` · paying ${st.paydown === 0.5 ? "half" : "a quarter"} down` : ""}`;
  const blocked = !!x.player.unavailable || !reach;
  const setup = live ? `<div class="p3-note"><b>Request sent</b> · ${summary} · ${st.agent ? "Extension talks allowed" : "No extension talks"}</div>` : `<div class="p3-grid p3-g21">
      <div class="panel"><h2>Request trade proposals</h2>
        <div class="body">
          <div class="p3-field"><span class="lb">Clubs to contact</span>${mode}
            <span class="t2">${st.open ? "Your staff asks every other club for a proposal. Each GM can offer players, picks or both." : "Choose clubs in the market below. Your staff makes the calls."}</span></div>
          <div class="p3-field"><span class="lb">Your asking price</span>${askSeg}
            <span class="t3">${x.ask_points ? `The gold line marks your ask of ${x.ask_points} points. Clubs far below it may pass.` : "Consider every package, including conditional picks and pick swaps."}</span></div>
          <div class="p3-field"><span class="lb">Pay part of his salary down</span>${pdSeg}
            <span class="t3">This helps a buyer fit him under the cap. What you pay stays on your cap as dead money.</span></div>
          ${stToggle('class="row" data-act="tf" data-tf="agent"', st.agent, 'Allow buyers to discuss an extension with his agent.<br><small>They can make an offer conditional on a new contract.</small>')}
        </div></div>
      <div class="p3-grid">
        <div class="panel"><h2>Before you send</h2><div class="body">
          <div class="p3-field"><span class="lb">Reach</span><b>${reach} of ${reads.length} clubs</b></div>
          <div class="p3-field"><span class="lb">Replies due</span><b>${reply}</b></div>
          <div class="p3-field"><span class="lb">Player trust</span><span class="t2">${x.player.wants_out ? `${esc(x.player.name)} asked for a trade. Shopping him won't cost you his trust.` : st.open ? `The press and ${esc(x.player.name)} will hear about the request. He'll lose trust in the club.` : "Each call could leak to the press and hurt his trust."}</span></div>
          ${x.player.over ? `<div class="p3-field"><span class="lb">Your cap</span><span class="t2">Trading him puts you ${foM(x.player.over)} over the ${x.later ? `${x.later.year} ` : ""}cap: the bonus you keep costs more than his pay frees. ${x.later ? `Make room by ${esc(x.later.short)}, or the league turns the trade down.` : "You can ask now, but make room before you accept."}</span></div>` : ""}
          ${x.player.unavailable ? `<span class="t2">${esc(x.player.unavailable)}</span>` : ""}
          ${tfBtn("start", st.open ? "Request proposals" : "Send private requests", {}, "primary", blocked)}
          <span class="t3">You decide whether to accept any offer.</span>
        </div></div>
        ${levNote}
      </div></div>`;
  const market = `<div class="panel"><h2>The market for him <small>your pro scouts' read of each club${st.open || live ? "" : " · select the clubs to contact"}</small></h2>
      ${stTable('class="p3-t"', `<tr><th></th><th>Club</th><th>Their season</th><th>Need at ${esc(x.player.pos)}</th><th class="num">Cap room</th><th>Fits his cap</th><th>What he'd fetch <span style="text-transform:none;letter-spacing:0;font-weight:500">· <span style="color:var(--gold)">| your ask</span> · on your chart</span></th></tr>`, rows, { text: true, pin: 2 })}
      <div class="body t3" style="border-top:1px solid var(--hair)">What he'd fetch is your staff's read of where each club's offers land. Its top price stays hidden, as it does in real life. A club in the race near the deadline pays by its playoff odds.</div></div>`;
  const closing = live && x.shop.closing && !x.shop.closing.result;
  const act = live
    ? tfAct(closing ? "" : tfBtn("close", "Close request"), "Your staff’s latest read of the market", tfBtn("go_offers", "Review proposals", {}, "primary"))
    : tfAct(tfBtn("another", "Change player"), summary, foBtn("block", "Put him on the block instead", { id: x.player.id, on: 1 }));
  return setup + market + act;
}

// The list shows the return at a glance. The selected club's full terms
// and actions stay together, even when comparing two different offers.
function tfOfferRow(o, active) {
  const pk = o.package;
  const summary = pk.back.map((p) => `${esc(p.name)} (${esc(p.pos)})`);
  if (pk.picks.length) {
    const counts = new Map();
    for (const p of pk.picks) counts.set(p.round, (counts.get(p.round) || 0) + 1);
    summary.push([...counts].sort(([a], [b]) => a - b).map(([r, n]) => n === 1 ? `R${r}` : `${n} × R${r}`).join(" · "));
  }
  if (pk.picks.some((p) => p.cond)) summary.push("Conditional");
  if (o.ext) summary.push("Extension");
  return `<button type="button" class="p3-offer-row" data-act="tf" data-tf="review" data-club="${o.club}" aria-pressed="${active}">
      ${mark(o.team, 34)}
      <span><b>${esc(o.team.name)}</b><small>${summary.join(" + ")}${pk.change ? ` · you add R${pk.change.round}` : ""}</small></span>
      <span><b>${numText(pk.worth)} pts</b><small>${o.state === "won" ? "Accepted" : `By ${esc(o.until_short)}`}</small></span>
    </button>`;
}

function tfOfferDetail(x, o, other, all, side, closing) {
  const pk = o.package;
  const club = o.club;
  const price = x.player.points;
  const diff = pk.worth - price;
  const scale = Math.max(1, price, ...all.map((b) => b.package.worth));
  const options = other && all.map((b) => [b.club, b.team.name, { off: b.club === other.club }]);
  const name = other
    ? stMenu(`data-tf-compare="${side}" aria-label="${side === "review" ? "First" : "Second"} club to compare"`, options, club)
    : teamLink(o.team);
  const title = `<div class="p3-bid-head">${mark(o.team, 38)}
    <div><h2>${name}</h2><span class="t3">GM ${esc(o.gm)}</span></div>
    <div>${o.state === "won" ? "<b>Accepted</b>" : `<span class="lb">Expires</span><b title="${esc(o.until)}">${esc(o.until_short)}</b>`}</div>
  </div>`;
  const back = pk.back.map((p) => `<div class="p3-return">
    <b>${playerLink(p.id, p.name)}</b><span>${esc(p.pos)} · ${p.age}</span>
    ${range(p.ovr, null, { p: p.id, k: "ovr" })}</div>`).join("");
  const picks = pk.picks.slice().sort((a, b) => a.year - b.year || a.round - b.round).map((p) =>
    `<div class="p3-ticket" title="${esc(p.text)} · ${esc(p.place)} · ${numText(p.points)} pts" style="--p3-source:${esc(p.from.colors?.[0] || "var(--edge)")}">
      <span>${mark(p.from, 18)} ${p.year}</span><b>R${p.round}${p.cond ? "*" : ""}</b>
      <small>${foFalls(p)}</small><small>${numText(p.points)} pts</small>
      ${p.orig !== club || p.comp ? `<small>${esc(p.from.name.split(" ").pop())}${p.comp ? " · comp" : ""}</small>` : ""}
    </div>`).join("");
  const conditions = pk.picks.filter((p) => p.cond).map((p) =>
    `<p class="t2">* ${p.year} R${p.round} becomes R${p.round - 1} ${esc(p.cond)}.</p>`).join("");
  const assets = `<div class="p3-receive"><span class="lb">You receive</span>
      ${back}${picks ? `<div class="p3-tickets">${picks}</div>` : ""}
      ${conditions}
      ${pk.change ? `<div class="t2">You add ${tfPick(pk.change)}</div>` : ""}
      ${o.ext ? `<p class="t2"><b>Extension required</b> · ${o.ext.years} years at ${foM(o.ext.apy)} a year. The trade depends on him signing.</p>` : ""}
    </div>`;
  const difference = diff === 0 ? "Even value" : `${numText(Math.abs(diff))} pts ${diff > 0 ? "above" : "below"} your value`;
  const value = `<div class="p3-bid-value">
      <div><span class="lb">Trade value</span>
      ${price == null ? "" : `<b>${difference}</b>`}</div>
      ${price == null ? "" : `<div><span>You give</span>${tfBar(price, scale, { f: "dim" })}<b>${numText(price)}</b></div>`}
      <div><span>You get</span>${tfBar(pk.worth, scale)}<b>${numText(pk.worth)}</b></div>
    </div>`;
  const acts = o.state === "offer" && !closing && !x.shop.closed
    ? `<div class="p3-bid-actions">${tfBtn("lapse", "Decline", { club }, "plain")}
        ${tfBtn("talk", "Counter", { club })}${tfBtn("accept", "Accept", { club }, "primary")}</div>`
    : closing ? `<div class="p3-bid-actions">${tfBtn("tab", "View closing", { t: "closing" }, "primary")}</div>` : "";
  return `<section class="panel p3-bid" aria-label="${esc(o.team.name)} proposal" data-bid="${club}">${title}${assets}${value}${o.state === "offer" && !closing && !x.shop.closed ? tfEarlier(o) : ""}${acts}</section>`;
}

function tfOffers(x, st) {
  const s = x.shop;
  if (!s) return `<div class="panel"><div class="body">${stEmpty("", "No request yet.", "Ask the league or choose clubs for private calls.", tfBtn("tab", "Set terms", { t: "shop" }))}</div></div>`;
  const closing = s.closing && !s.closing.result;
  const all = s.bids.filter((b) => b.state === "offer" || b.state === "won").sort((a, b) => b.package.worth - a.package.worth);
  const categories = [
    ["all", "All", () => true],
    ["picks", "Picks only", (p) => !p.back.length],
    ["players", "Players only", (p) => p.back.length && !p.picks.length],
    ["both", "Players + picks", (p) => p.back.length && p.picks.length],
    ["conditional", "Conditional", (p) => p.picks.some((pick) => pick.cond)],
    ["change", "You add a pick", (p) => p.change],
  ].map(([key, title, test]) => [key, title, all.filter((o) => test(o.package))]).filter(([, , items]) => items.length);
  const selected = categories.find(([key]) => key === st.filter) || categories[0];
  const offers = categories.length > 2 ? selected[2] : all;
  const filters = categories.length > 2 ? stSwitch('class="small" aria-label="Filter proposals"', categories.map(([k, t, items]) => [k, t, { badge: items.length }]), selected[0], { act: "tf", tf: "filter" }) : "";
  // Keep the user's choice by club, even after a counter changes the order.
  const current = offers.find((o) => o.club === st.review) || offers[0];
  const other = !closing && all.find((o) => o.club === st.compare && o.club !== current?.club);
  st.review = current?.club ?? null;
  st.compare = other?.club ?? null;
  const waiting = s.bids.filter((b) => b.state === "waiting");
  const passed = s.bids.filter((b) => ["passed", "dropped", "ended", "lapsed"].includes(b.state));
  const others = [...waiting, ...passed].map((b) => `<tr><td>${tfClub(b.team)}</td><td>${b.state === "waiting" ? `Reply due ${esc(s.replies_at || b.due)}` : esc(b.words)}</td></tr>`).join("");
  const log = s.log.slice().reverse().map((l) => `<div><span class="d">${esc(l.date)}</span><span style="${l.you ? "color:var(--fg)" : ""}">${esc(l.text)}</span></div>`).join("");
  const due = esc(s.replies_at || s.next_due);
  const empty = waiting.length
    ? stEmpty("", "Waiting for proposals", `${s.replies_at ? "All replies" : "Next reply"} due ${due}. Use Continue to advance the game clock.`, '<button class="st-btn small primary" data-act="continue">Continue</button>')
    : s.closed ? stEmpty("", "Request closed.", "You can shop another player.", tfBtn("another", "Choose a player"))
    : stEmpty("", "No offers on the table.", "See each club’s response below. Close this request to change your terms or shop another player.");
  let board;
  if (!current) {
    board = `<div class="panel"><div class="body">${empty}</div></div>`;
  } else if (other) {
    const gap = Math.abs(current.package.worth - other.package.worth);
    const top = current.package.worth > other.package.worth ? current : other;
    board = `<div class="p3-match-head">${tfBtn("list", "Back to offers")}<b>${gap ? `${esc(top.team.name)} offer ${numText(gap)} more points` : "Equal value on your chart"}</b></div>
      <div class="p3-pair">${tfOfferDetail(x, current, other, all, "review", closing)}${tfOfferDetail(x, other, current, all, "compare", closing)}</div>`;
  } else {
    const next = offers.find((o) => o !== current) || all.find((o) => o !== current);
    board = `<div class="p3-pair">
      <section class="panel p3-incoming" aria-label="Trade proposals">
        <div class="p3-choices">${filters || `<b>${all.length === 1 ? "Proposal" : "Proposals"}</b>`}
          ${next && !closing ? tfBtn("compare", "Compare", { club: next.club }) : ""}</div>
        <div class="p3-offer-list">${offers.map((o) => tfOfferRow(o, o === current)).join("")}</div>
      </section>
      ${tfOfferDetail(x, current, null, all, "review", closing)}
    </div>`;
  }
  const status = s.closed ? "Request closed" : closing ? "In closing" : s.open ? "Whole league" : "Private calls";
  const trust = !x.mood.knows ? "Unaware" : x.player.wants_out ? "Wants a trade" : x.mood.trust >= 60 ? "Fine" : x.mood.trust >= 35 ? "Unsettled" : "Angry";
  return `${board}
    <div class="p3-request-line">
      <span><b>${status}</b> · ${s.count.called} contacted · ${passed.length} without offers${waiting.length ? ` · ${waiting.length} pending · Due ${due}` : ""}</span>
      <span title="${esc(x.mood.words)}">Player trust · <b>${trust}</b></span>
      ${s.closed ? (x.player.mine ? tfBtn("tab", "Set new terms", { t: "shop" }) : tfBtn("another", "Shop another player")) : closing ? "" : tfBtn("close", "Close request")}
    </div>
    ${others ? `<details class="panel" ${!all.length && !waiting.length ? "open" : ""}><summary>Other responses · ${passed.length + waiting.length}</summary>
      ${stTable('class="p3-t"', '<tr><th>Club</th><th>Response</th></tr>', others, { text: true })}</details>` : ""}
    <details class="panel"><summary>Call log · since ${esc(s.opened)}</summary><div class="p3-log">${log}</div></details>`;
}

function tfTalks(x, st) {
  const s = x.shop, t = x.talk;
  if (!s || !t) return `<div class="panel"><div class="body">${stEmpty("", "No offer to talk over.", "Offers land on the Offers tab.")}</div></div>`;
  st.club = t.club;
  const bid = s.bids.find((b) => b.club === t.club);
  const give = x.player.points;
  // The counter starts as their offer, ticked; `c` is what it comes to now.
  const c = t.counter;
  if (!c) st.want = null;
  const ticked = new Set(c ? c.picks.map(tfKey) : []);
  const offered = new Set(c ? c.offer.map(tfKey) : []);
  const row = (on, act, cells) => `<tr class="${on ? "on" : ""}" data-act="tf" ${act} style="cursor:pointer"><td style="width:34px"><span class="p3-cb ${on ? "on" : ""}"></span></td>${cells}</tr>`;
  const tag = (yes) => (yes ? ' <span class="p3-tag gold">Offered</span>' : "");
  const men = c ? c.men.map((p) => row(c.back.includes(p.id), `data-tf="tman" data-id="${p.id}"`,
    `<td>${playerLink(p.id, p.name)}${tag(p.offered)}</td><td>player · ${esc(p.pos)} · ${p.age}</td><td class="num">${p.points}</td>`)).join("") : "";
  // Their offered picks first, then the rest they own.
  const picks = t.picks.slice().sort((a, b) => offered.has(tfKey(b)) - offered.has(tfKey(a)))
    .map((p) => row(ticked.has(tfKey(p)), `data-tf="tpick" data-k="${tfKey(p)}"`,
      `<td>${tfPick(p)}${tag(offered.has(tfKey(p)))}</td><td>${p.orig === t.club && !p.comp ? "their own" : p.comp ? "compensatory" : "from the " + esc(p.from.name)} · ${esc(p.place)}</td><td class="num">${p.points}</td>`)).join("");
  const mine = c && c.change ? row(c.keeps_change, 'data-tf="tchange"',
    `<td>You add your ${tfPick(c.change)}</td><td>goes to them with him</td><td class="num">−${c.change.points}</td>`) : "";
  const changes = !c || c.stop ? "" : c.same ? "Their offer as it is"
    : [...c.added.map((w) => `+ ${esc(w)}`), ...c.dropped.map((w) => `− ${esc(w)}`)].join("<br>");
  const get = c && !c.stop ? c.after : 0;
  const th = t.lines.map((l) => `<div class="${l.you ? "me" : ""}"><span class="who">${l.you ? "You" : esc(t.gm)}</span><span class="txt">${esc(l.text)}</span></div>`).join("") || `<div><span class="who">${esc(t.gm)}</span><span class="txt">${bid && bid.package ? esc("We'd give " + bid.package.text + ".") : ""}</span></div>`;
  const rivals = t.rivals.filter((r) => r.true || r.believe > 0).slice(0, 4).map((r) => {
    const on = st.rival === r.club;
    const lvl = r.believe;
    const words = r.true ? "he'll believe it" : lvl >= 50 ? "he might believe it" : lvl >= 25 ? "he probably won't believe it" : "he won't believe it";
    return `<div class="p3-opt ${on ? "on" : ""}" data-act="tf" data-tf="rival" data-club="${r.club}" data-bluff="${r.true ? 0 : 1}" style="cursor:pointer"><span class="p3-rad"></span><div><b>${r.true ? `${esc(r.team.name)} offer more` : `Say ${esc(r.team.name)} offer more`}</b><span class="t2">${r.true ? `True: ${esc(r.package ? r.package.text : "")}. He raises toward his top, or drops out if it's past it.` : "A bluff. He judges it on their need, their cap and their season. Caught, it costs his trust in you for a year."}</span><div style="display:grid;grid-template-columns:auto 120px;gap:12px;align-items:center;margin-top:8px"><span class="t3">Your staff: ${words}</span>${tfBar(lvl, 100)}</div></div><span class="p3-tag ${r.true ? "" : "gold"}">${r.true ? "True" : "Bluff"}</span></div>`;
  }).join("");
  const offerOn = bid && bid.state === "offer" && (!s.closing || s.closing.result);
  // A league request can leave thirty clubs to talk to: one menu, best offer first.
  const open = s.bids.filter((b) => b.state === "offer" && b.package && b.club !== t.club).sort((a, b) => b.package.worth - a.package.worth);
  const others = open.length ? stMenu('data-tf-talk aria-label="Another club to talk to"', [["", `${open.length} other offer${open.length === 1 ? "" : "s"}…`], ...open.map((b) => [b.club, `${b.team.name} · ${numText(b.package.worth)} pts`])], "") : "";
  return `<div class="p3-grid p3-g11">
      <div style="display:grid;gap:18px">
        <div class="panel"><h2><span class="p3-club">${mark(t.team, 22)} Talks with ${teamLink(t.team)}</span> <small>GM ${esc(t.gm)}</small></h2>
          ${c ? `<div class="p3-cells" style="border-bottom:1px solid var(--hair)"><div><span class="lb">You give</span><b>${give} pts</b><span class="t3">${esc(x.player.name)}</span></div><div><span class="lb">You get</span><b>${c.stop ? "Nothing" : `${numText(get)} pts`}</b><span class="t3">${esc(c.stop || c.text)}</span></div><div><span class="lb">Their offer → yours</span><b style="color:var(--gold)">${numText(c.before)} → ${c.stop ? "-" : numText(get)} pts</b><span class="t3">${changes}</span></div></div>
          <div class="body" style="padding-bottom:6px"><span class="lb">Their offer is ticked · add or take away</span></div>
          ${stTable('class="p3-t"', `<tr><th></th><th>Pick or player</th><th>From</th><th class="num">Points</th></tr>`, men + picks + mine, { text: true })}
          ${bid ? tfEarlier(bid) : ""}` : ""}
          <div class="body" style="border-top:1px solid var(--hair)"><div style="display:grid;grid-template-columns:auto 1fr;gap:16px;align-items:center"><span class="lb">Their patience</span><div style="display:flex;gap:14px;align-items:center">${tfSeg(Math.round((bid ? bid.patience : 0) / 10), 10)}<span class="t3">your staff's read; asking for more can end the talks</span></div></div>${others ? `<div class="st-actions"><span class="t3">Talk to another club</span>${others}</div>` : ""}</div></div>
      </div>
      <div style="display:grid;gap:18px">
        <div class="panel"><h2>The talks <small>he opened below his top price</small></h2><div class="p3-th">${th}</div></div>
        <div class="panel"><h2>Tell him a rival offers more</h2><div class="body">${rivals || '<span class="t3">No club to name.</span>'}
          <div>${tfBtn("tell", "Tell him", {}, "glass", !offerOn || st.rival == null)}</div></div></div>
      </div></div>
    ${tfAct(offerOn ? tfBtn("walk", "Walk away", { club: t.club }) : "", offerOn ? `Their offer stands until ${esc(bid.until)}${c && !c.same && !c.stop ? " · accepting takes their offer, not your changes" : ""}` : esc(bid ? bid.words : ""), offerOn ? tfBtn("accept", "Accept their offer", { club: t.club }) + " " + tfBtn("counter", c && !c.same ? (c.less ? "Ask for less" : "Send this counter") : "Ask for more", { club: t.club }, "primary", !!(c && c.stop)) : "")}`;
}

function tfClosing(x) {
  const s = x.shop, c = s && s.closing;
  if (!c) return `<div class="panel"><div class="body">${stEmpty("", "Nothing is closing.", "Accept an offer first.")}</div></div>`;
  const steps = [...c.owners, ...(c.deal ? [c.deal] : []), c.physical];
  const done = steps.filter((x) => x.done === true).length;
  const now = steps.findIndex((x) => x.done == null);
  const waits = c.result === "Agreed";
  const finished = c.result === "Done" || waits;
  const left = steps.length - done;
  const step = (k, st) => {
    const cls = st.done === true ? "done" : st.done === false ? "" : k === now ? "now" : "";
    const tag = st.done === true ? '<span class="p3-tag">Done</span>' : st.done === false ? '<span class="p3-tag gold">Failed</span>' : `<span class="p3-tag gold">${esc(st.due)}</span>`;
    const what = st.what === "The physical" ? "Their doctors read his record and examine him. A new finding can cut the price or end the deal." : st.what === "His new deal with them" ? `${c.ext ? `${c.ext.years} years at ${foM(c.ext.apy)} a year. ` : ""}The offer hangs on it: no deal, no trade.` : "A big move, and their owner has the final say on those.";
    return `<div class="${cls}"><span class="p3-n ${st.done === true ? "done" : ""}">${st.done === true ? "✓" : k + 1}</span><div><b>${esc(st.what)}</b><span class="t2">${what}</span></div>${tag}</div>`;
  };
  const cap = c.cap;
  const deadPct = cap.hit > 0 ? Math.min(100, (100 * cap.dead) / cap.hit) : 0;
  const revised = c.revised ? `<div class="p3-note"><b>Their doctors found something.</b> They now offer ${esc(c.revised.text)}. ${tfBtn("revised", "Take the new terms", { yes: 1 }, "primary")} ${tfBtn("revised", "Walk away", { yes: 0 })}</div>` : "";
  const result = c.result ? `<div class="p3-note"><b>${waits ? `The trade is agreed.${x.later ? ` It becomes official on ${esc(x.later.date)}.` : ""}` : finished ? "The trade is done." : esc(c.result)}</b></div>` : "";
  return `${revised}${result}<div class="p3-grid p3-g21">
      <div class="panel"><h2><span class="p3-club">${mark(c.team, 22)} ${finished && !waits ? "Traded to" : "Agreed with"} ${teamLink(c.team)}</span> <small>${waits ? "it waits for the new league year" : finished ? "the trade is on the books" : c.result ? "the deal fell through" : `${left} step${left === 1 ? "" : "s"} before it counts`}</small></h2>
        <div class="p3-cells" style="border-bottom:1px solid var(--hair)"><div><span class="lb">You give</span><b>${esc(x.player.name)}</b><span class="t3">${esc(x.player.pos)} · ${x.player.age} · ${foM(x.player.hit)}</span></div><div><span class="lb">You get</span><b>${c.package.worth} pts</b><span class="t3">${esc(c.package.text)}</span></div><div><span class="lb">Progress</span><b>${done} of ${steps.length} done</b><div class="p3-bar" style="margin-top:4px"><i class="f" style="width:${(100 * done) / steps.length}%"></i></div></div></div>
        <div class="p3-steps">${steps.map((st, k) => step(k, st)).join("")}</div></div>
      <div style="display:grid;gap:18px">
        <div class="panel"><h2>What it does to your cap</h2>
          <div class="p3-cells" style="grid-auto-flow:row;grid-template-columns:1fr 1fr"><div><span class="lb">Cap hit gone</span><b>${foM(cap.hit)}</b><span class="t3">${x.later ? `in ${x.later.year}` : "this year"}</span></div><div><span class="lb">Dead money</span><b>${foM(cap.dead)}</b><span class="t3">${cap.paydown ? "his bonus, pay so far and the pay-down" : "his bonus and pay so far"}</span></div><div style="border-top:1px solid var(--hair)"><span class="lb">Pay-down</span><b>${cap.paydown ? foM(cap.paydown) : "None"}</b><span class="t3">${cap.paydown ? "stays on your cap" : "he fit their cap"}</span></div><div style="border-top:1px solid var(--hair)"><span class="lb">Coming back</span><b>${foM(cap.back)}</b><span class="t3">players in the deal</span></div></div>
          <div class="body" style="border-top:1px solid var(--hair)"><div class="p3-bar tall"><i class="f hatch" style="width:${deadPct}%"></i><i class="f" style="left:${deadPct}%;width:${100 - deadPct}%"></i></div><span class="t3">Hatched: dead money still on your cap. Solid: his pay that leaves. In all ${cap.saved < 0 ? `${foM(-cap.saved)} more on your cap` : `${foM(cap.saved)} freed`} ${x.later ? `in ${x.later.year}` : "this year"}.</span></div></div>
        <div class="panel"><h2>How he's taking it</h2><div class="body"><b class="tx">${x.player.wants_out || x.mood.trust >= 60 ? "Ready to go" : x.mood.trust >= 35 ? "Unsettled" : "Angry"}</b><span class="t2">${esc(x.mood.words)}</span></div></div>
      </div></div>
    ${c.result ? tfAct(tfBtn("go_offers", "Back to the offers"), waits ? "See it on the Trades screen under Agreed" : finished ? "The trade is on the books" : "The deal fell through", tfBtn("another", "Shop another player", {}, "primary")) : tfAct(tfBtn("go_offers", "Back to the offers"), "A trade counts only after the physical", tfBtn("noop", "Complete after the physical", {}, "primary", true))}`;
}

function tfDraft(x, st) {
  const d = x.draft;
  if (!d) return `<div class="panel"><div class="body">${stEmpty("", "The finder works in the war room on draft night.", "The draft isn't live.")}</div></div>`;
  const rail = d.strip.map((r) => `<div class="${r.now ? "now" : ""} ${r.mine ? "you" : ""}"><span class="lbl">${r.now ? "On the clock" : r.mine ? "You" : "&nbsp;"}</span><b>${r.pick}</b>${mark(r.team, 24)}<span>${esc(r.team.name.split(" ").pop())}</span></div>`).join("");
  const offers = d.offers.map((o, k) => `<tr class="${k === 0 ? "on" : ""}"><td>${tfClub(o.from)}</td><td>${o.gets.map(esc).join(" + ")}</td><td>${o.after ? `they want ${playerLink(o.after.id, o.after.name)}` : ""}</td><td><div class="p3-row-act">${tfBtn("daccept", "Accept", { k }, "primary")}</div></td></tr>`).join("");
  const nights = d.nights.map((n, k) => `<tr class="${k === 0 ? "on" : ""}"><td>${tfClub(n.team)}</td><td>${n.slots.map((s) => `pick ${s}`).join(" + ")}</td><td class="num">${n.worth}</td><td><div class="p3-row-act">${tfBtn("night", "Accept", { club: n.club }, "primary")}</div></td></tr>`).join("");
  const q = d.quotes[0];
  return `<div class="p3-sumbar"><div class="p3-cells">
      <div><span class="lb">On the clock</span><b>Pick ${d.pick}</b><span class="t3">${d.on_clock ? "you're on the clock" : d.my_next ? `you pick at ${d.my_next}` : "no more picks tonight"}</span></div>
      <div><span class="lb">Your pick</span><b>${d.my_next ? `Pick ${d.my_next}` : "-"}</b><span class="t3">round ${d.round ?? "-"}</span></div>
      <div><span class="lb">Player in play</span><b>${esc(x.player.name)} · ${esc(x.player.pos)} · ${x.player.age}</b><span class="t3">${x.player.points} pts to you</span></div>
    </div><div class="p3-rail">${rail}</div></div>
    ${d.on_clock ? `<div class="panel"><h2>Shopping your pick <small>every call holds only while the clock runs</small></h2>${stTable('class="p3-t"', `<tr><th>Club</th><th>They give</th><th></th><th></th></tr>`, `${offers || `<tr><td colspan="4">${stEmpty("", "No calls for this pick.")}</td></tr>`}`, { text: true })}</div>` : ""}
    <div class="p3-grid p3-g11">
      <div class="panel"><h2>Shop a player tonight <small>for picks in this draft</small></h2>${stTable('class="p3-t"', `<tr><th>Club</th><th>They give</th><th class="num">On your chart</th><th></th></tr>`, `${nights || `<tr><td colspan="4">${stEmpty("", `No club gives tonight's picks for ${esc(x.player.name)}.`)}</td></tr>`}`, { text: true })}</div>
      <div class="panel"><h2>Moving up</h2>${d.quotes.length ? `${stTable('class="p3-t"', "", `${d.quotes.map((q) => `<tr><td><b>Pick ${q.pick}</b><small>${teamLink(q.from)}</small></td><td>for ${q.gets.map(esc).join(" + ")}</td><td>${tfBtn("up", "Move up", { slot: q.slot })}</td></tr>`).join("")}`, { text: true })}` : '<div class="body"><span class="t3">Nobody between here and your pick will move down for what you have.</span></div>'}</div>
    </div>
    ${tfAct(q ? tfBtn("up", `Move up to ${q.pick}`, { slot: q.slot }) : "", "Clubs answer within minutes tonight", '<a class="st-btn small glass" data-go="warroom">Back to the war room</a>')}`;
}

function tfMove(x, st) {
  const m = x.move;
  if (!m) return "";
  const opts = m.options.slice(0, 8);
  if (st.dump == null && opts.length) st.dump = opts[0].club;
  const hit = Math.max(1, x.player.hit);
  const what = (o) => {
    const parts = [];
    if (o.paydown) parts.push(`<span class="p3-pk"><b>Pay ${o.paydown === 0.5 ? "half" : "a quarter"} down</b></span>`);
    if (o.back) parts.push(`<span class="p3-pk"><b>Their deal back</b><span>${esc(o.back.name)} · ${esc(o.back.pos)} · ${o.back.age}</span></span>`);
    parts.push(...o.picks.map(tfPick));
    if (!parts.length) parts.push('<span class="p3-pk"><b>Nothing</b><span>they take him as he is</span></span>');
    return `<div class="p3-pks">${parts.join("")}</div>`;
  };
  const rows = opts.map((o) => {
    const on = st.dump === o.club;
    const dp = Math.min(100, (100 * o.dead) / hit), sp = Math.max(0, Math.min(100 - dp, (100 * o.saved) / hit));
    return `<tr class="${on ? "on" : ""}" data-act="tf" data-tf="dump" data-club="${o.club}" style="cursor:pointer"><td style="width:34px"><span class="p3-rad" style="display:block;${on ? "box-shadow:inset 0 0 0 5px var(--fg)" : ""}"></span></td>
      <td>${tfClub(o.team)}</td><td>${what(o)}<div class="t3" style="margin-top:6px">${o.cost > 0 ? `${o.cost} pts on your chart` : "costs you no picks"}</div></td>
      <td class="num">${foM(o.dead)}</td><td class="num">${foM(o.saved)}</td>
      <td style="min-width:170px"><div class="p3-bar tall"><i class="f hatch" style="width:${dp}%"></i><i class="f" style="left:${dp}%;width:${sp}%"></i></div><div class="t3" style="margin-top:6px">${o.back ? "Their deal comes back to you" : `of his ${foM(x.player.hit)}`}</div></td></tr>`;
  }).join("");
  const sel = opts.find((o) => o.club === st.dump);
  const rel = m.release;
  return `${m.worth < 0 ? `<div class="p3-note"><b>Nobody takes his deal as it is.</b> Every club's read has him worth less than his pay (${m.worth} pts to you). To move him you pay with a pick, take a worse deal back or pay part of his salary down.</div>` : `<div class="p3-note"><b>His deal still has value</b> (${m.worth} pts to you). Shop him for offers instead; these are the prices to move him for nothing back.</div>`}
    <div class="panel"><h2>What it costs, club by club <small>cheapest first · hatched is your dead money, solid is cap saved ${x.later ? `in ${x.later.year}` : "this year"}</small></h2>
      ${stTable('class="p3-t"', `<tr><th></th><th>Club</th><th>What it takes</th><th class="num">Your dead money</th><th class="num">Cap saved</th><th></th></tr>`, `${rows || `<tr><td colspan="6">${stEmpty("", "No club takes him on any terms.")}</td></tr>`}`, { text: true, pin: 2 })}
      ${rel ? `<div class="body" style="border-top:1px solid var(--hair)"><span class="t2"><b style="color:var(--fg)">Or release him.</b> No pick leaves: ${foM(rel.dead)} lands on your cap now${rel.later ? ` and ${foM(rel.later)} next year` : ""}, saving ${foM(rel.saved)} this year.</span><span class="t3">Real example: in 2017 Houston gave Cleveland a second-round pick to take Brock Osweiler's contract.</span></div>` : ""}</div>
    ${tfAct(`<a class="st-btn small glass" data-go="fo_cap">Open the cap sheet</a>`, sel ? `${esc(sel.team.name)} · ${sel.cost > 0 ? sel.cost + " pts" : "no picks"}` : "", tfBtn("dumpgo", "Make this offer", {}, "primary", !sel))}`;
}

// The desk shortcut always asks for the best offers with no salary pay-down.
// The detailed route can set different terms or choose individual clubs.
async function tfRequest(options) {
  const { id, open, ask, paydown, agent, clubs } = options;
  const from = S.route;
  try {
    await api("tf_start", { id, open, ask, paydown, agent, clubs: open ? [] : clubs });
    peekForget();
    S.status = null;
    foTrade().request = null;
    if (S.route === from) go("fo_finder", { id, tab: "offers" }, { push: from.screen !== "fo_finder" });
  } catch (e) { toast(e.message || String(e)); }
}

// Reviewing a bid only changes the view. Settlement always goes through
// the normal trade commands and confirmation.
async function tfReview(el, selector, showPackage = false) {
  const frame = el.closest(".beside") ? ".beside" : ".view";
  const scroll = el.closest(".p3-offer-list")?.scrollTop || 0;
  await refresh(el);
  // The main frame, including .view, is replaced on a refresh.
  const root = $(frame);
  const list = root?.querySelector(".p3-offer-list");
  const target = root?.querySelector(selector);
  if (list) list.scrollTop = scroll;
  if (target) {
    target.focus({ preventScroll: true });
    target.scrollIntoView({ block: "nearest" });
  }
  const detail = root?.querySelector(".p3-bid");
  if (showPackage && detail && list && detail.getBoundingClientRect().top >= list.getBoundingClientRect().bottom) {
    detail.scrollIntoView({ block: "nearest" });
  }
}

// Opens the talks with one club, from its offer or from another club's talks.
function tfTalk(club) {
  const st = tfState();
  Object.assign(st, { club, want: null, rival: null, tab: "talks", review: club });
  if (st.compare != null) st.filter = "all";
  st.compare = null;
  foRedraw();
}

document.addEventListener("change", async (ev) => {
  if (ev.target.dataset.tfTalk != null && ev.target.value) { tfTalk(Number(ev.target.value)); return; }
  const side = ev.target.dataset.tfCompare;
  if (side !== "review" && side !== "compare") return;
  const st = tfState();
  st[side] = Number(ev.target.value);
  if (side === "review") st.filter = "all";
  await tfReview(ev.target, `[data-tf-compare="${side}"]`);
});

document.addEventListener("click", async (ev) => {
  const el = ev.target.closest("[data-act=tf]");
  if (!el || el.disabled) return;
  const d = el.dataset;
  const st = tfState();
  const club = d.club != null ? Number(d.club) : undefined;
  const run = async (cmd, args, after) => {
    try {
      const r = await api(cmd, { id: st.id, ...args });
      if (r && r.text) toast(r.text);
      if (after) after(r);
      peekForget();
      S.status = null;
    } catch (e) { toast(e.message || String(e)); }
    foRedraw();
  };
  // Its control says it is busy while the game works on it (`acting`).
  await acting(el, ev, async () => {
    switch (d.tf) {
      case "tab":
        if (st.tab === "offers" && d.t === "talks" && st.club !== st.review) {
          st.club = st.review;
          st.want = null;
          st.rival = null;
        }
        st.tab = d.t;
        foRedraw();
        break;
      case "pick": go("fo_finder", { id: Number(d.id) }); break;
      case "mode": st.open = d.v === "1"; foRedraw(); break;
      case "ask": st.ask = d.v; foRedraw(); break;
      case "paydown": st.paydown = Number(d.v); foRedraw(); break;
      case "agent": st.agent = !st.agent; foRedraw(); break;
      case "club": { const i = st.clubs.indexOf(club); if (i >= 0) st.clubs.splice(i, 1); else st.clubs.push(club); foRedraw(); break; }
      case "league": await tfRequest(tfDefaults(Number(d.id))); break;
      case "start": await tfRequest(st); break;
      case "filter": st.filter = d.v; st.review = null; await tfReview(el, '[data-tf="filter"][aria-pressed="true"]'); break;
      case "review": st.review = club; await tfReview(el, '[data-tf="review"][aria-pressed="true"]', true); break;
      case "compare": st.compare = club; await tfReview(el, '[data-tf="list"]'); break;
      case "list": st.compare = null; await tfReview(el, '[data-tf="review"][aria-pressed="true"]'); break;
      case "go_offers": st.tab = "offers"; foRedraw(); break;
      case "another": go("fo_finder", { pick: true }); break;
      case "talk": tfTalk(club); break;
      case "tpick":
      case "tman":
      case "tchange": {
        // From the ticks on screen: one more, or one fewer.
        const c = tfTicks;
        if (!c) break;
        const flip = (list, v) => (list.includes(v) ? list.filter((a) => a !== v) : [...list, v]);
        const keys = c.picks.map(tfKey);
        st.want = { club: c.club, sig: c.sig, picks: (d.tf === "tpick" ? flip(keys, d.k) : keys).map(tfUnkey), back: d.tf === "tman" ? flip(c.back, Number(d.id)) : c.back, change: d.tf === "tchange" ? !c.keeps_change : c.keeps_change };
        foRedraw();
        break;
      }
      case "counter":
        await run("tf_counter", { club, want: st.want && st.want.club === club ? st.want : undefined }, () => { st.want = null; });
        break;
      case "earlier": {
        const pk = tfOpen.get(club);
        if (pk) await run("tf_counter", { club, want: tfWantOf(pk) }, () => { st.want = null; });
        break;
      }
      case "rival": st.rival = club; st.bluff = d.bluff === "1"; foRedraw(); break;
      case "tell": await run("tf_rival", { club: st.club, rival: st.rival, bluff: st.bluff }, () => { st.rival = null; }); break;
      case "accept": await run("tf_accept", { club }, () => { st.tab = "closing"; }); break;
      case "lapse": await run("tf_lapse", { club, walk: false }); break;
      case "walk": await run("tf_lapse", { club, walk: true }, () => { st.tab = "offers"; }); break;
      case "close": await run("tf_close", {}, () => { Object.assign(st, tfDefaults(st.id)); }); break;
      case "revised": await run("tf_revised", { yes: d.yes === "1" }); break;
      case "dump": st.dump = club; foRedraw(); break;
      case "dumpgo": await run("tf_dump", { club: st.dump }, () => { st.dump = null; st.id = null; st.tab = "shop"; S.route.args.of = null; }); break;
      case "night": await run("tf_night", { club }); break;
      case "daccept": await run("draft_accept", { offer: Number(d.k) }); break;
      case "up": await run("draft_trade_up", { slot: Number(d.slot) }); break;
    }
  });
});
