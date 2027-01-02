// Game day (section 9, docs/design/game-day.md): the game day screen
// (your staff's report on the opponent, the film room and its hints, the
// plan and your game rules, which snaps stop for you), your game called
// live snap by snap, halftime, the final whistle and every game's page.
"use strict";
(() => {
  // ---------- small helpers ----------
  const pct = (v, d = 0) => (v == null || Number.isNaN(v) ? "-" : (100 * v).toFixed(d) + "%");
  const sign = (v, d = 2) => (v == null ? "-" : (v > 0 ? "+" : v < 0 ? "−" : "") + Math.abs(v).toFixed(d));
  const one = (v) => (v == null ? "-" : Number(v).toFixed(1));
  // Each change you made to the week's plan, back after the game (lane
  // J21): what you changed, how often it came up, its snaps in the game
  // page's numbers and your coordinator's view where you overruled him.
  function planBack(list, head) {
    if (!list || !list.length) return "";
    const rows = list
      .map((x) => {
        const nums = x.snaps ? `<div class="pb-nums">${x.snaps} snap${x.snaps === 1 ? "" : "s"} · ${sign(x.epa)} EPA a play · ${x.success.toFixed(0)}% success</div>` : "";
        const view = x.view ? `<div class="pb-view">“${esc(x.view)}”${x.coach ? ` <small>${esc(x.coach)}</small>` : ""}</div>` : "";
        return `<div class="pb-line"><div class="pb-what"><span class="st-label">${esc(x.side)}</span> ${esc(x.what)}</div><div class="sub">${esc(x.came)}</div>${nums}${view}</div>`;
      })
      .join("");
    return `<div class="panel warm">${head || "<h2>Your changes to the plan <small>how each came out</small></h2>"}${rows}</div>`;
  }
  const colorsOf = (t) => (t && t.colors ? t.colors : ["#444", "#222"]);
  // A game's room is lit by both teams (screens topic 2).
  const lightBoth = (a, b) => setColors([colorsOf(a)[0], colorsOf(b)[0]]);
  const teamGo = (t) => (t ? `data-go="team" data-kind="${t.ref.kind}" data-id="${t.ref.id}"` : "");
  const teamArgs = (t, screen) => (t ? `data-go="${screen}" data-kind="${t.ref.kind}" data-id="${t.ref.id}"` : "");
  const goLine = (links) => `<nav class="gd-goto"><span class="st-label">Go to</span>${links.filter(Boolean).slice(0, 5).map(([t, attrs]) => `<a class="link" ${attrs}>${esc(t)}</a>`).join("")}</nav>`;
  // Names in a line of play text as links: each play carries who was in it.
  function linkNames(text, who) {
    let out = esc(text);
    const seen = new Set();
    for (const [id, name] of (who || []).slice().sort((a, b) => b[1].length - a[1].length)) {
      if (!name || seen.has(name)) continue;
      seen.add(name);
      const e = esc(name);
      const i = out.indexOf(e);
      if (i < 0) continue;
      // Only the first mention links (screens topic 17, rule 7).
      out = out.slice(0, i) + playerLink(id, name) + out.slice(i + e.length);
    }
    return out;
  }
  // A hint's names as links (the hint carries who it names).
  const linkNamesIn = (text, who) => (who ? linkNames(text, who) : esc(text));
  // The confidence pill. (Named for what it draws: called `sure` it hid the confirmation
  // dialog `sure()` in this file, and the three "Hand it to your staff?" questions
  // never asked.)
  const surePill = (s) => `<span class="gd-sure ${s === "sure" ? "good" : s === "fairly sure" ? "warn" : ""}">${esc(s)}</span>`;
  const upper = (t) => {
    const x = t == null ? "" : String(t);
    return x ? x[0].toUpperCase() + x.slice(1) : "";
  };
  const qClock = (p) => `<span class="gd-qc">${esc(p.q)} ${esc(p.clock)}</span>`;
  // A spot from your side of the ball: the engine's "OWN 25" is the
  // offense's own, so on defense it is their 25.
  const rel = (s, ours) => String(s || "").replace(/\b(OWN|OPP) (\d+)/g, (_, w, n) => `${(w === "OWN") === !!ours ? "your" : "their"} ${n}`);
  // How many plays the live chart is drawn across: the plays so far over
  // the share of the game played, so the line grows left to right.
  function liveSpan(st) {
    const v = st.view;
    const last = st.wp && st.wp.length ? st.wp[st.wp.length - 1][0] : 0;
    if (st.status !== "live" || v.overtime || v.quarter > 4) return last;
    const ql = v.quarter_len || 900;
    const played = Math.min(1, Math.max(0.06, (v.quarter - 1 + (ql - v.secs) / ql) / 4));
    return Math.max(last, Math.round(last / played));
  }

  // A small win-probability chart: the series (play, home chance) drawn
  // as your team's line, with the big swings as dots that link to the play.
  function wpChart(series, mineHome, opts = {}) {
    if (!series || series.length < 2) return "";
    const W = opts.w || 900, H = opts.h || 120, pad = 6;
    const n = Math.max(series[series.length - 1][0], opts.span || 0) || 1;
    const xs = (k) => pad + ((W - 2 * pad) * k) / n;
    const ys = (v) => pad + (H - 2 * pad) * (1 - (mineHome ? v : 1 - v));
    const pts = series.map(([k, v]) => `${xs(k).toFixed(1)},${ys(v).toFixed(1)}`).join(" ");
    const area = `${xs(series[0][0]).toFixed(1)},${(H / 2).toFixed(1)} ${pts} ${xs(series[series.length - 1][0]).toFixed(1)},${(H / 2).toFixed(1)}`;
    const marks = (opts.marks || [])
      .map((m) => `<circle cx="${xs(m.n).toFixed(1)}" cy="${ys(m.wp).toFixed(1)}" r="4.5" class="gd-wp-dot ${m.good ? "good" : "bad"}" data-act="gp-play" data-n="${m.n}"><title>${esc(m.title)}</title></circle>`)
      .join("");
    const halves = (opts.halves || []).map((k) => `<line x1="${xs(k)}" x2="${xs(k)}" y1="0" y2="${H}" class="gd-wp-half"/>`).join("");
    return `<svg class="gd-wp" viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Win probability">
      <line x1="0" x2="${W}" y1="${H / 2}" y2="${H / 2}" class="gd-wp-mid"/>${halves}
      <polygon points="${area}" class="gd-wp-area"/><polyline points="${pts}" class="gd-wp-line"/>${marks}</svg>`;
  }

  // ======================================================================
  // The game day screen: the week before your game and its morning.
  // ======================================================================
  // "12 parts of it go in"
  const unchecked = (n) => `${n} part${n === 1 ? "" : "s"} of the call sheet ${n === 1 ? "goes" : "go"} in`;
  const TOSS_WORDS = { receive: "Receive", defer: "Defer to the second half", kick: "Kick off", goal: "Take the wind", defense_first: "Defense first", offense_first: "Offense first" };
  const SIT = [["third_down", "3rd down"], ["fourth_down", "4th down"], ["red_zone", "Red zone"], ["goal_line", "Goal line"], ["two_minute", "Two-minute drill"], ["decisions", "Toss, tries, kicks, challenges"]];

  screens.gameday = async () => {
    const h = await api("gameday");
    const tab = keep("gdtab", { t: "Report" });
    // The morning after a game (sanity check J22): the first tab from the
    // day after it until the next kickoff, open on its own once per game;
    // after that the tab you pick stays, and a link's own tab always wins.
    if (h.after && tab.after !== h.after.date) { tab.after = h.after.date; if (!tab.asked) tab.t = AFTER; }
    tab.asked = false;
    if (!h.has_game) {
      if (h.me) setColors(h.me.colors);
      if (h.after) return `<div class="film"><div class="pad"><div class="h1">Game day</div><p class="sub">${esc(h.why)}</p>${await morningAfter()}</div></div>`;
      return `<div class="film"><div class="pad"><div class="h1">Game day</div><p class="sub">${esc(h.why)}</p>
        ${h.calling ? callingPanel(h.calling) : ""}${h.settings ? settingsPanel(h.settings) : ""}</div></div>`;
    }
    lightBoth(h.me, h.opp);
    const at = h.neutral ? "vs" : h.home ? "vs" : "at";
    const where = h.neutral ? "Neutral site" : h.home ? "At home" : "On the road";
    const when = h.today ? `Today${h.kick ? " · kickoff " + esc(h.kick) : ""}` : `${esc(h.date)}${h.kick ? " · " + esc(h.kick) : ""} · in ${h.in} day${h.in === 1 ? "" : "s"}`;
    const live = h.live;
    let action = "";
    if (live && live.asleep) action = `<button class="st-btn glass" data-go="live">Stopped by lightning · ${esc(live.quarter)} ${esc(live.clock)}</button><span class="muted">The rest is played another day, and Continue takes you there.</span>`;
    else if (live && !live.over) action = `<button class="st-btn primary" data-go="live">Back to the game · ${esc(live.quarter)} ${esc(live.clock)}</button>`;
    else if (live && live.over) action = `<button class="st-btn primary" data-go="live">The final whistle</button>`;
    else if (h.can_kick_off) action = `${h.job ? "" : `<button class="st-btn primary" data-go="talk" title="The locker room before kickoff: your talk, or a captain's">Pregame talk</button>`}<button class="st-btn ${h.job ? "primary" : "glass"}" data-act="gd-kick" title="${h.job ? "Kick off now" : "Kick off now; without your talk, your staff reads the room for you"}">Kick off</button><button class="st-btn glass" data-act="gd-delegate" data-unchecked="${h.unchecked || 0}" title="${h.unchecked ? `Your staff coaches the whole game; ${unchecked(h.unchecked)} as they drew ${h.unchecked === 1 ? "it" : "them"}` : "Your staff coaches the whole game with your plan and rules; you see the result"}">Let the staff coach it</button>`;
    else if (h.today && h.kick && !h.sits) action = `${h.job ? "" : `<button class="st-btn primary" data-go="talk" title="The locker room before kickoff: your talk, or a captain's">Pregame talk</button>`}<span class="muted">Game morning: kickoff at ${esc(h.kick)}, and Continue takes you there.</span>`;
    const wx = h.weather;
    const why = [h.name, ...(h.why || [])].filter(Boolean);
    const hero = `<div class="st-room gd-room"><i></i><i></i><i></i>
      <div class="gd-hero">
        <div class="st-label">Game day · ${esc(h.level)} · ${when}</div>
        <div class="gd-match">
          <a class="gd-side" ${teamGo(h.me)}>${mark(h.me, 72)}<span><b>${esc(h.me.name)}</b><small>${esc(h.records[0])}</small></span></a>
          <span class="gd-at">${at}</span>
          <a class="gd-side" ${teamGo(h.opp)}>${mark(h.opp, 72)}<span><b>${esc(h.opp.name)}</b><small>${esc(h.records[1])}</small></span></a>
        </div>
        <div class="gd-meta">${why.map((w) => `<span class="st-pill">${esc(w)}</span>`).join("")}<span>${where}</span>
          ${wx ? `<span>${esc(wx.text)}${wx.crowd ? ` · crowd ${wx.crowd}%` : ""}</span>` : `<span class="muted">Weather and the kicking line come on game morning</span>`}</div>
        ${h.sits ? `<p class="gd-note">You are suspended. ${rich(h.sits.who)} has this game${h.sits.back ? `, and you're back on ${esc(h.sits.back)}` : ""}. ${linkTo("compliance", {}, "See your suspension")}</p>` : ""}
        ${wx ? `<div class="gd-kicking">${wx.kicking.map((k) => `<span>${esc(k)}</span>`).join("")}</div>` : ""}
        ${action ? `<div class="st-actions">${action}</div>` : h.today ? "" : `<p class="gd-note">The film room and the plan are open all week. Continue stops on the morning of the game.</p>`}
      </div></div>`;
    const tabs = [...(h.after ? [AFTER] : []), "Report", "Film room", "Game plan", "Calling"];
    if (!tabs.includes(tab.t)) tab.t = "Report";
    let body = "";
    // The deeper game plan (update 2, lane 5, screens/gameplan.js) draws
    // the week's plan and the teams like us; without it the older tabs.
    if (tab.t === AFTER) body = await morningAfter();
    else if (tab.t === "Report") body = reportTab(h) + (typeof window.dpLikeUs === "function" ? await window.dpLikeUs(h) : "");
    else if (tab.t === "Film room") body = filmTab(h);
    else if (tab.t === "Game plan") body = typeof window.dpWeekTab === "function" ? await window.dpWeekTab(h, { matchups: matchupsForm(h, true), fallback: planTab(h) }) : planTab(h);
    else body = `${settingsPanel(h.settings)}${callingPanel(h.calling)}`;
    const go = goLine([
      ["Their squad", teamArgs(h.opp, "roster")],
      ["Their schedule", teamArgs(h.opp, "schedule")],
      ["Your depth chart", 'data-go="depth"'],
      ["Your schedule", 'data-go="schedule"'],
      ["Standings", 'data-go="standings"'],
    ]);
    return `${hero}<div class="pad gd-pad">${go}
      ${stTabs("", tabs.map((t) => [t, t, { badge: t === "Film room" && h.finds.length ? h.finds.length : null }]), tab.t, (t) => `data-act="gd-tab" data-t="${t}"`)}
      ${body}</div>`;
  };

  // ======================================================================
  // The morning after a game is one page (sanity check J22, the mock-up
  // Cain agreed on 2026-12-06): what the game left behind, each part the
  // built view with its door to the full screen. Full screens stay full.
  // ======================================================================
  const AFTER = "The morning after";
  const door = (label, attrs) => `<a class="link ma-door" ${attrs}>${esc(label)} ›</a>`;
  const args = (o) => `data-args='${esc(JSON.stringify(o))}'`;
  const head2 = (title, small, doorHtml) => `<div class="ma-h"><h2>${esc(title)}${small ? ` <small>${small}</small>` : ""}</h2>${doorHtml || ""}</div>`;
  async function morningAfter() {
    let x;
    try { x = await api("gameday_after"); } catch (e) { return `<div class="panel warm">${panelFailed(e)}</div>`; }
    if (x.none) return `<div class="panel warm">${stEmpty("", esc(x.none))}</div>`;
    const [us, them] = x.score;
    const word = x.result === "win" ? "A win" : x.result === "loss" ? "A loss" : "A tie";
    const gameArgs = (tab) => `data-go="game" ${args(tab ? { index: x.index, tab } : { index: x.index })}`;
    const who = x.ran === "staff" ? "your staff called every snap" : x.ran === "you" ? `you called all ${x.calls.yours.snaps} snaps` : `you called ${x.calls.yours.snaps} snap${x.calls.yours.snaps === 1 ? "" : "s"} yourself`;
    const nx = x.next;
    const next = nx ? `${nx.bye ? "A bye week, then " : ""}${esc(nx.opp.name)}${nx.bye ? "" : " next"}, ${esc(nx.date)} ${nx.neutral ? "at a neutral site" : nx.home ? "at home" : "away"}, in ${nx.in} day${nx.in === 1 ? "" : "s"}.` : "No game of yours is on the schedule yet.";
    const top = `<div class="ma-top"><div><div class="st-label">${esc(AFTER)} · ${esc(x.today)}, ${esc(x.clock)}</div>
        <div class="ma-score"><span>${esc(x.us.name)} ${us}</span><span class="muted">${esc(x.them.name)} ${them}</span></div>
        <div class="ma-line"><b>${word}, ${us}-${them}${x.overtime ? " in overtime" : ""}.</b> ${esc(x.record)}. In the game on ${esc(x.game)} ${who}. ${next}</div></div>
      <div class="ma-doors">${door("The game's page", gameArgs())}${door("Box score", gameArgs("Box score"))}</div></div>`;

    // The keys, checked after the final whistle (they also sit under the next plan).
    const keys = x.keys
      ? `<div class="panel warm ma-keys">${head2("The keys", `your staff's ${x.keys.of}, checked after the final whistle · ${x.keys.met} of ${x.keys.of} met`, door("The plan", `data-go="gameday" ${args({ tab: "Game plan" })}`))}
        ${x.keys.keys.map((k) => `<div class="ma-key ${k.met ? "met" : "miss"}"><span class="ma-mark">${k.met ? "✓" : "✗"}</span><span>${esc(k.text)}<br><small class="muted">${esc(k.what)}</small></span></div>`).join("")}
        <div class="sub">They also sit under the next game's plan as "Last game's keys".</div></div>`
      : `<div class="panel warm">${head2("The keys", "", door("The plan", `data-go="gameday" ${args({ tab: "Game plan" })}`))}${stEmpty("", "No keys were written for this game.", "Your staff writes them on plan day.")}</div>`;

    // Your calls and your staff's, and the calls that decided it.
    const row = (t, c) => `<tr><td class="l">${t}</td><td>${c.snaps}</td><td>${c.snaps ? sign(c.epa) : "–"}</td><td>${c.snaps ? `${c.success.toFixed(0)}%` : "–"}</td></tr>`;
    const mine = x.home ? 0 : 1;
    const decided = x.decided.map((p) => {
      const you = p.yours ? (p.team === mine ? p.yours & 1 : p.yours & 2) : 0;
      const swing = (mine === 0 ? 1 : -1) * p.swing;
      return `<li class="${p.td ? "td" : ""} ${p.turnover ? "to" : ""}"><span class="lv-fq">${esc(p.q)} ${esc(p.clock)}</span><div><div class="lv-ftext">${linkNames(p.text, p.who)}</div><div class="lv-cmp">${you ? `Your call: ${esc(p.team === mine ? p.call : p.defense)}${p.staff_call ? ` · your staff's: ${esc(p.staff_call)}` : ""}` : esc(p.call || "")}</div></div><span class="lv-fe ${swing > 0 ? "up" : "down"}">${sign(100 * swing, 0)}%</span></li>`;
    }).join("");
    const calls = `<div class="panel warm">${head2("Your calls and your staff's", "this game, by EPA a play and success", door("Key plays", gameArgs("Key plays")))}
      ${stTable("", `<tr><th class="l">Called by</th><th>Snaps</th><th>EPA a play</th><th>Success</th></tr>`, `${row("You", x.calls.yours)}${row("Your staff", x.calls.staff)}`)}
      ${x.ran === "staff" ? `<div class="sub">Your staff called every snap and every fourth down, under your name.</div>` : x.calls.off_sheet ? `<div class="sub">${x.calls.off_sheet} of your calls ${x.calls.off_sheet === 1 ? "was" : "were"} off the week's sheet.</div>` : ""}
      ${decided ? `<div class="st-label ma-sub">The calls that decided it</div><ul class="lv-feed ma-feed">${decided}</ul>` : ""}</div>`;

    // Your changes to the week's plan (lane J21).
    const changes = x.changes.length
      ? planBack(x.changes, head2("Your changes to the week's plan", `${x.changes.length} change${x.changes.length === 1 ? "" : "s"}, each read against the play log`, door("The plan", `data-go="gameday" ${args({ tab: "Game plan" })}`)))
      : `<div class="panel warm">${head2("Your changes to the week's plan", "none this game", door("The plan", `data-go="gameday" ${args({ tab: "Game plan" })}`))}<div class="sub">${x.ran === "staff" ? "The plan your staff drew ran as drawn." : "You left the week's plan as your staff drew it."}</div></div>`;

    // Your fourth downs as the bots read them (Media's Grades).
    const fourth = x.fourth && typeof soReport === "function"
      ? `<div class="panel warm ma-fourth">${head2("Your fourth downs", `as ${esc(x.fourth.bot)} read them`, door("Media", `data-go="media" ${args({ tab: "Grades" })}`))}${soReport(x.fourth, true)}</div>`
      : "";

    // The team talk (People's button).
    const t = x.talk;
    const out = x.trainers.rows.filter((r) => r.role === "Starter").map((r) => r.name);
    const talk = t
      ? `<div class="panel warm">${head2("The team talk", "the meeting about the game", t.given ? "" : `<a class="link ma-door" data-act="ppteamtalk">Talk to the team ›</a>`)}
        <div class="ma-p">${esc(x.weekday)}, the day after the ${us}-${them} ${x.result === "win" ? "win over" : x.result === "loss" ? "loss to" : "tie with"} ${esc(x.them.name)}. The room is ${esc(t.room)}${t.unhappy ? `, ${t.unhappy} unhappy` : ""}.${out.length ? ` Out hurt: ${out.map(esc).join(", ")}.` : ""}${nx ? ` ${esc(nx.opp.name)} ${nx.bye ? "come after the bye" : "is next"}, in ${nx.in} day${nx.in === 1 ? "" : "s"}.` : ""}</div>
        <div class="sub">${t.given ? `${esc(t.given)}.${t.said ? " " + esc(t.said) : ""}` : t.open ? "Under way, not finished." : "Open all week, half an hour of it. Your words since the game: none yet."}</div></div>`
      : "";

    // The trainers' list this morning.
    const tr = x.trainers;
    const trRows = tr.rows.map((r) => `<tr><td class="l">${playerLink(r.id, r.name)}</td><td class="l">${esc(r.pos)}</td><td class="l muted">${esc(r.role || "")} · ${r.game ? "from the game" : "still out"}</td><td class="l">${esc(r.what)}</td><td>${esc(r.back)}</td></tr>`).join("");
    const trainers = `<div class="panel warm">${head2("The trainers", `${esc(x.weekday)}, 8 AM: ${tr.from_game ? `${tr.from_game} hurt in the game` : "nobody hurt in the game"}`, door("Training", 'data-go="training"'))}
      ${trRows ? stTable("", `<tr><th class="l">Player</th><th class="l">Pos</th><th class="l"></th><th class="l">What</th><th>Back in</th></tr>`, trRows) : stEmpty("", "Nobody on the trainers' list.", "Everyone came out of the game healthy.")}
      ${tr.more.length ? `<div class="sub">+${tr.more.length} more: ${tr.more.map((r) => `${playerLink(r.id, r.name)}, ${esc(r.pos)}, ${esc(r.back)}`).join("; ")}.</div>` : ""}
      ${x.taken ? `<div class="sub">${playerLink(x.taken.id, x.taken.name)}: ${esc(x.taken.text)}</div>` : ""}</div>`;

    // Still open from the game: it stays in the inbox too.
    const open = x.open.length
      ? `<div class="panel warm">${head2("Still open from the game", "in your inbox too")}${x.open.map((o) => `<div class="ma-open"><div><b>${esc(o.title)}</b><div class="sub">${esc(o.place)}</div>${o.first ? `<div class="pb-view">“${esc(o.first.text)}” <small>${esc(o.first.by)}</small></div>` : ""}</div>${o.kind === "mail" ? `<a class="link ma-door" data-act="openmail" data-id="${esc(o.id)}">Read ›</a>` : `<a class="link ma-door" data-go="people_scene" ${args({ id: o.id })}>Take it ›</a>`}</div>`).join("")}</div>`
      : "";

    // Room for the two designed parts not built yet (game day topic 11).
    const kept = `<div class="panel ma-kept">${head2("Room kept for", "not built yet")}
      <div class="ma-open"><div><b>The postgame talk</b><div class="sub">Your words in the locker room after the final whistle, before the press. Designed, game day topic 11.</div></div></div>
      <div class="ma-open"><div><b>Position grades</b><div class="sub">Each position coach's grade of his men from the tape, the next day. Designed, game day topic 11.</div></div></div></div>`;

    return `<div class="ma">${top}<div class="ma-grid"><div class="ma-col">${keys}${calls}${changes}${fourth}</div><div class="ma-col">${talk}${trainers}${open}${kept}</div></div></div>`;
  }

  // A run and a group that go together (lane OP3): the group picked keeps
  // (`byGroup`) and a run it has nobody for gives way, or the other way
  // round.
  window.optionFit = (options, runs, pick, byGroup) => {
    const fits = (r) => !options || !options[r] || options[r].groups.includes(pick.personnel);
    const { play, personnel } = pick;
    if (fits(play)) return { play, personnel };
    return byGroup ? { play: runs.find(fits), personnel } : { play, personnel: options[play].groups.slice(-1)[0] };
  };
  // The menu of what you can order on an option, empty for any other run.
  window.optionOrders = (options, play) => {
    const o = options && options[play];
    return o && o.orders.length ? [["", "He reads it"], ...o.orders.map((k) => [k, `Order the ${k}`])] : null;
  };

  // Who the passer looks at on a pass, in order (D06): "Looks at: 1 Gesicki
  // (stick), 2 Brown (flat)". A screen goes to one man. Nothing on a run.
  window.lookOrder = (f, order) => {
    const v = order || (f && f.order) || [];
    if (!v.length) return "";
    const man = (m, k) => `${f.reads ? `${k + 1} ` : ""}${m.name}${f.reads ? ` (${m.route})` : ""}${m.of10 && m.of10 < 10 ? ` on ${m.of10} of 10` : ""}`;
    return `${f.reads ? "Looks at" : "To"}: ${v.map(man).join(", ")}`;
  };
  // The First look menu: as drawn, each of your men with what naming him
  // does, whoever one of their corners covers.
  window.lookItems = (f) => [
    ["drawn", "As drawn"],
    { group: "Your men", items: f.men.map((m) => [`ours ${m.id}`, `${m.name}: ${m.how}`, { off: !m.ok }]) },
    ...(f.corners.length ? [{ group: "Go at a corner", items: f.corners.map((c) => [`theirs ${c.id}`, `Whoever ${c.name} covers`]) }] : []),
  ];

  // An option team is next (lane OP3): who of your men has the dive, the
  // quarterback and the pitch, and who your staff expects to leave his part.
  // On the opponent page and in the week's plan.
  window.optionNext = (o) => {
    if (!o) return "";
    const man = (m) => {
      const n = m.leaves != null ? Math.max(2, Math.round(100 / m.leaves)) : 0;
      const word = m.word === "worry" ? '<b class="amber">a worry</b>' : m.word === "steady" ? '<b class="up">steady</b>' : m.word;
      return `<div class="gd-line"><span>${playerLink(m.id, m.name)} <span class="muted">${esc(m.pos)}</span></span><small>${word}${n ? ` · leaves it about 1 snap in ${n}` : ""}${m.why ? `: ${esc(m.why)}` : ""}</small></div>`;
    };
    return `<div class="panel warm gd-option"><h2>An option team is next <small>${esc(o.why)}${o.share != null ? `: ${o.share}% of ${o.snaps} snaps on film` : ""}</small></h2>
      <div class="sub">${esc(o.says)}</div>
      <div class="gd-optjobs">${o.jobs.map((j) => `<div><div class="st-label">${esc(j.title)}</div><div class="sub">${esc(j.what)}</div><div class="gd-lines">${j.men.map(man).join("") || '<div class="sub">Nobody healthy at the spot.</div>'}</div></div>`).join("")}</div></div>`;
  };

  function reportTab(h) {
    const r = h.report;
    const finds = h.finds.length
      ? `<div class="panel warm gd-finds"><h2>Your finds <small>from the tapes you studied: what the film really shows, with the count</small></h2>${h.finds.map((f) => hintRow(f, f.sources[0])).join("")}</div>`
      : "";
    const line = (l) => `<div class="gd-line"><span>${l.id != null ? linkFirst(l.text, l.id) : esc(l.text)}</span>${l.sure ? `<small>${l.n} snap${l.n === 1 ? "" : "s"} · ${surePill(l.sure)}</small>` : ""}</div>`;
    const sections = (r.sections || [])
      .map((s) => `<div class="panel warm"><h2>${esc(s.title)} <small>${esc(s.unit)}</small></h2><div class="gd-lines">${s.lines.map(line).join("")}</div></div>`)
      .join("");
    const mine = h.out_mine.length ? `<div class="panel warm"><h2>Your injury report <small>${h.out_mine.length}</small></h2><div class="gd-lines">${h.out_mine.map((l) => `<div class="gd-line"><span>${linkFirst(l.text, l.id)}</span></div>`).join("")}</div></div>` : "";
    // Your two-deep's prep this week (update 2, TR43): the words, and the
    // ones your staff worries about.
    const pm = h.prep_mine;
    const prep = pm && typeof twWord === "function"
      ? `<div class="panel warm gd-prep"><h2>Your players' prep <small>the two-deep this week · <a class="link" data-go="training">Training</a></small></h2>
        <div class="gd-prepwords">${[5, 4, 3, 2, 1].map((w) => `<span>${twWord(w)} <b class="${w <= 2 && pm.words[w] ? "amber" : ""}">${pm.words[w]}</b></span>`).join("")}</div>
        ${pm.rows.length ? `<div class="gd-lines">${pm.rows.map((r) => `<div class="gd-line gd-prepline"><span>${playerLink(r.id, r.name)} <span class="muted">${esc(r.pos)} · ${esc(r.role)}</span> ${twWord(r.word)} ${twTrend(r.five)}${r.rust || r.says ? `<br><small class="${r.word <= 2 || r.rust ? "amber" : "muted"}">${r.rust ? `Rust ${esc(r.rust)}. ` : ""}${esc(r.says || "")}</small>` : ""}</span></div>`).join("")}</div>` : '<div class="sub">Everyone in the two-deep is prepared or sharp.</div>'}
        <div class="sub gd-prepnote">Poor prep shows only through the battles today: more busts and late reads, not a worse player.</div></div>`
      : "";
    return `<div class="gd-staff"><div><div class="st-label">Your staff's report on ${esc(h.opp.name)}</div>
        <div class="sub">${r.games ? `From ${r.games} game${r.games === 1 ? "" : "s"} of film, ${r.snaps} snaps tagged by ${esc(r.staff)}.${r.thin ? " Early in the season the report is thin: read every line as a small sample." : ""}` : `No film of ${esc(h.opp.name)} this season yet: they haven't played. The report fills in from their games, tagged by ${esc(r.staff)}.`}</div></div>
        <a class="link gd-side-link" data-act="gd-tab" data-t="Film room">Study their tapes yourself →</a></div>
      ${finds}${window.optionNext(h.option)}
      <div class="gd-report">${sections || ('<div class="panel warm">' + stEmpty("", "No film of them yet this season.", "The report fills in once they play.") + '</div>')}${mine}${prep}</div>`;
  }
  // A line whose subject is a player: his name (the text's start) links.
  function linkFirst(text, id) {
    const m = String(text).match(/^([^(:]+?)(\s*\(|:)/);
    if (!m || id == null) return esc(text);
    return playerLink(id, m[1]) + esc(String(text).slice(m[1].length));
  }

  function hintRow(f, src) {
    const key = `data-date="${src.date}" data-home="${src.home}" data-away="${src.away}" data-key="${esc(f.key)}"`;
    const btn = !f.plan
      ? `<span class="gd-eyes">For your eyes</span>`
      : f.added
        ? `<button class="st-btn small glass gd-in" data-act="gd-hint" data-add="0" ${key} title="Take it out of the plan">In the plan ✓</button>`
        : `<button class="st-btn small glass" data-act="gd-hint" data-add="1" ${key}>Add to plan</button>`;
    return `<div class="gd-hint ${f.added ? "added" : ""}"><div class="gd-hint-k"><span class="gd-kind">${esc(f.kind)}</span><small>${esc(f.unit)}</small></div>
      <div><b>${linkNamesIn(f.text, f.who)}</b><div class="gd-tip">${esc(f.tip)}</div><div class="gd-effect">${f.plan ? "In the plan: " : ""}${esc(f.effect)}</div></div>
      <div class="gd-hint-n"><b>${f.hit}/${f.of}</b><small>${f.tapes > 1 ? f.tapes + " tapes" : f.unit === "their kicking game" ? "kicks" : "snaps"}</small></div>${btn}</div>`;
  }

  function filmTab(h) {
    const f = h.film;
    const left = Math.max(0, f.budget - f.used);
    const hrs = (x) => one(x).replace(/\.0$/, "");
    const slots = Math.max(1, Math.floor(f.budget / f.per_tape + 1e-6));
    const done = Math.min(slots, Math.round(f.used / f.per_tape));
    const meter = `<div class="panel warm gd-time"><div><div class="st-label">Your film time this week</div><div class="gd-hours"><b>${hrs(left)}</b> hour${left === 1 ? "" : "s"} left of ${hrs(f.budget)}</div>
      <div class="sub">A tape takes about ${f.per_tape} hours to study properly. Each one studied gives its strongest few hints at once, the same whatever your staff's rating; a habit seen on several tapes becomes one stronger hint.</div></div>
      <div class="gd-slots" title="${done} of ${slots} tapes' worth studied">${Array.from({ length: slots }, (_, i) => `<i class="${i < done ? "on" : ""}"><span>${i < done ? "Studied" : `${f.per_tape} h`}</span></i>`).join("")}</div></div>`;
    const tapes = h.tapes.length
      ? h.tapes
          .map((t) => {
            const key = `data-date="${t.key.date}" data-home="${t.key.home}" data-away="${t.key.away}"`;
            const action = t.studied
              ? `<span class="gd-studied">Studied</span>`
              : left >= f.per_tape
                ? `<button class="st-btn small primary" data-act="gd-study" ${key}>Study · ${f.per_tape} h</button>`
                : `<button class="st-btn small glass" disabled title="Your film time this week is spent">No film time left</button>`;
            return `<div class="panel warm gd-tape ${t.studied ? "done" : ""}"><div class="gd-tape-head">
              <span class="gd-tape-date">${esc(t.date)}</span>
              <span class="gd-tape-vs"><span class="muted">${esc(t.home ? "vs" : "at")}</span>${mark(t.vs_ref, 22)}<a class="link name" ${teamGo(t.vs_ref)}>${esc(t.vs)}</a></span>
              <span class="gd-tape-score">${esc(t.score)}</span><span class="muted">${t.snaps} snaps</span>${action}</div>
              ${t.studied ? (t.hints.length ? t.hints.map((x) => hintRow(x, t.key)).join("") : stEmpty("", "Nothing on this tape stood out: no habit showed often enough to trust.")) : ""}</div>`;
          })
          .join("")
      : `<div class="panel warm">${stEmpty("", `No tape of ${esc(h.opp.name)} yet this season. Their games reach your film room as they play them.`)}</div>`;
    return `${meter}${tapes}`;
  }

  function pickSelect(name, cur, options, staffWords) {
    return stMenu(`data-act="gd-plan" data-k="${name}"`, [["staff", staffWords], ["none", "Nobody: play it straight"], ...options.map((o) => [o.id, `${o.name} (${o.pos})${o.seen ? ` · on tape ${o.seen} snap${o.seen === 1 ? "" : "s"}` : ""}`])], cur);
  }
  // What each answer to "how often two men on him" means.
  const BRACKET_WHEN = {
    Staff: "a pass here and there, most on third and long",
    Long: "every third or fourth down with 4 yards or more to go",
    Every: "he is covered twice all day, and somebody else is alone all day",
  };
  function triSeg(name, cur, words, block) {
    const v = cur == null ? "staff" : cur ? "yes" : "no";
    return stSwitch(block ? 'class="block"' : "", [["staff", "Staff decides"], ["yes", words[0]], ["no", words[1]]], v, { act: "gd-plan", k: name });
  }
  // The week's matchups against this opponent: whose corner to throw at,
  // the bracket, the spy, the kicks and the draws.
  // block: the week's plan draws it label over control, each switch the
  // column's width (gameplan.js, dpWeekTab).
  function matchupsForm(h, block) {
    const p = h.plan;
    const o = p.options;
    if (!mayOff(h) && !mayDef(h)) return `<p class="muted">The matchups are the head coach's and his coordinators'. Your job covers ${esc(h.job.covers)}.</p>`;
    return `<div class="gd-form">
          ${mayOff(h) ? `<label>Throw at their corner<small>your play caller looks his way first</small></label>${pickSelect("target_cb", p.target_cb, o.corners, "Staff decides")}` : ""}
          ${mayDef(h) ? `<label>Bracket their receiver<small>two men on him, someone short elsewhere</small></label>${pickSelect("bracket", p.bracket, o.receivers, "Staff decides")}` : ""}
          ${mayDef(h) && typeof p.bracket === "number" ? `<label>How often<small>${esc(BRACKET_WHEN[p.bracket_when])}</small></label>${stSwitch(block ? 'class="block"' : "", [["Staff", "As your staff would"], ["Long", "On third and long"], ["Every", "Every pass"]], p.bracket_when, { act: "gd-plan", k: "bracket_when" })}` : ""}
          ${mayDef(h) ? `<label>Spy their quarterback<small>a linebacker mirrors him instead of rushing or dropping</small></label>${triSeg("spy", p.spy, ["Spy him", "No spy"], block)}` : ""}
          ${!h.job ? `<label>Kick away from their returner<small>shorter, safer kicks: field position for the return</small></label>${triSeg("kick_away", p.kick_away, ["Kick away", "Kick deep to him"], block)}` : ""}
          ${mayOff(h) ? `<label>Draws and screens<small>more of them against edge rushers who win upfield</small></label>${triSeg("draws", p.draws, ["More of them", "As usual"], block)}` : ""}
        </div>
        <div class="sub">${p.hints ? `${p.hints} hint${p.hints === 1 ? "" : "s"} from your film study in the plan: your players key those habits from the snaps that show them. ` : ""}The plan holds whether you call the game or your staff does.</div>`;
  }
  function planTab(h) {
    const r = h.rules;
    const seg = (k, cur, opts) => stSwitch('class="block"', opts, cur, { act: "gd-rule", k });
    const fourth = { staff: "Your staff decides each one by its own lean and the game.", numbers: "Go for it whenever the model says going wins more often than punting or kicking.", aggressive: "Go for it unless kicking is clearly better (two points of win chance).", conservative: "Kick unless going is clearly better (four points of win chance)." };
    const two = { staff: "Your staff decides by its chart and its trust in the kicker.", chart: "Dick Vermeil's chart in the 4th quarter: go for two when the margin after the touchdown says so (down 2, 5, 9, 10, 13, 17 or 18; up 1, 4, 5, 12, 15 or 19).", kick: "Always kick the extra point." };
    return `<div class="grid2"><div class="panel warm"><h2>Matchups <small>the week's plan against ${esc(h.opp.name)}</small></h2>${matchupsForm(h)}</div>
      ${h.job ? `<div class="panel warm"><h2>The game rules</h2><p class="muted">4th downs, tries, tempo and timeouts are the head coach's rules.</p></div></div>` : `<div class="panel warm"><h2>Your game rules <small>they decide when no snap stops for you</small></h2>
        <div class="gd-form stack">
          <label>4th downs<small>${esc(fourth[r.fourth])}</small></label>${seg("fourth", r.fourth, [["staff", "Staff"], ["numbers", "The numbers"], ["aggressive", "Aggressive"], ["conservative", "Conservative"]])}
          <label>Two-point tries<small>${esc(two[r.two])}</small></label>${seg("two", r.two, [["staff", "Staff"], ["chart", "The chart"], ["kick", "Always kick"]])}
          <label>Tempo<small>${r.tempo === "hurry" ? "No-huddle: more snaps, less time for their defense to substitute and disguise." : r.tempo === "milk" ? "Use the play clock: fewer snaps, the game shorter." : "Huddle and snap as the play caller likes."}</small></label>${seg("tempo", r.tempo, [["normal", "Normal"], ["hurry", "No-huddle"], ["milk", "Milk the clock"]])}
          <label>Timeouts<small>${r.timeouts === "keep_two" ? "Keep two for the end of each half." : r.timeouts === "keep_one" ? "Keep one for the end of each half." : r.timeouts === "free" ? "Use them when the snap needs it." : "Your staff spends them as the game goes."}</small></label>${seg("timeouts", r.timeouts, [["staff", "Staff"], ["keep_two", "Keep two"], ["keep_one", "Keep one"], ["free", "Freely"]])}
          <label>Four-minute plan<small>${r.four === "run" ? "Ahead by one score late: run it out." : r.four === "attack" ? "Keep attacking with the lead." : "Your staff decides with the lead and the clock."}</small></label>${seg("four", r.four, [["staff", "Staff"], ["run", "Run it out"], ["attack", "Keep attacking"]])}
        </div>${r.changed ? `<div class="sub">Changed for this game only: the standing rules on the Playbook come back after it. <a class="link" data-act="gd-rulereset">Back to the standing rules</a></div>` : ""}</div></div>`}`;
  }

  function settingsPanel(s) {
    const seg = (k, cur, opts) => stSwitch("", opts, cur, { act: "gd-set", k });
    const sits = SIT.map(([k, t]) => `<label class="gd-check"><input type="checkbox" data-act="gd-sit" data-k="${k}" ${s.situations[k] ? "checked" : ""} ${s.stop !== "situations" ? "disabled" : ""}> ${t}</label>`).join("");
    return `<div class="panel warm"><h2>How you call it <small>change it between any two snaps</small></h2>
      <div class="gd-form">
        <label>Which snaps stop for you<small>${s.stop === "every" ? "Every snap stops: calling plays yourself is how you play and learn. After each one you see your call beside your play caller's." : s.stop === "off" ? "None: your staff calls the game with your plan and rules, and you watch." : "The situations you pick stop; any other snap you can take over with N."}</small></label>
        ${seg("stop", s.stop, [["situations", "Your situations"], ["every", "Every snap"], ["off", "None"]])}
        <label>Situations<small>with "Your situations"</small></label><div class="gd-checks">${sits}</div>
        <label>Time for a call<small>${s.clock === "realism" ? (s.radio === true ? "Realism: 25 seconds, the time between the play clock starting and the radio cutting out; then your play caller's call goes in." : s.radio === false ? "Realism: 25 seconds, the time to signal it in from the sideline (no helmet radios at this level); then your play caller's call goes in." : "Realism: 25 seconds, the time to get the call in; then your play caller's call goes in.") : "Learning: the game waits as long as you want."}</small></label>
        ${seg("clock", s.clock, [["realism", "Realism · 25 s"], ["learning", "Learning · no clock"]])}
      </div></div>`;
  }

  function callingPanel(c) {
    if (!c) return "";
    const row = (t, x) => `<tr><td class="l">${t}</td><td>${x.snaps}</td><td>${x.snaps ? sign(x.epa) : "–"}</td><td>${x.snaps ? `${x.success.toFixed(0)}%` : "–"}</td></tr>`;
    return `<div class="panel warm"><h2>Your play calling this season <small>${c.games} game${c.games === 1 ? "" : "s"} with your own calls</small></h2>
      ${stTable("", `<tr><th class="l">Snaps called by</th><th>Snaps</th><th>EPA a play</th><th>Success</th></tr>`, `${row("You", c.yours)}${row("Your staff", c.staff)}`)}
      <div class="sub">EPA counts for your team on both sides of the ball. A success is 40% of the distance on 1st down, 60% on 2nd and all of it on 3rd and 4th.</div></div>`;
  }

  // ---------- the game day screen's actions ----------
  async function gdDo(cmd, args) {
    try {
      await api(cmd, args);
      render($(".view") && $(".view").scrollTop);
    } catch (e) {
      toast(e.message);
    }
  }
  const tapeKey = (d) => ({ date: Number(d.date), home: Number(d.home), away: Number(d.away) });
  document.addEventListener("click", async (ev) => {
    const el = ev.target.closest("[data-act^='gd-'],[data-act^='lv-'],[data-act^='gp-'],[data-act='tk-word'],[data-act='tk-ball']");
    if (!el) return;
    const d = el.dataset;
    // Its control says it is busy while the game works on it (`acting`).
    await acting(el, ev, async () => {
      switch (d.act) {
        case "gd-tab": keep("gdtab", { t: "Report" }).t = d.t; render(); break;
        case "gd-study": await gdDo("gameday_study", tapeKey(d)); break;
        case "gd-hint": await gdDo("gameday_hint", { ...tapeKey(d), key: d.key, add: d.add === "1" }); break;
        case "gd-rule": await gdDo("gameday_rules", { [d.k]: d.v }); break;
        case "gd-rulereset": await gdDo("gameday_rules", { reset: true }); break;
        case "gd-set": await gdDo("gameday_settings", { [d.k]: d.v }); break;
        case "gd-plan": if (d.v) await gdDo("gameday_plan", { [d.k]: d.k === "bracket_when" ? d.v : d.v === "yes" ? true : d.v === "no" ? false : "staff" }); break;
        case "gd-kick": await kickoff(); break;
        case "gd-delegate": {
          const open = Number(d.unchecked || 0);
          const plan = open ? ` You haven't checked the whole plan: ${unchecked(open)} as your staff drew ${open === 1 ? "it" : "them"}.` : "";
          if (!(await sure("Hand the whole game to your staff?", `They coach it with your plan, your film study and your game rules.${plan} You see the result and the game page.`, "Hand it over"))) break;
          // Not cont(): at the kickoff stop Continue opens the live game for you to call.
          showBusy("Your staff coaches the game…");
          try {
            LV.state = await api("gameday_kickoff");
            LV.watch = null;
            LV.seen = LV.state.plays ? LV.state.plays.length : 0;
            LV.state = await api("live_staff");
            LV.fresh = true;
            hideBusy();
            go("live");
          } catch (e) { hideBusy(); toast(e.message); }
          break;
        }
        default: if (live[d.act]) await live[d.act](d, el, ev);
      }
    });
  });
  document.addEventListener("change", (ev) => {
    const d = ev.target.dataset;
    if (d.act === "gd-plan" && ev.target.tagName === "ST-MENU") {
      const v = ev.target.value;
      gdDo("gameday_plan", { [d.k]: v === "staff" || v === "none" ? v : Number(v) });
    }
    if (d.act === "gd-sit") {
      const all = {};
      document.querySelectorAll("[data-act=gd-sit]").forEach((x) => (all[x.dataset.k] = x.checked));
      gdDo("gameday_settings", { situations: all });
    }
    if (d.act === "lv-set") live.setStop(ev.target.value);
  });

  async function kickoff() {
    showBusy("Kickoff…");
    try {
      LV.state = await api("gameday_kickoff");
      LV.seen = 0;
      hideBusy();
      go("live");
    } catch (e) {
      hideBusy();
      toast(e.message);
    }
  }

  // ======================================================================
  // The live game.
  // ======================================================================
  // An assistant's part of the game (st.job; none for a head coach): his
  // side's snaps, his side's part of the plan, his own men.
  const mayOff = (x) => !x.job || x.job.offense;
  const mayDef = (x) => !x.job || x.job.defense;
  // The decisions no 25 seconds run on.
  const NO_CLOCK = ["halftime", "toss", "end_early", "overnight"];
  // The state of the screen: the last answer from the game, how many plays
  // the feed has shown, the sheet picker, the realism clock and watching.
  const LV = { state: null, seen: 0, sheet: null, timer: null, deadline: 0, watch: null, busy: false, fourth: null, two: null };

  screens.live = async () => {
    const st = LV.state && LV.state.status === "live" && LV.fresh ? LV.state : await api("live");
    LV.fresh = false;
    LV.state = st;
    if (st.status === "none") return `<div class="film"><div class="pad"><div class="h1">No game is being played</div><p class="sub">Your games are called from the game day screen on their morning.</p><div><button class="st-btn glass" data-go="gameday">Game day</button></div></div></div>`;
    lightBoth(st.home, st.away);
    const html = st.status === "final" ? finalScreen(st) : liveScreen(st);
    setTimeout(() => live.after(st), 0);
    return html;
  };

  function scoreboard(st) {
    const v = st.view;
    const p = st.pending;
    const side = (k) => {
      const t = k === 0 ? st.home : st.away;
      const to = v.timeouts[k];
      const poss = v.poss === k && st.status === "live" && !(p && ["toss", "halftime", "overnight"].includes(p.ask));
      return `<div class="lv-team ${k === st.mine ? "mine" : ""}">
        <a ${teamGo(t)} class="lv-name">${mark(t, 54)}<span><b>${esc(st.names[k])}</b><small>${[0, 1, 2].map((i) => `<i class="lv-to ${i < to ? "on" : ""}"></i>`).join("")}${v.challenges && (v.challenges[0] || v.challenges[1]) ? ` <span class="lv-chal" title="Challenges left">⚑${v.challenges[k]}</span>` : ""}</small></span></a>
        <span class="lv-pts">${v.score[k]}</span><span class="lv-ball ${poss ? "on" : ""}" title="${poss ? "Ball" : ""}">●</span></div>`;
    };
    const wpMine = v.wp_mine;
    const ask = p && p.ask;
    const where = rel(v.spot, v.ours).toUpperCase();
    const dd =
      st.status === "final" ? "Final" + (v.overtime ? " (OT)" : "")
      : ask === "toss" ? "Coin toss"
      : ask === "onside" ? "Kickoff"
      : ask === "halftime" ? "Halftime"
      : ask === "overnight" ? "Stopped by lightning"
      : ask === "pat" ? `Try · ${esc(where)}`
      : `${esc(v.dd)} · ${esc(where)}`;
    return `<div class="lv-board">
      ${side(1)}
      <div class="lv-mid"><div class="lv-clock"><b>${esc(v.q)}</b> <span>${esc(v.clock)}</span></div><div class="lv-dd">${dd}</div>
        <div class="lv-wp" title="Your win chance: the model's, from the score, the ball and the time left"><span>${esc(st.names[st.mine])}</span><div class="lv-wpbar"><i style="width:${(100 * wpMine).toFixed(1)}%"></i></div><b>${pct(wpMine)}</b></div>
      </div>
      ${side(0)}</div>
      <div class="lv-wpline">${wpChart(st.wp, st.mine === 0, { h: 56, halves: [], span: liveSpan(st) })}</div>`;
  }

  // The field: the home team's end zone on the left all game, the ball,
  // the line to gain and the drive so far.
  function fieldStrip(st) {
    const v = st.view;
    const ask = st.pending && st.pending.ask;
    const showBall = st.status === "live" && !["toss", "onside", "halftime", "overnight"].includes(ask);
    const W = 1000, H = 64, ez = 70, fy = (W - 2 * ez) / 100;
    const fx = (x) => ez + fy * (v.poss === 0 ? x : 100 - x);
    const ball = fx(v.x);
    const gain = v.to_goal <= v.togo + 0.01 ? null : fx(Math.min(100, v.x + v.togo));
    // The drive: from its first snap to the ball.
    const plays = st.plays || [];
    let start = null;
    for (let i = plays.length - 1; i >= 0; i--) {
      const q = plays[i];
      if (q.off !== st.names[v.poss] || q.kind === "Kickoff" || q.kind === "ExtraPoint" || q.kind === "TwoPoint" || q.kind === "Punt") break;
      if (q.dd) start = q.x;
    }
    const lines = [];
    for (let y = 10; y < 100; y += 10) lines.push(`<line x1="${ez + fy * y}" x2="${ez + fy * y}" y1="6" y2="${H - 6}" class="lv-yl"/><text x="${ez + fy * y}" y="${H - 9}" class="lv-num">${y <= 50 ? y : 100 - y}</text>`);
    const [hc] = colorsOf(st.home), [ac] = colorsOf(st.away);
    const drive = start != null && showBall ? `<rect x="${Math.min(fx(start), ball)}" y="14" width="${Math.abs(ball - fx(start))}" height="${H - 28}" class="lv-drive"/>` : "";
    return `<svg class="lv-field" viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" aria-label="The field">
      <rect x="0" y="0" width="${ez}" height="${H}" fill="${hc}" opacity=".55"/><rect x="${W - ez}" y="0" width="${ez}" height="${H}" fill="${ac}" opacity=".55"/>
      <text x="${ez / 2}" y="${H / 2 + 4}" class="lv-ez">${esc(initials(st.names[0]))}</text><text x="${W - ez / 2}" y="${H / 2 + 4}" class="lv-ez">${esc(initials(st.names[1]))}</text>
      ${lines.join("")}${drive}
      ${showBall ? `<line x1="${ball}" x2="${ball}" y1="0" y2="${H}" class="lv-los"/>${gain != null && ask !== "pat" ? `<line x1="${gain}" x2="${gain}" y1="0" y2="${H}" class="lv-gain"/>` : ""}<circle cx="${ball}" cy="${H / 2}" r="6" class="lv-pball"/>` : ""}
    </svg>`;
  }

  function feedRow(p, st, fresh, delay) {
    const yours = p.yours && ((p.ours && p.yours & 1) || (!p.ours && p.yours & 2));
    const cls = [p.key ? "key" : "", p.td ? "td" : "", p.turnover ? "to" : "", p.ours ? "ours" : "theirs", fresh ? "fresh" : ""].join(" ");
    const extra = [
      p.read ? `<div class="lv-cmp">${linkNames(p.read, p.who)}</div>` : "",
      p.officiating ? `<div class="lv-ref">${esc(p.officiating)}</div>` : "",
      p.crowd ? `<div class="lv-crowd">${rich(p.crowd)}</div>` : "",
      ...(p.injuries || []).map((i) => `<div class="lv-hurt">${esc(i)}</div>`),
      yours && p.staff_call ? `<div class="lv-cmp">Your call: ${esc(p.ours ? p.call : p.defense)}${p.off_sheet ? " (off the sheet)" : ""} · your staff's: ${esc(p.staff_call)}</div>` : "",
      !yours && st.view && p.ours && p.call ? `<div class="lv-cmp">${esc(p.call)}${p.why ? " · " + esc(p.why) : ""}</div>` : "",
    ].join("");
    return `<li class="${cls}" style="${delay ? `animation-delay:${delay}ms` : ""}"><span class="lv-fq">${esc(p.q)} ${esc(p.clock)}</span>
      <div><div class="lv-ftext">${p.dd ? `<span class="lv-fdd">${esc(rel(p.dd, p.ours))}</span> ` : ""}${linkNames(p.text, p.who)}${yours ? ' <span class="lv-yours">Your call</span>' : ""}</div>${extra}</div>
      <span class="lv-fe ${p.epa > 0 ? "up" : p.epa < 0 ? "down" : ""}" title="Expected points added for ${esc(p.off)}">${p.kind === "Kickoff" || p.kind === "ExtraPoint" ? "" : sign(p.epa, 1)}</span></li>`;
  }

  function feed(st) {
    const plays = st.plays || [];
    const fresh = Math.max(0, plays.length - LV.seen);
    const logs = {};
    for (const l of st.log || []) (logs[l.n] ??= []).push(l);
    const rows = [];
    // Newest first; the snaps since your last look rise in one by one.
    for (let i = plays.length - 1; i >= Math.max(0, plays.length - 60); i--) {
      const p = plays[i];
      const isNew = i >= plays.length - fresh;
      const order = isNew ? i - (plays.length - fresh) : 0;
      // A line's number is the play it came after.
      for (const l of logs[p.n] || []) rows.push(`<li class="log"><span></span><div>${esc(l.text)}</div><span></span></li>`);
      rows.push(feedRow(p, st, isNew, isNew ? Math.min(order, 12) * 110 : 0));
    }
    // Before the kickoff: the toss, a held start.
    if (plays.length <= 60) for (const l of (logs[0] || []).slice().reverse()) rows.push(`<li class="log"><span></span><div>${esc(l.text)}</div><span></span></li>`);
    return `<ul class="lv-feed">${rows.join("")}</ul>`;
  }

  function teamLine(st) {
    const t = st.totals;
    const r = (k, f) => `<tr><td class="l">${k}</td><td>${f(t[1])}</td><td>${f(t[0])}</td></tr>`;
    return `${stTable('class="lv-totals"', `<tr><th class="l"></th><th>${esc(initials(st.names[1]))}</th><th>${esc(initials(st.names[0]))}</th></tr>`, `
      ${r("Yards", (x) => x.yards)}${r("Pass", (x) => x.pass)}${r("Rush", (x) => x.rush)}${r("1st downs", (x) => x.first_downs)}${r("3rd downs", (x) => x.third)}${r("Turnovers", (x) => x.turnovers)}${r("Sacks", (x) => x.sacks)}${r("Penalties", (x) => x.penalties)}${r("Possession", (x) => x.top)}`)}`;
  }

  // ---------- the decision panel ----------
  // What an order on an option tells the quarterback (lane OP3).
  const ORDER_SAYS = {
    give: "The ball goes to the back whatever the end does",
    keep: "He pulls it and runs whatever the end does, and never pitches",
    pitch: "He gets it to the pitch man as soon as the pitch is there",
  };
  function callCard(c, i, kind) {
    const today = c.today ? `<small class="lv-today">${c.today.n} today, ${c.today.yds.toFixed(1)} yds a play</small>` : "";
    const key = i < 9 ? `<kbd>${i + 1}</kbd>` : "";
    if (kind === "off") {
      // An option: he reads it, or you order the give, the keep or the pitch.
      const orders = (c.orders || []).length
        ? `<div class="lv-orders" role="group" aria-label="${esc(`Order it: ${c.play}`)}"><small>He reads it, or you order:</small>${c.orders.map((o) => `<button class="st-btn small glass" data-act="lv-call" data-i="${i}" data-order="${o}" title="${ORDER_SAYS[o]}">${upper(o)}</button>`).join("")}</div>`
        : "";
      const f = c.first;
      const pick = LV.looks && LV.looks[i] != null ? LV.looks[i] : f ? f.now : "";
      const named = f && (f.men || []).find((m) => `ours ${m.id}` === pick);
      const at = f && f.corners.find((x) => `theirs ${x.id}` === pick);
      const line = f ? window.lookOrder(f, pick !== f.now && named ? named.order : null) : "";
      const by = f && f.named && pick === f.now && f.named.by !== "you" ? ` (${f.named.by})` : "";
      const why = [line && `${line}${by}`, at && `First at whoever ${at.name} covers`].filter(Boolean).map((t) => `<small class="lv-first">${esc(t)}</small>`).join("");
      const looks = f && f.reads
        ? `<div class="lv-orders"><small>First look:</small>${stMenu(`class="small" data-act="lv-look" data-i="${i}" aria-label="${esc(`First look on ${c.play}`)}"`, window.lookItems(f), pick || "drawn")}</div>${[f.owed, f.price].filter(Boolean).map((t) => `<div class="lv-orders"><small>${esc(t)}</small></div>`).join("")}`
        : "";
      const under = orders || looks;
      return `${under ? '<div class="lv-callw">' : ""}<button class="lv-call ${c.staff ? "staff" : ""}" data-act="lv-call" data-i="${i}">${key}<span><b>${esc(c.play)}</b><small>${esc(c.look)} · ${esc(c.family)}</small>${c.staff && c.why ? `<em>${esc(c.why)}</em>` : ""}${why}${today}</span>${c.staff ? '<span class="lv-tag">Staff\'s call</span>' : ""}</button>${under ? `${orders}${looks}</div>` : ""}`;
    }
    return `<button class="lv-call ${c.staff ? "staff" : ""}" data-act="lv-def" data-i="${i}">${key}<span><b>${esc(c.coverage)}, ${esc(c.pressure)}</b><small>${esc(c.personnel)} · ${esc(c.front)} front${c.stunt && c.stunt !== "none" ? " · " + esc(c.stunt) : ""}${c.spy ? " · QB spy" : ""}${c.disguise ? " · disguised" : ""}</small>${today}</span>${c.staff ? '<span class="lv-tag">Staff\'s call</span>' : ""}</button>`;
  }

  // The passer who just went down, and what most callers do next.
  function rattledHtml(r) {
    if (!r) return "";
    return `<div class="lv-advice" ${r.tip ? `title="${esc(r.tip)}"` : ""}><b>Rattled:</b> ${esc(r.text)}${r.hint ? ` ${esc(r.hint)}` : ""}</div>`;
  }

  function decision(st) {
    const p = st.pending;
    const v = p.view;
    const mine = st.mine;
    const advice = `${rattledHtml(p.rattled)}${(p.advice || []).map((a) => `<div class="lv-advice">${esc(a)}</div>`).join("")}`;
    const ruling = p.ruling ? `<div class="lv-ruling">${esc(p.ruling)}</div>` : "";
    const clock = st.settings.clock === "realism" && !NO_CLOCK.includes(p.ask) && !LV.watch ? `<div class="lv-timer"><b id="lv-secs">25</b><div class="st-bar"><i id="lv-tbar" style="width:100%"></i></div></div>` : "";
    let head = "", body = "", foot = "";
    const sideline = () => {
      const them = st.their_players || [];
      const opts = (pos) => them.filter((x) => pos.includes(x.pos)).map((x) => [x.id, `${x.name} (${x.pos})${x.today ? ` · ${x.today} today` : ""}`]);
      const ours = v.poss === mine;
      const off = mayOff(st), def = mayDef(st);
      if (!off && !def) return lineupPanel(st);
      return `<details class="lv-side"><summary>Sideline <small>timeouts ${v.timeouts[mine]} · tempo ${esc(v.tempo)}${st.job ? "" : " · a word to a coordinator"}</small></summary><div class="lv-side-body">
        <div class="lv-row">${st.job ? "" : `<button class="st-btn small glass" data-act="lv-timeout" ${v.timeouts[mine] ? "" : "disabled"}><kbd>T</kbd> Timeout</button>`}
        ${ours && off ? stSwitch('aria-label="Tempo"', [["normal", "Normal"], ["hurry", "No-huddle"], ["milk", "Milk the clock"]], v.tempo, { act: "lv-tempo" }) : ""}</div>
        <div class="gd-form small">
          ${off ? `<label>Throw at</label>${stMenu('data-act="lv-word" data-k="target_cb"', [["", st.job ? "As the plan has it" : "Your coordinator's choice"], ["none", "Nobody in particular"], ...opts(["CB"])])}` : ""}
          ${def ? `<label>Bracket</label>${stMenu('data-act="lv-word" data-k="bracket"', [["", st.job ? "As the plan has it" : "Your coordinator's choice"], ["none", "Nobody"], ...opts(["WR", "TE"])])}` : ""}
          ${def ? `<label>Their QB</label>${stSwitch('aria-label="Their QB"', [[1, "Spy him"], [0, "No spy"]], null, { act: "lv-wordb", k: "spy" })}` : ""}
          ${!st.job ? `<label>Kicking</label>${stSwitch('aria-label="Kicking"', [[1, "Away from the returner"], [0, "Kick deep"]], null, { act: "lv-wordb", k: "kick_away" })}` : ""}
          ${off ? `<label>Their rush</label>${stSwitch('aria-label="Their rush"', [[1, "Draws and screens"], [0, "As usual"]], null, { act: "lv-wordb", k: "draws" })}` : ""}
        </div></div></details>${lineupPanel(st)}`;
    };
    if (p.ask === "toss") {
      head = `<div class="lv-ask"><span class="st-label">The coin toss</span><h2>${v.overtime ? "Overtime: you won the toss" : "You won the toss"}</h2></div>`;
      body = `<div class="lv-choices">${p.toss.map((k, i) => `<button class="lv-choice ${p.staff_toss === k ? "staff" : ""}" data-act="lv-toss" data-v="${k}"><kbd>${i + 1}</kbd><b>${TOSS_WORDS[k] || k}</b>${p.staff_toss === k ? "<small>Your staff's choice</small>" : ""}</button>`).join("")}</div>
        <div class="lv-advice">${esc(st.weather.text)}. ${esc(st.weather.kicking.join(" · "))}.${(p.advice || []).map((x) => " " + esc(x)).join("")}</div>`;
    } else if (p.ask === "halftime") {
      return halftimePanel(st);
    } else if (p.ask === "overnight") {
      return overnightPanel(st);
    } else if (p.ask === "end_early") {
      const [us, them] = [v.score[mine], v.score[1 - mine]];
      const say = us > them ? "They're ready to go home and take the loss." : "They would take the win tonight.";
      const end = !!p.staff_end;
      const word = !end ? "Your staff would play it out: there's time to come back." : us > them ? "Your staff would end it: the lead is safe." : "Your staff would end it: this one is out of reach.";
      head = `<div class="lv-ask"><span class="st-label">Lightning · too late to go on tonight · ${us}-${them}</span><h2>End it here?</h2></div>`;
      body = `<div class="lv-advice">${say} ${word}</div>
        <div class="lv-choices"><button class="lv-choice ${end ? "staff" : ""}" data-act="lv-early" data-v="1"><kbd>1</kbd><b>End it here</b><small>The score stands</small></button><button class="lv-choice ${end ? "" : "staff"}" data-act="lv-early" data-v="0"><kbd>2</kbd><b>Finish it another day</b><small>From this play, with this score</small></button></div>`;
    } else if (p.ask === "challenge") {
      head = `<div class="lv-ask"><span class="st-label">Replay</span><h2>Challenge the call?</h2></div>`;
      body = `${ruling}<div class="lv-advice">${p.staff_challenge ? "Your replay assistant upstairs: “Throw it.”" : "Your replay assistant upstairs: “Don't. It stands.”"} A lost challenge costs a timeout. You have ${v.challenges ? v.challenges[mine] : 0} left.</div>
        <div class="lv-choices"><button class="lv-choice ${p.staff_challenge ? "staff" : ""}" data-act="lv-chal" data-v="1"><kbd>1</kbd><b>Throw the flag</b></button><button class="lv-choice ${!p.staff_challenge ? "staff" : ""}" data-act="lv-chal" data-v="0"><kbd>2</kbd><b>Let it go</b></button></div>`;
    } else if (p.ask === "onside") {
      head = `<div class="lv-ask"><span class="st-label">Kickoff</span><h2>Onside or deep?</h2></div>`;
      body = `${advice}<div class="lv-choices"><button class="lv-choice ${!p.staff_onside ? "staff" : ""}" data-act="lv-onside" data-v="0"><kbd>1</kbd><b>Kick deep</b>${!p.staff_onside ? "<small>Your staff's choice</small>" : ""}</button><button class="lv-choice ${p.staff_onside ? "staff" : ""}" data-act="lv-onside" data-v="1"><kbd>2</kbd><b>Onside kick</b>${p.staff_onside ? "<small>Your staff's choice</small>" : ""}</button></div>`;
    } else if (p.ask === "pat") {
      const two = LV.two;
      // Their foul on the touchdown: on the try, or on what comes after it.
      const f = p.td_foul;
      const onTry = f && (LV.onTry == null ? f.staff_try : LV.onTry);
      // A flag on the try itself: it is played again, a kick or for two from
      // the new spot, or the point of a good kick stays.
      const t = p.try_foul;
      const from = (y) => (onTry || t ? `<small>from the ${y}-yard line</small>` : "");
      const foul = f ? `<div class="lv-advice">Flag on the touchdown: <b>${esc(f.text)}</b>. ${f.later === "series" ? `Move their overtime series back ${f.yards} yards, or take it on the try, half the distance closer.` : `Take the ${f.yards} yards on the kickoff, or on the try, half the distance closer.`} Your staff would take it on ${f.staff_try ? "the try" : f.later === "series" ? "their series" : "the kickoff"}.</div>
        <div class="lv-row">${stSwitch('aria-label="Where to take the foul"', [[0, f.later === "series" ? "On their series" : "On the kickoff"], [1, "On the try"]], onTry ? 1 : 0, { act: "lv-tdfoul" })}</div>` : "";
      const kept = t && t.good && (t.carry ? `the ${t.carry.yards} yards go on ${t.carry.on === "series" ? "their overtime series" : "the kickoff"}` : "their foul is declined");
      const flag = !t ? "" : `<div class="lv-advice">${t.good ? `The kick was good, with a flag on them: <b>${esc(t.text)}</b>. Keep the point and ${kept}, or take it off the board and go for two from closer.` : `Flag on ${t.theirs ? "them" : "you"}: <b>${esc(t.text)}</b>. The try is played again, a kick or for two.`}</div>`;
      head = `<div class="lv-ask"><span class="st-label">${t ? "Flag on the try" : "After the touchdown"} · ${v.score[mine]}-${v.score[1 - mine]}</span><h2>${t && t.good ? "Keep the point or go for two?" : "Kick or go for two?"}</h2></div>`;
      body = `${advice}${foul}${flag}<div class="lv-choices"><button class="lv-choice ${!p.staff_two ? "staff" : ""}" data-act="lv-pat" data-v="0"><kbd>K</kbd><b>${t && t.good ? "Keep the point" : "Kick the extra point"}</b>${t && t.good ? "" : from((t || f || {}).kick_from)}${!p.staff_two ? "<small>Your staff's choice</small>" : ""}</button><button class="lv-choice ${p.staff_two ? "staff" : ""} ${two ? "on" : ""}" data-act="lv-pat" data-v="1"><kbd>G</kbd><b>Go for two</b>${from((t || f || {}).two_from)}${p.staff_two ? "<small>Your staff's choice</small>" : ""}</button></div>
        ${two ? `<div class="lv-calls">${p.offense.map((c, i) => callCard(c, i, "off")).join("")}<button class="lv-call sheet" data-act="lv-sheet"><kbd>F</kbd><span><b>The full sheet…</b><small>any formation and play</small></span></button></div>` : ""}`;
    } else if (p.ask === "defense") {
      head = `<div class="lv-ask"><span class="st-label">${esc(v.q)} ${esc(v.clock)} · your defense</span><h2>${esc(v.dd)} <small>at ${esc(rel(v.spot, false))}</small></h2>${p.their_personnel ? `<div class="lv-pers">They sent on <b>${esc(p.their_personnel)}</b> personnel</div>` : ""}</div>`;
      body = `${advice}${mayDef(st) ? `<div class="lv-calls">${p.defense.map((c, i) => callCard(c, i, "def")).join("")}<button class="lv-call sheet" data-act="lv-sheet"><kbd>F</kbd><span><b>The full sheet…</b><small>any package, coverage, pressure and front</small></span></button></div>` : ""}`;
      foot = sideline();
    } else {
      // Your offense's snap, and 4th downs.
      // The kick or the try on 4th down is the head coach's: a coordinator
      // is asked for a play once he goes for it.
      // After a fair catch the next snap may be a free kick at the posts.
      // With no time left it is that kick or the end of the half.
      const free = !st.job && !!p.free_kick;
      const last = free && !p.offense.length;
      const fourth = !st.job && (v.down === 4 || p.staff_fourth || free);
      const staffF = p.staff_fourth || "go";
      const choose = LV.fourth || (p.staff_fourth ? null : "go");
      head = `<div class="lv-ask"><span class="st-label">${esc(v.q)} ${esc(v.clock)} · your offense</span><h2>${esc(v.dd)} <small>at ${esc(rel(v.spot, true))}</small></h2></div>`;
      let fourthRow = "";
      if (fourth) {
        const w = p.fourth_wp;
        const opt = (k, key, t, extra) => `<button class="lv-choice ${staffF === k ? "staff" : ""} ${choose === k ? "on" : ""}" data-act="lv-fourth" data-v="${k}"><kbd>${key}</kbd><b>${t}</b>${extra}${staffF === k ? "<small>Your staff's call</small>" : ""}</button>`;
        fourthRow = `<div class="lv-choices">${opt("go", "G", last ? "Let the half end" : free ? "Run a play" : "Go for it", w ? `<span class="lv-wpn">${pct(w[0])}</span>` : "")}${free || p.no_punt ? "" : opt("punt", "P", "Punt", w ? `<span class="lv-wpn">${pct(w[1])}</span>` : "")}${p.fg_make != null ? opt("fg", "K", free ? "Free kick after the fair catch" : "Field goal", `<span class="lv-wpn">${w && w[2] ? pct(w[2]) : ""}</span><small>make about ${pct(p.fg_make)}</small>`) : ""}</div>`;
      }
      const showCalls = !fourth || choose === "go";
      body = `${advice}${fourthRow}${showCalls && p.offense.length && mayOff(st) ? `<div class="lv-calls">${p.offense.map((c, i) => callCard(c, i, "off")).join("")}<button class="lv-call sheet" data-act="lv-sheet"><kbd>F</kbd><span><b>The full sheet…</b><small>any formation and play; off the week's sheet it's less practiced</small></span></button></div>` : ""}
        ${fourth && choose && (choose !== "go" || last) ? `<div class="lv-row"><button class="st-btn primary" data-act="lv-fourth-go">${choose === "punt" ? "Send the punt team" : choose === "go" ? "Head for the locker room" : "Send the kicking team"} <kbd>↵</kbd></button></div>` : ""}`;
      foot = sideline();
    }
    const word = typeof tkWordCard === "function" ? tkWordCard(st) + tkBallCard(st) : "";
    return `<div class="panel warm lv-decide">${clock}${word}${lineupOffers(st)}${officialCard(st)}${head}${ruling && p.ask !== "challenge" ? ruling : ""}${body}
      <div class="lv-row lv-keys"><button class="st-btn small glass" data-act="lv-staff" title="Your staff's call on this snap"><kbd>↵</kbd> Go with the staff</button>
      <button class="st-btn small glass" data-act="lv-watch" title="Your staff calls the snaps and you watch, stepping in at any one"><kbd>W</kbd> Watch</button>
      <button class="st-btn small glass" data-act="lv-sim" title="Your staff coaches the rest of the game at once"><kbd>E</kbd> Staff to the end</button></div>${foot}</div>`;
  }

  // Lightning stopped it for the night: the rest waits for its own day.
  function overnightPanel(st) {
    const v = st.pending.view;
    const at = `${esc(v.q)} ${esc(v.clock)} · ${v.score[st.mine]}-${v.score[1 - st.mine]}`;
    if (st.asleep) {
      return `<div class="panel warm lv-decide"><div class="lv-ask"><span class="st-label">${at}</span><h2>Stopped by lightning</h2></div>
        <div class="lv-advice">It's too late to go on tonight. The rest is played another day, from this play and with this score. Your schedule shows the day once tonight is over.</div>
        <div class="lv-row"><button class="st-btn primary" data-act="lv-leave">Continue <kbd>↵</kbd></button></div></div>`;
    }
    return `<div class="panel warm lv-decide"><div class="lv-ask"><span class="st-label">${at}${st.begun ? ` · begun ${esc(st.begun)}` : ""}</span><h2>Play the rest</h2></div>
      <div class="lv-advice">${esc(st.weather.text)}. Both teams are back, with the score and the clock as they stood.</div>
      <div class="lv-row"><button class="st-btn primary" data-act="lv-resume">Back on the field <kbd>↵</kbd></button>
      <button class="st-btn small glass" data-act="lv-sim" title="Your staff coaches the rest of the game at once"><kbd>E</kbd> Staff to the end</button></div></div>`;
  }

  // The change your staff wants (`lineup.offers`): yours to make or turn
  // down. Go with the staff and they make it; call the snap and he stays.
  function lineupOffers(st) {
    const L = st.lineup;
    if (!L || !L.offers.length) return "";
    const half = st.pending.ask === "halftime";
    return L.offers.map((o) => `<div class="lv-offer"><span class="st-label">Your staff wants a change</span>
      <div class="lv-offer-t">${playerLink(o.out, o.name)} <small>${esc(o.pos)}${o.today ? " · " + esc(o.today) : ""}</small></div>
      <div class="sub">${esc(o.text)} ${half ? "Start the second half without an answer and he stays in." : "Go with the staff and they make it. Call the snap yourself and he stays in."}</div>
      <div class="lv-row"><button class="st-btn small primary" data-act="lv-offer-yes" data-id="${o.out}">Make the change</button><button class="st-btn small glass" data-act="lv-offer-no" data-id="${o.out}">Keep him in</button></div></div>`).join("");
  }

  // Who comes out, who goes in, for how long and why.
  const LINE_GROUPS = [["QB"], ["RB", "TE", "WR"], ["OT", "IOL"], ["EDGE", "DT", "LB"], ["CB", "S"], ["K", "P"]];
  function lineupPanel(st) {
    const L = st.lineup;
    if (!L) return "";
    const ln = LV.line || (LV.line = { span: "game", why: "bench" });
    const up = L.men.filter((m) => m.up);
    const row = (m) => [m.id, `${m.name} (${m.pos}) · ${m.wind}${m.today ? " · " + m.today : ""}`];
    const def = st.pending.ask === "defense";
    const isDef = (m) => ["EDGE", "DT", "LB", "CB", "S"].includes(m.pos);
    const starters = up.filter((m) => m.starter);
    // The unit on the field first.
    const outs = [...starters.filter((m) => isDef(m) === def), ...starters.filter((m) => isDef(m) !== def)];
    const out = outs.find((m) => m.id === Number(ln.out));
    const group = out ? LINE_GROUPS.find((g) => g.includes(out.pos)) || [out.pos] : [];
    const near = up.filter((m) => out && m.id !== out.id && !m.starter && group.includes(m.pos)).sort((a, b) => (b.pos === out.pos) - (a.pos === out.pos));
    const inn = near.find((m) => m.id === Number(ln.in));
    const sitting = L.sitting.map((s) => `<div class="lv-row lv-sit"><span>${playerLink(s.id, s.name)} <small>${esc(s.pos)}${s.for ? " · " + esc(s.for) + " is in for him" : ""} · ${esc(s.long)} · ${esc(s.wind)}</small></span><button class="st-btn small glass" data-act="lv-back" data-id="${s.id}">Put him back in</button></div>`).join("");
    const note = !out ? "" : ln.why === "bench"
      ? `<div class="sub">${out.earned ? "The room has seen why." : "He hasn't done much wrong today: he and the men at his position will wonder why."}</div>` : "";
    return `<details class="lv-side" data-k="line" ${LV.lineOpen ? "open" : ""}><summary>Lineup <small>${L.sitting.length ? L.sitting.length + " sitting · " : ""}bench a man, rest him or bring one in</small></summary><div class="lv-side-body">${sitting}
      <div class="gd-form small">
        <label>Comes out</label>${stMenu('data-act="lv-line" data-k="out"', [["", "Pick a starter"], ...outs.map(row)], out ? out.id : "")}
        ${out ? `<label>Goes in</label>${stMenu('data-act="lv-line" data-k="in"', [["", "The next man up"], ...near.map(row)], inn ? inn.id : "")}
        <label>For</label>${stSwitch('aria-label="For how long"', [["series", "A series"], ["game", "The rest of the game"]], ln.span, { act: "lv-lineb", k: "span" })}
        <label>Why</label>${stSwitch('aria-label="Why"', [["bench", "Bench him"], ["rest", "A rest"], ["look", "Snaps for the other man"]], ln.why, { act: "lv-lineb", k: "why" })}` : ""}
      </div>${note}${out ? `<div class="lv-row"><button class="st-btn small primary" data-act="lv-swap">Make the change</button></div>` : ""}</div></details>`;
  }

  // The official (live talks v3, lane N5d): the last flag or close call
  // against you, and what you take to him. Arguing earns a warning, then a
  // flag on your sideline.
  function officialCard(st) {
    const o = st.official;
    if (!o) return "";
    const chips = o.options.map((c) => `<button class="st-btn small glass" data-act="lv-official" data-how="${esc(c.how)}">${esc(c.label)}</button>`).join("");
    const box = typeof aiSayBox === "function" ? aiSayBox(o, "official:" + o.play, { echo: true, preset: { cmd: "official_talk", args: {}, limit: 400 }, words: { ph: "Type what you'd say to the official." } }) : "";
    return `<details class="tk-card"><summary><span class="st-label">The official</span> <small>${esc(o.called)}${o.warned ? " · you've been warned" : ""}</small></summary>
      <div class="lv-row">${chips}</div>${box}</details>`;
  }

  function halftimePanel(st) {
    const h = st.halftime;
    const unit = (u, who) => `<div class="lv-half-u"><div class="st-label">${who}</div><div class="lv-half-n"><b>${u.yards}</b><small>${u.yards === 1 ? "yard" : "yards"} on ${u.plays} play${u.plays === 1 ? "" : "s"}</small></div>
      <div class="sub">Runs ${u.run.n} at ${u.run.ypc.toFixed(1)} a carry (${sign(u.run.epa)} EPA) · dropbacks ${u.pass.n} (${sign(u.pass.epa)} EPA, ${u.pass.sacks} sacked) · success ${u.success.toFixed(0)}%</div></div>`;
    const adj = (h.adjust || [])
      .map((a, i) => `<label class="lv-adj"><input type="checkbox" class="lv-adj-on" data-i="${i}" checked><span><b>${esc(a.who)}</b>${esc(a.text)}</span></label>`)
      .join("");
    return `<div class="panel warm lv-decide lv-half"><div class="lv-ask"><span class="st-label">Halftime · ${esc(st.names[1])} ${h.score[1]}, ${esc(st.names[0])} ${h.score[0]}</span><h2>The locker room</h2></div>
      <div class="grid2">${unit(h.us, "Your offense")}${unit(h.them, "Their offense")}</div>
      ${h.works.length ? `<div><div class="st-label">What works</div>${h.works.map((x) => `<div class="lv-advice">${esc(upper(x))}</div>`).join("")}</div>` : ""}
      ${h.fails.length ? `<div><div class="st-label">What doesn't</div>${h.fails.map((x) => `<div class="lv-advice">${esc(upper(x))}</div>`).join("")}</div>` : ""}
      ${adj ? `<div><div class="st-label">Your coordinators' adjustments</div>${adj}</div>` : `<div class="lv-advice">Your coordinators want no change: the plan holds.</div>`}
      ${h.hurt.length ? `<div><div class="st-label">The trainers</div>${h.hurt.map((x) => `<div class="lv-hurt">${esc(x)}</div>`).join("")}</div>` : ""}
      ${lineupOffers(st)}${lineupPanel(st)}
      ${typeof tkHalfBlock === "function" ? tkHalfBlock(st) : ""}
      <div class="lv-row"><button class="st-btn primary" data-act="lv-half">Start the second half <kbd>↵</kbd></button></div></div>`;
  }

  // The card of the call on the full sheet: who the passer looks at, asked of
  // the game each time the call changes.
  async function askCard() {
    const s = LV.sheet;
    if (!s || !LV.state || LV.state.pending.ask === "defense") return;
    const t = (LV.cardAsk = (LV.cardAsk || 0) + 1);
    const card = await api("live_card", { custom: s }).catch(() => null);
    if (t !== LV.cardAsk || LV.sheet !== s) return;
    LV.card = card;
    render($(".view").scrollTop);
  }

  function sheetPanel(st) {
    const sh = st.sheet;
    const p = st.pending;
    const s = LV.sheet;
    const sel = (k, list, label) => `<label>${label}</label>${stMenu(`data-act="lv-sheetv" data-k="${k}"`, list.map((x) => { const v = typeof x === "string" ? x : x.name; return [v, upper(v)]; }), (v) => s[k] === v)}`;
    if (p.ask === "defense") {
      return `<div class="overlay lv-sheet-o"><div class="box lv-sheet"><b>Your defensive call</b>
        <div class="gd-form small">${sel("personnel", sh.def_personnel, "Package")}${sel("coverage", sh.coverages, "Coverage")}${sel("pressure", sh.pressures, "Pressure")}${sel("front", sh.fronts, "Front")}${sel("stunt", sh.stunts, "Stunt")}
        <label>Disguise</label>${stMenu('data-act="lv-sheetv" data-k="disguise"', [["", "Show it"], ["1", "Disguise it"]], s.disguise ? "1" : "")}
        <label>QB spy</label>${stMenu('data-act="lv-sheetv" data-k="spy"', [["", "No"], ["1", "Yes"]], s.spy ? "1" : "")}</div>
        <div class="ask-actions"><button class="st-btn glass" data-act="lv-sheet-x">Cancel</button><button class="st-btn primary" data-act="lv-sheet-go">Call it</button></div></div></div>`;
    }
    const orders = s.kind === "run" && window.optionOrders(sh.options, s.play);
    const plays = s.kind === "run" ? sh.runs : s.kind === "rpo" ? sh.rpos : sh.passes;
    return `<div class="overlay lv-sheet-o"><div class="box lv-sheet"><b>Your call from the full sheet</b><small class="sub">A play off the week's sheet is less practiced: a few more busts.</small>
      <div class="gd-form small">${sel("personnel", sh.personnel, "Personnel")}${sel("backfield", sh.backfield, "Backfield")}${sel("set", sh.set, "Set")}${sel("motion", sh.motion, "Motion")}
      <label>Strength</label>${stMenu('data-act="lv-sheetv" data-k="strength"', [["left", "Left"], ["right", "Right"]], s.strength)}
      <label>Kind</label>${stMenu('data-act="lv-sheetv" data-k="kind"', [["pass", "Pass"], ["run", "Run"], ["rpo", "RPO"]], s.kind)}
      ${sel("play", plays, "Play")}
      ${orders ? `<label>The read</label>${stMenu('data-act="lv-sheetv" data-k="order"', orders, s.order || "")}` : ""}
      ${LV.card && LV.card.reads ? `<label>First look</label>${stMenu('data-act="lv-sheetv" data-k="look"', window.lookItems(LV.card), s.look || LV.card.now || "drawn")}` : ""}
      ${s.kind === "rpo" ? sel("run", sh.runs, "The run") : ""}
      ${s.kind !== "pass" && !(s.kind === "rpo" && s.play === "RPO bubble") ? `<label>Direction</label>${stMenu('data-act="lv-sheetv" data-k="dir"', [["left", "Left"], ["right", "Right"]], s.dir)}` : ""}</div>
      ${LV.card && LV.card.order.length ? `<small class="lv-first">${esc(window.lookOrder(LV.card))}</small>${[LV.card.owed, LV.card.price].filter(Boolean).map((t) => `<small class="sub">${esc(t)}</small>`).join("")}` : ""}
      <div class="ask-actions"><button class="st-btn glass" data-act="lv-sheet-x">Cancel</button><button class="st-btn primary" data-act="lv-sheet-go">Call it</button></div></div></div>`;
  }

  // The home crowd (people topic 9): its signs, and its latest roar or
  // groan; every line also rides on its play in the feed.
  function standsPanel(st, last) {
    const signs = st.signs || [];
    const crowd = (st.crowd || []).slice(0, last ? 1 : 2);
    if (!signs.length && !crowd.length) return "";
    return `<div class="panel warm lv-stands"><h2>The stands <small>${esc(st.names[0])}'s home crowd</small></h2>${crowd.map((c) => `<div class="lv-crowd big">${rich(c)}</div>`).join("")}${signs.length ? `<div class="lv-signs">${signs.map((x) => `<span class="lv-sign">${esc(x)}</span>`).join("")}</div>` : ""}</div>`;
  }

  function liveScreen(st) {
    const p = st.pending;
    const watching = LV.watch ? `<div class="lv-watching"><span class="st-pill live">Watching</span> Your staff calls it at ${LV.watch.pace === "every" ? "every-snap" : "key-play"} pace. <a class="link" data-act="lv-pace">${LV.watch.pace === "every" ? "Key plays only" : "Every snap"}</a> · <button class="st-btn small primary" data-act="lv-stepin">Step in <kbd>Esc</kbd></button></div>` : "";
    const stop = st.settings.stop;
    const opts = stMenu('class="small" data-act="lv-set" aria-label="Which snaps stop for you"', [["situations", "Your situations stop"], ["every", "Every snap stops"], ["off", "No snap stops"]], stop);
    return `<div class="st-room lv-room"><i></i><i></i><i></i>${scoreboard(st)}${fieldStrip(st)}</div>
      <div class="pad lv-pad">
        <div class="lv-bar"><span class="st-label">${esc(st.date)} · ${esc(st.weather.text)}</span><span class="lv-bar-r">${opts}
          ${mayOff(st) || mayDef(st) ? `<button class="st-btn small glass" data-act="lv-take" title="${st.job ? `The next snap of ${esc(st.job.covers)} stops for you whatever the situation` : "The next snap stops for you whatever the situation"}" aria-pressed="${st.take_next}"><kbd>N</kbd> ${st.take_next ? "Next snap is yours" : "Take the next snap"}</button>` : ""}</span></div>
        ${st.job ? `<p class="sub">Your job covers ${esc(st.job.covers)}: ${mayOff(st) || mayDef(st) ? "its snaps and a word with your men wait for you" : "a word with your men waits for you"}. The rest is the head coach's.</p>` : ""}
        ${watching}
        <div class="lv-grid">${p ? decision(st) : ""}
          <div class="lv-right"><div class="panel warm"><h2>The game <small>newest first · names link</small></h2>${feed(st)}</div>${standsPanel(st, false)}${teamLine(st)}</div></div>
      </div>${LV.sheet ? sheetPanel(st) : ""}`;
  }

  function finalScreen(st) {
    const a = st.after;
    const mine = st.mine;
    const v = st.view;
    const word = st.void ? "No contest" : a.tied ? "A tie" : a.won ? "A win" : "A loss";
    const row = (t, x) => `<tr><td class="l">${t}</td><td>${x.snaps}</td><td>${x.snaps ? sign(x.epa) : "–"}</td><td>${x.snaps ? `${x.success.toFixed(0)}%` : "–"}</td></tr>`;
    const kp = a.key_plays.map((p) => `<li class="${p.td ? "td" : ""} ${p.turnover ? "to" : ""}"><span class="lv-fq">${esc(p.q)} ${esc(p.clock)}</span><div><div class="lv-ftext">${linkNames(p.text, p.who)}</div><div class="lv-cmp">${esc(p.call || "")}${p.why ? " · " + esc(p.why) : ""}</div></div><span class="lv-fe ${(p.team === mine) === (p.swing * (mine === 0 ? 1 : -1) > 0) ? "up" : "down"}">${sign(100 * Math.abs(p.swing) * ((mine === 0 ? 1 : -1) * Math.sign(p.swing)), 0)}%</span></li>`).join("");
    const balls = a.stars.map((s) => `<div class="lv-star ${s.side === mine ? "mine" : ""}">${playerLink(s.id, s.name)} <small>${esc(s.pos || "")} · ${esc(s.team)}</small><div class="sub">${esc(s.line)}</div></div>`).join("");
    const off = a.officials;
    // What finishing the day skips (lane T5): the podium first, each with
    // what happens instead and its cost; a row opens it.
    const tonight = a.tonight && a.tonight.length ? `<div class="panel warm"><h2>Before the day ends <small>${a.tonight.length === 1 ? "it waits for you tonight, and finishing the day skips it" : "they wait for you tonight, and finishing the day skips them"}</small></h2>${needsHtml(a.tonight, 6)}</div>` : "";
    return `<div class="st-room lv-room"><i></i><i></i><i></i>${scoreboard(st)}</div>
      <div class="pad lv-pad">
        <div class="lv-final"><div><div class="st-label">Final · ${esc(st.date)}</div><div class="h1">${word}, ${v.score[mine]}-${v.score[1 - mine]}</div></div>
          <button class="st-btn primary" data-act="lv-finish" title="The rest of the night plays; you stop at 8 AM tomorrow on the morning after">Finish the day: the morning after <kbd>↵</kbd></button></div>
        <div class="grid2"><div class="panel warm"><h2>The plays that decided it <small>by the swing in your win chance</small></h2><ul class="lv-feed">${kp}</ul></div>
          <div style="display:grid;gap:18px;align-content:start">
            ${tonight}
            <div class="panel warm"><h2>Your calls and your staff's <small>this game</small></h2>${stTable("", `<tr><th class="l">Called by</th><th>Snaps</th><th>EPA a play</th><th>Success</th></tr>`, `${row("You", a.calls.yours)}${row("Your staff", a.calls.staff)}`)}${a.calls.off_sheet ? `<div class="sub">${a.calls.off_sheet} of your calls ${a.calls.off_sheet === 1 ? "was" : "were"} off the week's sheet.</div>` : ""}</div>
            ${planBack(a.plan_back)}
            <div class="panel warm"><h2>Game balls</h2>${balls || stEmpty("", "Nobody stood out.")}</div>
            ${a.hurt.length ? `<div class="panel warm"><h2>The trainers <small>scans tomorrow</small></h2>${a.hurt.map((x) => `<div class="lv-hurt">${esc(x)}</div>`).join("")}</div>` : ""}
            ${a.taken ? `<div class="panel warm"><h2>Your quarterback</h2><div class="sub">${playerLink(a.taken.id, a.taken.name)}: ${esc(a.taken.text)}</div></div>` : ""}
            <div class="panel warm"><h2>The officials</h2><div class="sub">${off.close ? `${off.close} close call${off.close === 1 ? "" : "s"}: ${off.wrong} wrong on the field, ${off.fixed} fixed by replay.` : "No close calls."}</div></div>
            ${standsPanel(st, true)}
          </div></div></div>`;
  }

  // ---------- the live screen's actions ----------
  async function send(input, opts = {}) {
    if (LV.busy) return;
    LV.busy = true;
    clearTimer();
    // Where you take their foul on your touchdown goes with the try.
    if (input.kind === "pat" && LV.onTry != null) input = { ...input, on_try: LV.onTry };
    try {
      LV.seen = (LV.state && LV.state.plays ? LV.state.plays.length : 0);
      const st = await api("live_answer", input);
      LV.state = st;
      LV.fresh = true;
      LV.fourth = null;
      LV.two = null;
      LV.onTry = null;
      if (!opts.keepSheet) LV.sheet = null;
      LV.looks = {};
      if (input.kind !== "lineup") LV.line = LV.lineOpen = null;
      LV.busy = false;
      if (S.route.screen === "live") render();
      else go("live");
      return true;
    } catch (e) {
      LV.busy = false;
      toast(e.message);
      return false;
    }
  }
  // A word to a coordinator changes nothing on the board, so say it went in.
  const wordSent = (ok, what) => { if (ok) toast(`Your word is passed to your coordinator: ${what}.`); };
  function clearTimer() {
    if (LV.timer) clearInterval(LV.timer);
    LV.timer = null;
    LV.hold = (LV.hold || 0) + 1;
  }
  const live = {
    // After the screen is drawn: the realism clock, watching, focus.
    after(st) {
      clearTimer();
      if (S.route.screen !== "live") return;
      LV.seen = st.plays ? st.plays.length : 0;
      if (st.status !== "live" || !st.pending) return;
      // Nothing left to watch tonight, or the rest is about to begin.
      if (LV.watch && st.pending.ask === "overnight") return void live.stepIn();
      if (LV.watch) {
        const last = st.plays[st.plays.length - 1];
        const wait = LV.watch.pace === "every" ? 900 : last && last.key ? 1700 : 160;
        const step = () => LV.watch && S.route.screen === "live" && send({ kind: "staff", stop: "every" });
        // The 2D view (lane 13) shows the snap first, then the next one goes.
        const hold = window.AFMViews && window.AFMViews.liveHold ? window.AFMViews.liveHold(LV.watch.pace, !!(last && last.key)) : null;
        if (hold) {
          const tok = (LV.hold = (LV.hold || 0) + 1);
          hold.then(() => tok === LV.hold && (LV.timer = setTimeout(step, 350)));
          return;
        }
        LV.timer = setTimeout(step, wait);
        return;
      }
      if (st.settings.clock === "realism" && !NO_CLOCK.includes(st.pending.ask)) {
        // The 25 seconds run for one call: a redraw of the same call (the play sheet, a toggle) doesn't restart them.
        const callKey = `${(st.plays || []).length}:${st.pending.ask}`;
        if (LV.deadlineKey !== callKey || !LV.deadline) { LV.deadlineKey = callKey; LV.deadline = Date.now() + 25000; }
        LV.timer = setInterval(() => {
          const left = Math.max(0, LV.deadline - Date.now());
          const s = $("#lv-secs"), b = $("#lv-tbar");
          if (s) s.textContent = Math.ceil(left / 1000);
          if (b) b.style.width = `${(100 * left) / 25000}%`;
          if (left <= 0) {
            clearTimer();
            toast(st.settings.radio === true ? "The radio cut out: your play caller's call went in." : st.settings.radio === false ? "Time to signal it in ran out: your play caller's call went in." : "Time to get the call in ran out: your play caller's call went in.");
            send({ kind: "staff" });
          }
        }, 200);
      }
    },
    "lv-call": (d) => {
      const p = LV.state.pending;
      const look = LV.looks && LV.looks[d.i] != null ? { look: LV.looks[d.i] } : {};
      const order = { ...(d.order ? { order: d.order } : {}), ...look };
      if (p.ask === "pat") return send({ kind: "pat", two: true, option: Number(d.i), ...order });
      return send({ kind: "call", option: Number(d.i), ...order, ...(p.view.down === 4 || p.staff_fourth ? { fourth: "go" } : {}) });
    },
    "lv-early": (d) => send({ kind: "end_early", end: d.v === "1" }),
    "lv-resume": () => send({ kind: "resume" }),
    "lv-leave": () => cont(),
    "lv-def": (d) => send({ kind: "defense", option: Number(d.i) }),
    "lv-staff": () => {
      const p = LV.state && LV.state.pending;
      if (!p) return;
      if (p.ask === "halftime") return live["lv-half"]();
      if (p.ask === "overnight") return LV.state.asleep ? live["lv-leave"]() : live["lv-resume"]();
      // Going for it against your staff's kick: his play call stands.
      if (LV.fourth === "go" && p.staff_fourth) return send({ kind: "call", fourth: "go" });
      if (LV.fourth) return send({ kind: "call", fourth: LV.fourth });
      return send({ kind: "staff" });
    },
    "lv-fourth": (d) => {
      const p = LV.state.pending;
      if (d.v !== "go" && d.v === LV.fourth) return send({ kind: "call", fourth: d.v });
      LV.fourth = d.v;
      // Going when your staff planned to: his call stands as the first card.
      if (d.v === "go" && !p.offense.length) return send({ kind: "call", fourth: "go" });
      render($(".view").scrollTop);
    },
    "lv-fourth-go": () => LV.fourth && send({ kind: "call", fourth: LV.fourth }),
    "lv-pat": (d) => {
      if (d.v === "0") return send({ kind: "pat", two: false });
      if (LV.two) return send({ kind: "pat", two: true, option: 0 });
      LV.two = true;
      render($(".view").scrollTop);
    },
    "lv-tdfoul": (d) => {
      LV.onTry = d.v === "1";
      render($(".view").scrollTop);
    },
    "lv-onside": (d) => send({ kind: "onside", onside: d.v === "1" }),
    "lv-toss": (d) => send({ kind: "toss", choice: d.v }),
    "lv-chal": (d) => send({ kind: "challenge", throw: d.v === "1" }),
    "lv-official": async (d) => {
      try {
        const st = await api("official_talk", { how: d.how });
        LV.state = st;
        LV.fresh = true;
        render($(".view").scrollTop);
        if (st.text) toast(st.text);
      } catch (e) { toast(e.message); }
    },
    "lv-timeout": () => send({ kind: "timeout" }),
    "lv-tempo": (d) => send({ kind: "tempo", tempo: d.v }),
    "lv-wordb": async (d) => wordSent(await send({ kind: "plan", [d.k]: d.v === "1" }), d.k === "spy" ? (d.v === "1" ? "spy their QB" : "no spy") : d.k === "kick_away" ? (d.v === "1" ? "kick away from the returner" : "kick deep") : d.v === "1" ? "draws and screens" : "their rush as usual"),
    // Your lineup: your staff's change, a man put back, your own change.
    "lv-offer-yes": (d) => {
      const o = LV.state.lineup.offers.find((x) => x.out === Number(d.id));
      if (o) return send({ kind: "lineup", do: "swap", out: o.out, in: o.in, span: o.span, why: o.why });
    },
    "lv-offer-no": (d) => send({ kind: "lineup", do: "keep", id: Number(d.id) }),
    "lv-back": (d) => send({ kind: "lineup", do: "back", id: Number(d.id) }),
    "lv-lineb": (d) => { LV.line[d.k] = d.v; LV.lineOpen = true; render($(".view").scrollTop); },
    "lv-swap": async () => {
      const ln = { ...LV.line };
      LV.line = null;
      LV.lineOpen = true;
      if (await send({ kind: "lineup", do: "swap", out: Number(ln.out), in: ln.in ? Number(ln.in) : null, span: ln.span, why: ln.why })) toast("The change is made.");
      else LV.line = ln;
    },
    // A word on the sideline to a player after his mistake (lane 14, D6).
    "tk-word": (d) => {
      const w = (LV.state.words || []).find((x) => x.id === Number(d.id));
      const o = w && w.options[Number(d.i)];
      if (o) return send({ kind: "word", id: w.id, move: o.pick.move, tone: o.pick.tone });
    },
    // A man who needs the ball (personality step 4).
    "tk-ball": (d) => send({ kind: "ball", id: Number(d.id), how: d.how }),
    "lv-half": () => {
      const st = LV.state;
      const input = { kind: "halftime" };
      document.querySelectorAll(".lv-adj-on").forEach((x) => {
        if (!x.checked) return;
        const a = st.halftime.adjust[Number(x.dataset.i)];
        Object.assign(input, a.change || {});
      });
      return send(input);
    },
    "lv-take": async () => {
      try { LV.state = await api("live_take"); LV.fresh = true; render($(".view").scrollTop); toast("The next snap stops for you."); } catch (e) { toast(e.message); }
    },
    "lv-watch": () => {
      LV.watch = { pace: keep("lvpace", { p: "key" }).p, stop: LV.state.settings.stop };
      return send({ kind: "staff", stop: "every" });
    },
    "lv-pace": () => {
      const k = keep("lvpace", { p: "key" });
      k.p = k.p === "every" ? "key" : "every";
      if (LV.watch) LV.watch.pace = k.p;
      render($(".view").scrollTop);
    },
    "lv-stepin": () => live.stepIn(),
    async stepIn() {
      if (!LV.watch) return;
      const stop = LV.watch.stop;
      LV.watch = null;
      clearTimer();
      try { await api("gameday_settings", { stop }); LV.state = await api("live"); LV.fresh = true; render($(".view").scrollTop); } catch (e) { toast(e.message); }
    },
    "lv-sim": async () => {
      if (!(await sure("Hand the rest of the game to your staff?", "They call every snap from here with your plan and rules. You'll see the final.", "Hand it over"))) return;
      LV.watch = null;
      clearTimer();
      showBusy("Your staff coaches the rest of the game…");
      try { LV.seen = LV.state.plays.length; LV.state = await api("live_staff"); LV.fresh = true; hideBusy(); render(); } catch (e) { hideBusy(); toast(e.message); }
    },
    async setStop(v) {
      try { await api("gameday_settings", { stop: v }); LV.state = await api("live"); LV.fresh = true; render($(".view").scrollTop); } catch (e) { toast(e.message); }
    },
    "lv-sheet": () => {
      const p = LV.state.pending;
      const sh = LV.state.sheet;
      LV.sheet = p.ask === "defense"
        ? { personnel: "Nickel", coverage: sh.coverages[4] || sh.coverages[0], pressure: sh.pressures[0], front: sh.fronts[0], stunt: sh.stunts[0], disguise: false, spy: false }
        : { personnel: "11", backfield: "shotgun", set: "doubles", motion: "none", strength: "left", kind: "pass", play: sh.passes[0].name, run: sh.runs[0], dir: "left" };
      LV.card = null;
      askCard();
      render($(".view").scrollTop);
    },
    "lv-sheet-x": () => { LV.sheet = null; render($(".view").scrollTop); },
    "lv-sheet-go": () => {
      const p = LV.state.pending;
      const s = { ...LV.sheet };
      if (p.ask === "defense") return send({ kind: "defense", custom: { ...s, disguise: !!s.disguise, spy: !!s.spy } });
      if (p.ask === "pat") return send({ kind: "pat", two: true, custom: s });
      return send({ kind: "call", custom: s, ...(p.view.down === 4 || p.staff_fourth ? { fourth: "go" } : {}) });
    },
    "lv-finish": async () => {
      // It names what the rest of the day skips first, when anything is
      // left tonight (the big-actions confirm, lane T5).
      try {
        const r = await api("finish_day", {}, { busy: "The rest of the day plays…" });
        S.status = r.status;
        hideBusy();
        LV.state = null;
        // The morning after, at 8 AM (sanity check J22).
        if (r.after) go("gameday", { tab: AFTER });
        else if (r.game) go("game", { index: r.game.index });
        else go("home");
      } catch (e) { hideBusy(); toast(e.message); }
    },
  };
  document.addEventListener("change", (ev) => {
    const d = ev.target.dataset;
    if (d.act === "lv-sheetv" && LV.sheet) {
      LV.sheet[d.k] = ev.target.value === "1" ? true : ev.target.value === "" && (d.k === "disguise" || d.k === "spy") ? false : ev.target.value;
      if (d.k === "kind") {
        const sh = LV.state.sheet;
        LV.sheet.play = ev.target.value === "run" ? sh.runs[0] : ev.target.value === "rpo" ? sh.rpos[0].name : sh.passes[0].name;
      }
      // The option needs its men: picking the play brings its group on, and
      // a group without them takes the play off (lane OP3).
      if (["kind", "play", "personnel"].includes(d.k)) {
        const sheet = LV.state.sheet;
        if (LV.sheet.kind === "run") Object.assign(LV.sheet, optionFit(sheet.options, sheet.runs, LV.sheet, d.k === "personnel"));
        LV.sheet.order = "";
        LV.sheet.look = "";
        render($(".view").scrollTop);
      }
      askCard();
    }
    if (d.act === "lv-look") {
      LV.looks = { ...LV.looks, [d.i]: ev.target.value };
      render($(".view").scrollTop);
    }
    if (d.act === "lv-line") {
      LV.line = { ...LV.line, [d.k]: ev.target.value, ...(d.k === "out" ? { in: "" } : {}) };
      LV.lineOpen = true;
      render($(".view").scrollTop);
    }
    if (d.act === "lv-word" && ev.target.value) {
      const v = ev.target.value;
      const label = ev.target.options[ev.target.selectedIndex].textContent;
      send({ kind: "plan", [d.k]: v === "none" ? "none" : Number(v) }).then((ok) => wordSent(ok, (d.k === "target_cb" ? "throw at " : "bracket ") + label));
    }
  });

  // Keys on the live screen: they never reach the global Continue.
  document.addEventListener(
    "keydown",
    (ev) => {
      if (S.route.screen !== "live" || !LV.state) return;
      const typing = ev.target.closest && ev.target.closest("input, textarea, st-menu, [contenteditable]");
      if (typing || ev.metaKey || ev.ctrlKey || ev.altKey || document.querySelector(".overlay:not(.lv-sheet-o)")) return;
      const st = LV.state;
      const p = st.pending;
      const k = ev.key.toLowerCase();
      const act = (fn) => { ev.preventDefault(); ev.stopPropagation(); fn(); };
      // A button the person has tabbed to answers Enter and Space itself (they ran "Go with the staff" instead).
      if ((k === " " || k === "enter") && ev.target.closest && ev.target.closest("button, a[href], summary, [role=button], [role=tab]")) return;
      if (k === " ") return act(() => {});
      if (k === "escape") return act(() => (LV.sheet ? live["lv-sheet-x"]() : live.stepIn()));
      if (st.status === "final") { if (k === "enter") act(() => live["lv-finish"]()); return; }
      if (!p || LV.busy) return;
      if (LV.sheet) { if (k === "enter") act(() => live["lv-sheet-go"]()); return; }
      if (k === "enter") {
        if (p.ask === "halftime") return act(() => live["lv-half"]());
        return act(() => live["lv-staff"]());
      }
      if (p.ask === "overnight" && (st.asleep || k !== "e")) return;
      if (k === "w") return act(() => live["lv-watch"]());
      if (k === "e") return act(() => live["lv-sim"]());
      if (k === "n" && (mayOff(st) || mayDef(st))) return act(() => live["lv-take"]());
      if (k === "t" && !st.job && ["snap", "defense"].includes(p.ask)) return act(() => live["lv-timeout"]());
      if (k === "f" && ["snap", "defense", "pat"].includes(p.ask) && (p.ask === "defense" ? mayDef(st) : mayOff(st))) return act(() => live["lv-sheet"]());
      if (!st.job && p.ask === "snap" && (p.view.down === 4 || p.staff_fourth || p.free_kick)) {
        const m = { g: "go", p: "punt", k: "fg" }[k];
        if (m && (m !== "fg" || p.fg_make != null) && !(m === "punt" && (p.free_kick || p.no_punt))) return act(() => live["lv-fourth"]({ v: m }));
      }
      if (p.ask === "pat" && (k === "k" || k === "g")) return act(() => live["lv-pat"]({ v: k === "g" ? "1" : "0" }));
      const n = Number(k);
      if (n >= 1 && n <= 9) {
        const i = n - 1;
        if (p.ask === "toss" && p.toss[i]) return act(() => send({ kind: "toss", choice: p.toss[i] }));
        if (p.ask === "challenge" && i < 2) return act(() => send({ kind: "challenge", throw: i === 0 }));
        if (p.ask === "end_early" && i < 2) return act(() => live["lv-early"]({ v: i === 0 ? "1" : "0" }));
        if (p.ask === "onside" && i < 2) return act(() => send({ kind: "onside", onside: i === 1 }));
        if (p.ask === "defense" && mayDef(st) && p.defense[i]) return act(() => live["lv-def"]({ i }));
        if (mayOff(st) && (p.ask === "snap" || (p.ask === "pat" && LV.two)) && p.offense[i]) return act(() => live["lv-call"]({ i }));
      }
    },
    true,
  );

  // ======================================================================
  // The game page (screens topic 10).
  // ======================================================================
  // Tabs other lanes add (the Watch tab): name -> async (game, args) => html.
  window.gamePageTabs = window.gamePageTabs || {};
  // The fans (people topic 9): the town after the game, and the home crowd
  // play by play with its signs, drawn as the tab opens.
  window.gamePageTabs.Fans = async (g) => {
    const f = await api("fans_game", { index: g.index });
    const town = f.town.length
      ? `<div class="fn-voices">${f.town.map((v) => `<div class="fn-voice"><p>${rich(v.text)}</p><div class="fn-who">${esc(v.who)}${v.place ? `, ${esc(v.place)}` : ""}</div></div>`).join("")}</div>`
      : stEmpty("", "The town had nothing to say.");
    const signs = f.signs.length ? `<div class="lv-signs">${f.signs.map((x) => `<span class="lv-sign">${esc(x)}</span>`).join("")}</div>` : "";
    const crowd = f.crowd.length
      ? `<ul class="lv-feed">${f.crowd.map((c) => `<li><span class="lv-fq">${esc(c.q || "")} ${esc(c.clock || "")}</span><div>${c.play ? `<div class="lv-ftext">${linkNames(c.play, c.who)}</div>` : ""}<div class="lv-crowd">${rich(c.text)}</div></div><span></span></li>`).join("")}</ul>`
      : stEmpty("", "A quiet crowd.");
    return `<div class="grid2"><div class="panel warm"><h2>Around town <small>${esc(f.team.name)}'s fans after the game · going in ${esc(f.mood_before.toLowerCase())}, now ${esc(f.mood_after.toLowerCase())}</small></h2>${town}</div>
      <div class="panel warm"><h2>The stands <small>${esc(f.crowd_team.name)}'s home crowd · its signs, then the plays that moved it</small></h2>${signs}${crowd}</div></div>`;
  };
  const GP_TABS = ["Key plays", "Box score", "Advanced", "Drive chart", "Play by play", "Snaps", "Charts", "Officials"];

  screens.game = async (a) => {
    const g = await api("game_page", { index: a.index });
    lightBoth(g.home, g.away);
    // Lanes may put their tabs first (window.gamePageFirst); the first tab
    // is the default.
    const first = (window.gamePageFirst || []).filter((t) => window.gamePageTabs[t]);
    const extra = Object.keys(window.gamePageTabs).filter((t) => !first.includes(t));
    const tabs = [...first, ...GP_TABS, ...extra];
    const tab = keep("gptab", { t: tabs[0] });
    // A link's tab opens the page on it once; later clicks on the tab bar are the person's (they were undone on every redraw).
    if (a.tab) { tab.t = a.tab; a.tab = null; }
    if (!tabs.includes(tab.t)) tab.t = tabs[0];
    const [h, w] = g.sides;
    const mineHome = g.mine !== 1;
    const marks = g.key_plays.filter((p) => Math.abs(p.swing) >= 0.08).map((p) => ({ n: p.n, wp: p.wp_home + p.swing, good: (p.swing > 0) === mineHome, title: `${p.q} ${p.clock}: ${p.text}` }));
    const qs = (g.quarters || []).map((q, i) => `<th>${i < 4 ? "Q" + (i + 1) : "OT"}</th>`).join("");
    const qline = (k) => (g.quarters || []).map((q) => `<td>${q[k]}</td>`).join("");
    const won = (k) => g.sides[k].score > g.sides[1 - k].score;
    const half = (() => { const p = g.snaps.find((x) => x.q === "Q3"); return p ? [p.n] : []; })();
    const sideTeam = (k) => (k === 0 ? g.home : g.away);
    const hero = `<div class="st-room gp-room"><i></i><i></i><i></i><div class="gp-hero">
      <div class="st-label">${esc(g.date)} · ${esc(g.level)}${g.overtime ? " · overtime" : ""}${g.mine != null ? " · your game" : ""}</div>${g.name || g.place ? `<div class="gp-named">${[g.name, g.place].filter(Boolean).map(esc).join(" · ")}</div>` : ""}
      <div class="gp-score">
        <a class="gp-team ${won(1) ? "won" : ""}" ${teamGo(g.away)}>${mark(g.away, 60)}<b>${esc(w.name)}</b></a><span class="gp-pts ${won(1) ? "won" : ""}">${w.score}</span>
        <span class="gp-at">${g.neutral ? "vs" : "at"}</span>
        <span class="gp-pts ${won(0) ? "won" : ""}">${h.score}</span><a class="gp-team ${won(0) ? "won" : ""}" ${teamGo(g.home)}><b>${esc(h.name)}</b>${mark(g.home, 60)}</a>
      </div>
      ${g.line && (g.line.words || g.line.crowd) ? `<div class="gp-line">${g.line.words ? `<span><span class="st-label">The line</span> ${esc(g.line.words)}${g.line.against ? ` · <b>${esc(g.line.against)}</b>` : ""}</span>` : ""}${g.line.crowd ? `<span><span class="st-label">Crowd</span> ${numText(g.line.crowd)}</span>` : ""}</div>` : ""}
      <div class="gp-under">${stTable('class="gp-qs"', `<tr><th class="l"></th>${qs}<th>T</th></tr>`, `<tr><td class="l">${esc(w.name)}</td>${qline(1)}<td><b>${w.score}</b></td></tr><tr><td class="l">${esc(h.name)}</td>${qline(0)}<td><b>${h.score}</b></td></tr>`)}
        ${(window.gamePageOwnWp || []).includes(tab.t) ? "" : `<div class="gp-wpbox"><div class="st-label">${esc(g.mine != null ? sideTeam(g.mine).name : h.name)} win chance · the big swings marked</div>${wpChart(g.wp, mineHome, { h: 110, marks, halves: half })}</div>`}</div>
      ${g.stars.length ? `<div class="gp-stars"><span class="st-label">Game balls</span>${g.stars.slice(0, 4).map((s) => `<span>${playerLink(s.id, s.name)} <small>${esc(s.pos || "")} · ${esc(s.line)}</small></span>`).join("")}</div>` : ""}
    </div></div>`;
    let body;
    if (window.gamePageTabs[tab.t]) body = await window.gamePageTabs[tab.t](g, a);
    else body = gp[tab.t](g, a);
    const go = goLine([
      ["Your schedule", 'data-go="schedule"'],
      ["Standings", 'data-go="standings"'],
      ["Game pages", 'data-go="games"'],
      ["Next game", 'data-go="gameday"'],
      [g.mine === 0 ? g.away.name : g.home.name, teamGo(g.mine === 0 ? g.away : g.home)],
    ]);
    return `${hero}<div class="pad gp-pad">${go}${stTabs("", tabs, tab.t, (t) => `data-act="gp-tab" data-t="${t}"`)}${body}</div>`;
  };

  const yoursOn = (p, mine) => mine != null && p.yours && ((p.team === mine && p.yours & 1) || (p.team !== mine && p.yours & 2));
  function playRows(list, g, opts = {}) {
    let lastQ = null;
    return list
      .map((p) => {
        const sep = opts.quarters && p.q !== lastQ ? `<tr class="group"><td colspan="7">${p.q === "OT" ? "Overtime" : "Quarter " + p.q.slice(1)} · ${esc(g.sides[1].name)} ${p.score[1]}, ${esc(g.sides[0].name)} ${p.score[0]}</td></tr>` : "";
        lastQ = p.q;
        const you = yoursOn(p, g.mine);
        const ofs = p.officiating ? `<div class="gp-ref">${esc(p.officiating.note)}${p.officiating.reviewed ? (p.officiating.overturned ? " · overturned on review" : " · stood after review") : ""}</div>` : "";
        return `${sep}<tr id="gp-p${p.n}" class="${p.td ? "td" : ""} ${p.turnover ? "to" : ""}"><td class="l q"><a class="vw-pbp" data-vwgo="${p.n}" title="Watch this snap" aria-label="Watch this snap">▶</a>${esc(p.q)} ${esc(p.clock)}</td><td class="l q"><span class="gp-off" style="--c:${colorsOf(p.team === 0 ? g.home : g.away)[0]}"></span>${esc(initials(p.off))}</td><td class="l q">${esc(p.dd)}</td>
          <td class="l wrap gp-text">${linkNames(p.text, p.who)}${you ? ' <span class="lv-yours">Your call</span>' : ""}${ofs}</td>
          <td class="l wrap gp-why">${p.call ? `<b>${esc(p.call)}</b>` : ""}${p.defense ? `<span>vs ${esc(p.defense)}</span>` : ""}${p.look ? `<span>${esc(p.look)}</span>` : ""}${p.read ? `<em>${linkNames(p.read, p.who)}</em>` : ""}${p.why ? `<em>${esc(p.why)}</em>` : ""}${you && p.staff_call ? `<span>Your staff's call: ${esc(p.staff_call)}</span>` : ""}</td>
          <td class="${p.epa > 0 ? "up" : p.epa < 0 ? "down" : ""}">${p.kind === "Kickoff" || p.kind === "ExtraPoint" ? "" : sign(p.epa)}</td><td>${pct(p.wp_home + (p.swing || 0))}</td></tr>`;
      })
      .join("");
  }
  const pbpHead = (g) => `<tr><th class="l">Q</th><th class="l">Ball</th><th class="l">Down</th><th class="l">Play</th><th class="l">The calls and why</th><th title="Expected points added for the offense">EPA</th><th title="${esc(g.home.name)} win chance after the play">${esc(initials(g.home.name))} win</th></tr>`;

  const gp = {
    "Key plays": (g) => {
      const rows = g.key_plays
        .map((p) => {
          const swing = (g.mine === 1 ? -1 : 1) * p.swing;
          return `<div class="gp-kp ${p.td ? "td" : ""} ${p.turnover ? "to" : ""}"><span class="gp-kp-q">${esc(p.q)}<small>${esc(p.clock)}</small></span>
            <span class="gp-off big" style="--c:${colorsOf(p.team === 0 ? g.home : g.away)[0]}"></span>
            <div><div class="gp-kp-text">${linkNames(p.text, p.who)}</div><div class="gp-kp-why">${p.dd ? esc(p.dd) + " · " : ""}${esc(p.call || p.kind)}${p.defense ? " vs " + esc(p.defense) : ""}${p.why ? " · " + esc(p.why) : ""}</div>${p.read ? `<div class="gp-kp-why">${linkNames(p.read, p.who)}</div>` : ""}</div>
            <div class="gp-kp-n"><b class="${swing > 0 ? "up" : "down"}">${sign(100 * swing, 0)}%</b><small>${esc(g.mine != null ? "your" : g.home.name)} win chance</small></div>
            <span class="gp-kp-links"><a class="link gp-kp-go" data-vwgo="${p.n}" title="Watch this snap">Watch ›</a><a class="link gp-kp-go" data-act="gp-play" data-n="${p.n}" title="This snap in the play by play">Snap ›</a></span></div>`;
        })
        .join("");
      const calls = g.calls ? `<div class="panel warm"><h2>Your calls and your staff's <small>EPA for your team, success by the 40/60/100 rule</small></h2>${stTable("", `<tr><th class="l">Called by</th><th>Snaps</th><th>EPA a play</th><th>Success</th></tr>`, `${[["You", g.calls.yours], ["Your staff", g.calls.staff]].map(([t, x]) => `<tr><td class="l">${t}</td><td>${x.snaps}</td><td>${sign(x.epa)}</td><td>${x.success.toFixed(0)}%</td></tr>`).join("")}`)}</div>` : "";
      const stars = g.stars.map((s) => `<div class="lv-star ${s.side === g.mine ? "mine" : ""}">${playerLink(s.id, s.name)} <small>${esc(s.pos || "")} · ${esc(s.team)}</small><div class="sub">${esc(s.line)}</div></div>`).join("");
      return `<div class="grid2"><div class="panel warm"><h2>The plays that decided it <small>the biggest swings in win chance, scores and turnovers</small></h2>${rows || stEmpty("", "No play swung this one.")}</div>
        <div style="display:grid;gap:18px;align-content:start">${calls}${planBack(g.plan_back)}<div class="panel warm"><h2>Game balls</h2>${stars || stEmpty("", "Nobody stood out.")}</div></div></div>`;
    },
    "Box score": (g) => {
      const [h, w] = g.sides;
      const T = g.totals;
      const stat = (t, f) => `<tr><td class="l">${t}</td><td>${f(T[1])}</td><td>${f(T[0])}</td></tr>`;
      const bx = g.box || [{}, {}];
      const side = (s, k) => {
        const b = bx[k] || {};
        return `<div class="panel warm"><h2>${esc(s.name)}</h2>
        ${tbl(["Passing", "C/A", "Yds", "TD", "Int", "Sk", "Clean", "Pressured", "aDOT"], (b.passing || s.passing.map((r) => ({ ...r }))).map((r) => [playerLink(r.id, r.name), `${r.cmp}/${r.att}`, r.yds, r.td, r.int, r.sk, r.clean || "", r.pressured || "", r.adot != null ? one(r.adot) : ""]))}
        ${tbl(["Rushing", "Car", "Yds", "TD", "Long", "Before contact"], (b.rushing || s.rushing).map((r) => [playerLink(r.id, r.name), r.car, r.yds, r.td, r.long, r.bc != null ? one(r.bc) : ""]))}
        ${tbl(["Receiving", "Rec", "Tgt", "Looked at first", "Yds", "TD", "Air yds", "YAC", "Sep"], (b.receiving || s.receiving).map((r) => [playerLink(r.id, r.name), r.rec, r.tgt, r.first || "", r.yds, r.td, r.air != null ? Math.round(r.air) : "", r.yac != null ? Math.round(r.yac) : "", r.sep != null ? one(r.sep) : ""]))}
        ${tbl(["Defense", "Tkl", "TFL", "Sk", "Pres", "Int", "PD"], (b.defense || s.defense).map((r) => [playerLink(r.id, r.name), r.tkl, r.tfl, r.sk, r.pres ?? "", r.int, r.pd]))}
        ${b.kicking && b.kicking.length ? tbl(["Kicking", "FG", "Long", "XP", "Punts", "Avg", "In 20"], b.kicking.map((r) => [playerLink(r.id, r.name), r.fg, r.long || "", r.xp, r.punts || "", r.avg ? one(r.avg) : "", r.in20 || ""])) : ""}
        ${b.returns && b.returns.length ? tbl(["Returns", "KR", "Yds", "PR", "Yds", "Long"], b.returns.map((r) => [playerLink(r.id, r.name), r.kr, r.kr_yds, r.pr, r.pr_yds, r.long])) : ""}</div>`;
      };
      const team = (k) => (k === 0 ? g.home : g.away);
      const scores = (g.scoring || [])
        .map((x) => `<div class="gp-sum"><span class="gp-sum-t">${mark(team(x.side), 24)}</span>
          <div><div class="gp-sum-h"><b>${esc(x.what)}</b><span class="muted">${esc(x.q)} ${esc(x.clock)}</span></div>
          <div>${linkNames(x.text + (x.try ? ` (${x.try})` : ""), x.who)}</div>${x.drive ? `<small class="muted">${esc(x.drive)}</small>` : ""}</div>
          <span class="gp-sum-s"><span class="${x.side === 1 ? "lead" : ""}">${x.score[1]}</span>–<span class="${x.side === 0 ? "lead" : ""}">${x.score[0]}</span></span></div>`)
        .join("");
      return `<div class="grid2 gp-box-top"><div class="panel warm"><h2>Team stats</h2>${stTable("", `<tr><th class="l"></th><th>${esc(w.name)}</th><th>${esc(h.name)}</th></tr>`, `
        ${stat("Total yards", (t) => t.yards)}${stat("Passing", (t) => t.pass)}${stat("Rushing", (t) => t.rush)}${stat("First downs", (t) => t.first_downs)}${stat("Third downs", (t) => t.third)}${stat("Fourth downs", (t) => t.fourth)}${stat("Sacks by", (t) => t.sacks)}${stat("Turnovers", (t) => t.turnovers)}${stat("Penalties", (t) => t.penalties)}${stat("Possession", (t) => t.top)}${stat("Plays", (t) => t.plays)}
        `)}</div>
        <div class="panel warm"><h2>Scoring <small>${esc(w.name)} first</small></h2>${scores || stEmpty("", "No points in this game.")}</div></div>
        <div class="grid2 even">${side(w, 1)}${side(h, 0)}</div>
        <div class="sub">Clean and pressured: completions and attempts with the pocket clean and under pressure. Sep: yards of separation at the catch point. Pres: pressures. Before contact: yards a carry before the first defender touched him.</div>`;
    },
    Advanced: (g) => {
      const A = g.advanced;
      const r = (t, f, tip) => `<tr><td class="l" title="${esc(tip || "")}">${t}</td><td>${f(A[1])}</td><td>${f(A[0])}</td></tr>`;
      const halves = g.halves || [];
      const hrow = (t, f) => `<tr><td class="l">${t}</td>${halves.map((x) => `<td>${f(x[1])}</td><td>${f(x[0])}</td>`).join("")}</tr>`;
      const fourth = (g.fourths || [])
        .map((x) => `<tr><td class="l">${esc(x.q)} ${esc(x.clock)}</td><td class="l">${esc(x.team)}</td><td class="l">${esc(x.dd)}</td><td class="l"><b>${esc(x.did)}</b></td><td>${pct(x.go)}</td><td>${pct(x.punt)}</td><td>${x.fg ? pct(x.fg) : "-"}</td><td class="l ${x.agreed === false ? "down" : ""}">${esc(x.verdict)}</td></tr>`)
        .join("");
      const tries = (g.tries || [])
        .map((x) => `<tr><td class="l">${esc(x.q)} ${esc(x.clock)}</td><td class="l">${esc(x.team)}</td><td class="l"><b>${esc(x.did)}</b></td><td>${pct(x.kick)}</td><td>${pct(x.two)}</td><td class="l ${x.agreed === false ? "down" : ""}">${esc(x.verdict)}</td></tr>`)
        .join("");
      const five = window.nb8Five ? nb8Five(g.five, g.pgwe, A[1].name, A[0].name) : "";
      return `<div class="panel warm"><h2>Team numbers <small>from every snap: success is 40% of the distance on 1st down, 60% on 2nd, all of it on 3rd and 4th</small></h2>${stTable("", `<tr><th class="l"></th><th>${esc(A[1].name)}</th><th>${esc(A[0].name)}</th></tr>`, `
        ${r("Plays", (x) => x.plays)}${r("EPA a play", (x) => sign(x.epa_play))}${r("Total EPA", (x) => sign(x.epa, 1))}${r("Success rate", (x) => x.success.toFixed(0) + "%")}${r("Explosive plays", (x) => x.explosive, "Runs of 10+ and passes of 20+")}
        ${r("Run EPA a play", (x) => sign(x.run_epa))}${r("Dropback EPA a play", (x) => sign(x.pass_epa))}${r("Early-down pass rate", (x) => x.early_pass.toFixed(0) + "%")}${r("Red zone TDs / trips", (x) => x.rz)}${r("Pressure rate allowed", (x) => x.pressure.toFixed(0) + "%")}
        ${r("Average depth of target", (x) => one(x.adot))}${r("Yards after the catch", (x) => one(x.yac))}${r("Time to throw", (x) => x.ttt.toFixed(2) + " s")}${r("Completion rate", (x) => x.cmp.toFixed(0) + "%")}${r("Yards a carry", (x) => one(x.ypc))}${r("Yards before contact", (x) => one(x.before_contact))}${r("Average start (own yard line)", (x) => Math.round(x.start))}
        `)}</div>
        ${halves.length ? `<div class="panel warm"><h2>By half</h2>${stTable("", `<tr><th class="l"></th>${halves.map((x, i) => `<th>${i === 0 ? "1st" : i === 1 ? "2nd" : "OT"} · ${esc(initials(A[1].name))}</th><th>${esc(initials(A[0].name))}</th>`).join("")}</tr>`, `
          ${hrow("EPA a play", (x) => sign(x.epa_play))}${hrow("Success rate", (x) => x.success.toFixed(0) + "%")}${hrow("Explosive plays", (x) => x.explosive)}${hrow("Pressure rate allowed", (x) => x.pressure.toFixed(0) + "%")}`)}</div>` : ""}
        ${five}
        <div class="panel warm"><h2>Every 4th down against the model <small>the analysts' win chance of going, punting and kicking at the snap, fitted on every snap the engine plays</small></h2>${fourth ? `${stTable("", `<tr><th class="l">When</th><th class="l">Team</th><th class="l">Situation</th><th class="l">Did</th><th data-h8="WpGo">Go</th><th data-h8="WpPunt">Punt</th><th data-h8="WpKick">Kick</th><th class="l">The model</th></tr>`, fourth)}` : stEmpty("", "No 4th-down decisions in this game.")}</div>
        ${tries ? `<div class="panel warm"><h2>Every try after a touchdown <small>the win chance kicking and going for two</small></h2>${stTable("", `<tr><th class="l">When</th><th class="l">Team</th><th class="l">Did</th><th>Kick</th><th>Two</th><th class="l">The model</th></tr>`, tries)}</div>` : ""}`;
    },
    "Drive chart": (g) => {
      const bars = g.drives
        .map((d, i) => {
          const homeSide = d.team === 0;
          // The home team drives left to right, as on the live field.
          const a = homeSide ? d.start_x : 100 - d.start_x, b = homeSide ? d.end_x : 100 - d.end_x;
          const lo = Math.min(a, b), hi = Math.max(a, b);
          const c = colorsOf(homeSide ? g.home : g.away)[0];
          return `<div class="gp-drive" data-act="gp-drive" data-i="${i}"><span class="gp-dq">${esc(d.q)} ${esc(d.clock)}</span><span class="gp-dteam">${esc(initials(d.name))}</span>
            <span class="gp-dtrack"><i style="left:${lo}%;width:${Math.max(0.8, hi - lo)}%;background:${c}"></i><b style="left:${homeSide ? hi : lo}%">${homeSide ? "▶" : "◀"}</b></span>
            <span class="gp-dres ${d.points > 0 ? "score" : d.points < 0 ? "bad" : ""}">${esc(d.result)}</span><span class="gp-dn">${d.plays} pl · ${d.yards} ${d.yards === 1 ? "yd" : "yds"} · ${esc(d.time)}</span></div>`;
        })
        .join("");
      return `<div class="panel warm"><h2>Every drive <small>${esc(g.home.name)} drives left to right · click a drive for its plays</small></h2><div class="gp-drives">${bars}</div></div>`;
    },
    "Play by play": (g, a) => {
      const f = keep("gppbp", { team: "all", only: "all", drive: null });
      let list = g.snaps;
      if (f.drive != null && g.drives[f.drive]) { const d = g.drives[f.drive]; list = list.filter((p) => p.n >= d.first && p.n <= d.last); }
      if (f.team !== "all") list = list.filter((p) => String(p.team) === f.team);
      if (f.only === "key") { const ks = new Set(g.key_plays.map((p) => p.n)); list = list.filter((p) => ks.has(p.n)); }
      if (f.only === "yours") list = list.filter((p) => yoursOn(p, g.mine));
      if (f.only === "scoring") list = list.filter((p) => p.td || p.kind === "FieldGoal");
      const seg = (k, opts) => stSwitch("", opts, f[k], { act: "gp-f", k });
      const on = [f.team !== "all" && esc(f.team === "1" ? g.away.name : g.home.name), { key: "Key plays", scoring: "Scores", yours: "Your calls" }[f.only], f.drive != null && `Drive ${f.drive + 1}`];
      const none = list.length ? null : stFiltered("gppbp", "No plays match.", on, () => Object.assign(f, { team: "all", only: "all", drive: null }));
      return `<div class="filters">${seg("team", [["all", "Both teams"], ["1", esc(g.away.name)], ["0", esc(g.home.name)]])}${seg("only", [["all", "Every snap"], ["key", "Key plays"], ["scoring", "Scores"], ...(g.mine != null ? [["yours", "Your calls"]] : [])])}${f.drive != null ? `<a class="link" data-act="gp-f" data-k="drive" data-v="">Drive ${f.drive + 1} only · show all ×</a>` : ""}</div>
        <div class="panel warm">${stTable('class="pbp gp-pbp" data-key="gpplays"', pbpHead(g), playRows(list, g, { quarters: f.drive == null }), { noun: ["play", "plays"], empty: none || undefined })}</div>`;
    },
    Snaps: (g) => {
      const sn = g.snap_counts;
      if (!sn) return stEmpty("", "No snap counts for this game.");
      const pers = (k) => tbl(["Personnel", "Snaps", "Share", "Run", "Pass", "Yds a play", "EPA a play"], sn.personnel[k].map((r) => [`<b>${esc(r.name)}</b>`, r.n, r.share + "%", r.run + "%", r.pass + "%", one(r.ypp), sign(r.epa)]));
      const pack = (k) => tbl(["Their package", "Snaps", "Share", "Yds a play", "EPA a play"], sn.packages[k].map((r) => [`<b>${esc(r.name)}</b>`, r.n, r.share + "%", one(r.ypp), sign(r.epa)]));
      const rot = (k) => {
        const rows = sn.players[k];
        const unit = keep("gprot", { u: "OFF" }).u;
        const list = rows.filter((r) => r.unit === unit);
        return table(`gprot${k}${unit}`, [
          { k: "name", t: "Player", l: true, f: (r) => playerLink(r.id, r.name) },
          { k: "pos", t: "Pos", l: true },
          { k: "snaps", t: "Snaps" },
          { k: "share", t: "Share", f: (r) => r.share + "%" },
        ], list, { sort: "snaps", empty: "Nobody played here." });
      };
      const u = keep("gprot", { u: "OFF" }).u;
      return `<div class="grid2 even"><div class="panel warm"><h2>${esc(g.away.name)} on offense <small>by personnel</small></h2>${pers(1)}<h2>Against ${esc(g.home.name)}'s packages</h2>${pack(1)}</div>
        <div class="panel warm"><h2>${esc(g.home.name)} on offense <small>by personnel</small></h2>${pers(0)}<h2>Against ${esc(g.away.name)}'s packages</h2>${pack(0)}</div></div>
        <div class="filters">${stSwitch('aria-label="Unit"', [["OFF", "Offense"], ["DEF", "Defense"], ["ST", "Special teams"]], u, { act: "gp-rot" })}<span class="sub">The rotations: every player's snaps</span></div>
        <div class="grid2 even"><div><div class="st-label gp-sl">${esc(g.away.name)}</div>${rot(1)}</div><div><div class="st-label gp-sl">${esc(g.home.name)}</div>${rot(0)}</div></div>`;
    },
    Charts: (g) => {
      const c = keep("gpchart", { team: g.mine != null ? String(g.mine) : "0" });
      const k = Number(c.team);
      const seg = stSwitch('aria-label="Team"', [["1", esc(g.away.name)], ["0", esc(g.home.name)]], c.team, { act: "gp-ct" });
      return `<div class="filters">${seg}<span class="sub">The offense's charts; their defense's are the other team's</span></div>
        <div class="grid2 even"><div class="panel warm"><h2>Pass chart <small>every throw from the line to where it was caught or fell</small></h2>${passChart(g, k)}</div>
          <div class="panel warm"><h2>Runs by gap <small>carries and yards a carry</small></h2>${gapChart(g, k)}</div></div>
        <div class="grid2 even"><div class="panel warm"><h2>EPA by drive</h2>${driveEpa(g)}</div><div class="panel warm"><h2>EPA by quarter</h2>${quarterEpa(g)}</div></div>
        <div class="panel warm"><h2>Win chance <small>${esc(g.mine != null ? (g.mine === 0 ? g.home : g.away).name : g.home.name)}</small></h2>${wpChart(g.wp, g.mine !== 1, { h: 180, marks: g.key_plays.filter((p) => Math.abs(p.swing) >= 0.08).map((p) => ({ n: p.n, wp: p.wp_home + p.swing, good: (p.swing > 0) === (g.mine !== 1), title: p.text })) })}</div>`;
    },
    Officials: (g) => {
      const o = g.officials;
      const rows = o.rows.map((r) => `<tr><td class="l">${esc(r.q)} ${esc(r.clock)}</td><td class="l">${esc(r.call)}</td><td class="l wrap">${esc(r.note)}</td><td class="l">${r.wrong ? '<span class="dot bad"></span>Wrong on the field' : '<span class="dot good"></span>Right'}</td><td class="l">${esc(r.who)}</td><td class="l">${r.overturned ? "Overturned" : r.who === "nobody" ? "" : "Stands"}</td><td class="l">${esc(r.against)}</td></tr>`).join("");
      const flags = o.flags || [];
      const team = (k) => (k === 0 ? g.home : g.away);
      const tally = [0, 1].map((k) => {
        const on = flags.filter((f) => f.side === k && f.accepted);
        return `<div class="gp-flagteam"><span>${mark(team(k), 26)}<a class="link name" ${teamGo(team(k))}>${esc(team(k).name)}</a></span><b>${on.length}</b><small>for ${on.reduce((a, f) => a + f.yards, 0)} yards${flags.some((f) => f.side === k && !f.accepted) ? ` · ${flags.filter((f) => f.side === k && !f.accepted).length} declined` : ""}</small></div>`;
      }).join("");
      const frows = flags
        .map((f) => `<tr class="${f.accepted ? "" : "muted"}"><td class="l q"><a class="link" data-act="gp-play" data-n="${f.n}">${esc(f.q)} ${esc(f.clock)}</a></td><td class="l"><span class="gp-off" style="--c:${colorsOf(team(f.side))[0]}"></span>${esc(team(f.side).name)}</td><td class="l"><b>${esc(upper(f.foul))}</b>${f.pre_snap ? '<small class="muted"> · before the snap</small>' : ""}</td><td class="l">${f.name ? `${playerLink(f.id, f.name)} <small class="muted">${esc(f.pos)}</small>` : ""}</td><td>${f.yards}</td><td class="l">${f.accepted ? "Accepted" : "Declined"}</td></tr>`)
        .join("");
      return `<div class="gp-stack"><div class="panel warm"><h2>Flags <small>${flags.length} thrown · every one on the play-by-play</small></h2>
          <div class="gp-flags">${tally}</div>
          ${frows ? `${stTable("", `<tr><th class="l">When</th><th class="l">Against</th><th class="l">Foul</th><th class="l">On</th><th>Yards</th><th class="l"></th></tr>`, frows)}` : stEmpty("", "A clean game: no flags.")}</div>
        <div class="panel warm"><h2>Close calls <small>${o.close} · ${o.wrong} wrong on the field · ${o.fixed} fixed by replay</small></h2>
          ${rows ? `${stTable("", `<tr><th class="l">When</th><th class="l">The call</th><th class="l">What happened</th><th class="l">On the field</th><th class="l">Review</th><th class="l">Result</th><th class="l">Against</th></tr>`, rows)}` : stEmpty("", "No close calls: nothing in this game was a matter of inches or angles.")}
          <div class="sub">A close call is a catch at the sideline, a ball across the goal line, a spot against the line to gain, a fumble or a trapped ball. ${g.level === "High school" ? "High school games have no replay." : g.level === "NFL" ? "Coaches challenge with a red flag; the booth reviews scoring plays, turnovers and the last two minutes of each half." : "The booth can review any play."}</div></div></div>`;
    },
  };

  // ---------- the charts ----------
  function passChart(g, k) {
    const throws = (g.passes || []).filter((p) => p.team === k);
    if (!throws.length) return stEmpty("", "No throws charted.");
    const W = 420, H = 380, x0 = W / 2, y0 = H - 40, sy = 6.2, sx = 7.4;
    const grid = [-10, 0, 10, 20, 30, 40, 50].map((d) => `<line x1="10" x2="${W - 10}" y1="${y0 - d * sy}" y2="${y0 - d * sy}" class="${d === 0 ? "gp-los" : "gp-gl"}"/><text x="4" y="${y0 - d * sy - 3}" class="gp-gt">${d}</text>`).join("");
    const cls = (p) => (p.int ? "int" : p.td ? "td" : p.complete ? "c" : "i");
    const lines = throws
      .map((p) => {
        const x = x0 + Math.max(-27, Math.min(27, p.y)) * sx, y = y0 - Math.max(-10, Math.min(55, p.air)) * sy;
        return `<g class="gp-throw ${cls(p)}"><line x1="${x0 + (p.from || 0) * sx}" y1="${y0}" x2="${x}" y2="${y}"/><circle cx="${x}" cy="${y}" r="4.2"><title>${esc(p.text)}</title></circle></g>`;
      })
      .join("");
    const n = (f) => throws.filter(f).length;
    return `<svg class="gp-chart" viewBox="0 0 ${W} ${H}">${grid}${lines}</svg>
      <div class="gp-legend"><span class="c">Complete ${n((p) => p.complete && !p.td)}</span><span class="td">Touchdown ${n((p) => p.td)}</span><span class="i">Incomplete ${n((p) => !p.complete && !p.int)}</span><span class="int">Intercepted ${n((p) => p.int)}</span><span class="muted">Left of the QB is left on the chart</span></div>`;
  }
  function gapChart(g, k) {
    const gaps = (g.gaps || [])[k];
    if (!gaps || !gaps.some((x) => x.n)) return stEmpty("", "No designed runs.");
    const max = Math.max(...gaps.map((x) => x.n));
    return `<div class="gp-gaps">${gaps.map((x) => `<div class="gp-gap"><div class="gp-gapbar"><i style="height:${(100 * x.n) / Math.max(1, max)}%"></i></div><b>${x.n ? one(x.ypc) : "–"}</b><small>${x.n} ${x.n === 1 ? "carry" : "carries"}</small><span>${esc(x.name)}</span></div>`).join("")}</div>`;
  }
  function bars(values, labels, colors) {
    const max = Math.max(0.5, ...values.map((v) => Math.abs(v)));
    return `<div class="gp-bars">${values.map((v, i) => `<div class="gp-bar" title="${esc(labels[i])}: ${sign(v, 1)}"><div class="gp-bar-up">${v > 0 ? `<i style="height:${(50 * v) / max}%;background:${colors[i]}"></i>` : ""}</div><div class="gp-bar-dn">${v < 0 ? `<i style="height:${(50 * -v) / max}%;background:${colors[i]}"></i>` : ""}</div><small>${esc(labels[i].split(" ")[0])}</small></div>`).join("")}</div>`;
  }
  function driveEpa(g) {
    const vals = [], labels = [], cols = [];
    g.drives.forEach((d, i) => {
      const e = g.snaps.filter((p) => p.n >= d.first && p.n <= d.last && p.team === d.team && !["Kickoff", "ExtraPoint", "TwoPoint", "Punt", "FieldGoal"].includes(p.kind)).reduce((s, p) => s + p.epa, 0);
      vals.push(e);
      labels.push(`${i + 1} ${d.name}: ${d.result}`);
      cols.push(colorsOf(d.team === 0 ? g.home : g.away)[0]);
    });
    return bars(vals, labels, cols);
  }
  function quarterEpa(g) {
    const rows = g.epa_q.map((q, i) => `<tr><td class="l">${i < 4 ? "Q" + (i + 1) : "OT"}</td><td class="${q[1] > 0 ? "up" : "down"}">${sign(q[1], 1)}</td><td class="${q[0] > 0 ? "up" : "down"}">${sign(q[0], 1)}</td></tr>`).join("");
    return stTable("", `<tr><th class="l"></th><th>${esc(g.away.name)}</th><th>${esc(g.home.name)}</th></tr>`, rows);
  }

  // ---------- the game page's actions ----------
  Object.assign(live, {
    "gp-tab": (d) => { S.keep.gptab = { t: d.t }; render(); },
    "gp-play": (d) => {
      S.keep.gptab = { t: "Play by play" };
      S.keep.gppbp = { team: "all", only: "all", drive: null };
      render().then(() => { const r = document.getElementById("gp-p" + d.n); if (r) { r.scrollIntoView({ block: "center" }); r.classList.add("flash"); } });
    },
    "gp-drive": (d) => { S.keep.gptab = { t: "Play by play" }; S.keep.gppbp = { team: "all", only: "all", drive: Number(d.i) }; render(); },
    "gp-f": (d) => { const f = keep("gppbp", { team: "all", only: "all", drive: null }); f[d.k] = d.k === "drive" ? null : d.v; render($(".view").scrollTop); },
    "gp-rot": (d) => { keep("gprot", { u: "OFF" }).u = d.v; render($(".view").scrollTop); },
    "gp-ct": (d) => { keep("gpchart", {}).team = d.v; render($(".view").scrollTop); },
  });

  // ======================================================================
  // Continue on game day: the morning of your game opens the game day
  // screen; a game under way is handed to your staff only if you say so.
  // ======================================================================
  CRUMBS.gameday = "Game day";
  CRUMBS.live = "Live";
  // The week before a game is when the film and the plan get done, so the
  // game day screen has its own sidebar line, not only the morning's stop.
  I.gameday = '<circle cx="6.5" cy="17" r="2.5"/><path d="M15 4l5 5M20 4l-5 5M8.5 15c2.5-4.5 5.5-6.5 9.5-6.5M15.5 6.5l2.5 2-2 2.5"/>';
  const baseCont = cont;
  // Continue's arguments go through: `staff` (hand every waiting meeting
  // on) and `until` (Next for you, lane T2). Before, this wrapper dropped
  // them, so the waiting meetings' "Hand all on and continue" asked again.
  cont = async function (args = {}) {
    if (S.busy) return;
    if (S.status && S.status.mine) {
      let now = null;
      try { now = await api("gameday_now"); } catch (e) { now = null; }
      // Game day: at the kickoff stop (the six-part day: the game plays in
      // its kickoff's section) Continue kicks off, unless no snap stops for
      // you. The sections before it are game morning.
      if (now && now.today && now.at_kick && now.live === "none" && now.stop !== "off") return kickoff();
      if (now && now.live === "live") {
        if (S.route.screen !== "live") return go("live");
        if (!(await sure("Hand the rest of your game to your staff?", "Continue plays the day: your staff calls every snap left with your plan and rules.", "Hand it over"))) return;
      }
    }
    await baseCont(args);
    // The kickoff stop: the game day screen opens.
    if (S.lastLive === "Kickoff" && S.route.screen !== "gameday") go("gameday");
  };
  // The live moment the last Continue stopped at.
  const baseApi = api;
  api = async function (cmd, args, opts) {
    const r = await baseApi(cmd, args, opts);
    if (cmd === "continue" && r) S.lastLive = r.card ? r.card.live : null;
    return r;
  };
})();
