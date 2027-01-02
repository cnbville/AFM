// How a player came to his club, and trade history (Cain, 2027-01-02): the
// player page's Moves tab and the line under his name, and the Trade history
// page, a club's or the league's, a season at a time. The words come from
// lane_core/journey.rs.

// One thing a club got: a man, or a pick with who it became.
function tradeItem(x) {
  if (x.kind === "man") return `<li>${playerLink(x.id, x.name)}${x.pos ? ` <small class="muted">${esc(x.pos)}</small>` : ""}</li>`;
  const became = (x.became || []).map((b) => `<div class="trc-became">${esc(x.became.length > 1 ? "Maybe" : "Became")} ${playerLink(b.id, b.name)} <small class="muted">${b.pos ? esc(b.pos) + ", " : ""}pick ${b.pick}</small></div>`).join("");
  const small = [x.via && `via ${x.via}`, x.note].filter(Boolean).join(" · ");
  return `<li><span>${esc(x.words)}${small ? ` <small class="muted">${esc(small)}</small>` : ""}</span>${became}</li>`;
}

// A trade: both clubs and what each got.
function tradeCard(t, dated = true) {
  const side = (s) => `<div class="trc-side"><div class="trc-club">${teamChip(s.team, 20)}<small class="muted">got</small></div><ul>${s.gets.map(tradeItem).join("") || '<li class="muted">Nothing on record</li>'}</ul></div>`;
  const date = dated ? `<div class="trc-date">${esc(t.date)}${t.agreed ? ` <small class="muted">agreed ${esc(t.agreed)}</small>` : ""}</div>` : "";
  return `<div class="trc">${date}<div class="trc-sides">${t.sides.map(side).join("")}</div>${t.thin && t.text ? `<p class="trc-text">${rich(t.text)}</p>` : ""}</div>`;
}

// What one thing is, in a few words, for the line under his name.
function tradeWords(x) {
  if (x.kind === "man") return playerLink(x.id, x.name);
  const one = x.became && x.became.length === 1 ? x.became[0] : null;
  return `${esc(x.words)}${one ? ` (${playerLink(one.id, one.name)})` : ""}`;
}

const cameFrom = (m) => /^(Came|Claimed|Taken|Transferred)/.test(m.how);

// The line under his name: how he got here. Drafting is already said by the
// contract line, and a college player's only news is a transfer.
function cameLine(p) {
  const j = p.journey;
  const m = j && j.on_club && !p.joining && j.moves[0];
  if (!m || /^(Drafted|Here|Joined)/.test(m.how) || (p.stage === "College" && !m.from)) return "";
  // Only a trade or a claim takes him "from" a club; a signing only follows it.
  const from = m.from && cameFrom(m) ? ` from ${teamA(m.from)}` : "";
  const theirs = m.trade && m.trade.sides.find((s) => s.team.ref.id !== m.team.ref.id);
  const given = theirs ? theirs.gets.map(tradeWords) : [];
  const gave = given.length ? `, for ${given.length > 1 ? given.slice(0, -1).join(", ") + " and " : ""}${given[given.length - 1]}` : "";
  return `<div class="pjoin"><b>${esc(m.how)}</b>${from}${m.when ? `, ${esc(m.when)}` : ""}${gave} · <button type="button" class="phero-entry" data-act="tab" data-key="ptab" data-t="Moves" data-v="tab">Moves</button></div>`;
}

playerTab("Moves", {
  show: (p) => !!(p.journey && p.journey.moves.length),
  draw: (p) => {
    const row = (m) => `<div class="trc-move"><div class="trc-move-when">${esc(m.when || "")}</div><div class="trc-move-body"><div class="trc-move-head">${teamChip(m.team, 20)}<b>${esc(m.how)}</b>${m.from ? `<span class="muted">${cameFrom(m) ? "from" : "after"}</span>${teamChip(m.from, 18)}` : ""}</div>${m.words ? `<div class="trc-move-words">${esc(m.words)}</div>` : ""}${m.trade ? tradeCard(m.trade, false) : ""}</div></div>`;
    return `<div class="panel"><h2>How he got here <small>newest first</small></h2><div class="trc-moves">${p.journey.moves.map(row).join("")}</div></div>`;
  },
});

screens.tradelog = async (a = {}) => {
  const num = (v) => (v == null || v === "" ? undefined : Number(v));
  const x = await api("trade_history", { team: num(a.team), season: num(a.season) });
  title("Trade history", x.name || "The league");
  const clubs = stMenu('data-act="tlog" data-k="team" aria-label="Club"', [["", "All clubs"], ...x.clubs.map((c) => [c.id, c.name])], x.team ?? "");
  const years = x.seasons.length ? stMenu('data-act="tlog" data-k="season" aria-label="Season"', x.seasons.map((y) => [y, `${y} season`]), x.season) : "";
  const n = x.trades.length;
  const sub = n ? `${n} trade${n === 1 ? "" : "s"}${x.team == null ? " across the league" : ""}, newest first` : "";
  const body = n
    ? `<div class="trc-grid">${x.trades.map((t) => tradeCard(t)).join("")}</div>`
    : stEmpty("", x.team != null ? "No trades on record for this club." : "No trades yet.", "Every trade is written here the day it counts.");
  return `<div class="pad">${pageHead({ kicker: "NFL", title: x.name ? `${esc(x.name)} trades` : "Trade history", sub, actions: clubs + years, goto: gotoFor("tradelog", a) })}${body}</div>`;
};
GOTO.tradelog = (a) => [["Trades", "fo_trades"], ["Front office", "fo_office"], a.team != null && a.team !== "" ? ["Team page", "team", { kind: "nfl", id: Number(a.team) }] : null, ["Draft board", "draftboard"]];

document.addEventListener("change", (ev) => {
  const t = ev.target;
  if (!t.dataset || t.dataset.act !== "tlog") return;
  const a = S.route.args;
  if (t.dataset.k === "team") { a.team = t.value; delete a.season; }
  else a.season = t.value;
  refresh(t);
});
