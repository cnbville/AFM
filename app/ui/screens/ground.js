/* Ground's map and school page (lane S1; docs/design/ground.md part N, board 1,
 * GR2, GR5, GR6, GR8, GR11, GR70, GR79).
 *
 *   ground         the state in its leaders' colors, your standing beside each
 *                  area, fog where your ground hasn't opened it, your signees,
 *                  the areas' legends and rivals' pipelines, what people kept
 *                  of you lately, and the area you pick: who leads it, you,
 *                  its people by name. Beside the map, "Your day" (GR12-GR15):
 *                  who warmed or cooled overnight and why, the calls you
 *                  missed, your men's road, what is still to come; "Areas":
 *                  the area you pick and the state's list.
 *   groundschool   a school as a place: its colors, people, where its kids
 *                  went, its seasons and the kids you have signed from it.
 *
 * Data screens use the Press Box look (dark blocks, ivory text, one gold
 * accent for what needs a call, amber for what slips); the school page uses
 * the glass look with the school's own colors (GR79). Every class is grd- so
 * the app's global names never restyle it. Your men's routes, road days and
 * the week's hours come with the week (lane G3). */
"use strict";

I.gdmap = '<path d="M12 21s-7-6.2-7-11a7 7 0 0 1 14 0c0 4.8-7 11-7 11z"/><circle cx="12" cy="10" r="2.5"/>';
CRUMBS.ground = "The map";
CRUMBS.groundschool = "School";

const GD_ART = {};
async function gdArt(code) {
  if (GD_ART[code]) return GD_ART[code];
  try {
    const r = await fetch(`art/ground/${code}.json`);
    GD_ART[code] = r.ok ? await r.json() : null;
  } catch (e) { GD_ART[code] = null; }
  return GD_ART[code];
}

// A team color toned down for a fill: toward the sea so nothing shouts (GR79).
function gdTone(hex, amt = 0.5) {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex || "");
  if (!m) return "#3a3f4a";
  const n = parseInt(m[1], 16), c = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  const lum = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255;
  const k = lum > 0.62 ? amt * 0.7 : amt;
  let mix = c.map((v, i) => Math.round(v * k + [16, 18, 23][i] * (1 - k)));
  // A very dark color (navy, black) would vanish into the sea: lift it a little.
  if ((0.2126 * mix[0] + 0.7152 * mix[1] + 0.0722 * mix[2]) / 255 < 0.15) mix = mix.map((v, i) => Math.round(v * 0.65 + [84, 96, 122][i] * 0.35));
  return `rgb(${mix[0]},${mix[1]},${mix[2]})`;
}
const gdPt = (art, lat, lon) => {
  const p = art.projection;
  const lo = p.wrap && lon > 0 ? lon - 360 : lon;
  return [p.pad + (lo - p.lon0) * p.cos * p.k, p.pad + (p.lat1 - lat) * p.k];
};
const gdLv = (lv, cls = "you") => `<span class="grd-lv ${cls}">${esc(lv.name)} <i>${[1, 2, 3].map((n) => `<b${lv.n >= n ? ' class="on"' : ""}></b>`).join("")}</i></span>`;
const gdIni = (name, size = 28) => `<span class="grd-ini" style="--s:${size}px">${esc((name || "?").split(/\s+/).map((x) => x[0]).slice(0, 2).join("").toUpperCase())}</span>`;
const gdLayers = () => keep("gdlayers", { owners: true, pins: true, pipes: true });

screens.ground = async (args) => {
  const [x, day] = await Promise.all([api("ground_map", { state: args && args.state, area: args && args.area }), api("ground_day", {})]);
  const art = await gdArt(x.state.code);
  title("The map", x.state.name);
  const L = gdLayers();
  const areas = Object.fromEntries(x.areas.map((a) => [a.code, a]));
  const sel = x.picked;
  const W = art ? art.projection.w : 800, H = art ? art.projection.h : 800;

  // ---- the map ----
  let svg = "", labs = "", pins = "";
  if (art) {
    const paths = Object.entries(art.areas).map(([k, v]) => {
      const a = areas[k];
      if (!a) return `<path class="grd-away" d="${v.d}"/>`;
      const own = a.leader && L.owners ? gdTone(a.leader.colors[0], a.leader.yours ? 0.62 : 0.5) : "var(--grd-blank)";
      const cls = `grd-area${k === sel ? " sel" : ""}${a.fog ? " fog" : ""}`;
      return `<path class="${cls}" d="${v.d}" style="fill:${own}" data-act="gdarea" data-area="${esc(k)}" role="button" tabindex="0" aria-label="${esc(a.name)}"><title>${esc(a.name)}</title></path>`;
    }).join("");
    const fog = Object.entries(art.areas).filter(([k]) => areas[k] && areas[k].fog).map(([k, v]) => `<path class="grd-fogp" d="${v.d}"/>`).join("");
    const picked = sel && art.areas[sel] ? `<path class="grd-selp" d="${art.areas[sel].d}"/>` : "";
    svg = `<defs><pattern id="gdhatch" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="9" stroke="rgba(255,255,255,.13)" stroke-width="3"/></pattern></defs>
      ${paths}<g style="fill:url(#gdhatch);pointer-events:none">${fog}</g><path class="grd-bord" d="${art.borders}"/><path class="grd-edge" d="${art.edge}"/>${picked}`;
    // Pipelines: each area's strongest rival, and the picked area's few more,
    // drawn toward the campus and cut at the frame.
    if (L.pipes) {
      const lines = [];
      for (const a of x.areas) {
        const [lx, ly] = gdPt(art, a.label[0], a.label[1]);
        const ps = a.code === sel ? a.pipelines.slice(0, 3) : a.pipelines.slice(0, 1);
        for (const p of ps) {
          if (p.strength < 0.12) continue;
          let [tx, ty] = gdPt(art, p.at[0], p.at[1]);
          const t = Math.min(1, ...[tx < 0 ? (0 - lx) / (tx - lx) : 1, tx > W ? (W - lx) / (tx - lx) : 1, ty < 0 ? (0 - ly) / (ty - ly) : 1, ty > H ? (H - ly) / (ty - ly) : 1]);
          const ex = lx + (tx - lx) * t, ey = ly + (ty - ly) * t;
          lines.push(`<line x1="${lx.toFixed(1)}" y1="${ly.toFixed(1)}" x2="${ex.toFixed(1)}" y2="${ey.toFixed(1)}" stroke="${esc(p.color)}" stroke-width="${a.code === sel ? 2 : 1.4}" stroke-dasharray="2 5" stroke-linecap="round" opacity="${a.code === sel ? 0.95 : 0.6}"><title>${esc(p.name)} into ${esc(a.name)}</title></line>`);
          if (t < 1 || (a.code === sel && Math.hypot(tx - lx, ty - ly) > 70)) {
            const near = t < 1 ? [ex, ey] : [tx, ty];
            const side = near[0] > W - 90 ? "end" : "start";
            lines.push(`<text x="${(near[0] + (side === "end" ? -6 : 6)).toFixed(1)}" y="${(near[1] + 4).toFixed(1)}" text-anchor="${side}" class="grd-rv">${esc(p.name)}</text>`);
          }
        }
      }
      svg += `<g>${lines.join("")}</g>`;
    }
    if (L.pins) {
      const dots = [];
      for (const a of x.areas) {
        for (const p of a.legends) { const [px, py] = gdPt(art, p.at[0], p.at[1]); dots.push(`<circle cx="${px.toFixed(1)}" cy="${py.toFixed(1)}" r="3.4" class="grd-leg"><title>${esc(p.name)}, ${esc(p.pos)}, ${esc(p.school_name)}: ${esc(p.what)}</title></circle>`); }
        for (const p of a.signees) { const [px, py] = gdPt(art, p.at[0], p.at[1]); dots.push(`<circle cx="${px.toFixed(1)}" cy="${py.toFixed(1)}" r="3.6" class="grd-sig"><title>${esc(p.name)}, ${esc(p.pos)}, ${esc(p.school_name)}: ${esc(p.what)}</title></circle>`); }
      }
      pins = dots.join("");
    }
    svg += `<g>${pins}</g>`;
    // Labels: the area's name, who leads it and where you stand. Crowded
    // ones shrink to a name or hide, and gdFit() decides which.
    const order = [...x.areas].sort((a, b) => (a.code === sel ? -1 : b.code === sel ? 1 : b.people - a.people));
    labs = order.map((a) => {
      const [lx, ly] = gdPt(art, a.label[0], a.label[1]);
      const who = a.leader ? (a.leader.yours ? "yours" : a.leader.name) : "";
      return `<div class="grd-lab${a.fog ? " fog" : ""}${a.code === sel ? " sel" : ""}" data-act="gdarea" data-area="${esc(a.code)}" style="left:${Math.min(84, Math.max(16, lx / W * 100)).toFixed(2)}%;top:${Math.min(94, Math.max(6, ly / H * 100)).toFixed(2)}%"><b>${esc(a.name)}</b><small>${esc(a.nickname)}${who ? ` · ${esc(who)}${a.leader && a.leader.contested ? ", contested" : ""}` : ""}</small>${gdLv(a.you.level, a.you.level.n ? "you" : "")}</div>`;
    }).join("");
  }
  const layerBtn = (k, label) => `<button aria-pressed="${!!L[k]}" data-act="gdlayer" data-k="${k}">${label}</button>`;
  const map = `<div class="grd-mapcol" style="--w:${W};--h:${H}">
    <div class="grd-layers" role="group" aria-label="Map layers">${layerBtn("owners", "Owners")}${layerBtn("pins", "Pins")}${layerBtn("pipes", "Pipelines")}</div>
    <div class="grd-mapwrap">
      <svg viewBox="0 0 ${W} ${H}" class="grd-svg" role="group" aria-label="${esc(x.state.name)} by recruiting area, shaded by who leads each">${svg}</svg>
      <div class="grd-labs">${labs}</div></div>
    <div class="grd-legend">
      <div><span class="grd-dot sig"></span>Your signees since ${x.season - 3}</div>
      <div><span class="grd-dot leg"></span>The area's legends</div>
      <div><svg width="22" height="8" aria-hidden="true"><line x1="1" y1="4" x2="21" y2="4" stroke="#f07a1c" stroke-width="1.6" stroke-dasharray="2 4"/></svg>Rivals' pipelines</div>
      <div><svg width="22" height="10" aria-hidden="true"><rect width="22" height="10" rx="3" fill="#1a1d24"/><line x1="4" y1="10" x2="12" y2="0" stroke="rgba(255,255,255,.25)" stroke-width="2"/><line x1="12" y1="10" x2="20" y2="0" stroke="rgba(255,255,255,.25)" stroke-width="2"/></svg>Fog: your ground hasn't opened it</div>
    </div></div>`;

  // ---- the side ----
  const lately = x.lately.length ? x.lately.map((m) => `<div class="grd-row" ${m.school != null ? `data-go="groundschool" data-id="${m.school}"` : ""}>${gdIni(m.name, 30)}<div><b class="${m.good ? "" : "amber"}">${esc(m.name)}</b><small>${esc(m.role)}: “${esc(m.words)}”</small></div></div>`).join("") : stEmpty("", `Quiet since ${esc(x.since)}. Nobody on your ground has said anything new.`);
  const heard = `<section class="grd-pb"><h2>Lately <small>${x.lately.length ? `${x.lately.length} since ${esc(x.since)}` : "what people kept of you"}</small></h2><div class="grd-rows">${lately}</div></section>`;
  const picked = x.detail ? gdDetail(x, x.detail, areas[x.picked]) : "";
  const list = `<section class="grd-pb grd-list"><h2>${esc(x.state.name)} <small>${x.areas.length} area${x.areas.length === 1 ? "" : "s"}</small></h2><div class="grd-rows tight">${[...x.areas].sort((a, b) => b.you.level.points - a.you.level.points).map((a) => `<div class="grd-row${a.code === sel ? " pick" : ""}" data-act="gdarea" data-area="${esc(a.code)}"><span class="grd-sw" style="background:${a.leader ? gdTone(a.leader.colors[0], 0.9) : "transparent"}"></span><div><b>${esc(a.name)}</b><small>${a.leader ? `${a.leader.yours ? "Yours" : esc(a.leader.name)}${a.leader.contested ? ", contested" : ""}` : "Nobody leads it"}</small></div>${gdLv(a.you.level, a.you.level.n ? "you" : "")}</div>`).join("")}</div></section>`;

  // Your day first; an area you click, or another state, opens its own side.
  const side = args && args.side ? args.side : args && (args.area || args.state) ? "areas" : "day";
  const tabs = stTabs('aria-label="Beside the map"', [["day", "Your day"], ["areas", "Areas"]], side, { act: "gdside" });

  const states = stMenu('class="grd-state" aria-label="State"', x.states.map((s) => [s.code, s.name]), x.state.code);
  const topbar = `<div class="grd-top"><div><h1>${esc(x.today)}</h1><small>${esc(x.period.name)}: ${esc(x.period.note)}</small></div><div class="grd-sp"></div>${x.state.yours ? "" : `<button class="st-btn small glass" data-act="gdhome">Back to your state</button>`}<label class="grd-pick"><span class="st-label">Looking at</span>${states}</label></div>`;
  return `<div class="pad sl grd">${topbar}<div class="grd-body"><div class="grd-left">${art ? map : stEmpty("", `No map is drawn for ${esc(x.state.name)} yet.`)}</div><aside class="grd-side">${tabs}${side === "day" ? `${gdDay(day)}${heard}` : `${picked}${list}`}</aside></div></div>`;
};

// A list that runs long shows its first rows and a button for the rest.
function gdMore(key, rows, n) {
  if (rows.length <= n || keep("gdmore", {})[key]) return rows.join("");
  return `${rows.slice(0, n).join("")}<button type="button" class="st-btn small glass" data-act="gdmore" data-k="${key}">Show all ${rows.length}</button>`;
}
// A person's name as the door to his page, from a "coach:12" key.
const gdName = (who, name, cls = "") => {
  const [kind, id] = who.split(":");
  return `<a class="${cls}" data-go="groundperson" data-kind="${esc(kind)}" data-id="${esc(id)}">${esc(name)}</a>`;
};

// Your day on Ground (GR12-GR15): the morning's news, then the day as it
// goes. Gold for the one coach on the line, amber for who slipped and whom
// you missed.
function gdDay(d) {
  if (!d) return "";
  const n = (k, one, many) => `${k} ${k === 1 ? one : many}`;
  const row = (left, name, small, right = "") => `<div class="grd-row still">${left}<div>${name}<small>${small}</small></div>${right}</div>`;
  const time = (t) => `<span class="grd-t tn">${esc(t)}</span>`;

  const on = d.waiting.filter((c) => c.on).map((c) => row(gdIni(c.name, 30), `<b>${gdName(c.who, c.name)}</b>`, `${esc(c.where)}. ${callMissed(c)}`, `<button class="st-btn small primary" data-act="takecall" data-id="${c.id}">Take the call</button>`));
  const line = on.length ? `<section class="grd-pb gold"><h2>On the line now</h2><div class="grd-rows">${on.join("")}</div></section>` : "";

  const LV = { Stranger: 0, Known: 1, Trusted: 2, Home: 3 };
  const moved = d.moved.map((m) => row(gdIni(m.name, 30), `<b>${gdName(m.who, m.name, m.up ? "" : "amber")}</b>`, `${esc(m.where)}. ${m.up ? "Up" : "Slipped"} from ${esc(m.from)}${m.why ? `: ${esc(m.why)}` : ""}.`, gdLv({ name: m.to, n: LV[m.to] }, LV[m.to] ? "you" : "")));
  const missed = d.missed.map((c) => row(gdIni(c.name, 30), `<b>${gdName(c.who, c.name, "amber")}</b>`, `${esc(c.where)}. He called back at ${esc(c.time)} yesterday and you missed him. He won't call again.`, d.off ? "" : `<button class="st-btn small glass" data-act="gwcall" data-who="${esc(c.who)}">Call him</button>`));
  const ups = d.moved.filter((m) => m.up).length, downs = d.moved.length - ups;
  const sum = [ups ? `${ups} up` : "", downs ? `${downs} slipped` : "", missed.length ? `${n(missed.length, "call", "calls")} missed` : ""].filter(Boolean).join(", ");
  const night = `<section class="grd-pb"><h2>Overnight <small>${sum || "since yesterday morning"}</small></h2>${moved.length || missed.length ? `<div class="grd-rows">${missed.join("")}${gdMore("moved", moved, 8)}</div>` : stEmpty("", "Nobody on your ground moved a level, and you missed no calls.")}</section>`;

  // The road is today's once your men have made their schools, else yesterday's.
  const now = d.road_today.length > 0;
  const road = (now ? d.road_today : d.road).map((r) => {
    const call = d.night_calls.find((c) => c.man === r.man && c.today === now && c.come);
    return row(gdIni(r.name, 30), `<b>${esc(r.name)} in ${esc(r.area.name)}</b>`, `${n(r.schools, "school", "schools")}, ${n(r.kids, "recruit", "recruits")} seen.${call ? ` “${esc(call.said)}”` : ""}`);
  });
  const roads = road.length ? `<section class="grd-pb"><h2>On the road <small>${now ? "today" : `yesterday, ${esc(d.yesterday)}`}</small></h2><div class="grd-rows">${gdMore("road", road, 6)}</div></section>` : "";

  const done = d.today.map((t) => row(time(t.time), "", t.who ? gdName(t.who, t.text) : esc(t.text)));
  const next = d.in_flight.map((f) => row("", `<b>${esc(f.what)}</b>`, esc(f.lands.charAt(0).toUpperCase() + f.lands.slice(1))));
  const today = `<section class="grd-pb"><h2>Today <small>${esc(d.clock)}</small></h2>${d.off ? '<p class="grd-note">You are off this week. Your coordinator holds the phones.</p>' : ""}${done.length ? `<div class="grd-rows">${gdMore("today", done, 8)}</div>` : ""}<div class="grd-lab2">Still to come</div>${next.length ? `<div class="grd-rows">${gdMore("next", next, 6)}</div>` : stEmpty("", "You are waiting on nothing. A coach you call, a man on the road or tape you asked for shows here.", "", { screen: "groundweek", label: "Plan the week" })}</section>`;
  return line + night + today + roads;
}

function gdDetail(x, d, a) {
  const lead = d.lead
    ? `<div><span>Leads it</span><b style="color:${gdTone(a.leader ? a.leader.colors[0] : "#888", 1)}">${d.lead.yours ? "You" : esc(d.lead.name)}</b>${d.fog ? "" : `<small>${esc(d.lead.line)}${d.lead.coach ? ` ${esc(d.lead.coach.name)}${d.lead.coach.years ? `, ${d.lead.coach.years} year${d.lead.coach.years === 1 ? "" : "s"}` : ""}.` : ""}</small>`}</div>`
    : `<div><span>Leads it</span><b>Nobody</b><small>No program has a hold here.</small></div>`;
  const you = `<div><span>You</span><b>${gdLv(a.you.level, a.you.level.n ? "you" : "")}</b><small>${d.fog ? "Your ground hasn't opened it." : `With ${a.you.known} of its ${a.you.of} head coaches${a.you.since ? `, since ${esc(a.you.since)}` : ""}.`}</small></div>`;
  const words = d.fog
    ? `<p class="grd-note">${esc(a.public)}</p><p class="grd-note dim">Fog: the public view shows here (rosters, stars, box scores). What its coaches say, and what the area is like, opens when you are Known with someone there. A school visit does it.</p>`
    : `<p class="grd-note">${esc(a.public)}${a.words.length ? ` ${esc(a.words.map((w) => w.charAt(0).toUpperCase() + w.slice(1)).join(". "))}.` : ""}</p>`;
  const who = d.fog
    ? `<div class="grd-lab2">Biggest schools, by the public view</div><div class="grd-rows tight">${d.public.map((s) => `<div class="grd-row" data-go="groundschool" data-id="${s.school}">${gdIni(s.name, 26)}<div><b>${esc(s.name)}</b><small>${esc(s.town)} · ${numText(s.enrollment)} students</small></div><span class="grd-lv">Stranger <i><b></b><b></b><b></b></i></span></div>`).join("")}</div>`
    : `<div class="grd-lab2">Who matters here</div><div class="grd-rows tight">${d.people.map((p) => `<div class="grd-row" data-go="groundperson" data-kind="${esc(p.who.kind)}" data-id="${p.who.id}">${gdIni(p.name, 26)}<div><b>${esc(p.name)}</b><small>${esc(p.role)}</small></div>${gdLv(p.level, p.level.n ? "you" : "")}</div>`).join("") || stEmpty("", "No head coaches on file here.")}</div>`;
  const cells = `<div class="grd-kv c3"><div><span>From campus</span><b>${esc(d.trip.replace(/^a /, "A "))}</b><small>${d.a_day} school${d.a_day === 1 ? "" : "s"} a day</small></div><div><span>Signed</span><b class="tn">${d.signed}</b><small>since ${x.season - 3}</small></div><div><span>Schools</span><b class="tn">${d.schools}</b><small>${d.heads} head coaches</small></div></div>`;
  return `<section class="grd-pb grd-detail"><div><div class="st-label">Selected area</div><h2 class="grd-h">${esc(d.name)}</h2><div class="grd-sub">${esc(d.nickname)}${d.codes && !d.nickname.includes(d.codes.split(",")[0]) ? ` · area code ${esc(d.codes)}` : ""} · ${esc(d.counties)}</div></div>
    <div class="grd-kv c2">${lead}${you}</div>${words}<div class="grd-hr"></div>${who}${cells}</section>`;
}

// A school as a place (GR11), in the glass look with the school's colors.
screens.groundschool = async (args) => {
  const x = await api("ground_school", { id: args.id });
  const s = x.school;
  title(s.name, `${s.town}, ${s.state}`);
  const [c1, c2] = s.colors;
  const folks = x.folks.map((p) => `<div class="grd-person${p.head ? " head" : ""}" data-go="groundperson" data-kind="${esc(p.who.kind)}" data-id="${p.who.id}" style="cursor:pointer">${gdIni(p.name, 40)}<div class="grd-pb2"><b>${esc(p.name)}</b><small>${esc(p.role)}</small>${p.why ? `<small class="why">${esc(p.why)}</small>` : '<small class="why dim">Nobody on your staff has dealt with him yet.</small>'}${p.moment ? `<p class="grd-q ${p.moment.good ? "" : "bad"}">${esc(p.moment.words)} <small>${esc(p.moment.date)}</small></p>` : ""}</div>${gdLv(p.level, p.level.n ? "you" : "")}</div>`).join("");
  const maxk = Math.max(1, ...x.went.map((w) => w.kids));
  const went = x.went.length ? x.went.map((w) => `<div class="grd-went"><span class="grd-sw" style="background:${gdTone(w.color, 0.9)}"></span><b>${teamLinkById(w)}</b><span class="grd-bar"><i style="width:${Math.max(6, Math.round(100 * w.kids / maxk))}%;background:${gdTone(w.color, 0.9)}"></i></span><span class="tn">${w.kids}${w.drafted ? ` · ${w.drafted} drafted` : ""}</span></div>`).join("") : stEmpty("", "Nobody from here has gone on in this world's years.");
  const seasons = x.seasons.map((z) => `<div class="grd-ssn"><span class="tn">${z.year}</span><b class="tn">${z.w}-${z.l}</b>${z.state_title ? '<span class="grd-chip gold">State champs</span>' : z.title ? `<span class="grd-chip">${esc(z.title)}</span>` : ""}</div>`).join("");
  const mine = x.signees.length ? x.signees.slice(0, 12).map((p) => `<div class="grd-ssn">${p.player ? `<a data-go="player" data-id="${p.player}">${esc(p.name)}</a>` : esc(p.name)}<span class="dim">${esc(p.pos)} · class of ${p.class}</span></div>`).join("") : stEmpty("", "You haven't signed anyone from here.");
  const moreMine = x.signees.length > 12 ? `<small class="dim">and ${x.signees.length - 12} more.</small>` : "";
  const legends = x.legends.length ? x.legends.map((p) => `<div class="grd-ssn">${esc(p.name)}<span class="dim">${esc(p.pos)} · ${esc(p.what)}</span></div>`).join("") : "";
  const facts = [
    s.big ? "In the state's biggest classification" : "", s.private ? "Private" : "Public", `${numText(s.enrollment)} students`,
    s.state_titles ? `${s.state_titles} state title${s.state_titles === 1 ? "" : "s"}` : "", x.trip,
  ].filter(Boolean);
  const tape = `Season records back to ${x.first_season || "the start of this world"}. Film online (Hudl) from 2008: before it, a small school's tape was what its coach could send.`;
  return `<div class="sl grd"><div class="grd-room" style="--c1:${esc(c1)};--c2:${esc(c2)}">
    <div class="grd-glass grd-hero"><div class="grd-crest" style="background:linear-gradient(160deg,${esc(c1)},${esc(c2)})">${esc((s.name.match(/[A-Z]/g) || ["?"]).slice(0, 2).join(""))}</div>
      <div><div class="st-label">${esc(x.area.nickname)} · <a data-go="ground" data-args='${esc(JSON.stringify({ state: s.state, area: x.area.code }))}'>${esc(x.area.name)}</a></div><h1>${esc(s.name)}</h1><div class="grd-sub">${esc(s.town)}, ${esc(s.state_name)} · ${facts.map(esc).join(" · ")}</div></div></div>
    <div class="grd-cols"><div class="grd-glass"><h2>The people</h2>${folks}${x.head_since ? `<small class="dim">Head coach ${sinceYear(x.head_since)}.</small>` : ""}</div>
      <div class="grd-glass"><h2>Where its kids went</h2><div class="grd-rows tight">${went}</div><small class="dim">${x.kids} on to college, ${x.drafted} drafted.</small></div>
      <div class="grd-glass"><h2>Its seasons</h2>${seasons || stEmpty("", "No seasons on file.")}<small class="dim">${esc(tape)}</small></div></div>
    <div class="grd-cols two"><div class="grd-glass"><h2>Yours from here</h2>${mine}${moreMine}</div><div class="grd-glass"><h2>Its legends</h2>${legends || stEmpty("", "None the world remembers yet.")}</div></div></div></div>`;
};
const teamLinkById = (w) => `<a data-go="team" data-kind="college" data-id="${w.program}">${esc(w.name)}</a>${w.yours ? " (yours)" : ""}`;

// Layers, areas and the state picker.
Object.assign(CORE_MORE, {
  gdarea: (el) => {
    S.route.args = { ...S.route.args, area: el.dataset.area, side: "areas" };
    refresh(el);
  },
  gdside: (el) => {
    S.route.args = { ...S.route.args, side: el.dataset.v };
    refresh(el);
  },
  gdmore: (el) => { keep("gdmore", {})[el.dataset.k] = true; refresh(el); },
  gdlayer: (el) => {
    const L = gdLayers();
    L[el.dataset.k] = !L[el.dataset.k];
    refresh(el);
  },
  gdhome: () => { S.route.args = {}; refresh(); },
});
document.addEventListener("change", (ev) => {
  const el = ev.target.closest && ev.target.closest(".grd-state");
  if (!el) return;
  S.route.args = { state: el.value, side: "areas" };
  refresh(el);
});
document.addEventListener("keydown", (ev) => {
  if ((ev.key === "Enter" || ev.key === " ") && ev.target.matches && ev.target.matches(".grd-area")) { ev.preventDefault(); ev.target.dispatchEvent(new MouseEvent("click", { bubbles: true })); }
});

// After the page draws: crowded labels shrink to a name, then hide (the list
// beside lists every area and picks it).
(() => {
  const after0 = afterRender;
  afterRender = function () {
    after0();
    // The map is drawn in its own units and scaled to the window: marks that
    // must stay readable (dots, lines, rival names) are sized by that scale.
    const svg = document.querySelector(".grd-svg");
    if (svg && svg.clientWidth) {
      const k = svg.viewBox.baseVal.width / svg.clientWidth;
      svg.querySelectorAll("circle").forEach((c) => c.setAttribute("r", (c.classList.contains("grd-sig") ? 4.2 : 3.8) * k));
      svg.querySelectorAll(".grd-rv").forEach((e) => { e.style.fontSize = `${11.5 * k}px`; e.style.strokeWidth = `${3 * k}px`; });
      svg.querySelectorAll("line").forEach((e) => { const sel = e.getAttribute("opacity") > 0.9; e.setAttribute("stroke-width", (sel ? 2 : 1.5) * k); e.setAttribute("stroke-dasharray", `${2 * k} ${5 * k}`); });
      svg.querySelector(".grd-selp")?.setAttribute("stroke-width", 2.4 * k);
      svg.querySelector(".grd-bord")?.setAttribute("stroke-width", 1.1 * k);
      svg.querySelector(".grd-edge")?.setAttribute("stroke-width", 1.4 * k);
    }
    const labs = [...document.querySelectorAll(".grd-lab")];
    if (!labs.length) return;
    const placed = [];
    const clash = (r) => placed.some((q) => !(r.right < q.left || r.left > q.right || r.bottom < q.top || r.top > q.bottom));
    for (const l of labs) {
      l.classList.remove("compact", "hid");
      let r = l.getBoundingClientRect();
      if (clash(r) && !l.classList.contains("sel")) {
        l.classList.add("compact");
        r = l.getBoundingClientRect();
        if (clash(r)) { l.classList.add("hid"); continue; }
      }
      placed.push(r);
    }
  };
})();
