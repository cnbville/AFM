// Portraits of your own team, the screens (docs/design/portraits.md, step 4;
// how it works: docs/reference/how-it-works/portraits.md).
// - The card, in Settings and on the Faces and portraits page: your OpenAI
//   key, the price for this team before anything is paid, how far the work
//   is, the month's money and its limit, and the men no portrait came for.
// - The feeder: while portraits are on, it draws the next men's heads in
//   their turn and hands them to the game, a few at a time. The worker makes
//   the pictures beside the game (studio.rs), so nothing here waits for one.
// - The words beside a man's picture on his page (`line`).
// With portraits off this file asks the game once and then nothing.
"use strict";
(() => {
  // The latest status, null until asked; `err` when the game had no answer.
  let st = null, err = "", msg = "";
  // Heads can't be drawn on this computer, or a head was turned away.
  let stuck = "";
  let feeding = false, seen = "";
  // Heads waiting at once: a few minutes of the worker's time, so a man who
  // leaves is still on no list and the page is never busy drawing a roster.
  const AHEAD = 10;
  const LOOK = 20000; // how often it looks, in ms

  const ready = () => !!(st && st.on && st.team && st.team.can && st.team.agreed);
  const hasKey = () => !!(st && (st.pretend || (st.key && st.key.set)));
  const cents = (v) => `${numText(v * 100, 1)} cents`;
  const s = (n) => (n === 1 ? "" : "s");
  const them = (n) => `${numText(n)} portrait${s(n)}`;
  // About 22 seconds each, one at a time (the trial).
  const howLong = (n) => {
    const m = Math.max(1, Math.ceil((n * 22) / 60));
    return m < 5 ? "a few minutes" : `about ${numText(Math.ceil(m / 5) * 5)} minutes`;
  };

  // `card`: his own card is open, so the app may look for a saved key.
  async function probe(card = false) {
    try {
      st = await api("portraits_status", { card });
      err = "";
    } catch (e) { err = e.message; }
    return st;
  }

  // ---------- the card ----------
  const row = (t, sub, ctl, extra) => `<div class="setrow"><div><b>${t}</b><small>${sub}</small>${extra || ""}</div><div class="ai-ctl">${ctl || ""}</div></div>`;
  const warn = (t) => `<div class="ai-line"><span class="ai-warn">${esc(t)}</span></div>`;
  const btn = (act, words, o = {}) => `<button type="button" class="ai-btn${o.pri ? " pri" : ""}" data-pt="${act}"${o.id ? ` data-id="${o.id}"` : ""}${o.off ? " disabled" : ""}>${words}</button>`;

  function keyRow() {
    if (st.pretend) return row("Practice pictures", "This browser build makes plain pictures on this machine. Nothing is sent and nothing is paid.", "");
    const k = st.key || {};
    const bad = msg || k.note || "";
    if (!k.set) {
      return row("Your OpenAI key", "A key made for AFM alone on OpenAI's platform page, with its own monthly budget there. It stays in your Mac's Keychain and never goes into a save or a file.",
        `<input class="ai-inp" type="password" autocomplete="off" spellcheck="false" placeholder="Paste your key" aria-label="Your OpenAI key" data-pt-key>${btn("key", "Save key", { pri: true, off: true })}`, bad ? warn(bad) : "");
    }
    return row(`Key ending ${esc(k.tail || "")}`, k.kept ? "In your Mac's Keychain. After an app update, macOS may ask for your Mac password once." : "Kept in memory only: the game forgets it when it closes.", btn("unkey", "Remove key"), bad ? warn(bad) : "");
  }
  // What this month's money covers of the men still to come.
  function covers(t) {
    if (t.fits >= t.due) return `This month's limit of ${moneyFull(st.limit)} covers ${t.due === 1 ? "him" : "them all"}.`;
    if (!t.fits) return `This month's limit of ${moneyFull(st.limit)} has no room left, so they wait for next month or a higher limit.`;
    return `This month's limit of ${moneyFull(st.limit)} covers the best ${numText(t.fits)}; the rest wait for next month or a higher limit.`;
  }
  const later = (t) => (t.later ? ` ${t.later_why}` : "");
  function teamRow() {
    const t = st.team;
    if (!t) return row("No career is open", "The price for your team shows here once you have one.", "");
    if (!t.can) return row("Not for this career", esc(t.why), "");
    const name = esc(t.name);
    if (st.note) return row(name, "Nothing is made until this is put right.", st.on ? btn("off", "Turn off") : "", warn(st.note));
    if (!ready()) {
      if (!t.due) return row(name, `Every man has his portrait. Turn this on to make one for each new man.${later(t)}`, btn("on", "Turn on", { pri: true, off: !hasKey() }));
      const price = `${numText(t.due)} ${t.due === 1 ? "man" : "men"} at about ${cents(st.price)} each: <b class="pt-in">about ${moneyFull(t.cost, 2)}</b>, which OpenAI charges to your key. It takes ${howLong(t.due)} while you play. ${covers(t)}${later(t)}`;
      return row(name, price, btn("on", `Make ${them(t.due)} · ${moneyFull(t.cost, 2)}`, { pri: true, off: !hasKey() }), hasKey() ? "" : `<div class="ai-line"><span class="small">Save your key first.</span></div>`);
    }
    const w = st.worker || {}, left = t.due + t.waiting;
    let now = "", go = "";
    if (!hasKey()) now = warn("Portraits need your OpenAI key.");
    else if (stuck && left) now = warn(stuck);
    else if (w.doing === "stopped") { now = warn(w.note); go = btn("goon", "Go on", { pri: true }); }
    else if (w.doing === "retry") now = warn(w.note);
    else if (left && (w.doing === "limit" || (!t.waiting && !t.fits))) now = warn("This month's limit is reached. The rest wait for next month or a higher limit.");
    else if (w.doing === "making" && t.waiting) now = `<div class="ai-line"><span class="ai-pbar"><i></i></span><span class="small">Making ${esc(w.who)}'s portrait</span></div>`;
    else if (left) now = `<div class="ai-line"><span class="small">The next heads are being drawn.</span></div>`;
    const pct = t.men ? (t.have / t.men) * 100 : 0;
    const sub = left
      ? `${numText(t.have)} of ${numText(t.men)} made. The other ${numText(left)} cost about ${moneyFull(left * st.price, 2)} and take ${howLong(left)}.${later(t)}`
      : `${numText(t.have)} of ${numText(t.men)} made.${later(t)}`;
    return row(name, sub, go + btn("off", "Turn off"), `<span class="ai-mbar pt-bar"><i style="width:${pct.toFixed(1)}%"></i></span>${now}`);
  }
  function monthRow() {
    const pct = st.limit ? Math.min(100, (st.spent / st.limit) * 100) : 100;
    const steps = [5, 10, 20, 30, 50, 100].filter((v) => v <= st.limit_most);
    if (!steps.includes(st.limit)) steps.push(st.limit);
    steps.sort((a, b) => a - b);
    // The one being made now counts too until it is there.
    const lost = st.maybe_paid - (st.worker && st.worker.doing === "making" ? 1 : 0);
    const menu = stMenu(`class="small" data-pt-limit aria-label="The most a month may cost"`, steps.map((v) => [v, `${moneyFull(v, v % 1 ? 2 : 0)} a month`]), st.limit);
    return row("This month", `${them(st.made)} made. At the limit nothing more is made until next month.`,
      `<div class="ai-sp2"><b>${moneyFull(st.spent, 2)} <span class="small">of ${moneyFull(st.limit, st.limit % 1 ? 2 : 0)}</span></b><span class="ai-mbar${pct >= 100 ? " am" : ""}"><i style="width:${pct.toFixed(2)}%"></i></span></div>${menu}`,
      lost > 0 ? `<div class="ai-line"><span class="small">The month counts ${numText(lost)} request${s(lost)} that brought no portrait and may have been charged.</span></div>` : "");
  }
  function maybeRow() {
    const men = ready() ? st.team.maybe : [];
    if (!men.length) return "";
    const list = men.map((m) => `<li>${playerLink(m.id, m.name)}${btn("again", `Try again · ${cents(st.price)}`, { id: m.id, off: !hasKey() })}</li>`).join("");
    return `<div class="setrow pt-maybe"><div><b>No portrait came for ${numText(men.length)} ${men.length === 1 ? "man" : "men"}</b><small>OpenAI may have charged for ${men.length === 1 ? "him" : "them"}, so nobody is asked for a second time unless you say so.</small><ul>${list}</ul></div></div>`;
  }
  function html() {
    const head = `<h2>Portraits of your team <small>optional · every man has his drawn head without them</small></h2>`;
    if (!st) return head + row("Not available", esc(err || "The game gave no answer."), "");
    if (st.team && !st.team.can && !st.on) return head + teamRow();
    const lede = `<p class="small ai-lede">OpenAI turns the drawn head of each man on your team into a portrait like a photo, once. A man who joins you gets one, and each man a new one every four years, always inside the monthly limit. Going back to an older save never pays again. OpenAI gets his drawn head and a description of his looks, never his name, your team's name or a logo.</p>`;
    return head + lede + teamRow() + maybeRow() + keyRow() + monthRow();
  }
  async function panel() {
    msg = "";
    await probe(true);
    setTimeout(feed); // no wait for the next look with the card open
    return `<div class="panel ai-card pt-card" data-pt-card>${html()}</div>`;
  }
  function paint() {
    document.querySelectorAll("[data-pt-card]").forEach((el) => {
      // never under a key being pasted or an open menu
      if (el.querySelector("[data-pt-key]:focus") || el.querySelector('st-menu[aria-expanded="true"]')) return;
      el.innerHTML = html();
    });
  }

  // ---------- its buttons ----------
  const acts = {
    key: async (el) => {
      const inp = el.closest("[data-pt-card]").querySelector("[data-pt-key]");
      const key = inp ? inp.value.trim() : "";
      if (!key) return;
      inp.value = "";
      inp.blur();
      try { st = await api("portraits_key_set", { key }); msg = ""; } catch (e) { msg = e.message; }
    },
    unkey: async () => {
      if (!(await sure("Remove your OpenAI key?", "It leaves your Mac's Keychain. The portraits you have stay, and nothing more is made.", "Remove key"))) return;
      st = await api("portraits_key_clear");
      msg = "";
    },
    on: async () => {
      // The number asked about is today's, not the one the card was drawn with.
      await probe();
      const t = st && st.team;
      if (!t || !t.can) return;
      if (t.due && !t.agreed) {
        const yes = await sure(`Make ${them(t.due)} for your team?`, `OpenAI charges about ${moneyFull(t.cost, 2)} to your key, ${cents(st.price)} each. It can't be taken back once a portrait is made. ${covers(t)} After these, each new man on your team costs ${cents(st.price)} too, inside the same limit, until you turn portraits off.`, `Make ${them(t.due)}`);
        if (!yes) return;
      }
      st = await api("portraits_on", { on: true, men: t.due });
      stuck = "";
    },
    off: async () => {
      st = await api("portraits_on", { on: false });
      toast("Portraits are off. The ones you have stay.");
    },
    goon: async () => { st = await api("portraits_go_on"); },
    again: async (el) => {
      const id = Number(el.dataset.id);
      const m = (st.team.maybe || []).find((x) => x.id === id);
      if (!m) return;
      if (!(await sure(`Ask for ${m.name}'s portrait again?`, `This costs about ${cents(st.price)}, on top of the first try if OpenAI charged for that.`, "Ask again"))) return;
      const x = await api("portraits_due", { id });
      if (!x.next.length) return;
      if (!(await send(x.next[0], x.frame, true))) toast(stuck);
      await probe();
    },
  };
  document.addEventListener("click", (ev) => {
    const el = ev.target.closest && ev.target.closest("[data-pt]");
    if (!el || !acts[el.dataset.pt]) return;
    ev.preventDefault();
    acting(el, ev, async () => {
      try { await acts[el.dataset.pt](el); } catch (e) { toast(e.message); await probe(); }
      paint();
      feed();
    });
  });
  document.addEventListener("input", (ev) => {
    const k = ev.target.closest && ev.target.closest("[data-pt-key]");
    if (k) k.closest("[data-pt-card]").querySelector('[data-pt="key"]').disabled = !k.value.trim();
  });
  document.addEventListener("keydown", (ev) => {
    const k = ev.target.closest && ev.target.closest("[data-pt-key]");
    if (k && ev.key === "Enter") { ev.preventDefault(); k.closest("[data-pt-card]").querySelector('[data-pt="key"]').click(); }
  });
  document.addEventListener("change", async (ev) => {
    const m = ev.target.closest && ev.target.closest("[data-pt-limit]");
    if (!m) return;
    try { st = await api("portraits_limit", { usd: Number(m.value) }); } catch (e) { toast(e.message); }
    paint();
    feed();
  });

  // ---------- the feeder ----------
  // Draws one man's head and hands it over; false when it can't.
  async function send(m, frame, again) {
    const data = await AFMFaces.framedHead(m.spec, frame);
    if (!data) { stuck = "This computer can't draw the heads the portraits are made from."; return false; }
    await api("portraits_ask", { id: m.id, for: m.for, data, again: !!again });
    return true;
  }
  const inCareer = () => !!(S.status && S.status.today && S.route && !outside(S.route));
  async function feed() {
    if (feeding || stuck || !ready() || !hasKey() || !inCareer()) return;
    feeding = true;
    try {
      while (ready() && inCareer() && !document.hidden) {
        const t = st.team;
        const n = Math.min(t.due, t.fits, AHEAD - st.waiting);
        if (n <= 0 || (st.worker && st.worker.doing === "stopped")) break;
        const x = await api("portraits_due", { most: Math.min(n, 3) });
        if (!x.next.length) break;
        for (const m of x.next) if (!(await send(m, x.frame))) return;
        await probe();
        paint();
      }
    } catch (e) {
      // Another save was opened or he left in between: the next look asks anew.
      console.warn("portraits:", e.message);
    } finally {
      feeding = false;
      paint();
    }
  }
  // Every look: quiet while portraits are off, and once all are made only on
  // a new day (a man may have joined).
  async function look() {
    if (feeding || document.hidden || apiBusy > 0 || !inCareer()) return;
    const day = `${S.status.you}|${S.status.save_name || ""}|${S.status.today}`;
    const t = st && st.team;
    if (st && day === seen && !(ready() && (t.waiting || (t.due && t.fits)))) return;
    if (st && !st.on) { seen = day; return; }
    seen = day;
    const had = st && st.team ? st.team.have : 0;
    await probe();
    paint();
    if (ready() && st.team.have !== had) AFMFaces.renew().catch(() => {});
    feed();
  }
  setInterval(() => { look(); }, LOOK);

  // ---------- a man's page ----------
  // Where his portrait stands, beside his picture; nothing while portraits
  // are off or he has the one that is due.
  function line(f) {
    const n = f.portrait && f.portrait.next;
    if (!n || n.state === "have") return "";
    const go = (words) => ` <a data-go="faces">${words}</a>`;
    const words = {
      waiting: "His portrait is on its way.",
      due: `His portrait is still to come.${go("See why")}`,
      later: "His portrait waits until his place is surer.",
      maybe: `${n.refused ? "OpenAI would not draw him." : "No portrait came for him."}${go("Try again")}`,
    }[n.state];
    return words ? `<span class="fp-cap">${words}</span>` : "";
  }

  window.AFMPortraits = { panel, line };
})();
