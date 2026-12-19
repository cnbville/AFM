// The drawing for a squadboards depth response. No lineup decisions live here.
// Positions are the cleats in percent of the Formation artboard. Repeated
// spots (DT, TE, etc.) have distinct anchors in AFM's board order.
const sbDepthField = (() => {
  const ratio = 1922 / 818;
  const at = (slot, x, y, pose = "wide", side = "") => ({ slot, x, y, pose, side });
  const line = (xs) => xs.map((x, i) => at(["LT", "LG", "C", "RG", "RT"][i], x, 58,
    ["line", "line guard flip", "line center", "line guard", "line flip"][i]));
  const heavy = (goal) => [
    at("QB", goal ? 50 : 48, 80, "pass", "right"),
    ...line(goal ? [29, 39.5, 50, 60.5, 71] : [29, 38.5, 48, 57.5, 67]),
    at("TE", 17, 60, "run"), at("TE", 81, 60, "run flip"), at("TE", 93, 60, "run flip"),
    ...(goal ? [at("FB", 39, 97, "run", "left"), at("RB", 61, 97, "run flip", "right")]
      : [at("RB", 48, 98.85, "run", "left")]),
  ];
  const front = [at("LE", 24, 57, "line"), at("DT", 40, 56, "line guard flip"),
    at("DT", 56, 56, "line guard"), at("RE", 72, 57, "line flip")];
  const corner = (x) => at("CB", x, 68, x > 50 ? "wide flip" : "wide");
  const safeties = [at("FS", 37, 97, "wide", "left"), at("SS", 61, 97, "wide flip", "right")];
  const coverage = [corner(7), at("NICKEL", 81, 79, "run flip"), corner(93), ...safeties];
  const row = (slot, xs, y, pose) => xs.map((x) => at(slot, x, y, pose + (x > 50 ? " flip" : "")));
  const shapes = {
    offense: [
      at("QB", 46.5, 80, "pass", "right"), at("RB", 46.5, 98.85, "run", "left"),
      at("X", 6.6, 61), at("Z", 93.4, 71.8, "wide flip"), at("SLOT", 81.85, 81.6, "run flip"),
      at("TE", 73.35, 60, "run"), ...line([25, 35.9, 46.5, 56.3, 64.7]),
    ],
    jumbo: heavy(false),
    goal_line_o: heavy(true),
    defense: [...front, at("SAM", 64, 78, "run flip", "right"), at("MIKE", 48, 78, "run", "right"),
      at("WILL", 32, 78, "run", "left"), corner(7), corner(93), ...safeties],
    nickel: [...front, at("MIKE", 40, 78, "run", "left"), at("WILL", 56, 78, "run flip", "right"), ...coverage],
    dime: [...front, at("MIKE", 48, 78, "run", "right"), corner(7), at("NICKEL", 81, 79, "run flip"),
      at("DIME", 15, 79, "run"), corner(93), ...safeties],
    goal_line_d: [
      at("LE", 24, 58, "line"), at("DT", 37, 57, "line"), at("NT", 50, 56, "line center"),
      at("DT", 63, 57, "line flip"), at("RE", 76, 58, "line flip"), at("SAM", 68, 78, "run flip", "right"),
      at("MIKE", 50, 78, "run", "right"), at("WILL", 32, 78, "run", "left"), corner(7), corner(93),
      at("SS", 50, 97, "wide", "left"),
    ],
    specialists: [at("K", 25, 73), at("P", 48, 86), at("LS", 75, 58, "line")],
    field_goal: [
      at("K", 39, 96, "wide", "left"), at("H", 50, 80, "line", "right"), at("LS", 50, 56, "line center"),
      at("LT", 29, 58, "line"), at("LG", 39.5, 57, "line guard flip"),
      at("RG", 60.5, 57, "line guard"), at("RT", 71, 58, "line flip"),
      ...row("TE", [19, 81], 60, "line"), ...row("WING", [8, 92], 67, "run"),
    ],
    kick_cover: [at("K", 50, 90), ...[6, 15, 24, 33, 42, 58, 67, 76, 85, 94]
      .map((x, i) => at(i < 5 ? "L" + (5 - i) : "R" + (i - 4), x, 59, i < 5 ? "run" : "run flip"))],
    punt_cover: [
      at("P", 50, 97, "wide", "left"), at("LS", 50, 56, "line center"), ...row("GUNNER", [7, 93], 60, "wide"),
      at("PP", 61, 78, "run flip", "right"), ...row("WING", [19, 81], 63, "run"),
      ...row("GUARD", [40, 60], 57, "line"), ...row("TACKLE", [30, 70], 58, "line"),
    ],
    kick_return: [
      at("KR", 50, 97, "wide", "right"), at("UP", 36, 90, "run", "left"),
      at("WEDGE", 18, 75, "run", "left"), at("WEDGE", 50, 75, "run", "right"),
      at("WEDGE", 82, 75, "run flip", "right"), ...row("FRONT", [7, 24, 41, 59, 76, 93], 55, "wide"),
    ],
    punt_return: [at("PR", 50, 97), ...row("JAM", [7, 93], 62, "wide"),
      ...row("RUSH", [20, 32, 44, 56, 68, 80], 56, "line"),
      at("HOLD", 30, 80, "run", "left"), at("HOLD", 70, 80, "run flip", "right")],
  };

  const bound = (x, lo, hi) => Math.min(hi, Math.max(lo, x));
  function fit(row, p, offense, over) {
    if (over) return { size: 6.9, build: 1 };
    const line = row.pose.startsWith("line"), qb = row.pose === "pass";
    const [height, weight] = line ? [76, 310] : qb ? [76, 225] : row.slot === "TE" ? [76, 250]
      : row.pose.startsWith("run") ? [71, 215] : [73, 200];
    // Dimensions come from the same public measurements as the player's
    // panel. Limit foreshortening for small players and crowded formations.
    const scale = bound((p?.height_in || height) / height, 0.94, 1.035);
    const build = bound(Math.sqrt((p?.weight_lb || weight) / weight) / scale, 0.91, 1.1);
    const size = line ? (offense ? 7.36 : 7) : qb ? 9.4 : offense ? 8.6 : 7.5;
    return { size: size * scale, build };
  }

  function layout(x, over) {
    const shape = shapes[x.form];
    if (!shape || shape.length !== x.slots.length || shape.some((r, i) => r.slot !== x.slots[i].slot)) return null;
    const off = x.tab === "offense";
    const rows = shape.map((r, i) => ({ ...r, ...fit(r, x.slots[i].picks[0], off, over) }));
    if (over) {
      for (const r of rows) {
        if (off) {
          r.y = r.slot === "QB" ? 68 : r.side ? 91 : r.slot === "SLOT" ? 62 : r.slot === "Z" ? 46 : 39;
          if (r.slot === "FB") r.x = 34;
          if (r.slot === "RB" && x.form === "goal_line_o") r.x = 66;
        // Leave space for the name and the private-plan line above the
        // front, including the first rank of a kickoff return.
        } else r.y = 31 + (r.y - 55) * 1.48;
      }
    } else if (off) {
      const qb = rows[0], rb = rows.find((r) => r.slot === "RB");
      if (qb.x === rb.x) qb.y = Math.min(qb.y, rb.y - (rb.size * 0.84 + 0.72) * ratio);
      const snap = qb.y - (qb.size + 0.55) * ratio;
      for (const r of rows) {
        if (r.pose.startsWith("line")) r.y = snap + (r.slot === "C" ? 0 : r.pose.includes("guard") ? 0.32 : 0.6) * ratio;
        if (r.slot === "TE" || r.slot === "X") r.y = snap + (r.slot === "TE" ? 1.4 : 1.85) * ratio;
      }
    }
    return rows;
  }

  // The number pairs share a yard line and mirror across the midfield axis.
  // These are projected coordinates in the stadium artwork's native space.
  const yards = [
    [342.69645, 260, 0.114935, 0.181, 0.5], [312.57205, 307.44, 0.1415533, 0.2229186, 0.5635696],
    [271.03035, 372.86, 0.1834796, 0.2889443, 0.6512324], [206, 475.27, 0.2612623, 0.4114366, 0.7884618],
    [94.44955, 650.94, 0.4292212, 0.6759389, 1.0238596],
  ];
  const numbers = yards.map(([x, y, a, b, c], i) => [1, -1].map((side) =>
    `<g transform="matrix(${-a} ${side * b} ${-side * c} 0 ${side === 1 ? x : 1922 - x} ${y})"><text x="-32" y="34.5">${i + 1}</text><text x="32" y="34.5">0</text></g>`).join("")).join("");
  const hashes = Array.from({ length: 23 }, (_, i) => [36, 681, 1241, 1886].map((x) =>
    `M${x - 12} ${13 + 36 * i}h24`).join("")).join("");
  const ends = [49, 409, 769].map((y, i) => [119, 1803].map((x) =>
    `<text transform="translate(${x} ${y}) rotate(${x < 900 ? 90 : -90})" y="18">${30 + 10 * i}</text>`).join("")).join("");
  const fieldInk = `<svg class="df-yards" viewBox="0 0 1922 818" aria-hidden="true">${numbers}</svg>
    <svg class="topField" viewBox="0 0 1922 818" aria-hidden="true"><path stroke="#f8f6e8" stroke-opacity=".48" stroke-width="2" d="${hashes}"/>
    <g fill="#f3f1db" fill-opacity=".41" font-weight="850" font-size="54" text-anchor="middle">${ends}</g></svg>`;

  function read(p) {
    return p?.read ? `<b${rrAttrs({ p: p.id, k: "ovr" }, ...p.read)}>${rpair(p.read)}</b>` : "–";
  }
  function availability(p) {
    if (p?.health === "out") return '<span class="sb-tag df-tag bad">OUT</span>';
    if (p?.health === "limited") return '<span class="sb-tag df-tag warn">Q</span>';
    return "";
  }
  function title(s, p) {
    const leaving = s.plan_change?.leaving;
    return esc([s.pos_full, p?.name || "Open", p?.class, p?.size, p?.health_why, s.plan_change?.status,
      leaving && leaving + " departs", !s.controls && "Head coach’s call"].filter(Boolean).join(" · "));
  }
  function render(x, sel, cf, over) {
    const rows = layout(x, over);
    if (!rows) return null; // An unknown board still has the regular AFM plates.
    const bk = !!(x.base || x.package);
    const matches = (p) => !cf || cf === "ALL" || p?.grp === cf;
    const athletes = x.slots.map((s, i) => {
      const p = s.picks[0], row = rows[i], selected = i === sel, status = s.plan_change?.status;
      const data = { ...row, alpha: !p || matches(p) ? 1 : 0.24 };
      const marker = over && p && p.num == null;
      const info = status ? `<span class="future ${status}">${esc(status)}</span>` : read(p);
      const detail = p && (selected || status) ? `<span class="smalltype">${selected ? esc(p.class) : ""}${info}</span>` : "";
      const classes = [row.pose, row.side, row.side && "back", selected && "selected", !p && "vacant",
        !s.controls && "sb-lock", x.form !== "offense" && "dense"].filter(Boolean).join(" ");
      const label = title(s, p);
      return `<div class="human df-athlete ${classes}" tabindex="0" role="button" aria-pressed="${selected}" aria-label="${label}" title="${label}"
        data-position="${esc(s.slot)}" data-act="sbspot" data-target="${esc(JSON.stringify(data))}"${sbCell(s, s.k, 1, p, bk)}>
        <span class="jersey ${marker ? "df-marker" : ""}">${esc(marker ? s.slot : p?.num)}</span>
        <span class="caption">${detail}<span class="surname">${esc(p?.last || "Open")}${sbStar(p)}${availability(p)}</span>
        ${marker ? "" : `<span class="df-role">${esc(s.slot)}</span>`}</span></div>`;
    }).join("");
    const color = x.team.colors?.[0];
    const kit = /^#[a-f0-9]{6}$/i.test(color) ? color : "#73000a";
    const pitch = `<div class="df-pitch${over ? " aerial" : ""}" data-rive="depth" data-kit="${kit}" inert>
      <div class="rvs-stage df-stage"></div><div class="zone">${esc(x.team.name)}</div>${fieldInk}<div class="lineup">${athletes}</div></div>`;

    // Keep every staff range and drop target available underneath the field.
    function depthRow(s) {
      const cells = [1, 2, 3].map((n) => {
        const p = s.picks[n - 1];
        const dim = p && !matches(p) ? " dim" : "";
        return `<span class="df-cell${s.controls ? "" : " sb-lock"}${dim}" title="${title(s, p)}"${sbCell(s, s.k, n, p, bk)}>
          <span>${p ? playerLink(p.id, p.last, "Development") : "–"}${sbStar(p)}${availability(p)}</span>${p ? read(p) : ""}</span>`;
      }).join("");
      const by = s.by ? `<span class="hp-by df-by ${s.by.toLowerCase()}">${esc(s.by)}</span>` : "";
      return `<div class="df-row${s.k === sel ? " on" : ""}" data-act="sbspot" data-k="${s.k}">
        <button type="button" aria-label="Inspect ${esc(s.pos_full)}" aria-pressed="${s.k === sel}">${esc(s.slot)}${by}</button>${cells}</div>`;
    }
    const split = x.slots.length > 6 ? Math.ceil(x.slots.length / 2) : x.slots.length;
    const groups = [x.slots.slice(0, split), x.slots.slice(split)].filter((g) => g.length);
    const head = '<div class="df-row head sb-lbl"><span>Spot</span><span>First</span><span>Second</span><span>Third</span></div>';
    const departures = x.slots.filter((s) => s.plan_change?.leaving)
      .map((s) => esc(s.slot + " " + s.plan_change.leaving));
    const note = departures.length ? `<div class="df-leaving"><b>Departures</b> ${departures.join(" · ")}</div>` : "";
    const order = `<div class="df-order" role="group" aria-label="Depth order">
      ${groups.map((g) => `<div>${head}${g.map(depthRow).join("")}</div>`).join("")}${note}</div>`;
    return { pitch, order };
  }
  return { render, layout };
})();
