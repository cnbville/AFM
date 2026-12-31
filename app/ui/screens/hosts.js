// One sidebar entry per job (post-release 3, SC1 and SC2): screens that
// draw their sibling pages as tabs. Loaded last, over every lane's screens:
// a host takes each page as it stands now, so a script loaded after this
// one that wrapped a page wrapped the host instead and drew its own views
// outside it (History's Conference champions lost the host's row). The
// test one_tab_row::hosts_load_after_every_screen keeps it last.
"use strict";
/* Several jobs had two or three sidebar entries: Cap and Cap sheet, News
 * and Media, Standings and the race, five pages about you. A host keeps one
 * entry and draws the others as tabs over the page. Every page draws as it
 * did, with its own head and "Go to" line.
 *
 *   hostTabs(key, parts)  screens[key] becomes a host. parts, in tab order:
 *                         {t: the tab's name (or a function, for a name by
 *                         seat), go: the page's screen, seats, show(args)};
 *                         one of them is key itself, the host's own page. A
 *                         part a seat doesn't have shows no tab, and a host
 *                         left with one page draws it bare.
 *   One row of tabs       the host owns the tab row (sanity check seed 402,
 *                         N3). A page with tabs of its own marks its row
 *                         (pageTabs, core.js) and the host lifts it into
 *                         its bar as the second row, under the tab it
 *                         belongs to: the page never draws a second full
 *                         row of its own further down. Pages wrapped whole
 *                         used to keep theirs, so "Profile" and "Standings"
 *                         showed twice. No second-row tab carries the name
 *                         of the tab above it.
 *   Old keys stay         go("media", args) opens News on its Media tab: the
 *                         route becomes the host's (redirect, app.js), so
 *                         the sidebar lights its entry and back returns to
 *                         the tab. A page a host draws as a tab for this
 *                         seat has no sidebar line of its own (nav.js reads
 *                         hostOf).
 *   args.on               the tab shown, by its page's screen key, kept in
 *                         the route; a page's own tabs keep args.tab. With no
 *                         args, a sidebar click or a redraw keeps the last
 *                         tab; a link with args of its own opens the host's
 *                         own page.
 */

const HOSTS = {};
// Each page's own screen function, from before any host took its key.
const HOST_PAGE = {};

function hostTabs(key, parts) {
  for (const p of parts) HOST_PAGE[p.go] ??= screens[p.go];
  HOSTS[key] = parts;
  screens[key] = (a) => hostDraw(key, a || {});
  for (const p of parts) if (p.go !== key) screens[p.go] = (a) => hostAlias(p.go, a || {});
}
// The parts this seat and these args have. Out of work is a seat of its
// own ("out"): it has the parts that name no seats, and those that list it.
function hostParts(key, a) {
  const seat = seatKind();
  return HOSTS[key].filter((p) => (!p.seats || p.seats.includes(seat)) && (!p.show || p.show(a)));
}
// The host that draws a page as one of its tabs, or null.
function hostOf(go, a = {}) {
  for (const k in HOSTS) {
    const parts = hostParts(k, a);
    if (parts.length > 1 && parts.some((p) => p.go === go)) return k;
  }
  return null;
}
const hostLabel = (p) => (typeof p.t === "function" ? p.t() : p.t);
// The screen on show: under a host, the page of the tab you're on.
function hostShown() {
  const s = S.route.screen;
  if (!HOSTS[s]) return s;
  const k = keep("host:" + s, {});
  return k.route === S.route && k.on ? k.on : s;
}

async function hostDraw(key, a) {
  const parts = hostParts(key, a);
  // One part left: draw it, never a part the seat filtered out.
  if (parts.length < 2) {
    const only = parts.find((p) => p.go === key) || parts[0];
    return (only && HOST_PAGE[only.go] ? HOST_PAGE[only.go] : HOST_PAGE[key])(a);
  }
  const own = parts.find((p) => p.go === key) || parts[0];
  const k = keep("host:" + key, { on: parts[0].go, route: null });
  const bare = Object.keys(a).every((x) => x === "on" || a[x] == null);
  let p = parts.find((q) => q.go === a.on);
  if (!p && bare && !S.besideDrawing && (S.route.root || S.route === k.route)) p = parts.find((q) => q.go === k.on);
  if (!p) p = own;
  if (!S.besideDrawing) { k.on = p.go; k.route = S.route; }
  const route = S.besideDrawing ? S.beside : S.route;
  const was = route && route.screen;
  const t0 = S.title;
  const page = await HOST_PAGE[p.go](a);
  // A page that handed itself to another screen (redirect) is that screen's
  // now, without this host's tabs (an old Record book link is Stat history).
  if (route && route.screen !== was) return page;
  const [html, sub] = hostLift(page);
  // A page that names itself keeps its name; one that doesn't takes the host's.
  if (S.title === t0 && p !== own) title(CRUMBS[key] || hostLabel(own), hostLabel(p));
  const bar = tabRow(parts.map((q) => ({ name: hostLabel(q), on: q === p, data: { act: "hosttab", host: key, on: q.go } })), "large");
  // Its Go to line keeps only the chips the row above doesn't show.
  const rest = gotoWithout(html, parts.map((q) => q.go));
  return `<div class="pad host-bar">${bar}${sub ? `<div class="host-sub">${sub}</div>` : ""}</div>${rest}`;
}
// The page's own tab row (pageTabs), out of its page and into the host's
// bar as its second row, Showtime's pills (stTabs, class "sub"): [the page
// without it, the row or ""].
function hostLift(html) {
  const [open, shut] = PAGE_TABS;
  const at = html.indexOf(open);
  const end = at < 0 ? -1 : html.indexOf(shut, at);
  if (end < 0) return [html, ""];
  const row = html.slice(at + open.length, end).replace(/^(\s*<div class="st-tabs)(?![\w-])(?! sub\b)/, "$1 sub");
  return [html.slice(0, at) + html.slice(end + shut.length), row];
}
function hostAlias(go, a) {
  const key = hostOf(go, a);
  return key ? redirect(go, key, { ...a, on: go }) : HOST_PAGE[go](a);
}
CORE_MORE.hosttab = (el) => {
  const d = el.dataset;
  keep("host:" + d.host, {}).on = d.on;
  if (el.closest(".beside")) {
    if (S.beside) { S.beside = { screen: d.host, args: { on: d.on } }; return drawBeside(false, el); }
    return;
  }
  S.route.screen = d.host;
  S.route.args = { on: d.on };
  render();
};

// ---------- SC1: one entry where two did one job ----------
const hostMine = () => !!(S.status && S.status.mine);
const HOST_SEATS = ["college", "nfl", "hs"];
// An assistant has no desk: he keeps the plain page and its own line.
hostTabs("fo_cap", [
  { t: "Cap board", go: "capboard", seats: ["nfl"] },
  { t: "Cap sheet", go: "fo_cap", seats: ["nfl"], show: foIsHead },
]);
hostTabs("nil_desk", [
  { t: "NIL", go: "nil_desk", seats: ["college"], show: foIsHead },
  { t: "Budget map", go: "capboard", seats: ["college"] },
]);
hostTabs("roster", [
  { t: "Squad", go: "roster" },
  { t: "Varsity and JV", go: "squads", seats: ["hs"], show: (a) => foIsHead() && trMine(a) },
]);
hostTabs("area", [
  { t: "School and feeders", go: "area", seats: ["hs"], show: foIsHead },
  { t: "Former players", go: "draftoutlook", seats: ["hs"] },
]);
// High school Recruiting is Colleges calling: the same players, their
// offers and where they stand, with every college that calls.
{
  const page = screens.recruiting;
  screens.recruiting = (a) => (seatKind() === "hs" ? redirect("recruiting", "hsside", a || {}) : page(a));
}

// ---------- SC2: related pages under one entry ----------
hostTabs("news", [{ t: "News", go: "news" }, { t: "Media", go: "media" }]);
hostTabs("standings", [
  // Out of work reads the standings too (nav.js, its own list).
  { t: "Standings", go: "standings", seats: [...HOST_SEATS, "out"] },
  { t: () => ({ nfl: "Playoff picture", hs: "State rankings" })[seatKind()] || "Polls", go: "polls", seats: HOST_SEATS, show: hostMine },
  { t: "Other leagues", go: "leagues" },
]);
hostTabs("history", [
  { t: "History", go: "history" },
  // Another team's page stays its own page.
  { t: "Team history", go: "team", show: (a) => hostMine() && !a.kind },
]);
hostTabs("you", [
  { t: "Profile", go: "you" },
  // Your ten attributes and your archetype (coachdev.js).
  { t: "Coach development", go: "coachdev" },
  // You as a person (coach life CS1, life.js).
  { t: "Your life", go: "life" },
  { t: "Career story", go: "story" },
  { t: "Season chapters", go: "chapters" },
  { t: "Your legacy", go: "legacy" },
  { t: "Office", go: "office" },
]);
hostTabs("people", [
  { t: "People", go: "people" },
  { t: "Locker room", go: "locker", seats: HOST_SEATS, show: hostMine },
  { t: "Traditions", go: "traditions", seats: HOST_SEATS, show: hostMine },
]);
// A club in another league: its league's page is its Standings already.
{
  const alias = screens.leagues;
  screens.leagues = (a) => {
    if (seatKind() !== "other") return alias(a);
    moveRoute("leagues", "leagues_mine", a || {});
    return HOST_PAGE.leagues(a || {});
  };
}
