// Signing day's board (lane T5 of the seed 402 sanity check; the screens
// design's "signing day hour by hour", docs/design/screens.md topic 9): a
// live studio in your colours. Who signs today, the letters as they come
// in, who is still out, and a call on each. The day's first stop opens it
// at 7 AM; the film room and the calendar open it too.
//
// The letters land when compliance files them (the office hour, 10 AM
// Eastern, shown on your clock): before then your commits are due and a
// call can still move a target; after it the board shows who signed, who
// flipped and who is still out. A college seat calls a recruit
// (`recruit_call`, the call's room); a high school seat calls a college
// about a senior from Colleges calling.
"use strict";

const sgWho = (r, college) => (college ? `<a class="link name" data-go="recruit_file" data-id="${r.id}">${esc(r.name)}</a>` : playerLink(r.id, r.name));
const sgSub = (r) => [r.pos, r.school, r.town].filter(Boolean).map(esc).join(" · ");
// A call button, or why not today.
function sgCall(r, college) {
  if (!college) return `<button class="st-btn small glass" data-act="sgcallhs" data-id="${r.id}" title="Call a college about him">Make a call</button>`;
  if (!r.call || !r.call.ok) return `<span class="sg-dim" title="${esc(r.call && r.call.why ? r.call.why : "")}">${esc(r.call && r.call.why ? r.call.why : "No call today")}</span>`;
  return `<button class="st-btn small glass" data-act="sgcall" data-id="${r.id}">Call him</button>`;
}
function sgRow(r, college, right) {
  // A man under the academic line can't sign today (lane J17).
  const line = (r.cant_sign ? ` ${fcCantSign(r.cant_sign)}` : "") + (r.no_place ? ' <span class="st-pill gold" title="Your class is over its places and he is among the last of your commitments on your board: your recruiting coordinator tells him there is no place when the letters land, unless you make room or tell him first.">No place in the class</span>' : "");
  return `<li><span class="sg-st">${stars(r.stars) || '<span class="sg-dim">–</span>'}</span><span><b>${sgWho(r, college)}</b>${line}<small>${sgSub(r)}</small></span>${right}</li>`;
}

screens.signingday = async () => {
  const x = await api("signing_board");
  const college = x.seat === "college";
  title("Signing day", x.today || "");
  const c = (S.status && S.status.mine && S.status.mine.colors) || ["#1d2330", "#0c0f15"];
  const room = (inner) => `<div class="sg-room st-room" style="--accent:${esc(c[0])};--accent-2:${esc(c[1] || c[0])}"><i></i><i></i><i></i><div class="sg-in">${inner}</div></div>`;
  if (x.seat === "none") return room(`<div class="st-glass sg-now"><div><span class="st-label">Signing day</span><h1>No class to sign</h1><p>Signing day's board is for a college or high school head seat.</p></div></div>`);
  if (!x.today) {
    const next = x.next ? `${esc(x.next.name)} is ${esc(x.next.date)}.` : "Signing days are the early period in December and the first Wednesday in February.";
    return room(`<div class="st-glass sg-now"><div><span class="st-label">${esc(x.school)} · signing day</span><h1>Not today</h1><p>${next} The board opens at 7 AM that morning.</p></div></div>`);
  }
  const letters = x.letters || [];
  const mineToday = letters.filter((l) => l.ours);
  const flips = letters.filter((l) => l.flip);
  const due = x.due || [];
  const out = x.out || [];
  // The NowCard: the letters' hour before they land, the day's tally after.
  const now = x.letters_in
    ? `<div class="st-glass sg-now"><div><span class="st-label">${esc(x.today)} · compliance filed the letters at ${esc(x.letters_at)}</span><h1>The letters are in</h1>
        <p>${college ? `${mineToday.length} signed with you today${flips.length ? `, ${flips.length} ${flips.length === 1 ? "flip" : "flips"} on your board` : ""}. ${due.length ? `${due.length} of your commits held off: ${due.length === 1 ? "he waits" : "they wait"} for a later day.` : "Every commit of yours who was due has signed."}` : `${letters.length} of your players signed today. ${due.length ? `${due.length} with offers ${due.length === 1 ? "is" : "are"} still out.` : "Nobody with an offer is left."}`}</p></div>
        <div class="sg-facts">${college ? `<span><b>${x.rank.n ?? "–"}</b>class rank${x.rank.of ? ` of ${x.rank.of}` : ""}</span><span><b>${x.rank.conf ?? "–"}</b>in the ${esc(x.rank.conference)}</span>` : ""}</div></div>`
    : `<div class="st-glass sg-now"><div><span class="st-label">${esc(x.today)} · opened ${esc(x.opens)}</span><h1>The letters land at ${esc(x.letters_at)}</h1>
        <p>${college ? `Your staff work the phones until compliance files the day's agreements. ${due.length} of your commits ${due.length === 1 ? "is" : "are"} due to sign, and a call now can still move a target: his case is read when the letters land.` : `Your seniors sign at the table in your gym. A call to a college now can still help a man who is out.`}</p></div>
        <div class="sg-facts">${college ? `<span><b>${x.rank.n ?? "–"}</b>class rank${x.rank.of ? ` of ${x.rank.of}` : ""}</span><span><b>${x.rank.conf ?? "–"}</b>in the ${esc(x.rank.conference)}</span>` : ""}</div></div>`;
  // Who signs today: your commits due (college) or your seniors at the table.
  const dueRows = due.map((r) => sgRow(r, college, `<span class="sg-r">${x.letters_in ? '<span class="st-pill">Held off</span>' : '<span class="st-pill live">Due</span>'}${college ? sgCall(r, true) : r.committed_to ? `<small>Committed to ${esc(r.committed_to)}</small>` : `<small>${r.offers} ${r.offers === 1 ? "offer" : "offers"}</small>`}</span>`)).join("");
  const signedRows = college ? (x.signed || []).map((r) => sgRow(r, true, `<span class="sg-r">${r.today ? '<span class="st-pill good">Today</span>' : `<small>${r.campus ? "On campus" : "Signed " + esc(r.on || "")}</small>`}</span>`)).join("") : "";
  const today = `<div class="st-glass sg-col"><h2>${college ? "Your class" : "At the table"} <small>${college ? esc(x.class.words) : `${due.length} still to sign`}</small></h2>
      ${due.length ? `<ul class="st-feed sg-list">${dueRows}</ul>` : `<div class="sg-dim sg-pad">${college ? "No commit of yours is left to sign." : "Nobody with an offer is left to sign."}</div>`}
      ${signedRows ? `<div class="sg-sec"><span class="st-label">Signed</span><ul class="st-feed sg-list">${signedRows}</ul></div>` : ""}
      ${college ? `<div class="sg-dim sg-foot">${esc(x.left)}${x.walk_ons ? ` · ${x.walk_ons} preferred ${x.walk_ons === 1 ? "walk-on" : "walk-ons"}, who sign no paper` : ""}</div>` : ""}</div>`;
  // The letters as they come in.
  const feed = letters.map((l) => `<li class="${l.ours ? "sg-ours" : ""}"><span class="n">${esc(l.time)}</span><span class="sg-st">${stars(l.stars)}</span><span><b>${sgWho(l, college)} <span class="sg-dim">signs with</span> ${esc(l.to)}</b><small>${esc(l.line)}</small></span><span class="sg-r">${l.flip ? '<span class="st-pill gold">A flip</span>' : ""}${l.ours ? '<span class="st-pill good">Yours</span>' : ""}</span></li>`).join("");
  const letterCol = `<div class="st-glass sg-col"><h2>The letters <small>${x.letters_in ? `${letters.length} today` : `land at ${esc(x.letters_at)}`}</small></h2>
      ${letters.length ? `<ul class="st-feed sg-feed">${feed}</ul>` : `<div class="sg-dim sg-pad">${x.letters_in ? "Nobody you follow signed today." : `Compliance files the agreements at ${esc(x.letters_at)}. Until then nobody's paper is in.`}</div>`}</div>`;
  // Who is still out, each with a call.
  const outRows = out.slice(0, 60).map((r) => sgRow(r, true, `<span class="sg-r"><small title="${esc(r.lean)}">${r.committed_to ? `Committed to ${esc(r.committed_to)}` : r.leader ? `Leans ${esc(r.leader)}` : esc(r.lean)}</small>${sgCall(r, true)}</span>`)).join("");
  const outCol = college
    ? `<div class="st-glass sg-col"><h2>Still out <small>${out.length} holding your offer</small></h2>
        ${out.length ? `<ul class="st-feed sg-list">${outRows}</ul>${out.length > 60 ? `<div class="sg-dim sg-foot">${out.length - 60} more on your recruiting board.</div>` : ""}` : '<div class="sg-dim sg-pad">Nobody holding your offer is still out.</div>'}</div>`
    : `<div class="st-glass sg-col"><h2>Still out <small>your seniors with offers</small></h2>
        ${due.length ? `<ul class="st-feed sg-list">${due.map((r) => sgRow(r, false, `<span class="sg-r">${sgCall(r, false)}</span>`)).join("")}</ul>` : '<div class="sg-dim sg-pad">Every senior with an offer has signed.</div>'}</div>`;
  return room(`<div class="sg-top"><div><span class="st-label">${esc(x.school)}${x.year ? ` · the class of ${x.year}` : ""}</span><h1 class="st-wide sg-h">${esc(x.today)}</h1></div>
      <div class="sg-go"><button class="st-btn small glass" data-go="${college ? "recruit_board" : "hsside"}">${college ? "Recruiting board" : "Colleges calling"}</button></div></div>
    ${now}
    <div class="sg-cols">${today}${letterCol}${outCol}</div>`);
};

Object.assign(CORE_MORE, {
  // A call to a recruit: his call opens in its room.
  sgcall: async (el) => {
    try {
      const r = await api("recruit_call", { id: Number(el.dataset.id) });
      go("people_scene", { id: r.scene });
    } catch (e) { toast(e.message); }
  },
  // A high school coach calls colleges about a senior from Colleges
  // calling, with the call box open under his row (as his menu's "Call a
  // college" does).
  sgcallhs: (el) => go("colleges_calling", { call: Number(el.dataset.id) }),
});
