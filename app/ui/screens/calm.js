// Whose each talk is, all year (delegation steps 1 and 3,
// docs/design/calm-month.md, docs/design/delegation.md): the
// page of the men who may leave, one meeting for all of them (people_scene
// draws it here when the game sends `leavers`), and the Calm or Full switch
// in Settings and at the start of a career.
"use strict";

const CM_PACES = [["calm", "Calm"], ["full", "Full"]];
// What each choice does, in the words both places use.
const CM_WORDS = {
  calm: "Your staff takes the small meetings and calls all year and sends you one note a day. What only you can settle still comes to you, and players who may leave come on one page.",
  full: "Every meeting, call and letter comes to you.",
};

// Your picks on a page, from your staff's suggestion until you change one.
function cmPick(id, m) {
  const st = keep("calm:" + id, { by: {} });
  return st.by[m.id] || (m.yours || m.see ? "see" : "coach");
}

function cmRow(s, m) {
  const r = m.read;
  const on = cmPick(s.id, m);
  const why = [m.why || (r && r.told) || (r && r.pushes && r.pushes.join(", ")) || "", m.told].filter(Boolean).join(". ").replace(/\.\. /g, ". ");
  const kept = r && r.keep && r.keep.length ? r.keep[0] : r ? "Nothing your staff can name" : "";
  const talk = m.asked ? `${esc(m.asked.talk)}<br><small class="muted">Decides ${esc(m.asked.decides)}</small>` : '<small class="muted">Hasn\'t asked to leave</small>';
  const choices = [["see", "See him"], ["coach", "His coach"], ...(m.asked ? [["go", "Let him go"]] : [])];
  return `<tr><td class="l wrap">${rich(m.link)}<br><small class="muted">${esc(m.words)}</small></td>
    <td class="l wrap">${esc(why) || "–"}</td>
    <td class="l wrap">${r ? `${esc(r.word)}<br><small class="muted">${esc(r.sure)}</small>` : "–"}</td>
    <td class="l wrap">${esc(kept) || "–"}</td>
    <td class="l">${talk}</td>
    <td class="l ${m.asked ? "cm-who3" : "cm-who"}">${stSwitch(`class="small" aria-label="${esc(m.name)}"`, choices, on, (v) => `data-act="cmpick" data-scene="${s.id}" data-id="${m.id}" data-v="${v}"`)}</td></tr>`;
}

function cmPage(s) {
  const men = s.leavers.men;
  title(plainText(s.title), s.kindName);
  const head = pageHead({ kicker: `${s.dateText}${s.place ? ` · ${s.place}` : ""}`, title: plainText(s.title) });
  if (s.future) return `<div class="pad">${head}${stEmpty("", "The list isn't ready yet.", `Your staff has it on the morning of ${esc(s.dateText)}.`)}</div>`;
  if (!men.length) return `<div class="pad">${head}${stEmpty("", "Nobody is waiting on you about leaving.", "Each of them has had his talk or made up his mind.", { label: "Close the page", act: "cmdone", data: { id: s.id } })}</div>`;
  const n = (k) => men.filter((m) => cmPick(s.id, m) === k).length;
  const sum = [[n("see"), "you see yourself"], [n("coach"), "with his position coach"], [n("go"), "let go"]].filter((x) => x[0]).map((x) => `${x[0]} ${x[1]}`).join(" · ");
  const top = `<tr><th class="l">Player</th><th class="l">Why, as your staff hears it</th><th class="l">Your staff's read</th><th class="l">What would keep him</th><th class="l">His talk</th><th class="l">Who talks to him</th></tr>`;
  const asked = men.filter((m) => m.asked), rest = men.filter((m) => !m.asked);
  const group = (t, l) => (l.length ? `<tr class="group"><td colspan="6">${t} · ${l.length}</td></tr>${l.map((m) => cmRow(s, m)).join("")}` : "");
  return `<div class="pad">${head}
    <p class="muted">Your staff set who you should see: the men who play, first. Change any of them. A man you don't see talks with his position coach on the same day.</p>
    <section class="panel">${stTable("", top, group("Asked to see you about leaving", asked) + group("Your staff thinks he could leave", rest), { find: false })}</section>
    <div class="cm-foot"><span class="cm-sum">${esc(sum)}</span><button class="st-btn small glass ${ppHandCls(s)}" data-act="pphand" data-id="${s.id}" title="See what you give up and what you get first">${esc(ppHandLabel(s))}</button><button class="st-btn primary" data-act="cmdone" data-id="${s.id}">Set it</button></div></div>`;
}

// Settings: the switch, with where your first month stands.
function cmSettings(c, row) {
  if (!c || !c.career || !c.college) return "";
  const where = c.on ? ` Until ${esc(c.last)}, your first month here, nobody holds it against you that you haven't got to him yet.` : "";
  return `<div class="panel"><h2>Who comes to you</h2>${row("Small meetings and calls", `${CM_WORDS[c.pace]}${where}`, stSwitch('aria-label="Small meetings and calls"', CM_PACES, c.pace, { act: "cmpace" }))}</div>`;
}

Object.assign(CORE_MORE, {
  cmpick: (el) => {
    keep("calm:" + el.dataset.scene, { by: {} }).by[el.dataset.id] = el.dataset.v;
    refresh(el);
  },
  cmdone: async (el) => {
    const id = Number(el.dataset.id);
    try {
      const s = await api("people_scene", { id });
      const men = (s.leavers && s.leavers.men) || [];
      const of = (k) => men.filter((m) => cmPick(id, m) === k).map((m) => m.id);
      const r = await api("calm_leavers", { scene: id, see: of("see"), go: of("go") });
      toast(r.say);
      S.status = await api("status");
      // The portal's opening day: its board comes next.
      if (r.next) go(r.next);
      else refresh(el);
    } catch (e) { if (e.message !== BIG_NO) toast(e.message); }
  },
  cmpace: async (el) => {
    try {
      await api("calm_set", { pace: el.dataset.v });
      S.status = await api("status");
      toast(el.dataset.v === "full" ? "Full: every meeting and call comes to you." : "Calm: your staff takes the small ones.");
      refresh(el);
    } catch (e) { toast(e.message); }
  },
});
