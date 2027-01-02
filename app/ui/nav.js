// The sidebar: every screen the game has, in one table (sanity check
// seed 402, lane N1). The sections, their order, which seats see each
// line, the short list on top and the search over screens all read this
// file, and nothing else adds to the sidebar. A screen that registers in
// `screens` without a row here fails the `nav_table` test (crates/afm-game,
// `lib.rs`).
//
// Each row also names the Handbook page its "?" opens (`help`), so a
// screen can't land without one (`nav_table` fails). `help: false` is a
// screen with no "?": the Handbook itself and pages that aren't a system
// of the game (setup, settings, logos). A line or a tab always has one.
//
// The sidebar opens short: the daily screens on top, the section you are
// in open, every other section closed. A click on a closed section's name
// opens it to look in (one at a time); a click on a screen in the sidebar
// closes the rest again. The search (⌘K) finds any screen by its name,
// a tab under a screen included.
//
// Out of work is a seat of its own ("out", lane N5): a coach with no team
// sees only the rows marked `out: true`, in the sidebar and in the search:
// the job market (out of work it is your Home), the inbox, the calendar,
// your career and the world's public pages. Every page about a team you
// don't have stays out.
"use strict";

// The sections in sidebar order. `name` may differ by seat ({seat: name,
// _: the rest}); `when` holds for every line in it.
const NAV_SECTIONS = [
  { key: "daily", name: "" },
  { key: "team", name: "Your team" },
  { key: "office", name: { nfl: "Front office", college: "Recruiting office", hs: "Your school", _: "Front office" } },
  { key: "ground", name: "Ground" },
  // An NFL club's draft and scouting year, all in one place, in Cain's
  // order (NFL Ground, docs/design/nfl-ground.md, section 10).
  { key: "nflground", name: "NFL Ground" },
  { key: "scout", name: "Scouting" },
  { key: "capital", name: "Capital" },
  { key: "data", name: "Data" },
  { key: "world", name: "World" },
];

// What a line can ask of your career before it shows. (A job needs no
// condition: out of work is its own seat, which sees only its own rows.)
const NAV_WHEN = {
  // A desk is the head coach's; an assistant sees only what every career has.
  head: () => foIsHead(),
  assistant: () => !!(S.status && S.status.mine) && !foIsHead(),
  // A new team's build year (Ground zero).
  ground: () => !!(S.status && S.status.ground),
  // Your league scouts and drafts: every seat, and of the other leagues'
  // clubs only the CFL's (SK77).
  drafts: () => seatKind() !== "other" || !!(S.status && S.status.cfl),
  cfl: () => !!(S.status && S.status.cfl),
  // The NFL draft is live from your chair.
  draft_live: () => !!(S.status && S.status.draft_live),
};

// Every screen, one row a line, in sidebar order. A row is one of:
//   a line    {go, label, icon, sec, seats?, out?, when?, badge?, quiet?, also?}:
//             in the sidebar under its section. `sec` may differ by seat
//             ({seat: section, _: the rest}); a seat it names no section
//             for opens the screen as a page. `seats` lists the seats
//             with a team that see it: "college", "nfl", "hs" and "other"
//             (a club in another league); every one of them when left out.
//             `out: true`: out of work sees it too, and out of work sees
//             nothing else. `label`, `icon` and `also` may differ by seat
//             ({seat: value, _: the rest}); `label` may be a function.
//             `also` holds other names the search knows it by.
//   a tab     {go, tab: true}: drawn as a tab under another screen's line
//             (hosts.js, `hostTabs`, where its seats are); the search finds
//             it by the tab's name.
//   a page    {go, page: true}: opened from a link or a button (a player,
//             a team, a game, a file); with `label` and `find: true` the
//             search finds it too, at the seats it lists.
// A line whose screen a host draws as a tab for this seat shows under the
// host's line instead (hosts.js, `hostOf`).
const NAV_SCREENS = [
  // ---------- on top: the daily screens ----------
  // Out of work your Home is the job market (screens.home), so it says so.
  { go: "home", help: { out: "career", _: "home" }, label: { out: "Job market", _: "Home" }, icon: { out: "market", _: "home" }, sec: "daily", out: true, also: { out: ["Home", "Jobs"] } },
  { go: "grounddesk", help: "ground", label: "Your desk", icon: "gddesk", sec: "daily", seats: ["college"], when: "assistant" },
  { go: "inbox", help: "calendar", label: "Inbox", icon: "inbox", sec: "daily", out: true, badge: () => (S.status && S.status.needs) || 0, quiet: () => (S.status && S.status.quiet) || 0, also: ["Mail"] },
  { go: "storylines", help: "news", label: "This week", icon: "flame", sec: "daily", out: true, badge: () => (S.status && S.status.stories_need) || 0, also: ["Storylines", "Stories"] },
  { go: "calendar", help: "calendar", label: "Calendar", icon: "cal", sec: "daily", out: true },
  { go: "groundzero", help: "newteams", label: "Ground zero", icon: "build", sec: "daily", when: "ground" },
  { go: "roster", help: "ratings", label: "Squad", icon: "squad", sec: "daily", also: ["Roster"] },
  { go: "depth", help: "ratings", label: "Depth chart", icon: "depth", sec: "daily" },
  { go: "gameday", help: "gameplan", label: "Game day", icon: "gameday", sec: "daily" },
  { go: "recruit_board", help: "recruiting", label: "Recruiting board", icon: "board", sec: "daily", seats: ["college"], when: "head", also: ["Recruiting"] },
  { go: "myplayers", help: "scouting", label: "My players", icon: "star", sec: "daily", out: true, also: ["Tracked players"] },
  // Your archetype and what it is doing (headhunter.js), named after it.
  { go: "archetype", help: "coachdev", label: () => (S.status && S.status.archetype) || "Archetype", icon: "hunter", sec: "daily", out: true, also: ["Archetype", "Headhunter", "First Call", "Not Signed Yet"] },
  // ---------- your team ----------
  { go: "needs", help: "moves", label: "Needs map", icon: "needs", sec: "team", seats: ["college", "nfl", "hs"] },
  { go: "training", help: "training", label: "Training", icon: "train", sec: "team", seats: ["college", "nfl", "hs"], also: ["Practice"] },
  { go: "plans", help: "gameplan", label: "Playbook", icon: "plans", sec: "team", seats: ["college", "nfl", "hs"], also: ["Plans", "Game plan", "Call sheet"] },
  { go: "designer", help: "gameplan", label: "Play designer", icon: "design", sec: "team", seats: ["college", "nfl", "hs"] },
  // An assistant's line; a head coach has it as a tab of NIL or the Cap sheet.
  { go: "capboard", help: { college: "portal", _: "contracts" }, label: { college: "NIL budget", _: "Cap" }, icon: "blocks", sec: "team", seats: ["nfl", "college"] },
  { go: "schedule", help: "calendar", label: "Schedule", icon: "sched", sec: "team" },
  { go: "games", help: "data", label: "Game pages", icon: "game", sec: "team", also: ["Games", "Results"] },
  { go: "people_staff", help: "staff", label: "Staff", icon: "staff", sec: "team", also: ["Your staff", "Hiring"],
    // The men other schools want: here while Ground's own line is locked.
    badge: () => (S.status?.ground_winter === "locked" && S.status.ground_courted) || 0 },
  { go: "people", help: "people", label: "People", icon: "people", sec: "team", also: ["Meetings"] },
  { go: "compliance", help: "rules", label: "Compliance", icon: "compliance", sec: "team", seats: ["college", "nfl", "hs"], badge: () => (S.status && S.status.compliance) || 0, also: ["Rules", "NCAA", "League office", "State association", "Violations", "Suspension"] },
  { go: "rostercount", help: "walkons", label: "Roster count", icon: "squad", sec: "team", seats: ["college"], also: ["Roster limit", "Scholarship limit", "Cuts"] },
  { go: "planned", help: "moves", label: "Planned moves", icon: "clip", sec: "team", seats: ["college", "nfl", "hs"], when: "head", also: ["Planned cuts", "Planned releases"] },
  { go: "money", help: "money", label: "Finances", icon: "ledger", sec: "team", seats: ["college", "nfl", "hs"], also: ["Money", "Budget"] },
  // ---------- the office: the desks are the head coach's ----------
  { go: "fo_office", help: "moves", label: "Front office", icon: "office", sec: "office", seats: ["nfl"], when: "head" },
  { go: "fo_cap", help: "contracts", label: "Cap sheet", icon: "cap", sec: "office", seats: ["nfl"], when: "head", also: ["Contracts", "Salary cap"] },
  { go: "fo_expiring", help: "contracts", label: "Deals and tags", icon: "tag", sec: "office", seats: ["nfl"], when: "head", also: ["Extensions", "Franchise tag"] },
  { go: "fo_market", help: "contracts", label: "Free agency", icon: "fa", sec: "office", seats: ["nfl"], when: "head" },
  { go: "fo_trades", help: "moves", label: "Trades", icon: "trade", sec: "office", seats: ["nfl"], when: "head" },
  { go: "fo_moves", help: "moves", label: "Roster moves", icon: "cut", sec: "office", seats: ["nfl"], when: "head", also: ["Cuts", "Release", "Practice squad", "Injured reserve", "Waivers"] },
  { go: "recruit_find", help: "recruiting", label: "Find recruits", icon: "find", sec: "office", seats: ["college"], when: "head" },
  { go: "visits_desk", help: "recruiting", label: "Visits", icon: "visit", sec: "office", seats: ["college"], when: "head" },
  { go: "portal_desk", help: "portal", label: "Transfer portal", icon: "portal", sec: "office", seats: ["college"], when: "head" },
  { go: "nil_desk", help: "portal", label: "NIL", icon: "nil", sec: "office", seats: ["college"], when: "head" },
  { go: "errands", help: "recruiting", label: "Coaches out", icon: "staff", sec: "office", seats: ["college"], when: "head", badge: () => (S.status && S.status.message ? 1 + S.status.message.more : 0), also: ["Send a coach", "Errands", "Text messages"] },
  { go: "walkons_desk", help: "walkons", label: "Walk-ons", icon: "walkon", sec: "office", seats: ["college"], when: "head" },
  { go: "school", help: "school", label: "School office", icon: "school", sec: "office", seats: ["hs"], when: "head" },
  { go: "area", help: "school", label: "School and feeders", icon: "map", sec: "office", seats: ["hs"], when: "head", also: ["Feeders"] },
  // A high school's recruiting: its own players' offers; an assistant keeps it.
  { go: "hsside", help: "recruiting", label: "Colleges calling", icon: "calls", sec: "office", seats: ["hs"], also: ["Recruiting"] },
  // ---------- Ground: the offseason game at a college ----------
  { go: "ground", help: "ground", label: "The map", icon: "gdmap", sec: "ground", seats: ["college"], also: ["Ground"] },
  { go: "groundweek", help: "ground", label: "The meeting", icon: "gdweek", sec: "ground", seats: ["college"] },
  { go: "groundleads", help: "ground", label: "Leads", icon: "gdlead", sec: "ground", seats: ["college"], badge: () => (S.status && S.status.ground_leads) || 0 },
  { go: "groundperson", help: "ground", label: "People", icon: "gdpeople", sec: "ground", seats: ["college"] },
  { go: "groundrival", help: "ground", label: "Rivals", icon: "gdrival", sec: "ground", seats: ["college"] },
  { go: "groundreport", help: "ground", label: "Ground report", icon: "gdreport", sec: "ground", seats: ["college"] },
  { go: "groundstaff", help: "ground", label: "Your men", icon: "gdstaff", sec: "ground", seats: ["college"], when: "head", badge: () => (S.status && S.status.ground_courted) || 0 },
  // ---------- NFL Ground (an NFL club) ----------
  // Cain's own screens, in his order (NAV_GROUPS below sets it).
  { go: "nfl_needs", help: "draft", label: "Team needs", icon: "needs", sec: "nflground", seats: ["nfl"], also: ["Open jobs", "Needs"] },
  { go: "nfl_pool", help: "draft", label: "My pool", icon: "star", sec: "nflground", seats: ["nfl"], badge: () => (typeof nflgSide === "function" ? nflgSide().men : 0), also: ["Pools", "My pools", "Short list"] },
  { go: "nfl_schools", help: "draft", label: "Schools & visits", icon: "map", sec: "nflground", seats: ["nfl"], also: ["Schools", "Campus visit", "A day at a school", "The map"] },
  { go: "nfl_week", help: "draft", label: "This week", icon: "cal", sec: "nflground", seats: ["nfl"], badge: () => (typeof nflgSide === "function" ? nflgSide().leads : 0), also: ["Monday meeting", "The week"] },
  // ---------- scouting ----------
  { go: "scouting", help: "scouting", label: "Department", icon: "scout", sec: { nfl: "nflground", _: "scout" }, seats: ["nfl", "college", "other"], when: "drafts", also: ["Scouting", "Scouts"] },
  { go: "evaluate", help: "scouting", label: () => evName(seatKind()), icon: "eye", sec: { nfl: "nflground", _: "scout" }, seats: ["nfl", "college", "hs", "other"], when: "drafts" },
  { go: "film", help: "scouting", label: "Film room", icon: "film", sec: { nfl: "nflground", _: "scout" }, seats: ["nfl", "college", "hs", "other"], when: "drafts", also: ["Tape"] },
  { go: "hunt", help: "hunt", label: "The hunt", icon: "hunt", sec: { nfl: "nflground", _: "scout" }, seats: ["nfl", "college", "hs"] },
  { go: "draftboard", help: "draft", label: "My draft board", icon: "board", sec: "nflground", seats: ["nfl"], also: ["Draft board", "The board"] },
  { go: "find_prospects", help: "draft", label: "Find prospects", icon: "find", sec: "nflground", seats: ["nfl"] },
  { go: "predraft", help: "draft", label: "Pre-draft", icon: "clip", sec: "nflground", seats: ["nfl"], also: ["Combine", "Pro days", "Top-30 visits"] },
  { go: "warroom", help: "draft", label: "Draft room", icon: "room", sec: "nflground", seats: ["nfl"], when: "draft_live", badge: () => "Live", also: ["War room"] },
  { go: "proscout", help: "scouting", label: "Pro scouting", icon: "pro", sec: "nflground", seats: ["nfl"] },
  // A high school head coach has it as a tab of School and feeders.
  { go: "draftoutlook", help: "draft", label: "Draft outlook", icon: "board", sec: "scout", seats: ["college", "hs"] },
  { go: "cfldraft", help: "draft", label: "CFL Draft", icon: "board", sec: "scout", seats: ["other"], when: "cfl", badge: () => (S.status && S.status.cfl_live ? "Live" : 0) },
  // ---------- Capital: the buildings and the people who pay for them ----------
  { go: "capitalcampus", help: "capital", label: "Campus", icon: "cccampus", sec: "capital", seats: ["college"], also: ["Facilities"] },
  { go: "capitaldonors", help: "capital", label: "Donors", icon: "cpdonor", sec: "capital", seats: ["college"], also: ["Boosters"] },
  { go: "capitaldrive", help: "capital", label: "The drive", icon: "capdrive", sec: "capital", seats: ["college"], also: ["Capital campaign"] },
  { go: "capitalproject", help: "capital", label: "Project", icon: "cpjproject", sec: "capital", seats: ["college"] },
  { go: "capitalpecking", help: "capital", label: "Pecking order", icon: "cappecking", sec: "capital", seats: ["college"] },
  { go: "capitalseat", help: "capital", label: "Your seat", icon: "capseat", sec: "capital", seats: ["hs", "nfl"], also: ["Facilities"] },
  // ---------- Data ----------
  // The league's numbers are out of work's too; Your numbers, Next
  // opponent, Team data and Money open on your own team.
  { go: "yournum", help: "data", label: "Your numbers", icon: "yournum", sec: "data" },
  { go: "nextopp", help: "data", label: "Next opponent", icon: "nextopp", sec: "data" },
  { go: "stathist", help: "data", label: "Stat history", icon: "stathist", sec: "data", out: true, also: ["Records"] },
  { go: "analytics", help: "data", label: "Player analytics", icon: "analytics", sec: "data", out: true },
  { go: "situations", help: "data", label: "Situations", icon: "situations", sec: "data", out: true },
  { go: "teamdata", help: "data", label: "Team data", icon: "teamdata", sec: "data", also: ["Power rating"] },
  { go: "leaders", help: "data", label: "Leaderboards", icon: "leader", sec: "data", out: true, also: ["Leaders"] },
  { go: "teamlead", help: "data", label: "Team leaderboards", icon: "teamlead", sec: "data", out: true },
  { go: "trends", help: "data", label: "Trends", icon: "trends", sec: "data", out: true },
  { go: "dcompare", help: "data", label: "Compare", icon: "dcompare", sec: "data", out: true },
  { go: "draftclass", help: "data", label: "Draft data", icon: "statfind", sec: { nfl: "nflground", _: "data" }, out: true, also: ["Draft leaders", "Eligible players", "Declared players"] },
  { go: "statfind", help: "data", label: "Stat finder", icon: "statfind", sec: "data", out: true },
  { go: "history", help: "data", label: "History", icon: "history", sec: "data", out: true, also: ["Hall of Fame", "Record book", "Champions"] },
  { go: "prospects", help: "data", label: "Prospects", icon: "prospects", sec: "data", out: true },
  { go: "draftdata", help: "data", label: "Draft and recruiting", icon: "draftdata", sec: "data", out: true },
  { go: "coachdata", help: "data", label: "Coaches", icon: "coachdata", sec: "data", out: true },
  { go: "moneydata", help: "data", label: "Money", icon: "moneydata", sec: "data" },
  { go: "infractions", help: "rules", label: "Infractions", icon: "infractions", sec: "data", out: true, also: ["World's cases", "NCAA cases", "League rulings", "Penalties"] },
  { go: "glossary", help: "data", label: "Glossary", icon: "glossary", sec: "data", out: true },
  // ---------- the world ----------
  { go: "news", help: "news", label: "News", icon: "news", sec: "world", out: true },
  { go: "standings", help: "standings", label: "Standings", icon: "table", sec: "world", seats: ["college", "nfl", "hs"], out: true, also: ["Rankings"] },
  // Another league's club: its league's table is its Standings.
  { go: "leagues_mine", help: "standings", label: "Standings", icon: "table", sec: "world", seats: ["other"] },
  // Out of work the job market is your Home (the first line).
  { go: "market", help: "career", label: "Job market", icon: "market", sec: "world", also: ["Jobs"] },
  { go: "you", help: "career", label: "Your career", icon: "you", sec: "world", out: true, also: ["Your profile", "Profile"] },
  { go: "handbook", help: false, label: "Handbook", icon: "book", sec: "world", out: true, also: ["Help"] },
  // ---------- tabs under another screen's line (hosts.js) ----------
  { go: "media", help: "news", tab: true },
  { go: "polls", help: "standings", tab: true },
  { go: "leagues", help: "standings", tab: true },
  // Your own team's history; any other team's page opens from its links.
  { go: "team", help: "data", tab: true },
  { go: "coachdev", help: "coachdev", tab: true },
  { go: "life", help: "yourlife", tab: true },
  { go: "story", help: "career", tab: true },
  { go: "chapters", help: "career", tab: true },
  { go: "legacy", help: "career", tab: true },
  { go: "office", help: "career", tab: true },
  { go: "locker", help: "people", tab: true },
  { go: "traditions", help: "people", tab: true },
  { go: "squads", help: "ratings", tab: true },
  // ---------- pages the search finds ----------
  { go: "settings", help: false, page: true, label: "Settings", find: true, out: true, also: ["Preferences"] },
  { go: "finder", help: "scouting", page: true, label: "Player finder", find: true, out: true, also: ["Find players"] },
  { go: "year", help: "calendar", page: true, label: "The year", find: true, seats: ["college", "nfl", "hs"] },
  { go: "compliance_case", help: "rules", page: true, label: "Cases", find: true, seats: ["college", "nfl", "hs"], also: ["NCAA case", "Your cases", "Association ruling", "League ruling"] },
  { go: "money_league", help: "money", page: true, label: "League money", find: true, out: true },
  { go: "logos", help: false, page: true, label: "Logos", find: true, out: true },
  { go: "draftrecord", help: "draft", page: true, label: "Draft record", find: true, seats: ["nfl"] },
  // Signing day's board (lane T5): the 7 AM stop on a signing day opens it,
  // and the film room's signing day links to it.
  { go: "signingday", help: "recruiting", page: true, label: "Signing day", find: true, seats: ["college", "hs"], also: ["Signing room", "Letters"] },
  // The portal's opening day (lane J8): the office hour of a window's first
  // day opens it, and the evening closes it.
  { go: "portalday", help: "portal", page: true, label: "Portal opening day", find: true, seats: ["college"], also: ["Transfer window", "Portal day"] },
  // ---------- pages opened from a link or a button ----------
  { go: "start", help: false, page: true },
  { go: "setup", help: false, page: true },
  { go: "load", help: false, page: true },
  { go: "whatsnew", help: false, page: true },
  { go: "search", help: false, page: true },
  { go: "player", help: "ratings", page: true },
  { go: "coach", help: "staff", page: true },
  { go: "staff", help: "staff", page: true },
  { go: "staff_person", help: "staff", page: true },
  { go: "game", help: "data", page: true },
  { go: "tgame", help: "data", page: true },
  { go: "live", help: "gameplan", page: true },
  { go: "studio", help: false, page: true },
  { go: "talk", help: "gametalks", page: true },
  { go: "asking", help: "people", page: true },
  // Side by side: a page opened from any table's ticks, and at an NFL club
  // NFL Ground's Compare, with the men you put in it.
  { go: "compare", help: "ratings", label: "Compare", icon: "dcompare", sec: { nfl: "nflground" }, badge: () => (typeof keep === "function" ? keep("cmp", { ids: [] }).ids.length : 0) },
  { go: "recruiting", help: "recruiting", page: true },
  { go: "recruitboard", help: "recruiting", page: true },
  { go: "recruit_file", help: "recruiting", page: true },
  { go: "recruit_race", help: "recruiting", page: true },
  { go: "portal_file", help: "portal", page: true },
  { go: "colleges_calling", help: "recruiting", page: true },
  { go: "find_offers", help: "recruiting", page: true },
  { go: "find_insider", help: "scouting", page: true },
  { go: "contracts", help: "contracts", page: true },
  { go: "fo_talk", help: "contracts", page: true },
  { go: "fo_finder", help: "moves", page: true },
  { go: "tradelog", help: "moves", page: true, label: "Trade history", find: true, out: true, also: ["Trades made", "Who traded"] },
  { go: "scout", help: "scouting", page: true },
  { go: "prospect", help: "scouting", page: true },
  { go: "people_scene", help: "talks", page: true },
  { go: "people_cast", help: "people", page: true },
  { go: "storyline", help: "news", page: true },
  { go: "jobpick", help: "career", page: true },
  { go: "yourdeal", help: "career", page: true },
  { go: "legacy_ambitions", help: "career", page: true },
  { go: "legacy_chases", help: "career", page: true },
  { go: "league_team", help: "standings", page: true },
  { go: "teamseasons", help: "data", page: true },
  { go: "groundschool", help: "ground", page: true },
  { go: "faces", help: false, page: true },
  { go: "logos_pack", help: false, page: true },
];

const NAV_SEC = Object.fromEntries(NAV_SECTIONS.map((s) => [s.key, s]));
// A section drawn in groups, each under its own small heading, in this
// order; a line of the section the list leaves out comes last. NFL Ground
// is Cain's own sidebar from his mock-ups: his screens first in each group,
// then the club's older pages where they belong.
const NAV_GROUPS = {
  nflground: [
    ["NFL Ground", ["find_prospects", "draftclass", "nfl_needs", "nfl_pool", "compare"]],
    ["On the road", ["nfl_schools", "nfl_week", "film", "evaluate", "scouting", "proscout", "hunt"]],
    ["Draft", ["draftboard", "predraft", "warroom"]],
  ],
};
// The group a line sits in, and its place in the section.
function navGroupOf(sec, go) {
  const gs = NAV_GROUPS[sec] || [];
  for (let i = 0; i < gs.length; i++) {
    const at = gs[i][1].indexOf(go);
    if (at >= 0) return { g: i, at, name: gs[i][0] };
  }
  return { g: gs.length, at: 0, name: "" };
}
// A name or a label as this seat reads it.
function navBySeat(v) {
  if (typeof v === "function") return v();
  if (v && typeof v === "object" && !Array.isArray(v)) return v[seatKind()] ?? v._;
  return v || "";
}
const navLabel = (n) => navBySeat(n.label);
// The section a line sits in at this seat; "" where it is a page.
const navSec = (n) => navBySeat(n.sec);
// The Handbook page a screen's "?" opens at this seat, "" for none.
const navHelp = (go) => {
  const n = NAV_SCREENS.find((r) => r.go === go);
  return (n && navBySeat(n.help)) || "";
};
const navAlso = (n) => navBySeat(n.also) || [];
const navWhen = (k) => !k || NAV_WHEN[k]();
// Does this seat see the row? Out of work sees only its own rows (`out`);
// a seat with a team sees every row its `seats` list names, or every row
// that lists none.
const navSeated = (n, seat) => (seat === "out" ? !!n.out : !n.seats || n.seats.includes(seat));

// ---------- the Go to chips (UI lane L6) ----------
// A page's Go to line is a hand list (`GOTO` and each screen's own), so it
// asks this table which of its chips the seat has, as the sidebar does.
// Where a seat does a job on a screen of its own, the chip goes there:
// another league's club reads its league's table as its Standings, and out
// of work the job market is your Home.
const NAV_STAND_IN = { standings: { other: "leagues_mine" }, market: { out: "home" } };
const navStandIn = (go) => (NAV_STAND_IN[go] && NAV_STAND_IN[go][seatKind()]) || go;
// Does this seat have the screen? A line: when its row shows in the
// sidebar (a line a host draws as a tab included). A tab: when a host draws
// it for this seat. A page: at the seats it lists, every seat when it lists
// none. A screen not in the table is left to its page.
function navHas(go) {
  const n = NAV_SCREENS.find((r) => r.go === go);
  if (!n) return true;
  const seat = seatKind();
  if (n.tab) {
    if (typeof HOSTS === "undefined") return true;
    return Object.values(HOSTS).some((parts) => parts.some((p) => p.go === go && (!p.seats || p.seats.includes(seat))));
  }
  if (n.page || !navSec(n)) return !n.seats || navSeated(n, seat);
  return navSeated(n, seat) && navWhen(n.when);
}
// Is the screen a desk your head coach keeps from you? A row under `when:
// "head"` seen from an assistant's seat. A link or a button in a page asks
// this (core.js, `linkTo`; showtime.js, `stEmpty`), so no page sends an
// assistant to a desk that isn't his.
const navShut = (go) => NAV_WHEN.assistant() && NAV_SCREENS.some((n) => n.go === screenFor(go) && n.when === "head");
// A chip ([label, screen, args]) this seat can follow, on its own screen
// for the job, or null. A chip that names a team (args kind and id) opens
// that team's page, which any seat may read, as its links do.
function navChip(item) {
  if (!item) return null;
  const [label, go, args] = item;
  const to = navStandIn(go);
  const team = args && args.kind != null && args.id != null;
  return team || navHas(to) ? [label, to, args] : null;
}

// The sections this seat has, with the lines each shows, in table order.
function navVisible() {
  const seat = seatKind();
  const out = [];
  for (const s of NAV_SECTIONS) {
    if (!navWhen(s.when)) continue;
    const items = NAV_SCREENS.filter((n) => {
      if (navSec(n) !== s.key || !navSeated(n, seat) || !navWhen(n.when)) return false;
      const host = hostOf(n.go);
      return !host || host === n.go;
    });
    if (NAV_GROUPS[s.key]) {
      const at = (n) => navGroupOf(s.key, n.go);
      items.sort((a, b) => at(a).g - at(b).g || at(a).at - at(b).at);
    }
    if (items.length) out.push({ key: s.key, name: navBySeat(s.name), items });
  }
  return out;
}

// What the sidebar keeps open: the section you are in (`here`, unless you
// folded it), and one more you opened to look in (`peek`). A click on a
// screen in the sidebar, or a career opened, starts it short again.
const NAV_OPEN = { here: null, fold: null, peek: null };
function navRoot() {
  NAV_OPEN.peek = null;
  NAV_OPEN.fold = null;
}
// The section you are in: the screen's own line, or on a page opened from
// a link (a player, a game) the line you came from since your last click
// in the sidebar.
function navHere(vis) {
  const secOf = (go) => (vis.find((g) => g.items.some((n) => n.go === go)) || {}).key || null;
  const own = secOf(S.route.screen);
  if (own || S.route.root) return own;
  for (let i = S.back.length - 1; i >= 0; i--) {
    const r = S.back[i];
    if (outside(r)) break;
    const s = secOf(r.screen);
    if (s || r.root) return s;
  }
  return null;
}
// A line's count or word ("Live"), or nothing.
const navBadge = (n) => (n.badge ? n.badge() || 0 : 0);
function navBadgeHtml(b) {
  return b ? `<em class="badge">${typeof b === "number" && b > 99 ? "99+" : esc(b)}</em>` : "";
}
// The quiet count beside a line's badge (the inbox's unread mail that
// doesn't need you, sanity check T6): muted, before the badge.
function navQuietHtml(n) {
  const q = n.quiet ? n.quiet() || 0 : 0;
  return q ? `<em class="badge quiet" title="${q} unread, nothing that needs you">${q > 99 ? "99+" : q}</em>` : "";
}
// A line's counts as drawn at its end, by its screen (the inbox redraws
// its own after a letter is read, core.js `badge`).
function navCountsHtml(go) {
  const n = NAV_SCREENS.find((x) => x.go === go);
  return n ? navQuietHtml(n) + navBadgeHtml(navBadge(n)) : "";
}
// The sidebar's list (frame() in app.js draws it inside <nav class="navs">).
function navHtml() {
  const vis = navVisible();
  const here = navHere(vis);
  if (here !== NAV_OPEN.here) { NAV_OPEN.here = here; NAV_OPEN.fold = null; }
  const line = (n) => `<button class="nav" data-nav="${n.go}" aria-current="${S.route.screen === n.go}">${icon(navBySeat(n.icon))}<span>${esc(navLabel(n))}</span>${navQuietHtml(n)}${navBadgeHtml(navBadge(n))}</button>`;
  return vis.map((g) => {
    if (g.key === "ground" && S.status?.ground_winter === "locked") {
      return `<div class="navgrp" data-sec="ground"><button class="nav" data-nav="ground" aria-current="${groundWinter.handles(S.route.screen)}" title="Ground opens 16 January">${icon("groundLock")}<span>The Ground</span><small>16 Jan</small></button></div>`;
    }
    if (g.key === "daily") return `<div class="navgrp" data-sec="daily">${g.items.map(line).join("")}</div>`;
    const open = (g.key === here && NAV_OPEN.fold !== here) || g.key === NAV_OPEN.peek;
    // A closed section names what is in it on hover and carries its
    // lines' counts, so nothing waiting for you hides in it.
    const counts = g.items.map(navBadge).filter(Boolean);
    const sum = counts.some((b) => typeof b !== "number") ? counts.find((b) => typeof b !== "number") : counts.reduce((a, b) => a + b, 0);
    const head = `<button class="sec st-label" data-act="navsec" data-sec="${g.key}" aria-expanded="${open}" title="${esc(g.items.map(navLabel).join(", "))}"><span>${esc(g.name)}</span>${open ? "" : navBadgeHtml(sum)}${icon("fold")}</button>`;
    return head + `<div class="navgrp" data-sec="${g.key}"${open ? "" : " hidden"}>${navGroupsHtml(g, line)}</div>`;
  }).join("");
}
// A section's lines, under their groups' small headings where it has them;
// NFL Ground ends on your club's open needs (nflground.js keeps them).
function navGroupsHtml(g, line) {
  if (!NAV_GROUPS[g.key]) return g.items.map(line).join("");
  let html = "", at = -1;
  for (const n of g.items) {
    const grp = navGroupOf(g.key, n.go);
    // The first group shares the section's name, which its button already says.
    if (grp.g !== at && grp.name && !(at < 0 && grp.name === g.name)) html += `<div class="navsub">${esc(grp.name)}</div>`;
    at = grp.g;
    html += line(n);
  }
  const needs = g.key === "nflground" && typeof nflgSide === "function" ? nflgSide().needs : [];
  if (needs.length) {
    html += `<div class="navsub">Open needs</div>` + needs.map((j) => `<button class="nav navneed" data-nav="nfl_needs" data-args='${esc(JSON.stringify({ job: j.key }))}' title="${esc(j.words)}"><b>${esc(j.pos)}</b><span>${esc(j.words)}</span></button>`).join("");
  }
  return html;
}
// A click on a section's name: open it to look in (closing the last one
// you opened), or close it.
function navToggle(sec) {
  const navs = $(".side .navs");
  const head = navs && navs.querySelector(`.sec[data-sec="${CSS.escape(sec)}"]`);
  if (!head) return;
  if (head.getAttribute("aria-expanded") === "true") {
    if (NAV_OPEN.peek === sec) NAV_OPEN.peek = null;
    if (NAV_OPEN.here === sec) NAV_OPEN.fold = sec;
  } else if (NAV_OPEN.here === sec) NAV_OPEN.fold = null;
  else NAV_OPEN.peek = sec;
  navs.innerHTML = navHtml();
  const again = navs.querySelector(`.sec[data-sec="${CSS.escape(sec)}"]`);
  if (again) again.focus();
}

// ---------- the search over screens (⌘K and the search page) ----------
// Every screen this seat can open by its name: the sidebar's lines, the
// tabs under them and the pages marked `find`, best match first. Returns
// a group for the search's list, or null.
function navFind(q) {
  const t = String(q || "").trim().toLowerCase();
  if (!t || !S.status) return null;
  const seat = seatKind();
  const hits = new Map();
  const score = (names) => {
    let best = 9;
    names.forEach((name, i) => {
      const s = String(name).toLowerCase();
      const at = s.indexOf(t);
      if (at < 0) return;
      // The screen's own name before another name it goes by; a start
      // of the name before a start of a word before anywhere in it.
      const v = (i ? 3 : 0) + (at === 0 ? 0 : /\s|-/.test(s[at - 1]) ? 1 : 2);
      best = Math.min(best, v);
    });
    return best;
  };
  const add = (go, name, sub, names, order) => {
    const s = score(names);
    if (s < 9 && (!hits.has(go) || hits.get(go).s > s)) hits.set(go, { s, order, item: { kind: "screen", go, name, sub } });
  };
  let order = 0;
  for (const g of navVisible()) {
    for (const n of g.items) {
      const name = navLabel(n);
      add(n.go, name, g.name ? `Screen · ${g.name}` : "Screen", [name, ...navAlso(n)], order++);
      if (!HOSTS[n.go]) continue;
      for (const p of hostParts(n.go, {})) if (p.go !== n.go) add(p.go, hostLabel(p), `Tab · ${name}`, [hostLabel(p)], order++);
    }
  }
  for (const n of NAV_SCREENS) {
    if (!n.find || !navSeated(n, seat) || !navWhen(n.when)) continue;
    add(n.go, navLabel(n), "Screen", [navLabel(n), ...navAlso(n)], order++);
  }
  const items = [...hits.values()].sort((a, b) => a.s - b.s || a.order - b.order).slice(0, 8).map((h) => h.item);
  return items.length ? { name: "Screens", items } : null;
}

// The old sidebar kept the sections you closed between sessions; it opens
// short now, so that list goes.
if (prefs.navShut) { delete prefs.navShut; savePrefs(); }
