/* The signed Atlas scene takes only drawing coordinates and paint. AFM
 * supplies the map, the calendar, the order of the contacts and the text. */
"use strict";

const groundAtlas = (() => {
  // The shared bridge handles the runtime, settings, canvas and slots.
  const scene = {
    file: "scenes/Atlas.riv", artboard: "Atlas", stateMachine: "Ground", viewModel: true,
    // Keep the large relief close to its 1000 px design size on Retina.
    // Pins, labels and the rest of the report stay at native resolution.
    get pixelRatio() { return Math.min(window.devicePixelRatio || 1, 1.25); },
    slots: [
      ["geometry", "string", f => f.geometry],
      ...["studio","visits","opening","yaw","pitch","pick","lift","zoom","light"]
        .map(key => [key, "number", f => f[key]])
    ],
    out: {}, nativeControls: true,
    present(m) {
      if (!m.vm) throw Error("Missing Atlas view model");
      rvPush(m);
      if (m.missing.size) throw Error("Incomplete Atlas bindings");
    },
    visibility(m, visible) { m.host.riveVisibility?.(visible); },
    dispose(m) { m.host.riveDispose?.(); }
  };

  // Cartographic seams can split a county outline into several arcs.
  // Join their matching ends, leaving detached islands on the same plate.
  const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
  function outlines(d, transform) {
    const parts = d.split("Z").filter(Boolean).map(path =>
      Array.from(path.matchAll(/(-?[\d.]+),(-?[\d.]+)/g), m => [+m[1], +m[2]])
    ).filter(points => points.length > 1);
    const result = [];
    while (parts.length) {
      const arc = parts.shift();
      while (parts.length && distance(arc[0], arc.at(-1)) > 0.15) {
        let join = -1, gap = Math.min(7, distance(arc[0], arc.at(-1)));
        for (const [i, other] of parts.entries()) {
          const delta = distance(other[0], arc.at(-1));
          if (delta < gap && distance(other[0], other.at(-1)) > 0.15) { join = i; gap = delta; }
        }
        if (join < 0) break;
        arc.push(...parts.splice(join, 1)[0]);
      }
      if (arc.length < 3) continue;
      const area = arc.reduce((sum, [x, y], i) => sum + arc.at(i - 1)[0] * y - arc.at(i - 1)[1] * x, 0);
      if (area < 0) arc.reverse();
      result.push(arc.flatMap(transform));
    }
    return result;
  }

  // A plate is an area. Its pin represents its latest known contact.
  // Constrain the symbol to the state and leave room for the campus model.
  function layout(art, state, report) {
    const {w, h} = art.projection, scale = Math.min(782 / w, 594 / h);
    const xy = ([x, y]) => [395 + (x - w/2)*scale, 292 + (y - h/2)*scale].map(v => +v.toFixed(1));
    const at = point => xy(gdPt(art, ...point));
    const inBounds = ([x,y]) => x >= 0 && x <= 790 && y >= 0 && y <= 590;
    const origin = at(report.campus);
    // On an away sheet the campus sits just outside the state, on the
    // side facing home. The legend identifies the origin of the routes.
    const campus = state.home && inBounds(origin) ? origin : [origin[0] < 395 ? 87 : 703, origin[1] < 292 ? 85 : 493];
    const sites = [campus], plates = [], rows = [];
    let home = 1, near = Infinity;
    for (const [index, area] of state.areas.entries()) {
      const polys = outlines(art.areas[area.code]?.d || "", xy);
      const center = at(area.label);
      const last = area.contacts.at(-1);
      const pin = last ? at(last.place) : center;
      if (distance(center, campus) < near) { near = distance(center, campus); home = index + 1; }
      // When the high school shares the campus town, prefer the area's
      // label, then an offset. This is a symbol, never a new school.
      let anchor = inBounds(pin) ? pin : center;
      const gap = p => Math.min(...sites.map((s, i) => distance(p,s) / (i ? 61 : 121)));
      if (gap(anchor) < 1 && gap(center) > gap(anchor)) anchor = center;
      if (gap(anchor) < 1) {
        const base = anchor;
        for (let k = 0; k < 12; ++k) {
          const candidate = [Math.round(base[0]+100*Math.cos(k*Math.PI/6)), Math.round(base[1]+100*Math.sin(k*Math.PI/6))];
          if (inBounds(candidate) && gap(candidate) > gap(anchor)) anchor = candidate;
        }
      }
      sites.push(anchor);
      plates.push(polys);
      rows.push([anchor, ...polys].join(";"));
    }
    const color = /^#?([a-f0-9]{6})$/i.exec(report.color);
    const rgb = (color?.[1] || "2f6fff").match(/../g).map(s => parseInt(s,16));
    const geometry = [[...rgb, ...campus, home], ...rows].join("|");
    return {sites, plates, home, geometry};
  }

  // Same orthographic camera as Relief.luau at rest. Positions stay in
  // artboard space so the browser can set real Archivo text over the map.
  function project(view, [x,y], z) {
    const angle = 0.11 + view.yaw, a = Math.sin(angle), b = Math.cos(angle);
    const depth = 0.736 + view.pitch;
    return [500 + 1.13 * (b*(x-395) - a*(y-285)),
      340 + 1.13 * ((a*(x-395)+b*(y-285))*depth - z*Math.sqrt(1-depth*depth))];
  }

  // AFM advances the shot only while the shared renderer can display it.
  // Wait for the first terrain frame after the signed export's splash.
  function renderer(host, view, sheet, ready, visibility, fallback) {
    let closed = false, painted = false, idle, probeFrame, timeout;
    const sample = document.createElement("canvas");
    sample.width = 24;
    sample.height = 16;
    const probe = sample.getContext("2d", {willReadFrequently:true});
    let nextProbe = 0;
    host.riveFeed = {...view, geometry:sheet.geometry};
    host.dataset.rive = "ground";
    rvStart(host);
    const m = RIVE.live.ground;
    function close() {
      closed = true;
      clearTimeout(timeout);
      clearTimeout(idle);
      cancelAnimationFrame(probeFrame);
      delete host.dataset.rive;
      delete host.riveVisibility;
      delete host.riveDispose;
      delete host.riveFeed;
      // A redraw can already have given the same scene a new host.
      if (RIVE.live.ground === m && m.host === host) rvStop("ground");
    }
    function fail() {
      if (closed) return;
      close();
      if (host.isConnected) fallback();
    }
    function paint(next = host.riveFeed) {
      if (closed) return;
      Object.assign(host.riveFeed, view, {geometry:next.geometry});
      if (!m.vm) return;
      try {
        rvPush(m);
        if (m.missing.size) return fail();
        if (painted) {
          clearTimeout(idle);
          idle = setTimeout(() => {
            if (RIVE.live.ground !== m || m.host !== host) return;
            m.rive.pause();
          }, 100);
        }
      } catch (error) { console.warn("Ground map", error); fail(); }
    }
    function check(now) {
      if (closed || !host.isConnected || painted) return;
      if (RIVE.live.ground !== m || !m.canvas.isConnected) return fail();
      if (m.vm && m.visible && now >= nextProbe) {
        // Reading back a WebGL surface is costly. Check only during startup.
        nextProbe = now + 100;
        try {
          if (m.missing.size) return fail();
          probe.clearRect(0,0,24,16);
          probe.drawImage(m.canvas,0,0,24,16);
          const pixels = probe.getImageData(0,0,24,16).data;
          let terrain = 0;
          for (let i=0; i<pixels.length; i+=4) if (pixels[i+3] > 170 && pixels[i+2]-pixels[i] > 5) ++terrain;
          if (terrain >= 4) {
            clearTimeout(timeout);
            painted = true;
            m.canvas.dataset.ready = "true";
            ready();
            return;
          }
        } catch (error) { console.warn("Ground drawing", error); return fail(); }
      }
      probeFrame = requestAnimationFrame(check);
    }
    // A failed load also disposes the scene before its first visibility event.
    host.riveDispose = fail;
    host.riveVisibility = visible => {
      visibility(visible);
      if (painted) {
        if (visible) paint();
        return;
      }
      clearTimeout(timeout);
      cancelAnimationFrame(probeFrame);
      if (visible) {
        timeout = setTimeout(fail, 10000);
        probeFrame = requestAnimationFrame(check);
      }
    };
    host.riveVisibility(m.visible);
    // Keep a stalled runtime from blocking the requested screen.
    if (!m.ready) timeout = setTimeout(() => {
      if (!m.ready && !document.hidden) fail();
    }, 10000);
    return {paint, close};
  }
  return {layout, project, scene, renderer};
})();
