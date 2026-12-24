// The Roster count (screen gap 9): your roster against its limit. Every page
// that shows a roster number leads with this one count and links here, where
// it is taken apart: everyone on the books, who doesn't count and why, who is
// still to come, the limit and its reason, the day it binds, and your staff's
// list of who has to go, with your say on each man. The game's own count
// (`lane_roster_count.rs`); nothing is worked out here.
"use strict";

CRUMBS.rostercount = "Roster count";
GOTO.rostercount = () => [["Squad", "roster"], ["Planned moves", "planned"], ["Transfer portal", "portal_desk"], ["Walk-ons", "walkons_desk"], ["Compliance", "compliance"]];

// ---------- the count on other pages ----------
const rcLink = (c) => linkTo("rostercount", {}, `${esc(c.standing)} ›`);
const rcLine = (c) => (c ? ` · ${rcLink(c)}` : "");
const rcSentence = (c) => (c ? ` ${rcLink(c)}.` : "");
// A tile for the hero panels: the number, what it says, and the way here.
const rcTile = (c) => [`${c.n}/${c.of}`, c.over ? `Count for ${c.season} · ${c.over} over` : `Count for ${c.season} · ${c.open} open`, ["rostercount"]];

// ---------- the page ----------
const rcMen = (men) => {
  const hold = (m) => (m.hold ? ` <button class="st-btn small glass" data-act="rckeep" data-id="${m.id}" data-on="1" title="He takes a place again and can play in the postseason if he is back for it.">Hold his place</button>` : "");
  const names = men.map((m) => `<span>${playerLink(m.id, m.name)} <small>${esc(m.pos)}${m.back ? `, back about ${esc(m.back)}` : ""}</small>${hold(m)}</span>`);
  if (names.length <= 6) return names.length ? `<div class="rcn-men">${names.join("")}</div>` : "";
  return `<details class="rcn-more"><summary>Show all ${names.length}</summary><div class="rcn-men">${names.join("")}</div></details>`;
};
const rcRow = (sign, n, label, why, men = "", cls = "") => `<div class="rcn-row${cls}"><b>${sign}${n}</b><div><span>${esc(label)}</span>${why ? `<small>${esc(why)}</small>` : ""}${men}</div></div>`;

function rcSum(x) {
  const c = x.count;
  const lines = x.lines.map((l) => rcRow(l.comes ? "+" : "−", l.n, l.label, l.why, rcMen(l.men))).join("");
  return `<section class="panel rcn-p"><h2>How the count is made</h2>
    ${rcRow("", x.on, "Everyone on your books", "The Squad's number.")}
    ${lines}
    ${rcRow("", c.n, `Count for ${c.season}`, x.lines.length ? "Everyone else counts." : "Everyone on your books counts.", "", " sum")}
  </section>`;
}

function rcLimit(x) {
  const c = x.count;
  const days = x.days == null ? "" : x.days === 0 ? "Today" : x.days === 1 ? "Tomorrow" : `In ${x.days} days`;
  const tail = x.rule === "squad" ? "" : x.days == null ? "" : `<div class="rcn-day"><b>${days}</b><span>${esc(x.deadline)}</span></div>`;
  const taken = x.limit.taken ? `<p class="rcn-pen">${linkTo("compliance", { tab: "risks" }, "What the NCAA case holds you to ›")}</p>` : "";
  return `<section class="panel rcn-p"><h2>${x.rule === "squad" ? "The squad size" : "The limit"}</h2>
    <div class="rcn-big"><b>${c.of}</b><span>${x.limit.taken ? `${x.limit.full} less ${x.limit.taken.n} taken by the NCAA` : esc(`for ${c.season}`)}</span></div>
    <p class="sub">${esc(x.limit.why)}</p>${taken}
    ${tail}<p class="sub">${esc(x.by)}</p></section>`;
}

function rcList(x) {
  if (x.rule === "squad") return "";
  const over = x.count.over;
  const cols = [
    { k: "go", t: "", l: true, v: (r) => (r.go ? 0 : r.keep ? 2 : 1), f: (r) => (r.go ? '<span class="tag due">To go</span>' : r.keep ? '<span class="tag soft">You keep him</span>' : '<span class="muted">Next in line</span>') },
    { k: "name", t: "Player", l: true, f: (r) => `${playerLink(r.id, r.name)}${pmvMark(r.id)}${r.walk_on ? ' <small class="sub">walk-on</small>' : ""}` },
    { k: "pos", t: "Pos", l: true },
    { k: "cls", t: "Class", l: true, v: (r) => classRank(r.cls) },
    { k: "read", t: "Read", v: (r) => mid(r.read), f: (r) => range(r.read, null, { p: r.id, k: "ovr" }) },
    { k: "why", t: "Your staff's reason", l: true, wrap: true, f: (r) => `<span class="sub">${esc(r.why)}</span>` },
    ...(x.head ? [{ k: "act", t: "", l: true, v: () => 0, f: rcActs }] : []),
  ];
  const note = over
    ? `${over} ${over === 1 ? "player has" : "players have"} to go. The first ${over} on the list ${over === 1 ? "goes" : "go"} the evening before your first game of ${x.count.season} unless you settle it first.`
    : "Nobody has to go. These are the first your staff would cut if you need a place.";
  const body = x.list.length
    ? table("rostercuts", cols, x.list, { tools: false, sort: null, groupBy: null })
    : stEmpty("", x.head ? "Nobody on the list." : "The head coach decides who goes.");
  return `<section class="panel"><h2>Your staff's list of cuts <small>${esc(note)}</small></h2>${body}</section>`;
}
function rcActs(r) {
  if (r.planned) return `<button class="st-btn small glass" data-act="pmvmenu" data-id="${r.id}">Change the plan</button>`;
  const keep = `<button class="st-btn small glass" data-act="rckeep" data-id="${r.id}" data-on="${r.keep ? 0 : 1}">${r.keep ? "Let him go in turn" : "Keep him"}</button>`;
  if (!r.can) return keep;
  return `${keep} <button class="st-btn small glass" data-act="pmvmenu" data-id="${r.id}">Plan his cut</button> <button class="st-btn small glass" data-act="rccut" data-id="${r.id}">Cut now</button>`;
}

screens.rostercount = async () => {
  const x = await api("roster_count");
  setColors(x.team.colors);
  title("Roster count", `${x.count.n} of ${x.count.of}`);
  return `<div class="pad rcn">${pageHead({ kicker: esc(x.team.name), title: "Roster count", sub: `${esc(x.count.standing)}.`, goto: gotoFor("rostercount", {}, x) })}
    <div class="rcn-two">${rcSum(x)}${rcLimit(x)}</div>${rcList(x)}</div>`;
};

Object.assign(CORE_MORE, {
  rckeep: (el, ev) => { if (ev) ev.stopPropagation(); return moveDo("roster_keep", { id: Number(el.dataset.id), on: el.dataset.on === "1" }); },
  rccut: (el, ev) => { if (ev) ev.stopPropagation(); return moveDo("college_cut", { id: Number(el.dataset.id) }); },
});
