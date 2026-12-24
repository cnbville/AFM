// Planned moves (summer start, lane SS4): cuts and releases you file today
// for a day of their own. The list with its switches, the menu every move
// list opens for one man, and the small notes other screens show. The game
// asks first when you file one, with what it does and the day it lands.
"use strict";

Object.assign(CRUMBS, { planned: "Planned moves" });
GOTO.planned = () => [["Squad", "roster"], ["Your staff", "people_staff", { tab: "Contracts" }], ["Calendar", "calendar"], ["Inbox", "inbox"]];

const pmvData = (r) => (r.kind === "player" ? `data-id="${r.id}"` : `data-coach="${r.coach}"`);
const pmvOf = (el) => (el.dataset.id != null ? { id: Number(el.dataset.id) } : { coach: Number(el.dataset.coach) });

// ---------- the menu for one man ----------
async function pmvMenu(at, who) {
  let m;
  try { m = await api("plan_menu", who); } catch (e) { return toast(e.message || String(e)); }
  const player = who.id != null;
  const cmd = player ? "plan_cut" : "plan_release";
  const p = m.plan;
  const items = m.choices.filter((c) => !p || c.when !== p.when).map((c) => [c.when, c.t]);
  items.push(["date", p && p.when === "date" ? "On another date…" : "On a date…"]);
  if (p) items.push(p.on ? ["pause", "Turn the plan off for now"] : ["resume", "Turn the plan on again"], ["off", "Take it off the list"]);
  items.push(["list", "All planned moves"]);
  const title = p ? `${p.when_words}${p.on ? "" : " (off)"}` : player ? "Cut him" : "Let him go";
  return moveMenu(at, title, items, async (v) => {
    if (v === "list") return go("planned");
    if (v === "off") return moveDo("plan_take_off", who);
    if (v === "pause" || v === "resume") return moveDo("plan_switch", { ...who, on: v === "resume" });
    if (v !== "date") return moveDo(cmd, { ...who, when: v });
    const day = await pmvDate(player ? "Cut him on" : "Let him go on", m.from, m.to, p && p.when === "date" ? p.date : "");
    return day ? moveDo(cmd, { ...who, when: "date", date: day }) : null;
  });
}
// A day from the calendar, as "2026-11-30", or null.
function pmvDate(title, from, to, was) {
  const { f, answer } = dialog(`<b>${esc(title)}</b><small class="sub">He isn't told until that day. The move is made at 5 PM.</small><input type="date" name="v" required min="${esc(from)}" max="${esc(to)}" value="${esc(was || from)}" aria-label="Day">`, "Go on", (g) => g.elements.v.value || null);
  f.elements.v.focus();
  return answer;
}

// ---------- the notes on other screens ----------
// On his own page: only you see it.
function pmvNote(p) {
  if (!p) return "";
  return `<div class="pjoin pmv-note"><b>${p.on ? "Planned cut" : "Planned cut, turned off"}</b>: ${esc(p.words)}. ${linkTo("planned", {}, "Planned moves ›")}</div>`;
}
// Beside his name in every list of your own players.
function pmvMark(id) {
  const p = ((S.status && S.status.planned_cuts) || {})[id];
  if (!p) return "";
  const tip = p.on ? `You cut him ${p.words}. He doesn't know.` : `Planned cut, turned off: ${p.words}.`;
  return ` <span class="tag ${p.on ? "due" : "soft"}" title="${esc(tip)}">${p.on ? "Planned cut" : "Cut plan off"}</span>`;
}
// Under a coach's name, so the table keeps its width.
function pmvTag(p) {
  if (!p) return "";
  return `<br><span class="tag ${p.on ? "due" : "soft"}" title="${esc(`You let him go ${p.words}. He doesn't know.`)}">${p.on ? "Leaving" : "Plan off"}</span>`;
}
const pmvBtn = (r) => `<button class="st-btn small glass" data-act="pmvmenu" data-coach="${r.coach}">${r.planned ? "Plan" : "Plan it"}</button>`;
// The places once the planned cuts land, beside a roster's count.
const pmvPlaces = (t) => (t ? ` · ${linkTo("planned", {}, `${esc(t)} ›`)}` : "");

// ---------- the list ----------
const pmvDays = (n) => (n == null ? "" : n <= 0 ? "today" : n === 1 ? "tomorrow" : `in ${n} days`);
function pmvLands(r) {
  const day = r.today ? "Today at 5 PM" : r.day ? `${r.sure ? "" : "As early as "}${r.day}` : "Not on the calendar yet";
  return `<b>${esc(day)}</b>${r.today || r.in == null ? "" : ` <small class="sub">${esc(pmvDays(r.in))}</small>`}${r.when === "date" ? "" : `<br><small class="sub">${esc(r.when_words)}</small>`}`;
}
const pmvBreaks = (r) => (r.breaks || []).map((b) => `<span class="pmv-breaks">${esc(b)}</span>`).join("");
const pmvSwitch = (r) => stToggle(`data-act="pmvon" ${pmvData(r)} data-on="${r.on ? 0 : 1}" aria-label="${esc(r.name)}'s plan"`, r.on, r.on ? "On" : "Off");
const pmvActs = (r) => `<button class="st-btn small glass" data-act="pmvmenu" ${pmvData(r)}>Change</button> <button class="st-btn small glass" data-act="pmvoff" ${pmvData(r)}>Take off</button>`;
const pmvWhen = { k: "lands", t: "Lands", l: true, wrap: true, f: pmvLands, v: (r) => r.date || "9999" };
const pmvOn = { k: "on", t: "Plan", l: true, f: pmvSwitch, v: (r) => (r.on ? 1 : 0) };
const pmvAct = { k: "act", t: "", f: pmvActs, v: () => 0 };

screens.planned = async () => {
  const x = await api("planned");
  title("Planned moves", `${x.players.length + x.coaches.length}`);
  const cuts = [
    { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
    { k: "pos", t: "Pos", l: true },
    { k: "cls", t: "Class", l: true },
    pmvWhen,
    { k: "myself", t: "Who tells him", l: true, f: (r) => stSwitch('class="small" aria-label="Who tells him"', [["0", esc(r.teller || "Your staff"), { tip: r.teller ? "His position coach" : "" }], ["1", "You"]], r.myself ? "1" : "0", (v) => `data-act="pmvteller" data-id="${r.id}" data-v="${v}"`), v: (r) => (r.myself ? 1 : 0) },
    { k: "breaks", t: "Your word", l: true, wrap: true, f: (r) => pmvBreaks(r) || '<span class="muted">Breaks none</span>', v: (r) => r.breaks.length },
    pmvOn,
    pmvAct,
  ];
  const releases = [
    { k: "name", t: "Coach", l: true, f: (r) => rich(r.link) },
    { k: "role", t: "Job", l: true },
    pmvWhen,
    { k: "owed", t: "You'll owe", tip: "Of his deal, on the day it lands" },
    { k: "breaks", t: "Your word", l: true, wrap: true, f: (r) => pmvBreaks(r) || '<span class="muted">Breaks none</span>', v: (r) => r.breaks.length },
    pmvOn,
    pmvAct,
  ];
  const players = x.level === "college"
    ? `<section class="panel"><h2>Cuts <small>${x.players.length}${x.places ? ` · places ${esc(x.places)}` : ""}</small></h2>${x.players.length ? table("pmv-cuts", cuts, x.players, { tools: false, pin: 1, sort: "lands" }) : stEmpty("", "No cuts planned.", "Right-click a player of yours, or open More on his page, and pick “Plan his cut”.", { label: "Open the squad", screen: "roster" })}</section>`
    : x.level === "nfl"
      ? `<section class="panel"><h2>Cuts</h2>${stEmpty("small", "Your cuts to 53 are planned on Roster moves until cutdown day. In season you release a player there on the day.", "", { label: "Open Roster moves", screen: "fo_moves" })}</section>`
      : "";
  const coaches = `<section class="panel"><h2>Coaches you'll let go <small>${x.coaches.length}</small></h2>${x.coaches.length ? table("pmv-coaches", releases, x.coaches, { tools: false, pin: 1, sort: "lands" }) : stEmpty("", "No releases planned.", "On your staff's Contracts tab, press “Plan it” beside a coach.", { label: "Open your staff", screen: "people_staff", args: { tab: "Contracts" } })}</section>`;
  return `<div class="pad pmv">${pageHead({ kicker: "Only you and your staff know", title: "Planned moves", sub: "Each lands on its day at 5 PM unless you take it off. A line reminds you a week ahead and again that morning.", goto: gotoFor("planned", {}, x) })}${players}${coaches}</div>`;
};

Object.assign(CORE_MORE, {
  pmvmenu: (el, ev) => { if (ev) ev.stopPropagation(); return pmvMenu(el, pmvOf(el)); },
  pmvon: (el, ev) => { if (ev) ev.stopPropagation(); return moveDo("plan_switch", { ...pmvOf(el), on: el.dataset.on === "1" }); },
  pmvoff: (el, ev) => { if (ev) ev.stopPropagation(); return moveDo("plan_take_off", pmvOf(el)); },
  pmvteller: (el, ev) => { if (ev) ev.stopPropagation(); return moveDo("plan_teller", { id: Number(el.dataset.id), myself: el.dataset.v === "1" }); },
});
