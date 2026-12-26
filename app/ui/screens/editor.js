/*
 * The in-game editor (Cain, 2026-12-17): type over any number on any player
 * for your own A/B tests. Apart from sandbox mode, which lifts your own
 * limits and shows the truth but never changes a player.
 *
 * Off by default; Settings turns it on (the career is marked for good, on
 * its saves too). While it is on every player's page has an Editor tab:
 * his position, every skill with its ceiling and limit, hidden game traits
 * and knacks, personality, tendencies, body, age, his contract (a pro) or
 * NIL deal (a college man), each edit logged with an Undo. A skill can wear
 * a padlock: it is put back to its number after every step of the clock,
 * so growth, decline, training and injuries can't move it. A skill typed
 * above its ceiling lifts the ceiling and limit with it, unless "keep"
 * is on. The game keeps playing as it always does: an edited man is read
 * like any other, so a 99 speed man of 31 still declines unless he is
 * locked.
 * docs/reference/how-it-works/editor.md
 */

// A number box for one field: `orig` is what it held, so Save sends only what you changed.
function edtBox(key, v, min, max, step, aria) {
  return `<input type="number" class="edt-in" data-edt-key="${esc(key)}" data-orig="${v ?? ""}" value="${v ?? ""}" min="${min}" max="${max}" step="${step}" aria-label="${esc(aria)}">`;
}

const edtLabel = (text, box) => `<label class="edt-f"><span>${esc(text)}</span>${box}</label>`;

function edtSkills(x) {
  const groups = [...new Set(x.skills.map((s) => s.group))];
  return groups
    .map((g) => {
      const rows = x.skills
        .filter((s) => s.group === g)
        .map((s) => `<div class="edt-row"><span>${esc(s.label)}${s.locked ? ' <span class="edt-locked" title="Put back to this number after every step of the clock">locked</span>' : ""}</span>${edtBox("a." + s.key, s.now, 1, 150, 1, s.label + " now")}${s.ceil == null ? '<span class="edt-none" title="Coaches teach it, and in this career nothing stops it">no ceiling</span>' : edtBox("c." + s.key, s.ceil, 1, 150, 1, s.label + " ceiling")}${s.limit == null ? '<span class="edt-none" title="This skill has no limit of its own">no limit</span>' : edtBox("l." + s.key, s.limit, 1, 150, 1, s.label + " limit")}<button type="button" class="st-btn small glass edt-pad" data-edt="lock" data-skill="${esc(s.key)}" data-on="${s.locked ? "" : "1"}" aria-pressed="${!!s.locked}" aria-label="${esc(s.label)} padlock" title="${s.locked ? "Locked: click to open" : "Lock him at this number"}">${s.locked ? "Unlock" : "Lock"}</button></div>`)
        .join("");
      return `<div class="edt-grp"><h3 class="st-label">${esc(g)}</h3><div class="edt-row edt-head"><span></span><b>Now</b><b>Ceiling</b><b>Limit</b><b>Padlock</b></div>${rows}</div>`;
    })
    .join("");
}

function edtGroup(g) {
  return `<div class="panel"><h2>${esc(g.name)}</h2><p class="edt-note">${esc(g.note)}</p><div class="edt-grid">${g.fields.map((f) => edtLabel(f.label, edtBox(f.key, f.v, f.min, f.max, f.step, f.label))).join("")}</div></div>`;
}

function edtContract(x) {
  if (!x.contract) return x.can_sign ? `<div class="panel"><h2>Contract</h2>${stEmpty("", "He has no contract yet: sign him first.")}</div>` : "";
  const t = x.contract.terms;
  const m = (n) => Math.round((n / 1e6) * 100) / 100;
  return `<div class="panel edt-deal" data-edt-deal="contract"><h2>Contract <small>${esc(x.contract.text)}</small></h2>
    <p class="edt-note">Saving replaces the deal with one laid out from these terms, starting this league year. His club's cap and the books recalculate from it.</p>
    <div class="edt-grid">
      ${edtLabel("Years", `<input type="number" class="edt-d" data-edt-part="years" data-orig="${t.years}" value="${t.years}" min="1" max="10" step="1" aria-label="Years">`)}
      ${edtLabel("A year, $ millions", `<input type="number" class="edt-d" data-edt-part="apy" data-scale="1000000" data-orig="${m(t.apy)}" value="${m(t.apy)}" min="0" max="1000" step="0.1" aria-label="A year in millions of dollars">`)}
      ${edtLabel("Signing bonus, % of total", `<input type="number" class="edt-d" data-edt-part="bonus_share" data-scale="0.01" data-orig="${Math.round(t.bonus_share * 100)}" value="${Math.round(t.bonus_share * 100)}" min="0" max="90" step="1" aria-label="Signing bonus share">`)}
      ${edtLabel("Guaranteed base, % of total", `<input type="number" class="edt-d" data-edt-part="guarantee_share" data-scale="0.01" data-orig="${Math.round(t.guarantee_share * 100)}" value="${Math.round(t.guarantee_share * 100)}" min="0" max="90" step="1" aria-label="Guaranteed base share">`)}
      <div class="edt-f"><span>No-trade clause</span>${stToggle(`data-edt="flag" data-part="no_trade" data-orig="${t.no_trade ? 1 : 0}"`, t.no_trade)}</div>
    </div></div>`;
}

function edtNil(x) {
  if (!x.nil) return "";
  const n = x.nil;
  const m = (v) => Math.round((v / 1e6) * 1000) / 1000;
  return `<div class="panel edt-deal" data-edt-deal="nil"><h2>NIL deal <small>${esc(n.text)}</small></h2>
    <p class="edt-note">What his school and collective pay him from ${n.year}. 0 takes the deal away. The school's budget goes below nothing if it must, and shows red.</p>
    <div class="edt-grid">
      ${edtLabel("A year, $ millions", `<input type="number" class="edt-d" data-edt-part="amount" data-scale="1000000" data-orig="${m(n.amount)}" value="${m(n.amount)}" min="0" max="1000" step="0.05" aria-label="NIL a year in millions of dollars">`)}
      ${edtLabel("Years", `<input type="number" class="edt-d" data-edt-part="years" data-orig="${n.years}" value="${n.years}" min="1" max="6" step="1" aria-label="NIL years">`)}
    </div></div>`;
}

function edtLog(rows) {
  if (!rows.length) return stEmpty("", "No edits to him yet.");
  return `<div class="edt-log">${rows
    .map((e) => `<div class="edt-entry${e.undone ? " undone" : ""}"><div><b>${esc(e.date)}</b> · edit ${e.n}${e.undone ? " · undone" : ""}<ul>${e.changes.map((c) => `<li>${esc(c.label)}: ${esc(c.from)} → <b>${esc(c.to)}</b></li>`).join("")}</ul></div>${e.undone ? "" : `<button type="button" class="st-btn small glass" data-edt="undo" data-n="${e.n}" data-id="${e.id}">Undo</button>`}</div>`)
    .join("")}</div>`;
}

async function editorTab(p) {
  let x, log;
  try {
    [x, log] = await Promise.all([api("editor_view", { id: p.id }), api("editor_log", { id: p.id })]);
  } catch (e) {
    return panelFailed(e, "The editor");
  }
  const st = keep("edt:" + p.id, { keep: false });
  const posMenu = stMenu(`data-edt="position" data-orig="${esc(x.position)}" aria-label="Position"`, x.positions.map((q) => [q, q]), x.position);
  return `<div class="edt" data-edt-id="${p.id}">
    <div class="panel edt-bar"><div><h2>Editor <small>${esc(x.name)}, ${x.age}</small></h2>
      <p class="edt-note">Type over any number, then save. ${S.status && S.status.open_development ? "What coaches teach has no ceiling in this career, so he goes on from the number you type. One of his body's numbers typed above its ceiling lifts the ceiling with it." : "A skill typed above its ceiling lifts its ceiling and limit with it, so his next development step doesn't pull him back down."} The game plays on as it always does: a 99 speed man of 31 still declines, unless you lock that skill with its padlock, which puts it back to its number after every step of the clock.</p></div>
      <div class="edt-actions"><div class="edt-f"><span>Keep ceilings and limits where they are</span>${stToggle(`data-edt="keep"`, st.keep)}</div><span class="edt-count" aria-live="polite"></span><button type="button" class="st-btn primary" data-edt="save" disabled>Save changes</button></div></div>
    <div class="panel"><h2>Position</h2><div class="edt-grid">${edtLabel("Plays", posMenu)}</div></div>
    <div class="panel"><h2>Skills <small>now, ceiling and limit: 1 to 150, the scale shows 99+ past 99</small></h2>${edtSkills(x)}</div>
    ${x.groups.map(edtGroup).join("")}${edtContract(x)}${edtNil(x)}
    <div class="panel"><h2>Edits to him</h2>${edtLog(log.log)}</div></div>`;
}

playerTab("Editor", { show: () => !!(S.status && S.status.editor), draw: editorTab });

// ---------- what you typed ----------

// Every number you changed on the tab, as the game takes it.
// An edit, a padlock or an Undo changes what every screen reads of him
// today: the truth kept for the day and the hover cards read again.
function edtFresh() {
  if (typeof TRUTH !== "undefined" && TRUTH.of) TRUTH.of.clear();
  if (typeof peekForget === "function") peekForget();
}
function edtChanges(root) {
  const edits = {};
  root.querySelectorAll(".edt-in").forEach((i) => {
    if (i.value !== "" && Number(i.value) !== Number(i.dataset.orig)) edits[i.dataset.edtKey] = Number(i.value);
  });
  const pos = root.querySelector('st-menu[data-edt="position"]');
  if (pos && pos.value && pos.value !== pos.dataset.orig) edits["x.position"] = pos.value;
  root.querySelectorAll("[data-edt-deal]").forEach((box) => {
    const parts = {};
    let changed = false;
    box.querySelectorAll(".edt-d").forEach((i) => {
      const v = Number(i.value) * Number(i.dataset.scale || 1);
      parts[i.dataset.edtPart] = i.dataset.scale === "1000000" ? Math.round(v) : Math.round(v * 1e6) / 1e6;
      if (Number(i.value) !== Number(i.dataset.orig)) changed = true;
    });
    box.querySelectorAll('[data-edt="flag"]').forEach((b) => {
      parts[b.dataset.part] = b.getAttribute("aria-pressed") === "true";
      if ((b.getAttribute("aria-pressed") === "true" ? 1 : 0) !== Number(b.dataset.orig)) changed = true;
    });
    if (changed) edits[box.dataset.edtDeal] = parts;
  });
  return edits;
}

function edtCount(root) {
  const n = Object.keys(edtChanges(root)).length;
  const b = root.querySelector('[data-edt="save"]');
  if (b) b.disabled = n === 0;
  const c = root.querySelector(".edt-count");
  if (c) c.textContent = n ? `${n} change${n === 1 ? "" : "s"} not saved` : "";
}

document.addEventListener("input", (ev) => {
  const root = ev.target.closest && ev.target.closest(".edt");
  if (root) edtCount(root);
});
document.addEventListener("change", (ev) => {
  const root = ev.target.closest && ev.target.closest(".edt");
  if (root) edtCount(root);
});

document.addEventListener("click", async (ev) => {
  const b = ev.target.closest && ev.target.closest("[data-edt]");
  if (!b) return;
  const how = b.dataset.edt;
  const root = b.closest(".edt");
  if (how === "keep" && root) {
    const id = root.dataset.edtId;
    const k = keep("edt:" + id, { keep: false });
    k.keep = !k.keep;
    b.setAttribute("aria-pressed", String(k.keep));
  } else if (how === "flag" && root) {
    b.setAttribute("aria-pressed", String(b.getAttribute("aria-pressed") !== "true"));
    edtCount(root);
  } else if (how === "save" && root) {
    const edits = edtChanges(root);
    if (!Object.keys(edits).length) return;
    const id = Number(root.dataset.edtId);
    try {
      const r = await api("editor_apply", { id, edits, keep: keep("edt:" + id, { keep: false }).keep });
      toast(`Saved: ${r.changes.map((c) => `${c.label} ${c.from} → ${c.to}`).slice(0, 3).join(", ")}${r.changes.length > 3 ? ` and ${r.changes.length - 3} more` : ""}.`);
      edtFresh();
      refresh(b);
    } catch (e) { toast(e.message); }
  } else if (how === "lock" && root) {
    if (Object.keys(edtChanges(root)).length) return toast("Save your changes first: the padlock holds the number he has saved.");
    const on = b.dataset.on === "1";
    try {
      const r = await api("editor_lock", { id: Number(root.dataset.edtId), skill: b.dataset.skill, on });
      toast(`${r.changes[r.changes.length - 1].label}: ${r.changes[r.changes.length - 1].to}.`);
      edtFresh();
      refresh(b);
    } catch (e) { toast(e.message); }
  } else if (how === "undo") {
    try {
      const r = await api("editor_undo", { n: Number(b.dataset.n), id: Number(b.dataset.id) });
      toast(r.text);
      edtFresh();
      refresh(b);
    } catch (e) { toast(e.message); }
  } else if (how === "toggle") {
    const on = b.dataset.v === "1";
    if (on && !(await sure("Turn on the in-game editor?", "It lets you type over any number on any player, for your own tests. The AI and the world read edited players like any other. This career is marked as an edited career, on its saves too, even after you turn it off.", "Turn it on"))) return;
    try {
      const r = await api("editor_set", { on });
      if (S.status) S.status.editor = r.on;
      toast(on ? "The editor is on: every player's page has an Editor tab." : "The editor is off. Your edits stay.");
      refresh(b);
    } catch (e) { toast(e.message); }
  }
});

// Settings' panel.
async function editorPanel(row) {
  let e;
  try { e = await api("editor"); } catch { return ""; }
  if (!e || !e.career) return "";
  const mark = e.since ? ` This career is marked as an edited career since ${esc(e.since)}, on its saves too, with ${e.edits} edit${e.edits === 1 ? "" : "s"} logged; the mark stays when you turn it off.` : " Turning it on marks this career and its saves for good.";
  return `<div class="panel"><h2>In-game editor${e.on ? ' <span class="st-pill gold">On</span>' : ""} <small>for your own tests</small></h2>${row("In-game editor", `Type over any number on any player: skills, ceilings and limits, hidden traits, personality, tendencies, body, position, contract and NIL, each edit logged with an Undo. Only you edit; the AI and the world read edited players like any other.${mark}`, stToggle(`data-edt="toggle" data-v="${e.on ? "" : "1"}" aria-label="In-game editor"`, e.on))}</div>`;
}
