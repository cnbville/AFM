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
//
// Any other day the page is the class page: what the last signing day left
// (`signing_board`'s `results`), who signed, who held off and why, who you
// lost and why, and the rank, December's day and February's as tabs.
"use strict";

const sgWho = (r, college) => (r.id == null ? esc(r.name) : college ? `<a class="link name" data-go="recruit_file" data-id="${r.id}">${esc(r.name)}</a>` : playerLink(r.id, r.name));
const sgSub = (r) => [r.pos, r.school, r.town].filter(Boolean).map(esc).join(" · ");
// A call button; why there is none goes on the row's own line (`sgNoCall`).
function sgCall(r, college) {
  if (!college) return `<button class="st-btn small glass" data-act="sgcallhs" data-id="${r.id}" title="Call a college about him">Make a call</button>`;
  return r.call && r.call.ok ? `<button class="st-btn small glass" data-act="sgcall" data-id="${r.id}">Call him</button>` : "";
}
const sgNoCall = (r) => (r.call && r.call.ok ? "" : (r.call && r.call.why) || "No call today.");
// The one reason nobody in the list can be called today, said once above it.
function sgOneNo(rows) {
  const why = rows.length ? sgNoCall(rows[0]) : "";
  return why && rows.every((r) => sgNoCall(r) === why) ? why : "";
}
const sgStars = (r) => (r.stars ? ` <span class="sg-st">${stars(r.stars)}</span>` : "");
// A row: his name with his stars, where he's from, then each of `says` on a
// line of its own under it (nothing is cut), and `right` beside it.
function sgRow(r, college, right, says) {
  // A man under the academic line can't sign today (lane J17).
  const line = (r.cant_sign ? ` ${fcCantSign(r.cant_sign)}` : "") + (r.no_place ? ' <span class="st-pill gold" title="Your class is over its places and he is among the last of your commitments on your board: your recruiting coordinator tells him there is no place when the letters land, unless you make room or tell him first.">No place in the class</span>' : "");
  const more = (says || []).filter(Boolean).map((t) => `<small class="sg-why">${t}</small>`).join("");
  return `<li><span><b>${sgWho(r, college)}${sgStars(r)}</b>${line}<small>${sgSub(r)}</small>${more}</span><span class="sg-r">${right || ""}</span></li>`;
}
// Your staff's read of where he leans, with the school when the words don't
// name it.
function sgLean(r, mine) {
  const at = r.committed_to ? `Committed to ${r.committed_to}. ` : r.leader && r.leader !== mine ? `Leans ${r.leader}. ` : "";
  const named = r.lean.includes(r.committed_to || r.leader || "");
  return esc((named ? "" : at) + r.lean);
}
const sgList = (rows) => `<ul class="st-feed sg-list">${rows.join("")}</ul>`;
// The class's rank, as the NowCard's facts.
const sgRank = (k) => `<div class="sg-facts"><span><b>${k.n ?? "–"}</b>class rank${k.of ? ` of ${k.of}` : ""}</span><span><b>${k.conf ?? "–"}</b>in the ${esc(k.conference)}</span></div>`;

// The class page of a signing day gone by (`d`, one of `results`).
function sgResult(x, d, i) {
  const college = x.seat === "college";
  const n = d.signed_n;
  const men = (k) => (k === 1 ? "man" : "men");
  const tabs = x.results.length > 1 ? stTabs('class="sub"', x.results.map((r, k) => [k, r.date]), i, (k) => `data-act="sgday" data-n="${k}"`) : "";
  const head = `<div class="sg-top"><div><span class="st-label">${esc(x.school)}${college ? ` · the class of ${d.class}` : ""}</span><h1 class="st-wide sg-h">${esc(d.name)}</h1></div>
      <div class="sg-go">${tabs}<button class="st-btn small glass" data-go="${college ? "recruit_board" : "hsside"}">${college ? "Recruiting board" : "Colleges calling"}</button></div></div>`;
  const next = x.next ? `<small class="sg-dim">${esc(x.next.name)} is ${esc(x.next.date)}. The board opens at 7 AM that morning.</small>` : "";
  if (!college) {
    return `${head}<div class="st-glass sg-now"><div><span class="st-label">${esc(d.date)}</span><h1>${n ? `${n} of your players signed` : "Nobody signed"}</h1>${next}</div></div>
      <div class="st-glass sg-col"><h2>At the table <small>${n} signed</small></h2>${n ? sgList(d.signed.map((r) => sgRow(r, false, d.signed.length && r.flip ? '<span class="st-pill gold">A flip</span>' : "", [`Signed with ${esc(r.to)}. ${esc(r.line)}`]))) : stEmpty('class="small"', "None of your seniors signed that day.")}</div>`;
  }
  const bits = [d.held_n ? `${d.held_n} held off` : "", d.told_n ? `${d.told_n} told there was no place` : "", d.lost_n ? `${d.lost_n} ${men(d.lost_n)} you offered chose another school${d.flipped_n ? `, ${d.flipped_n} of them a flip from you` : ""}` : ""].filter(Boolean);
  const now = `<div class="st-glass sg-now"><div><span class="st-label">${esc(d.date)} · the letters are in</span><h1>${n ? `${n} signed with you` : "Nobody signed with you"}</h1>${bits.length ? `<p>${bits.join(". ")}.</p>` : ""}${next}</div>${sgRank(d.rank)}</div>`;
  const signed = d.signed.map((r) => sgRow(r, true, r.today ? (r.flip ? '<span class="st-pill gold">A flip to you</span>' : '<span class="st-pill good">That day</span>') : `<small>${esc(r.on || "")}</small>`, [r.line ? esc(r.line) : ""]));
  const held = d.held.map((r) => sgRow(r, true, `<span class="st-pill ${r.since.tone}">${esc(r.since.words)}</span>`, [esc(r.why)]));
  const lost = d.lost.map((r) => sgRow(r, true, r.today ? '<span class="st-pill">That day</span>' : `<small>${esc(r.on || "")}</small>`, [esc((r.why || "").includes(r.to) ? r.why : `Chose ${r.to}. ${r.why || ""}`)]));
  return `${head}${now}<div class="sg-cols">
      <div class="st-glass sg-col"><h2>Who signed <small>${d.signed.length} in the class by then</small></h2>${signed.length ? sgList(signed) : stEmpty('class="small"', "Nobody had signed with you.")}</div>
      <div class="st-glass sg-col"><h2>Who held off <small>your commitments who didn't sign</small></h2>${held.length ? sgList(held) : stEmpty('class="small"', "Every commitment of yours signed.")}</div>
      <div class="st-glass sg-col"><h2>Who you lost <small>men you offered</small></h2>${lost.length ? sgList(lost) + (d.lost_n > d.lost.length ? `<div class="sg-dim sg-foot">${d.lost_n - d.lost.length} more, the lowest rated.</div>` : "") : stEmpty('class="small"', "Nobody you offered chose another school.")}</div></div>`;
}

screens.signingday = async (a) => {
  const x = await api("signing_board");
  const college = x.seat === "college";
  title("Signing day", x.today || "");
  const c = (S.status && S.status.mine && S.status.mine.colors) || ["#1d2330", "#0c0f15"];
  const room = (inner) => `<div class="sg-room st-room" style="--accent:${esc(c[0])};--accent-2:${esc(c[1] || c[0])}"><i></i><i></i><i></i><div class="sg-in">${inner}</div></div>`;
  if (x.seat === "none") return room(`<div class="st-glass sg-now"><div><span class="st-label">Signing day</span><h1>No class to sign</h1><p>Signing day's board is for a college or high school head seat.</p></div></div>`);
  if (!x.today && (x.results || []).length) {
    const i = Math.min(Number((a && a.n) || 0), x.results.length - 1);
    title("Signing day", x.results[i].date);
    return room(sgResult(x, x.results[i], i));
  }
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
        <p>${college ? `${mineToday.length} signed with you today${flips.length ? `, ${flips.length} ${flips.length === 1 ? "flip" : "flips"} on your board` : ""}. ${due.length ? `${due.length} of your commits held off, each with his reason below.` : "Every commit of yours who was due has signed."}` : `${letters.length} of your players signed today. ${due.length ? `${due.length} with offers ${due.length === 1 ? "is" : "are"} still out.` : "Nobody with an offer is left."}`}</p></div>
        ${college ? sgRank(x.rank) : ""}</div>`
    : `<div class="st-glass sg-now"><div><span class="st-label">${esc(x.today)} · opened ${esc(x.opens)}</span><h1>The letters land at ${esc(x.letters_at)}</h1>
        <p>${college ? `Your staff work the phones until compliance files the day's agreements. ${due.length} of your commits ${due.length === 1 ? "is" : "are"} due to sign, and a call now can still move a target: his case is read when the letters land.` : `Your seniors sign at the table in your gym. A call to a college now can still help a man who is out.`}</p></div>
        ${college ? sgRank(x.rank) : ""}</div>`;
  // Who signs today: your commits due (college) or your seniors at the table.
  const dueNo = college ? sgOneNo(due) : "";
  const dueRows = due.map((r) => sgRow(r, college, `${x.letters_in ? '<span class="st-pill">Held off</span>' : '<span class="st-pill live">Due</span>'}${college ? sgCall(r, true) : ""}`,
    college ? [r.why ? esc(r.why) : "", !dueNo ? esc(sgNoCall(r)) : ""] : [r.committed_to ? `Committed to ${esc(r.committed_to)}` : `${r.offers} ${r.offers === 1 ? "offer" : "offers"}`])).join("");
  const signedRows = college ? (x.signed || []).map((r) => sgRow(r, true, r.today ? '<span class="st-pill good">Today</span>' : `<small>${r.campus ? "On campus" : "Signed " + esc(r.on || "")}</small>`)).join("") : "";
  const today = `<div class="st-glass sg-col"><h2>${college ? "Your class" : "At the table"} <small>${college ? esc(x.class.words) : `${due.length} still to sign`}</small></h2>
      ${dueNo ? `<div class="sg-dim">${esc(dueNo)}</div>` : ""}
      ${due.length ? `<ul class="st-feed sg-list">${dueRows}</ul>` : stEmpty('class="small"', college ? "No commit of yours is left to sign." : "Nobody with an offer is left to sign.")}
      ${signedRows ? `<div class="sg-sec"><span class="st-label">Signed</span><ul class="st-feed sg-list">${signedRows}</ul></div>` : ""}
      ${college ? `<div class="sg-dim sg-foot">${esc(x.left)}${x.walk_ons ? ` · ${x.walk_ons} preferred ${x.walk_ons === 1 ? "walk-on" : "walk-ons"}, who sign no paper` : ""}</div>` : ""}</div>`;
  // The letters as they come in.
  const feed = letters.map((l) => `<li class="${l.ours ? "sg-ours" : ""}"><span class="n">${esc(l.time)}</span><span><b>${sgWho(l, college)}${sgStars(l)} <span class="sg-dim">signs with</span> ${esc(l.to)}</b><small>${esc(l.line)}</small>${l.why ? `<small class="sg-why">${esc(l.why)}</small>` : ""}</span><span class="sg-r">${l.flip ? '<span class="st-pill gold">A flip</span>' : ""}${l.ours ? '<span class="st-pill good">Yours</span>' : ""}</span></li>`).join("");
  const letterCol = `<div class="st-glass sg-col"><h2>The letters <small>${x.letters_in ? `${letters.length} today` : `land at ${esc(x.letters_at)}`}</small></h2>
      ${letters.length ? `<ul class="st-feed sg-feed">${feed}</ul>` : (x.letters_in ? stEmpty('class="small"', "Nobody you follow signed today.") : stEmpty('class="small"', "Nobody's paper is in yet.", `Compliance files the agreements at ${esc(x.letters_at)}.`))}</div>`;
  // Who is still out, each with a call.
  const shown = out.slice(0, 60);
  const outNo = sgOneNo(shown);
  const outRows = shown.map((r) => sgRow(r, true, sgCall(r, true), [sgLean(r, x.school), !outNo ? esc(sgNoCall(r)) : ""])).join("");
  const outCol = college
    ? `<div class="st-glass sg-col"><h2>Still out <small>${out.length} holding your offer</small></h2>
        ${outNo ? `<div class="sg-dim">${esc(outNo)}</div>` : ""}
        ${out.length ? `<ul class="st-feed sg-list">${outRows}</ul>${out.length > 60 ? `<div class="sg-dim sg-foot">${out.length - 60} more on your recruiting board.</div>` : ""}` : stEmpty('class="small"', "Nobody holding your offer is still out.")}</div>`
    : `<div class="st-glass sg-col"><h2>Still out <small>your seniors with offers</small></h2>
        ${due.length ? `<ul class="st-feed sg-list">${due.map((r) => sgRow(r, false, sgCall(r, false))).join("")}</ul>` : stEmpty('class="small"', "Every senior with an offer has signed.")}</div>`;
  return room(`<div class="sg-top"><div><span class="st-label">${esc(x.school)}${x.year ? ` · the class of ${x.year}` : ""}</span><h1 class="st-wide sg-h">${esc(x.today)}</h1></div>
      <div class="sg-go"><button class="st-btn small glass" data-go="${college ? "recruit_board" : "hsside"}">${college ? "Recruiting board" : "Colleges calling"}</button></div></div>
    ${now}
    <div class="sg-cols">${today}${letterCol}${outCol}</div>`);
};

Object.assign(CORE_MORE, {
  // Another signing day's class page.
  sgday: (el) => go("signingday", { n: Number(el.dataset.n) }, { push: false }),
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
