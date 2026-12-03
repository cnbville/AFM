/* Your first week at a job as a path on Home (the seed 402 sanity check,
 * H2): the meetings set for your first seven days at their hours, what
 * waits on your call and, with Help on Full, your No. 2's task for each
 * day, in the order they come, each with its button. Not a tutorial: it is
 * your real week, read from the meetings, the open-decisions list and the
 * guided week (lane_core/first_week.rs). Home draws it on top while the
 * week lasts, in place of its "Needs you" panel. Every name is fw-. */
"use strict";

// One row: a meeting, a decision or a task from your No. 2.
function fwRow(r) {
  const done = r.done === true;
  if (r.type === "task") {
    const act = done
      ? `<span class="fw-st">Done · <a class="link" data-act="hb8task" data-key="${esc(r.key)}" data-done="0">undo</a></span>`
      : `<span class="fw-go"><button class="st-btn ${r.today ? "primary" : "glass"} small" data-go="${esc(r.go)}">${esc(r.button)}</button>${r.act ? `<a class="link fw-mark" data-act="hb8task" data-key="${esc(r.key)}" data-done="1">mark done</a>` : ""}</span>`;
    return `<div class="fw-row task ${done ? "done" : ""}"><span class="fw-at">${done ? "✓" : ""}</span><div class="fw-tt"><b>${esc(r.title)}</b><span>${esc(r.text)}</span></div>${act}</div>`;
  }
  if (r.type === "decision") {
    // Its "by when" is on its small line, so the hour column stays a
    // meeting's.
    return `<div class="fw-row decision ${r.holds || r.in === 0 ? "now" : ""}"><span class="fw-at"></span><div class="fw-tt"><b>${esc(r.text)}</b><span>${esc([r.kind, needWhen(r)].filter(Boolean).join(" · "))}</span>${r.if_not ? `<em>${esc(r.if_not)}</em>` : ""}</div><span class="fw-go"><button class="st-btn small glass" ${needOpen(r)}>${esc(r.button)}</button></span></div>`;
  }
  const btn = done
    ? `<a class="link" data-go="people_scene" data-id="${r.id}">${esc(r.button)}</a>`
    : `<button class="st-btn small ${r.state === "waits" ? "primary" : "glass"}" data-go="people_scene" data-id="${r.id}">${esc(r.button)}</button>`;
  return `<div class="fw-row meeting s-${esc(r.state)} ${done ? "done" : ""}"><span class="fw-at">${esc(r.at || "")}</span><div class="fw-tt"><b>${esc(r.text)}</b><span>${esc(r.word)}${r.place ? " · " + esc(r.place) : ""}</span>${r.if_not && !done ? `<em>${esc(r.if_not)}</em>` : ""}</div><span class="fw-go">${btn}</span></div>`;
}

// One day: its node on the path, its date and its rows. Today and
// tomorrow open, an earlier day too while something on it is still open;
// a click opens or closes any day, kept while the app is open.
function fwDay(d) {
  const kept = keep("fw", { open: {} }).open[d.date];
  const open = kept != null ? kept : d.today || d.rel === "Tomorrow" || (d.past && d.open > 0);
  const node = d.of && d.done === d.of && !d.open ? "done" : d.today ? "now" : "";
  const sum = d.rows.map((r) => r.title || r.text).join(" · ");
  return `<li class="fw-day ${open ? "open" : ""} ${node ? "n-" + node : ""} ${d.past ? "past" : ""}" data-day="${esc(d.date)}">
    <button class="fw-dh" data-act="fwday" aria-expanded="${open}"><span class="fw-node">${node === "done" ? "✓" : ""}</span><b>${esc(d.date)}</b><span class="fw-rel">${esc(d.rel || "")}</span><span class="fw-sum">${esc(sum)}</span><span class="fw-cnt">${d.of ? `${d.done} of ${d.of} done` : ""}</span></button>
    <div class="fw-rows">${d.rows.length ? d.rows.map(fwRow).join("") : '<div class="fw-none">Nothing set for today. Continue moves the day on.</div>'}</div></li>`;
}

function fwPath(p) {
  const pct = p.total ? Math.round((100 * p.done) / p.total) : 0;
  const lede = p.from
    ? `Your meetings at their hours, what waits on your call and a task a day from ${p.from}, in the order they come.`
    : "Your meetings at their hours and what waits on your call, in the order they come.";
  return `<section class="sl fw" data-fw="1" aria-label="Your first week">
    <div class="fw-head"><div><div class="st-label">Your first week · day ${p.day} of ${p.of}</div><h2>${esc(p.title)}</h2><p>${esc(lede)}</p></div>
      <div class="fw-count"><b><em>${p.done}</em> of ${p.total} done</b><span class="fw-bar"><i style="width:${pct}%"></i></span>${p.open ? `<a class="link small" data-go="inbox" data-args='{"show":"need"}'>${p.open} ${p.open === 1 ? "waits" : "wait"} on you</a>` : ""}</div></div>
    <ol class="fw-days">${p.days.map(fwDay).join("")}</ol>
    <div class="fw-foot"><span>Each one ticks itself off once it's done. When a meeting's hour comes, Continue waits for it: hold it or hand it to your staff. After this week, what waits on you is under Needs you.</span>${p.help ? `<span>Help: <b>${esc(p.help)}</b> · ${linkTo("settings", {}, "Settings")}</span>` : ""}</div>
  </section>`;
}

Object.assign(CORE_MORE, {
  fwday: (el) => {
    const li = el.closest(".fw-day");
    if (!li) return;
    const on = !li.classList.contains("open");
    li.classList.toggle("open", on);
    el.setAttribute("aria-expanded", String(on));
    keep("fw", { open: {} }).open[li.dataset.day] = on;
  },
});
