// Your archetype's page (a line of the sidebar, named after it): its two
// abilities and how far they have come, what they are doing today, what
// happened and what they have won you. The numbers and the rules are the
// engine's (`archetype_page`, `world::ten`). A coach without an archetype
// picks one here, once.
//
// Every class is hh- or the ability cards' cd- (coachdev.css).
"use strict";

I.hunter = '<circle cx="12" cy="12" r="7.5"/><circle cx="12" cy="12" r="2.5"/><path d="M12 2v4M12 18v4M2 12h4M18 12h4"/>';

// An ability: what it does today, and what makes it better.
function cdGift(g, level) {
  const nfl = level === "nfl";
  const steps = g.steps.map((s, i) => {
    const have = i <= g.up, next = i === g.up + 1;
    const how = nfl ? s.earn_nfl : s.earn_college;
    const bar = next && g.next ? `<span class="cd-prog"><i style="width:${Math.min(100, (g.next.have / g.next.of) * 100).toFixed(0)}%"></i></span><small>${g.next.have} of ${g.next.of}</small>` : "";
    return `<div class="cd-gs${have ? " have" : next ? " next" : ""}"><small>${i === 0 ? "From day one" : have ? "Earned" : "Next"}</small><p>${esc(nfl ? s.nfl : s.college)}</p>${i && !have ? `<p class="cd-how">${esc(how)}</p>` : ""}${bar ? `<div class="cd-pr">${bar}</div>` : ""}</div>`;
  }).join("");
  return `<article class="cd-gift"><h3>${esc(g.name)}</h3><p>${esc(g.line)}</p><div class="cd-gss">${steps}</div></article>`;
}

// No archetype yet: the choices, picked once.
function hhPick(x) {
  const rows = x.choices.map((c) => `<article class="cd-gift cd-pick"><span class="cd-kick">Archetype</span><h3>${esc(c.name)}</h3><p>${esc(c.line)}</p>
    <div class="cd-gss two">${c.gifts.map((g) => `<div class="cd-gs have"><small>${esc(g.name)}</small><p>${esc(g.line)}</p></div>`).join("")}</div>
    <button type="button" class="st-btn cd-go" data-act="cdarch" data-k="${c.key}" data-name="${esc(c.name)}">Become a ${esc(c.name)}</button></article>`).join("");
  return `<section class="panel cd-arch"><h2>Pick your archetype <small>once, for this career</small></h2><p class="cd-lede">An archetype has two abilities no other coach can learn. Your ten attributes stay as they are. More archetypes come later.</p>${rows}</section>`;
}

const hhTile = (n, label, sub) => `<div class="hh-tile"><b>${n}</b><span>${esc(label)}</span>${sub ? `<small>${esc(sub)}</small>` : ""}</div>`;
const hhRead = (r, short) => (r ? `<span class="hh-read ${esc(r.tone)}">${esc(short ? r.short : r.words)}</span>` : "—");
const hhMore = (shown, all, what) => (all > shown ? `<p class="hh-note">And ${all - shown} more ${esc(what)}.</p>` : "");

// The live lists. `listen` is who said yes elsewhere: the school and why
// he listens, with your staff's read in a word.
function hhMen(key, rows, { stars, read, listen }) {
  const head = `<tr><th class="l">Player</th><th class="l">Pos</th>${stars ? "<th>Stars</th>" : ""}<th class="l">From</th><th class="l">${listen ? "Said yes to" : "Where he stands"}</th>${listen ? '<th class="l">Why he listens</th>' : ""}${read ? '<th class="l">Your staff\'s read</th>' : ""}</tr>`;
  const body = rows.map((m) => `<tr><td class="l">${playerLink(m.id, m.name)}</td><td class="l">${esc(m.pos)}</td>${stars ? `<td>${m.stars || "—"}</td>` : ""}<td class="l">${esc(m.from)}</td><td class="l">${esc((listen ? m.there : m.status) || "—")}</td>${listen ? `<td class="l">${esc(m.why || "—")}</td>` : ""}${read ? `<td class="l">${hhRead(m.read, listen)}</td>` : ""}</tr>`).join("");
  return stTable(`class="hh-table" data-key="${key}"`, head, body, { noun: ["player", "players"], cols: false });
}

function hhFirst(x) {
  const c = x.counts, nfl = x.level === "nfl";
  const sub = nfl
    ? `${c.reach} free starters weigh your offer more today`
    : `${c.reach} uncommitted players weigh your program more today`;
  const body = x.first.length
    ? `${hhMen("hhfirst", x.first, { stars: !nfl, read: !nfl })}${hhMore(x.first.length, c.first, "of them")}`
    : stEmpty("", nfl ? "No free starter is on the market today." : "Nobody has called yet.", nfl ? "They show the week their club lets them go." : "Some call you every Monday, and the men you offer show here.");
  return `<section class="panel"><h2>First Call at work <small>${esc(sub)}</small></h2>${body}</section>`;
}

function hhSecond(x) {
  const c = x.counts, nfl = x.level === "nfl";
  const turned = x.turned.length
    ? `<h3 class="hh-sub">Turned to you, not signed yet</h3>${hhMen("hhturned", x.turned, { stars: !nfl })}`
    : "";
  const listen = x.listen.length
    ? `<h3 class="hh-sub">Said yes to somebody else, and listening to you</h3>${hhMen("hhlisten", x.listen, { stars: !nfl, read: !nfl, listen: true })}${hhMore(x.listen.length, c.listen, "are listening")}`
    : stEmpty("", "Nobody who said yes elsewhere is listening to you today.", x.archetype.gifts[1].up ? "" : "A man listens once something goes wrong where he said yes.");
  const waits = c.waiting ? `<p class="hh-note">${c.waiting} more said yes elsewhere and aren't listening yet.</p>` : "";
  return `<section class="panel"><h2>Not Signed Yet at work <small>${c.listen} listening</small></h2>${turned}${listen}${waits}</section>`;
}

function hhLog(x) {
  const body = x.log.length
    ? `<ol class="hh-log">${x.log.map((e) => `<li><time>${esc(e.day)}</time><em>${esc(e.ability)}</em><span>${e.id == null ? esc(e.text) : esc(e.text).replace(esc(e.who), () => playerLink(e.id, e.who))}</span></li>`).join("")}</ol>`
    : stEmpty("", "Nothing logged yet.", "Calls, flips, signings and upgrades show here from now on.");
  return `<section class="panel"><h2>What happened <small>newest first</small></h2>${body}</section>`;
}

function hhWon(x) {
  const nfl = x.level === "nfl";
  const came = x.came.length
    ? stTable('class="hh-table" data-key="hhcame"', `<tr><th class="l">Player</th><th class="l">Pos</th><th>Season</th><th class="l">Now</th><th class="l">${nfl ? "Pro Bowl since" : "All-conference or Pro Bowl since"}</th></tr>`,
      x.came.map((m) => `<tr><td class="l">${playerLink(m.id, m.name)}</td><td class="l">${esc(m.pos)}</td><td>${m.year}</td><td class="l">${esc(m.now)}</td><td class="l">${m.star ? "Yes" : "—"}</td></tr>`).join(""), { noun: ["player", "players"], cols: false })
    : stEmpty("", "First Call hasn't won you a signing yet.", "A player it reaches counts the day he signs.");
  const won = x.won.length
    ? stTable('class="hh-table" data-key="hhwon"', `<tr><th class="l">Player</th><th class="l">Pos</th><th class="l">Now</th><th class="l">${nfl ? "Pro Bowler" : "Five-star"}</th></tr>`,
      x.won.map((m) => `<tr><td class="l">${playerLink(m.id, m.name)}</td><td class="l">${esc(m.pos)}</td><td class="l">${esc(m.now)}</td><td class="l">${m.star ? "Yes" : "—"}</td></tr>`).join(""), { noun: ["player", "players"], cols: false })
    : stEmpty("", "Not Signed Yet hasn't won you a signing yet.", "A man counts when he signs after saying yes to somebody else.");
  return `<section class="panel"><h2>Who First Call won you <small>${x.counts.came} signed, ${x.counts.made} stars</small></h2>${came}</section>
    <section class="panel"><h2>Who Not Signed Yet won you <small>${x.counts.won} signed</small></h2>${won}</section>`;
}

function hhTen(x) {
  const rows = x.ten.map((t) => {
    const d = t.now - t.start;
    return `<div class="hh-attr"><span>${esc(t.name)}</span><b>${t.now.toFixed(1)}</b><small${d > 0.005 ? ' class="up"' : d < -0.005 ? ' class="down"' : ""}>${Math.abs(d) < 0.005 ? "no change" : `${d > 0 ? "+" : ""}${d.toFixed(2)}`}</small></div>`;
  }).join("");
  return `<section class="panel"><h2>Your ten since day one <small>${linkTo("coachdev", {}, "Coach development ›", "link")}</small></h2><div class="hh-ten">${rows}</div></section>`;
}

screens.archetype = async () => {
  const x = await api("archetype_page");
  title((x && x.archetype && x.archetype.name) || "Archetype");
  if (!x) return `<div class="pad">${pageHead({ title: "Archetype" })}${stEmpty("", "No career yet.", "You pick an archetype when you start one.")}</div>`;
  const a = x.archetype;
  if (!a) return `<div class="pad cd">${pageHead({ kicker: "Your career", title: "Archetype" })}${hhPick(x)}</div>`;
  const c = x.counts, works = x.level === "college" || x.level === "nfl", nfl = x.level === "nfl";
  const tiles = (works
    ? hhTile(c.reach, nfl ? "Free starters who want you" : "Players it reaches", "First Call") +
      hhTile(c.first, "On your file", nfl ? "free today" : `${c.to_count} committed to you`) +
      hhTile(c.listen, "Listening to you", "Not Signed Yet")
    : "") +
    hhTile(c.came, "Signed by First Call", `${c.made} became stars`) +
    hhTile(c.won, "Won after a yes elsewhere", "Not Signed Yet");
  // Under the abilities, one thing at a time: the lists run long.
  const names = works ? ["Today", "Log", "Who you won"] : ["Log", "Who you won"];
  const on = tabOf("archetype", names, {});
  const spot = a.spot
    ? `<p class="hh-note">Your yes on the spot this season: ${playerLink(a.spot.id, a.spot.name)}.</p>`
    : a.gifts[1].up >= 2 && works ? '<p class="hh-note">Your yes on the spot is ready. Use it from a player\'s file.</p>' : "";
  return `<div class="pad cd hh">
    <section class="panel hh-hero"><span class="cd-kick">Your archetype</span><h1>${esc(a.name)}</h1><p>${esc(a.line)}</p>
      <dl><div><dt>Strong</dt><dd>${esc(x.strong)}</dd></div><div><dt>The price</dt><dd>${esc(x.price)}</dd></div><div><dt>The coach</dt><dd>${esc(x.like)}</dd></div></dl>
      ${a.waits ? `<p class="cd-waits">${esc(a.waits)}</p>` : ""}${spot}
      <div class="hh-tiles">${tiles}</div></section>
    <section class="panel cd-arch"><h2>Your two abilities <small>each gets better twice</small></h2><div class="cd-gifts">${a.gifts.map((g) => cdGift(g, x.level)).join("")}</div></section>
    ${pageTabs(tabs("archetype", names, on))}
    ${on === "Today" ? hhFirst(x) + hhSecond(x) : on === "Log" ? hhLog(x) : hhWon(x)}
    ${hhTen(x)}</div>`;
};
GOTO.archetype = () => [["Coach development", "coachdev"], ["Your career", "you"]];
