/*
 * The player page's Worth tab (value model step 6, Cain 2026-12-14: "just
 * implement the mock up"). `worth_view` answers from the engine's nightly
 * value tables and your staff's reads: what he is worth in points a game
 * over the next man up, as a range with the ladder's word and how sure the
 * read is; where that sits among the level's starters; what sets him
 * apart skill by skill and in the pairs that hold; the same man in your
 * other systems and why; what he is to your team; your room at his
 * position; and every starter of yours over his own next man up.
 *
 * Exact numbers come only with the sandbox's truth switch: the game sends
 * them whenever it is on, and the page's .truth-only / .truth-hide classes
 * pick which shows.
 */
const pwvF1 = (v) => (v == null ? "" : `${v >= 0 ? "+" : "−"}${Math.abs(v).toFixed(1)}`);
const pwvF2 = (v) => (v == null ? "" : `${v >= 0 ? "+" : "−"}${Math.abs(v).toFixed(2)}`);
const pwvRange = (r) => (r ? `${pwvF1(r[0])} to ${pwvF1(r[1])}` : "Not seen");
// A range, or its exact number under the truth switch.
function pwvNum(range, truth, cls = "") {
  return `<b class="${cls}${truth != null ? " truth-hide" : ""}">${pwvRange(range)}</b>${truth != null ? `<b class="${cls} truth-only">${pwvF2(truth)}</b>` : ""}`;
}
const pwvLink = (r) => `<a class="link" data-go="player" data-id="${r.id}">${esc(r.name)}</a>`;
const pwvGood = (w) => /Good|All|Pro Bowl|Elite/.test(w || "");

function pwvLadder(x) {
  const L = x.ladder;
  if (!L || !x.range) return "";
  const top = L.marks[L.marks.length - 1].at;
  const lo = Math.min(0, x.range[0], x.pts == null ? 0 : x.pts);
  const max = Math.max(top * 1.12, x.range[1] * 1.05, x.pts == null ? 0 : x.pts * 1.05);
  const pc = (v) => Math.max(0, Math.min(100, ((v - lo) / (max - lo)) * 100));
  const band = `<i class="pwv-band${x.pts != null ? " truth-hide" : ""}" style="left:${pc(x.range[0])}%;width:${Math.max(1.5, pc(x.range[1]) - pc(x.range[0]))}%"><b>${esc(x.name.split(" ").slice(-1)[0])}</b></i>`;
  const tick = x.pts != null ? `<i class="pwv-tick truth-only" style="left:${pc(x.pts)}%"><b>${esc(x.name.split(" ").slice(-1)[0])}</b></i>` : "";
  const marks = L.marks.map((m) => `<span style="left:${pc(m.at)}%">${m.at === 0 ? "0" : pwvF1(m.at)} ${esc(m.label)}</span><u style="left:${pc(m.at)}%"></u>`).join("");
  return `<div><h3 class="pwv-h">Where that sits among ${esc(L.among)}</h3><div class="pwv-lad"><div class="pwv-tr"><i class="pwv-zero" style="left:${pc(0)}%"></i>${band}${tick}</div><div class="pwv-ax">${marks}</div></div></div>`;
}

function pwvApart(x) {
  if (!x.range || (!x.apart.length && !x.pairs.length)) return "";
  const row = (e) => `<div class="pwv-edge" title="${esc(e.what ? `At this job the engine reads it for: ${e.what}.` : "")}"><span>${esc(e.label)}${e.elite ? ' <em>Elite at the job</em>' : ""}</span><small>his ${e.his} · typical starter ${e.starter}</small>${pwvNum2(e.pts, e.truth, e.pts > 0 ? "up" : "dn")}</div>`;
  const pairs = x.pairs.length
    ? `<div class="pwv-pairs">${x.pairs.map((q) => `<div class="pwv-pair"><span>${esc(q.line)}</span>${q.pts == null ? "" : pwvNum2(q.pts, q.truth, "")}</div>`).join("")}</div>`
    : "";
  return `<div><h3 class="pwv-h">What sets him apart <small>each skill against a typical starter at the job, points a game</small></h3>${x.apart.map(row).join("") || `<p class="pwv-note">Nothing about him moves his worth at the job by more than a few hundredths of a point.</p>`}${pairs}</div>`;
}
function pwvNum2(v, truth, cls) {
  return `<b class="${cls}${truth != null ? " truth-hide" : ""}">${pwvF2(v)}</b>${truth != null ? `<b class="${cls} truth-only">${pwvF2(truth)}</b>` : ""}`;
}

function pwvSystems(x) {
  const many = x.systems.length > 1;
  return `<div><h3 class="pwv-h">Same man, other schemes</h3>${x.systems
    .map((k) => `${many ? `<div class="pwv-kind">${esc(k.label)}</div>` : ""}${k.rows.map((r) => `<div class="pwv-kv"><span>${esc(r.label)}${r.yours ? " <small>(yours)</small>" : ""}</span>${pwvNum(r.range, r.truth)}</div>`).join("")}`)
    .join("")}</div>`;
}

function pwvMain(x) {
  const menu = x.roles.length > 1 ? stMenu(`class="small" data-pwv="role" data-id="${x.id}" aria-label="Job"`, x.roles.map((r) => [r.key, r.label]), x.role) : "";
  const sure = x.sure ? ` · confidence: ${esc(x.sure.word)} (${esc(x.sure.why)})` : "";
  const read = x.range
    ? `<div class="pwv-read"><div class="pwv-top"><div class="st-label">${esc(x.reader)}</div>${menu}</div>
        <div class="pwv-big${x.pts != null ? " truth-hide" : ""}">${pwvRange(x.range)} <small>points a game</small></div>
        ${x.pts != null ? `<div class="pwv-big truth-only">${pwvF2(x.pts)} <small>points a game · the truth</small></div>` : ""}
        <div class="pwv-word${x.truth_word ? " truth-hide" : ""}">${esc(x.word || "")}</div>${x.truth_word ? `<div class="pwv-word truth-only">${esc(x.truth_word)}</div>` : ""}
        <div class="pwv-sub">${esc(x.over)}${sure}</div></div>`
    : `<div class="pwv-read"><div class="pwv-top"><div class="st-label">${esc(x.reader)}</div>${menu}</div>${stEmpty("", "Nobody of yours has read the skills this job counts.", "Send a scout or watch his film, and his worth reads here.")}</div>`;
  const team = x.to_team ? `<div class="pwv-team"><span>${esc(x.to_team.line)}</span>${pwvNum(x.to_team.range, x.to_team.truth)}</div>` : "";
  const why = x.why.length ? `<div><h3 class="pwv-h">Why, in your staff's words</h3><p class="pwv-why">${x.why.map(esc).join(" ")}</p></div>` : "";
  const note = `Points a game over the level's typical next man up at the job (the middle of every team's first man behind its starters), priced on the engine's own games at ${esc(x.level_words)}${x.measured ? ` (${esc(x.measured)})` : ""}. The range is how far your staff's reads of him can be off. Exact numbers show with the sandbox's truth switch.`;
  return `<div class="panel pwv-main">${read}${pwvLadder(x)}${pwvApart(x)}<div class="pwv-two">${pwvSystems(x)}${why}</div>${team}<p class="pwv-note">${note}</p></div>`;
}

function pwvRoom(x) {
  const R = x.room;
  if (!R) return "";
  const rows = R.rows.map((r) => ({ ...r, cls: r.him ? "on" : "" }));
  const tbl = table("pwvroom", [
    { k: "name", t: "Player", l: true, f: (r) => `${pwvLink(r)} <span class="muted">· ${esc(r.class)}${r.tag ? " · " + esc(r.tag) : ""}${r.elsewhere ? " · not yours" : ""}</span>` },
    { k: "ovr", t: "OVR", f: (r) => `${r.ovr_truth != null ? `<span class="truth-hide">${r.ovr ?? ""}</span><span class="truth-only">${r.ovr_truth}</span>` : r.ovr ?? ""}` },
    { k: "mid", t: "Worth", f: (r) => pwvNum(r.range, r.truth) },
    { k: "word", t: "In words", l: true, f: (r) => (r.word ? `<span class="${pwvGood(r.word) ? "pwv-gold" : ""}">${esc(r.word)}</span>` : '<span class="muted">Not seen</span>') },
  ], rows, { tools: false, moves: false, sort: null });
  return `<div class="panel"><h2>${esc(R.title)} <small>your staff's reads${R.systems ? " · " + esc(R.systems.toLowerCase()) : ""}</small></h2>${tbl}${R.notes.length ? `<p class="pwv-note">${R.notes.map(esc).join(" ")}</p>` : ""}</div>`;
}

function pwvAcross(x) {
  const A = x.across;
  if (!A || !A.rows.length) return "";
  const max = Math.max(0.1, ...A.rows.map((r) => Math.max(r.mid, r.truth == null ? 0 : r.truth)));
  const w = (v) => Math.max(0, (v / max) * 100);
  const bars = A.rows
    .map((r) => `<div class="pwv-bar${r.him ? " me" : ""}"><span>${esc(r.label)} · ${pwvLink(r)}</span><i><u class="${r.truth != null ? "truth-hide" : ""}" style="width:${w(r.mid)}%"></u>${r.truth != null ? `<u class="truth-only" style="width:${w(r.truth)}%"></u>` : ""}</i><b class="${r.truth != null ? "truth-hide" : ""}">${pwvF1(r.mid)}</b>${r.truth != null ? `<b class="truth-only">${pwvF2(r.truth)}</b>` : ""}</div>`)
    .join("");
  return `<div class="panel"><h2>Across positions <small>each starter over his own next man up</small></h2><div class="pwv-bars">${bars}</div>${A.notes.length ? `<p class="pwv-note">${A.notes.map(esc).join(" ")}</p>` : ""}</div>`;
}

async function worthTab(p) {
  const st = keep("pwv:" + p.id, {});
  let x;
  try {
    x = await api("worth_view", { id: p.id, role: st.role || null });
  } catch (e) {
    return panelFailed(e, "His worth");
  }
  if (x.none) return stEmpty("", esc(x.none));
  const right = pwvRoom(x) + pwvAcross(x);
  return `<div class="pwv${right ? "" : " one"}">${pwvMain(x)}${right ? `<div class="pwv-col">${right}</div>` : ""}</div>`;
}

playerTab("Worth", { show: (p) => !["K", "P", "LS"].includes(p.pos), draw: worthTab });

// The job menu asks the tab again for that job.
document.addEventListener("change", (ev) => {
  const t = ev.target;
  if (!t || !t.dataset || t.dataset.pwv !== "role") return;
  keep("pwv:" + t.dataset.id, {}).role = t.value;
  refresh(t);
});

/*
 * The card at the top right of every player page (Cain 2026-12-20, mock-up
 * B: "B but make the negative worths red"): the skills worth least at his
 * job against a typical starter there, from `worth_low` (your staff's
 * reads; the lowest by his true ratings under the truth switch), and a
 * note when you have changed him by hand in the editor (`p.edited`,
 * `editor::touched`).
 */
function pwvLowRows(rows) {
  return rows
    .map((r) => `<div class="pwv-lowr" title="${esc(r.what ? `At this job the engine reads it for: ${r.what}.` : "")}"><span>${esc(r.label)}</span><small>his ${r.his} · typical ${r.starter}</small><b class="${r.pts < 0 ? "neg" : ""}">${pwvF2(r.pts)}</b></div>`)
    .join("");
}
function pwvEdited(e, groups) {
  if (!e) return "";
  const has = (t) => groups.some((g) => g.tabs.some((x) => x.name === t));
  const head = e.development ? "You changed his development by hand." : "You edited him by hand.";
  const shown = e.changes.slice(0, 3).map((c) => `${c.label} ${c.from} → ${c.to}`);
  const more = e.changes_n > shown.length ? `, and ${e.changes_n - shown.length} more` : "";
  const edits = e.edits ? `${e.edits} edit${e.edits === 1 ? "" : "s"}${e.first ? ` since ${e.first}` : ""}` : "";
  const what = shown.length ? `${edits}: ${shown.join(", ")}${more}.` : "";
  const locks = e.locks.length ? ` Padlocked: ${e.locks.join(", ")}.` : "";
  const go = has("Editor") ? ` <a class="link" data-act="tab" data-key="ptab" data-t="Editor" data-v="tab">Editor tab</a>` : "";
  return `<div class="pwv-lowe"><i aria-hidden="true"></i><span><b>${esc(head)}</b> ${esc(what + locks)}${go}</span></div>`;
}
function pwvLowCard(p, x, groups) {
  const edited = pwvEdited(p.edited, groups);
  const rows = x && !x.none ? x.low : null;
  if (!edited && !(x && !x.none)) return "";
  const go = groups.some((g) => g.tabs.some((t) => t.name === "Worth")) ? ` <a class="link" data-act="tab" data-key="ptab" data-t="Worth" data-v="tab">Worth tab</a>` : "";
  let body = "";
  if (x && !x.none) {
    const read = rows && rows.length ? pwvLowRows(rows) : `<p class="pwv-lown">Nobody of yours has read the skills this job counts.</p>`;
    const truth = x.truth ? `<div class="truth-only">${pwvLowRows(x.truth)}</div>` : "";
    body = `<div class="pwv-lowh"><b>Lowest worths at ${esc(x.job)}</b><small>pts a game${go}</small></div><div class="${x.truth ? "truth-hide" : ""}">${read}</div>${truth}`;
  }
  return `<aside class="pwv-low" aria-label="His lowest worths">${body}${edited}</aside>`;
}
