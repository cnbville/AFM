// The portal's opening day (lane J8 of the seed 402 sanity check; the
// design is docs/design/portal-opening-day.md): a live studio in your
// colours for the first day of a transfer window. The office hour opens
// it, the evening closes it. Your men who asked to see you, ranked by what
// they mean to the team, each with your staff's read and three choices; your
// six hours; the day's entrants at your positions of need with your staff's
// tape as it comes in; your targets and who is after them.
"use strict";

const pdWho = (r) => playerLink(r.id, r.name);
const pdSub = (r) => [r.pos, r.class, r.role, r.school].filter(Boolean).map(esc).join(" · ");
function pdRow(r, right) {
  return `<li><span class="sg-st">${stars(r.stars) || '<span class="sg-dim">–</span>'}</span><span><b>${pdWho(r)}</b><small>${pdSub(r)}</small></span>${right}</li>`;
}
const pdTone = (t) => (t === "bad" ? "" : t === "warn" ? " gold" : t === "good" ? " good" : "");

// A man who asked to see you: your staff's read, his talk, and the three
// choices (see him today, hand it to his position coach, let him go).
function pdAsked(r) {
  const s = r.stay;
  const word = s ? `<span class="st-pill${pdTone(s.tone)}" title="${esc(s.who || "")} · ${esc(s.sure || "")}">${esc(s.word)}</span>` : "";
  const why = s && s.told ? `<small>${esc(s.told)}</small>` : s && s.pushes && s.pushes.length ? `<small>${esc(s.pushes.join(" · "))}</small>` : "";
  const talk = r.talk ? (r.talk.today ? `Today${r.talk.at ? ", " + esc(r.talk.at) : ""}` : esc(r.talk.date)) + (r.talk.coach ? ", with his coach" : "") : "–";
  const acts = r.talk
    ? `<span class="pdy-acts"><button class="st-btn small glass" data-act="pdsee" data-id="${r.id}" ${r.can_see ? "" : "disabled"} title="Book his talk in one of today's six hours">See him today</button>
        <button class="st-btn small glass" data-act="pdhand" data-scene="${r.talk.scene}" ${r.can_hand ? "" : "disabled"} title="His position coach has the talk instead">Hand it</button>
        <button class="st-btn small glass" data-act="pdgo" data-id="${r.id}" title="No talk: he decides tomorrow">Let him go</button></span>`
    : "";
  return `<li class="pdy-man"><span class="sg-st">${stars(r.stars) || '<span class="sg-dim">–</span>'}</span><span><b>${pdWho(r)}</b><small>${pdSub(r)}</small>${why}</span><span class="sg-r">${word}<small>${talk}</small></span>${acts}</li>`;
}

// One of your six hours.
const pdHour = (h) => `<li class="${h.past ? "pdy-past" : ""}"><span class="n">${esc(h.at)}</span><span>${h.who ? `<b>${playerLink(h.who.id, h.who.name)}</b> <small>${esc(h.who.pos)}</small>` : '<span class="sg-dim">Free</span>'}</span></li>`;

screens.portalday = async () => {
  const x = await api("portal_day_board");
  title("Portal opening day", x.window ? `The ${x.window} opens` : "");
  const c = (S.status && S.status.mine && S.status.mine.colors) || ["#1d2330", "#0c0f15"];
  const room = (inner) => `<div class="sg-room st-room pdy-room" style="--accent:${esc(c[0])};--accent-2:${esc(c[1] || c[0])}"><i></i><i></i><i></i><div class="sg-in">${inner}</div></div>`;
  if (x.seat !== "college") return room(`<div class="st-glass sg-now"><div><span class="st-label">Portal opening day</span><h1>No window to open</h1><p>The portal's opening day is for a college head coach.</p></div></div>`);
  if (!x.day && x.running) {
    const r = x.running;
    title("Portal opening day", `The ${r.name} is open`);
    return room(`<div class="st-glass sg-now"><div><span class="st-label">${esc(x.school)} · the ${esc(r.name)} · closes ${esc(r.closes)}</span><h1>The portal is open</h1><p>The opening day was ${esc(r.opened)}, and this board is that day's. Players can enter until ${esc(r.closes)}. The entrants, your offers and your own men who are thinking about leaving are on the portal desk.</p></div><div class="sg-go"><button class="st-btn small glass" data-go="portal_desk">Open the portal desk</button></div></div>`);
  }
  if (!x.day) {
    const next = x.next ? `The next window to open is the ${esc(x.next.name)}, on ${esc(x.next.date)}.` : "No window opens in the year ahead. Players move when a coaching change opens one for them, or in the open portal of the older rule books.";
    return room(`<div class="st-glass sg-now"><div><span class="st-label">${esc(x.school)} · transfer portal</span><h1>Not today</h1><p>${next} The board opens at the office hour that day.</p></div></div>`);
  }
  if (x.stage === "dawn") {
    return room(`<div class="st-glass sg-now"><div><span class="st-label">${esc(x.school)} · the ${esc(x.window)} · closes ${esc(x.closes)}</span><h1>The portal opens at ${esc(x.opens)}</h1><p>The office hour opens the window. Your men who want to leave ask to see you then, and the day's entrants are in the pool. You have six hours for talks today, from 11 AM to 5 PM.</p></div></div>`);
  }
  const asked = x.asked || [];
  const pool = x.pool || { needs: [], fits: [], waiting: [], all: 0, watched: 0, passed: 0 };
  const targets = x.targets || [];
  const evening = x.stage === "evening";
  const now = evening
    ? `<div class="st-glass sg-now"><div><span class="st-label">${esc(x.school)} · the ${esc(x.window)} · ${esc(x.clock)}</span><h1>The day closes</h1><p>${pdTonight(x)}</p></div><div class="sg-facts"><span><b>${x.entered}</b>entered today</span><span><b>${pool.watched}</b>of ${pool.all} watched at your needs</span></div></div>`
    : `<div class="st-glass sg-now"><div><span class="st-label">${esc(x.school)} · the ${esc(x.window)} · closes ${esc(x.closes)}</span><h1>The portal is open</h1><p>${asked.length ? `${asked.length} of your men asked to see you. You have ${x.hours_left} of six hours left today, and the best first is yours to choose.` : "None of your men asked to see you today."} ${pool.all ? `${pool.all} entered at your positions of need.` : ""}</p></div><div class="sg-facts"><span><b>${x.entered}</b>entered so far</span><span><b>${x.hours_left}</b>hours free</span></div></div>`;
  const hours = `<div class="sg-sec"><span class="st-label">Your six hours</span><ul class="st-feed pdy-hours">${(x.hours || []).map(pdHour).join("")}</ul></div>`;
  const askedCol = `<div class="st-glass sg-col pdy-asked"><h2>Asked to see you <small>${asked.length} · best first</small></h2>
      ${asked.length ? `<ul class="st-feed sg-list pdy-list">${asked.map(pdAsked).join("")}</ul>` : '<div class="sg-dim sg-pad">Nobody asked to see you about leaving.</div>'}${hours}</div>`;
  const needRows = (pool.needs || []).map((n) => `<li><span class="n">${n.entrants}</span><span><b>${esc(n.name)}</b><small>Our spot is ${n.verdict === "a hole" ? "a hole" : esc(n.verdict)}</small></span><span class="sg-r"><small>${n.watched} watched${n.passed ? `, ${n.passed} passed over` : ""}</small></span></li>`).join("");
  const fitRows = (pool.fits || []).map((r) => pdRow(r, `<span class="sg-r"><span class="st-pill good">Fits</span><small>Our read ${esc(r.read)}</small></span>`)).join("");
  const waitRows = (pool.waiting || []).map((r) => pdRow(r, `<span class="sg-r"><small>${evening ? "Tape tomorrow" : "Tape coming"}</small></span>`)).join("");
  const poolCol = `<div class="st-glass sg-col"><h2>At your positions of need <small>${pool.all} entered</small></h2>
      ${needRows ? `<ul class="st-feed sg-list">${needRows}</ul>` : '<div class="sg-dim sg-pad">Nobody entered at a position you need.</div>'}
      ${fitRows ? `<div class="sg-sec"><span class="st-label">Fits what we need</span><ul class="st-feed sg-list">${fitRows}</ul></div>` : ""}
      ${waitRows ? `<div class="sg-sec"><span class="st-label">Your staff has not seen him yet</span><ul class="st-feed sg-list">${waitRows}</ul></div>` : ""}
      <div class="sg-dim sg-foot">Your staff watches the tape through the afternoon; a read turns a man into a fit or not.</div>
      <div class="sg-go">${linkTo("portal_desk", {}, "Open the portal desk", "st-btn small glass")}</div></div>`;
  const targetRows = targets.map((r) => pdRow(r, `<span class="sg-r"><small title="${esc(r.lean)}">${esc(r.lean)}</small>${r.rivals && r.rivals.length ? `<small>Also: ${esc(r.rivals.join(", "))}</small>` : ""}</span>`)).join("");
  const targetCol = `<div class="st-glass sg-col"><h2>Your targets <small>${targets.length} shopping</small></h2>
      ${targetRows ? `<ul class="st-feed sg-list">${targetRows}</ul>` : '<div class="sg-dim sg-pad">No target of yours is shopping. Add men from the portal desk.</div>'}</div>`;
  return room(`<div class="sg-top"><div><span class="st-label">${esc(x.school)} · ${esc(x.clock)}</span><h1 class="st-wide sg-h">Portal opening day</h1></div>
      <div class="sg-go">${linkTo("portal_desk", {}, "Portal desk", "st-btn small glass")}<button class="st-btn small glass" data-go="inbox">Inbox</button></div></div>
    ${now}
    <div class="sg-cols pdy-cols">${askedCol}${poolCol}${targetCol}</div>`);
};

// What the day came to, in a line.
function pdTonight(x) {
  const t = x.tonight;
  if (!t) return "";
  const names = (l) => l.map((m) => m.name).join(", ");
  const bits = [];
  if (t.saw.length) bits.push(`You sat down with ${names(t.saw)}.`);
  if (t.handed.length) bits.push(`Your staff took ${names(t.handed)}.`);
  if (t.let_go.length) bits.push(`You let ${names(t.let_go)} go.`);
  if (!bits.length) bits.push("You held no talks today.");
  bits.push(t.waiting ? `${t.waiting} still ${t.waiting === 1 ? "waits" : "wait"} on a talk or a decision: ${t.tomorrow_talks} talk${t.tomorrow_talks === 1 ? "" : "s"} tomorrow, ${t.deciding_tomorrow} deciding.` : "Nobody is left waiting on you.");
  if (t.entered_mine) bits.push(`${t.entered_mine} of yours entered today.`);
  if (t.tape_owed) bits.push(`${t.tape_owed} at your needs still wait for tape.`);
  return esc(bits.join(" "));
}

Object.assign(CORE_MORE, {
  // See him today: his talk takes one of today's hours (it asks first when
  // the hour is another man's).
  pdsee: async (el) => {
    try {
      const r = await api("portal_day_see", { id: Number(el.dataset.id) });
      toast(r.say);
      await refresh(el);
    } catch (e) { if (e.message !== BIG_NO) toast(e.message); }
  },
  // Hand it: his position coach has the talk instead.
  pdhand: async (el) => {
    try {
      await api("people_hand", { id: Number(el.dataset.scene) });
      await refresh(el);
    } catch (e) { toast(e.message); }
  },
  // Let him go: no talk, he decides tomorrow (the game asks first).
  pdgo: async (el) => {
    try {
      const r = await api("portal_day_go", { id: Number(el.dataset.id) });
      toast(r.say);
      await refresh(el);
    } catch (e) { if (e.message !== BIG_NO) toast(e.message); }
  },
});
