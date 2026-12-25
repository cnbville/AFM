// A pro's money: the Contract, Financials and Career earnings tabs (Codex's
// NFL contract pages, built on the game's own reads 2026-12-24). The game
// sends every figure: what the deal has paid this year and has still to pay,
// what a release or a trade would cost each club. Nothing is worked out here
// but sums of rows already sent. Dollars are every dollar (moneyFull).
// The contract is a schedule and Career earnings what was really paid: the
// two are never mixed.

const ctrCash = (n) => (n == null ? "—" : moneyFull(n));
const ctrShare = (y) => (y.limit ? `${numText((100 * y.hit) / y.limit, 2)}% of the league cap` : "No cap this year");
const ctrFact = (label, value, note = "") => `<div><span class="st-label">${esc(label)}</span><strong>${esc(value)}</strong><small>${esc(note)}</small></div>`;
const ctrLine = (label, value, total = false) => `<div${total ? ' class="ctr-total"' : ""}><dt>${esc(label)}</dt><dd>${esc(value)}</dd></div>`;
const ctrAmt = (label, amount, total) => ctrLine(label, ctrCash(amount), total);
const ctrPanel = (title, rows, note = "") => `<section class="panel"><h2>${esc(title)}</h2><dl class="ctr-list">${rows}</dl>${note ? `<p class="ctr-note">${esc(note)}</p>` : ""}</section>`;
const ctrTab = (name, words) => `<a class="link" data-act="tab" data-key="ptab" data-t="${esc(name)}" data-v="tab">${esc(words)}</a>`;
const ctrClubs = (r) => (r.clubs.length ? r.clubs.join(" → ") : "—");

// How he came into the league, for the hero and Career earnings.
function ctrEntry(f) {
  const d = f.draft;
  return d ? `${d.year} NFL Draft · Round ${d.round}, pick ${d.pick} · ${d.team}` : `Pro since ${f.first_year} · ${f.undrafted ? "Undrafted" : "Draft record unavailable"}`;
}

function ctrEarnings(p) {
  const f = p.pro.finance;
  const rows = f.history;
  const nfl = rows.filter((r) => r.league === "NFL");
  const peak = Math.max(0, ...rows.map((r) => r.pay));
  const playoffs = rows.reduce((n, r) => n + r.postseason, 0);
  const best = [...rows].reverse().find((r) => peak > 0 && r.pay === peak);
  const facts = `<div class="panel ctr-facts">
    ${ctrFact("Pro since", f.first_year, f.draft ? `Round ${f.draft.round} · No. ${f.draft.pick}` : f.undrafted ? "Undrafted" : "Draft record unavailable")}
    ${ctrFact("First NFL appearance", f.debut ?? "—", f.debut ? "First season with a game" : "No NFL game yet")}
    ${ctrFact("Career earnings", ctrCash(f.earnings), playoffs ? `${ctrCash(playoffs)} of it for the playoffs` : "Everything he has been paid")}
    ${ctrFact("Highest season", ctrCash(best ? best.pay : null), best ? `${best.year} · ${ctrClubs(best)}` : "Nothing paid yet")}
  </div>`;
  const body = [...rows].reverse().map((r) => `<tr${r.year === f.year && r.league === "NFL" ? ' class="on"' : ""}><td class="l"><b>${r.year}</b></td><td class="l">${esc(ctrClubs(r))}${r.league !== "NFL" ? ` <span class="muted">${esc(r.league)}</span>` : ""}${r.early ? ' <span class="muted">before the season</span>' : ""}</td>
      <td>${r.games}</td><td>${r.starts}</td><td>${r.weeks || "—"}</td><td>${r.ps || "—"}</td><td>${r.ir || "—"}</td><td>${r.postseason ? ctrCash(r.postseason) : "—"}</td>
      <td><span class="ctr-pay"><i aria-hidden="true" style="--share:${peak ? (100 * Math.max(0, r.pay)) / peak : 0}%"></i>${ctrCash(r.pay)}</span></td><td>${ctrCash(r.total)}</td></tr>`).join("");
  const ledger = body
    ? stTable('class="dense" data-key="player-pay"', '<tr><th class="l">Season</th><th class="l">Clubs</th><th>Games</th><th>Starts</th><th>Full pay wks</th><th>PS wks</th><th>IR wks</th><th>Playoffs</th><th>Paid</th><th>Running total</th></tr>', body, { cols: false, find: false })
    : stEmpty("", "No pay yet.", "His first check comes with his first week on a club's books, or a bonus when he signs.");
  const gap = Math.abs(f.earnings - f.recorded) >= 1;
  const missing = nfl.length && nfl[0].year > f.first_year;
  return `<div class="ctr">${facts}
    <section class="panel"><h2>Season by season <small>Through ${esc(f.today)}</small></h2>${ledger}
    <p class="ctr-note">Paid is what he was really handed that season: his weekly checks, bonuses when they came due, less fines and games he was suspended without pay. Playoffs is the part of it the league paid him for playoff games: a set amount a round, the same for every man who qualifies, and on no club's cap. Clubs lists every club he played for that season, in order.${missing ? ` His seasons before ${nfl[0].year} came before the world's records.` : ""}${gap ? ` The seasons add to ${ctrCash(f.recorded)}; his career total counts ${ctrCash(f.earnings - f.recorded)} more from seasons before the world's records.` : ""}</p></section>
    <div class="ctr-grid">
      ${ctrPanel("League entry", ctrLine("Entry", ctrEntry(f)) + ctrLine("First club", f.first_club || "Unknown") + ctrLine("Status", f.status))}
      ${ctrPanel("Service time", ctrLine("Accrued seasons", f.accrued) + ctrLine("Credited seasons", f.credited) + (f.tags ? ctrLine("Times tagged", f.tags) : ""), "Accrued seasons decide his free agency: four make him unrestricted. Credited seasons set his minimum salary and count toward his pension.")}
    </div></div>`;
}

// This league year's checks: the weeks this deal covers start where it
// began here (signed, claimed or traded for in season), not at week 1.
function ctrChecks(f, n) {
  const c = n.checks;
  const head = `<section class="panel ctr-checks"><h2>${f.year} pay so far <small>${esc(f.today)}</small></h2>`;
  const totals = `<dl class="ctr-list">${ctrAmt("Paid so far, bonuses included", n.paid)}${ctrAmt("Still to come", n.to_come)}${n.docked ? ctrAmt(`Lost to a suspension (${n.docked_games} game${n.docked_games === 1 ? "" : "s"})`, n.docked) : ""}</dl>`;
  if (!c) return `${head}${totals}</section>`;
  const mine = c.of - c.begun;
  const done = c.paid - c.begun;
  const bar = mine > 0 ? `<div class="ctr-weeks"><div><span>${done} of ${mine} weekly checks${c.begun ? ` (he joined after week ${c.begun})` : ""}</span><b>${ctrCash(c.weekly)} a week</b></div>
    <div class="ctr-bar"><i style="width:${(100 * done) / mine}%"></i></div>
    <div><span>Base paid <b>${ctrCash(c.base_paid)}</b></span><span>Base to come <b>${ctrCash(c.base_left)}</b></span></div></div>` : "";
  return `${head}${bar}${totals}<p class="ctr-note">Base salary comes in one check a week over the regular season, the bye included. For what he was paid in other seasons, see ${ctrTab("Career earnings", "Career earnings")}.</p></section>`;
}

function ctrYear(y, deal) {
  if (y.void) return ctrPanel(`${y.year} void year`, ctrAmt("Bonus proration", y.proration) + ctrAmt("Cap charge", y.hit, true), `No salary and no season. The deal ends after ${deal.through}; this year only carries the rest of his bonus on the cap.`);
  const pay = ctrAmt("Base salary", y.base) + ctrAmt("Roster bonus", y.roster) + ctrAmt("Workout bonus", y.workout) + ctrAmt("Per-game bonuses, every game", y.per_game);
  const clauses = y.clauses.map((a) => ctrAmt(`${a.term} · ${a.earned == null ? (a.likely ? "Likely" : "Unlikely") : a.earned ? "Earned" : "Missed"}`, a.amount)).join("");
  const vest = y.injury && y.vests ? `${ctrCash(y.injury)} ${y.vested ? "vested" : "vests if he's still on the roster"} ${y.vests}.` : "";
  const part = y.part != null ? ` He holds ${y.year} in part: this deal carries what was left of the year's ${ctrCash(y.part)} when it began here.` : "";
  return `<div class="ctr-grid">
    ${ctrPanel(`${y.year} his cash`, pay + ctrAmt("Signing and conversion bonuses", y.bonus) + ctrAmt("Cash", y.cash, true), `Incentives come on top.${part}`)}
    ${ctrPanel(`${y.year} the club's cap charge`, pay + ctrAmt("Bonus proration", y.proration) + ctrAmt("Likely incentives", y.ltbe) + ctrAmt("Cap hit", y.hit, true), y.limit ? `${ctrShare(y)}, a limit of ${ctrCash(y.limit)}.` : "No salary cap this year.")}
    ${ctrPanel("Guaranteed base", ctrAmt("Guaranteed", y.guaranteed) + ctrAmt(y.vested ? "Injury guarantee, vested" : "For injury only", y.injury) + ctrAmt("Still guaranteed", y.protected, true), `What has been paid this year comes off the guarantee first. ${vest}`)}
    ${ctrPanel("Incentives", ctrAmt("Likely to be earned", y.ltbe) + ctrAmt("Unlikely to be earned", y.nltbe) + clauses, "Likely incentives count on this year's cap now; unlikely ones when he earns them.")}
  </div>`;
}

function ctrFinancials(p) {
  const f = p.pro.finance, d = f.deal;
  const cur = d.schedule.find((y) => y.year === f.year) || d.schedule.find((y) => y.year > f.year) || d.schedule.at(-1);
  const pick = stSwitch('class="small" aria-label="Contract year"', d.schedule.map((y) => [y.year, `${y.year}${y.void ? " · Void" : ""}`]), cur.year, (year) => `data-ctr-year="${year}"`);
  return `<div class="ctr"><div class="ctr-title"><h2>Cash and cap</h2>${pick}</div>
    ${d.schedule.map((y) => `<div data-ctr-detail="${y.year}"${y === cur ? "" : " hidden"}>${y.year === f.year && d.now ? ctrChecks(f, d.now) : ""}${ctrYear(y, d)}</div>`).join("")}</div>`;
}

// The year switch changes only the open pane (a player opened beside
// another too); nothing is saved.
document.addEventListener("click", (ev) => {
  const pick = ev.target.closest("[data-ctr-year]");
  if (!pick) return;
  const pane = pick.closest(".ctr");
  for (const b of pane.querySelectorAll("[data-ctr-year]")) b.setAttribute("aria-pressed", String(b === pick));
  for (const s of pane.querySelectorAll("[data-ctr-detail]")) s.hidden = s.dataset.ctrDetail !== pick.dataset.ctrYear;
});

// Release and trade today, from the game's one reader of each.
function ctrMoves(f, d) {
  const r = d.release, t = d.trade;
  if (!r && !t) return ctrPanel("Contract status", ctrLine("Club on the deal", d.team) + ctrLine("Status", f.status), d.active ? "He has no cap charge to move this league year." : "He isn't on this club's books now.");
  let rows = "";
  let note = "";
  if (r) {
    rows += ctrAmt(`${f.year} dead money if released`, r.now) + (r.next ? ctrAmt(`${f.year + 1} dead money if released`, r.next) : "");
    if (r.termination) rows += ctrAmt("Of it, termination pay", r.termination);
    // The settlement goes on this year's cap with the dead money.
    const saved = r.saves - (r.settle || 0);
    if (r.settle) rows += ctrAmt(`Injury settlement (${r.settle_weeks} week${r.settle_weeks === 1 ? "" : "s"})`, r.settle);
    rows += ctrAmt(`${f.year} cap ${saved < 0 ? "cost" : "saved"} if released`, Math.abs(saved), true);
    if (r.june) rows += ctrAmt("With a post-June 1 designation: saved", r.june.saves) + ctrAmt(`Then on the ${f.year + 1} cap`, r.june.next);
    note += r.split ? "From 1 June every release splits its dead money over two years. " : "";
    if (r.settle) note += "He's hurt, so a release owes him an injury settlement, on this year's cap too. ";
    if (r.june && r.june_left != null) note += `You have ${r.june_left} of this year's two post-June 1 designations left. `;
    if (r.termination) note += "He's a vested veteran cut after the opener, so he can claim the rest of this season's salary as termination pay. ";
    if (r.guaranteed && r.offsets) note += "His deal has offsets: what his next club pays him comes off the guaranteed money owed. ";
    if (r.locks) note += `${ctrCash(r.locks)} more of his salary becomes guaranteed if he is on the roster when the season starts. `;
    if (r.waivable) note += `He'd go on waivers first: a club that claims him takes his guaranteed pay, leaving ${ctrCash(r.if_claimed)} dead this year. `;
  }
  if (t) {
    rows += ctrAmt("If traded today: the buyer's cap this year", t.buyer, true) + ctrAmt(`The buyer's cap in ${f.year + 1}`, t.buyer_next);
    rows += ctrAmt(`The seller keeps on its ${f.year} cap`, t.seller_now) + (t.seller_next ? ctrAmt(`The seller keeps on its ${f.year + 1} cap`, t.seller_next) : "");
    note += "The buyer takes the pay still to come and his likely incentives; the seller keeps what it has paid him and his bonus. No salary paid down." + (d.no_trade ? " He has a no-trade clause: he has to agree." : "");
  }
  return ctrPanel("Release or trade today", rows, note.trim());
}

function ctrContract(p) {
  const f = p.pro.finance, d = f.deal;
  if (!d) return `<div class="ctr">${stEmpty("", `${esc(f.status)}: no NFL contract`, f.history.length ? "What he was paid each season is on the Career earnings tab." : "He hasn't been paid by a club yet.")}</div>`;
  const y = d.schedule.find((x) => x.year === f.year && !x.void);
  const cap = d.active && p.mine && seatKind() === "nfl" && screens.fo_cap ? linkTo("fo_cap", { id: p.id }, "His row on the cap sheet") : "";
  const period = d.active ? (d.new_from > f.year ? "Upcoming" : "Current") : "Last";
  const terms = `${d.years} year${d.years === 1 ? "" : "s"} · ${ctrCash(d.total)}${d.new_from > d.signed ? " new money" : ""}`;
  const facts = `<div class="panel ctr-facts">
    ${ctrFact(`${f.year} base salary`, ctrCash(y ? y.base : null), y && y.part != null ? `The rest of a ${ctrCash(y.part)} year · ${d.team}` : `${d.kind} · ${d.team}`)}
    ${ctrFact(`${f.year} cash`, ctrCash(y ? y.cash : null), d.now ? `${ctrCash(d.now.paid)} paid so far` : "Before incentives")}
    ${ctrFact("Cap hit", ctrCash(y ? y.hit : null), y ? ctrShare(y) : "No charge this year")}
    ${ctrFact("Still guaranteed", ctrCash(d.protected), `${f.year} on, vested injury pay included`)}
  </div>`;
  const rows = d.schedule.map((r) => `<tr${r.year === f.year ? ' class="on"' : ""}>
    <td class="l"><b>${r.year}</b>${r.void ? " · Void" : r.year === f.year ? " · Now" : ""}${r.part != null ? ' <span class="muted">in part</span>' : ""}</td>
    <td>${ctrCash(r.base)}</td><td>${ctrCash(r.bonus)}</td><td>${ctrCash(r.other_pay)}</td>
    <td>${ctrCash(r.cash)}</td><td>${ctrCash(r.proration)}</td><td><b>${ctrCash(r.hit)}</b></td><td>${ctrCash(r.protected)}</td></tr>`).join("");
  const table = stTable('class="dense" data-key="player-contract"', '<tr><th class="l">Year</th><th>Base</th><th>Bonus cash</th><th>Other pay</th><th>Cash</th><th>Proration</th><th>Cap hit</th><th>Still gtd.</th></tr>', rows, { cols: false, find: false });
  const part = d.schedule.find((r) => r.part != null);
  const injury = d.schedule.filter((r) => r.injury && !r.vested && r.year >= f.year).map((r) => ctrAmt(r.vests ? `For injury only · vests ${r.vests}` : `For injury only · ${r.year}`, r.injury)).join("");
  const o = d.option;
  const opt = o ? ctrLine("Fifth-year option", o.state === "Pending" ? (o.by ? `Decided by ${o.by}${o.price ? ` · ${ctrCash(o.price)}` : ""}` : `Decided in the spring of ${o.decide}`) : o.state) : "";
  const a = d.after;
  return `<div class="ctr"><div class="ctr-title"><h2>${period} contract <small>${esc(terms)}</small></h2><span>${esc(f.today)}${cap ? ` · ${cap}` : ""}</span></div>
    ${facts}
    <section class="panel"><h2>Contract by year <small>${ctrTab("Financials", "Full cash and cap breakdown →")}</small></h2>
    ${table}<p class="ctr-note">Other pay is roster, workout and per-game bonuses. Cap hits include likely incentives. Still guaranteed is what is left after this year's checks so far.${d.schedule.some((r) => r.void) ? " Void years carry only bonus proration." : ""}${part ? ` ${part.year} is held in part: it began here during the season, so it carries what was left of a ${ctrCash(part.part)} year.` : ""}</p></section>
    <div class="ctr-grid">
    ${ctrPanel("Deal terms", ctrLine("Signed", `${d.signed} · ${d.kind}`) + ctrLine("Under contract", `${d.new_from}–${d.through}`) +
      ctrAmt("Average a year", d.apy) + ctrAmt("Signing and conversion bonuses", d.bonus) + ctrAmt("Guaranteed at signing", d.guaranteed) + injury + opt +
      ctrLine("No-trade clause", d.no_trade ? "Yes" : "No") + (d.offsets ? ctrLine("Offset language", "Yes") : "") +
      ctrLine(`After ${a.after}`, a.kind) + (f.agent ? ctrLine("Agent", f.agent.agency ? `${f.agent.name}, ${f.agent.agency}` : f.agent.name) : ""),
      `He'd have ${a.accrued} accrued season${a.accrued === 1 ? "" : "s"} by then if he earns one a year. Four or more make him free to sign anywhere; with fewer his club can keep him with a tender.`)}
    ${ctrMoves(f, d)}
    </div></div>`;
}

playerTab("Contract", { show: (p) => !!(p.pro && p.pro.finance), draw: ctrContract });
playerTab("Financials", { show: (p) => !!(p.pro && p.pro.finance && p.pro.finance.deal && p.pro.finance.deal.schedule.length), draw: ctrFinancials });
playerTab("Career earnings", { show: (p) => !!(p.pro && p.pro.finance), draw: ctrEarnings });
