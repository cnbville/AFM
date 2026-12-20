// Formation.riv has eleven Athlete instances and an extra one for a single
// substitution. Their property names and foot anchors are fixed in the file.
RV_SCENES.depth = (() => {
  const names = ["quarterback", "back", "split", "flanker", "slot", "tight", "leftTackle", "leftGuard",
    "center", "rightGuard", "rightTackle", "sub"];
  const anchors = [[894, 667], [894, 807], [127, 534], [1795, 587], [1573, 667], [1410, 537],
    [481, 524], [690, 524], [894, 524], [1082, 524], [1244, 524], [894, 957]];
  const types = {
    dx: "number", dy: "number", widthScale: "number", heightScale: "number", visibility: "number",
    marker: "number", team: "color", figure: "number", direction: "number", block: "number",
    pass: "number", run: "number", wide: "number", selected: "boolean",
  };
  const slots = [["overhead", "boolean", (f) => f.depth?.overhead]];
  names.forEach((name, i) => {
    for (const [k, type] of Object.entries(types)) {
      slots.push([name + "/" + k, type, (f) => f.depth?.players[i]?.[k]]);
    }
  });

  // Leave the original garnet kit unchanged. For other teams, shade the
  // jersey fabric only, in memory, once at load. Keep the white trim,
  // skin, shadows and the transparent boundaries of the atlas intact.
  async function uniform(bytes, color) {
    const image = await createImageBitmap(new Blob([bytes]));
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const ctx = canvas.getContext("2d");
    ctx.drawImage(image, 0, 0);
    image.close();
    const pixels = ctx.getImageData(0, 0, canvas.width, canvas.height);
    const p = pixels.data;
    const rgb = [color >> 16 & 255, color >> 8 & 255, color & 255];
    for (let k = 0; k < p.length; k += 4) {
      const r = p[k], g = p[k + 1], b = p[k + 2];
      if (!p[k + 3] || r < 24 || r < 1.45 * Math.max(g, b) || b < 0.78 * g) continue;
      const strength = Math.min(1, (r - Math.max(g, b)) / 65);
      const light = (r - g) / 115;
      for (let j = 0; j < 3; j++) p[k + j] += strength * (g + light * rgb[j] - p[k + j]);
    }
    ctx.putImageData(pixels, 0, 0);
    const png = await new Promise((ok) => canvas.toBlob(ok, "image/png"));
    canvas.width = canvas.height = 0;
    return new Uint8Array(await png.arrayBuffer());
  }
  // Cache only the two immutable local files (6.37 MiB) with the page.
  // WebKit can retain another response buffer on each visit otherwise.
  let files;
  async function readAsset(path) {
    const response = await fetch(path);
    if (!response.ok) throw Error("Missing " + path);
    return response.arrayBuffer();
  }
  // Decoding an image creates a browser object URL. Reuse the three
  // decoded textures on remount. Keep only the most recent uniform color.
  const textures = new Map();
  function texture(name, bytes, color) {
    const last = textures.get(name);
    if (last?.color === color) return last.image;
    if (last) last.image.then((img) => img.unref(), () => {});
    // Rive lends us the embedded bytes only for the loader callback.
    const source = new Uint8Array(bytes);
    const image = (async () => {
      const data = color === null ? source : await uniform(source, color);
      const img = await window.rive.decodeImage(data);
      try { await img.decoded; } catch (e) { img.unref(); throw e; }
      return img;
    })();
    textures.set(name, { color, image });
    image.catch(() => {
      if (textures.get(name)?.image === image) textures.delete(name);
    });
    return image;
  }
  async function assets(m) {
    files ||= Promise.all([readAsset(m.def.file), readAsset("scenes/depth-line.png")])
      .catch((e) => { files = null; throw e; });
    const [buffer, pose] = await files;
    const line = new Uint8Array(pose);
    const color = parseInt(m.host.dataset.kit.slice(1), 16);
    const pending = [];
    function loader(asset, bytes) {
      if (!asset.isImage || !["Stadium", "Linemen", "Skill positions"].includes(asset.name)) return false;
      const tint = asset.name === "Stadium" || color === 0x73000a || typeof createImageBitmap !== "function" ? null : color;
      pending.push(texture(asset.name, asset.name === "Linemen" ? line : bytes, tint).then((img) => {
        if (RIVE.live[m.name] === m) asset.setRenderImage(img);
      }));
      return true;
    }
    return { buffer, loader, ready: () => Promise.all(pending) };
  }

  function prepare(m) {
    if (!m.vm) throw Error("The Formation view model is missing");
    // The exported bench preset only defines visibility. Bind a full
    // Athlete instance before looking up any of its nested properties.
    if (!m.vm.number("sub/dx")) {
      const sub = m.rive.viewModelByName("Athlete").defaultInstance();
      sub.number("visibility").value = 0;
      if (!m.vm.replaceViewModel("sub", sub)) throw Error("Missing substitution component");
    }
    // Validate even the inactive slots. An empty spot may only receive
    // visibility and selection until the next personnel change.
    for (const [path, type] of slots) {
      if (!m.vm[type](path)) throw Error("Missing Formation property " + path);
    }
    m.entries = new Map();
    m.color = parseInt("ff" + m.host.dataset.kit.slice(1), 16);
  }

  // The Rive transform and the native name/number share a single foot
  // position. Morph each athlete into a true circle in the overhead view.
  const dimensions = { line: [1.105, 1], guard: [1.15, 0.945], center: [1.165, 0.915],
    pass: [1.18, 1], run: [1.092, 1], wide: [1.11, 1] };
  function place(e, color) {
    const { el, pose, index, now } = e;
    const { x, y, size, alpha, mix, build } = now;
    el.style.left = x + "%";
    el.style.bottom = 100 - y + "%";
    el.style.opacity = alpha;
    el.style.setProperty("--size", size + "cqw");
    const [baseX, baseY] = anchors[index];
    const scale = size / 100 * 1922 / 144;
    const [width, height] = dimensions[pose.replace(" flip", "").replace("line ", "")];
    return {
      dx: 1922 * x / 100 - baseX, dy: 818 * y / 100 - baseY,
      widthScale: scale * (mix + (1 - mix) * width * build),
      heightScale: scale * (mix + (1 - mix) * height),
      visibility: e.id ? alpha : 0, selected: !!(e.id && e.selected), team: color,
      direction: pose.includes("flip") ? -1 : 1, figure: 1 - mix, marker: mix,
      block: +pose.startsWith("line"), run: +pose.startsWith("run"),
      pass: +pose.startsWith("pass"), wide: +pose.startsWith("wide"),
    };
  }

  // Avoid showing labels over a loading canvas. This probe reads a single
  // patch of turf at startup. The ordinary board stays usable on failure.
  function reveal(m) {
    const show = () => {
      const now = performance.now();
      m.tShown ||= now;
      if (m.back) { m.tBack = Math.round(now - m.back); m.back = 0; }
      m.host.classList.add("ready");
      m.host.removeAttribute("inert");
    };
    if (m.painted) return show();
    if (m.probe || !m.visible) return;
    const sample = document.createElement("canvas");
    sample.width = sample.height = 1;
    const ctx = sample.getContext("2d", { willReadFrequently: true });
    let tries = 0;
    function inspect() {
      m.probe = 0;
      if (RIVE.live[m.name] !== m || !m.visible) return;
      try {
        if (m.canvas.width && m.canvas.height) {
          ctx.drawImage(m.canvas, m.canvas.width * 0.3, m.canvas.height * 0.8, 1, 1, 0, 0, 1, 1);
          const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
          if (a > 180 && g > r && g > b && g > 18) {
            m.painted = true;
            return show();
          }
          if (++tries > 240) throw Error("Formation did not draw");
        }
        m.probe = requestAnimationFrame(inspect);
      } catch (e) { rvFail(m, e); }
    }
    m.probe = requestAnimationFrame(inspect);
  }

  function present(m) {
    if (!m.entries) prepare(m);
    cancelAnimationFrame(m.motion);
    m.motion = 0;
    m.finish = null;
    const layer = m.host.querySelector(".lineup");
    layer.querySelector(".outgoing")?.remove();
    const overhead = m.host.classList.contains("aerial");
    const previous = m.entries;
    const animate = previous.size && m.visible && m.painted && !document.documentElement.classList.contains("calm");
    const entries = m.entries = new Map();
    const jobs = [];
    for (const [index, el] of Array.from(layer.children).entries()) {
      const id = el.dataset.pid, key = id && !entries.has(id) ? id : "cell-" + index;
      const to = { ...JSON.parse(el.dataset.target), mix: +overhead };
      const e = { id, el, index, pose: to.pose, selected: el.getAttribute("aria-pressed") === "true" };
      entries.set(key, e);
      const last = previous.get(key);
      const from = last?.now || (animate ? { ...to, y: to.y + 6, alpha: 0 } : to);
      jobs.push({ e, from, to, enter: !last });
    }
    const leaving = [...previous].filter(([key, e]) => e.id && !entries.has(key));
    const handoff = animate && leaving.length === 1;
    if (handoff) {
      const old = leaving[0][1];
      const el = document.createElement("div");
      el.className = old.el.className + " outgoing";
      el.setAttribute("inert", "");
      el.setAttribute("aria-hidden", "true");
      el.append(...Array.from(old.el.children, (node) => node.cloneNode(true)));
      layer.append(el);
      jobs.push({ e: { ...old, el, index: 11, selected: false }, from: old.now,
        to: { ...old.now, alpha: 0, x: old.now.x - 3, y: old.now.y + 5 }, exit: true });
    }
    const frame = { overhead, players: names.map(() => ({ visibility: 0, selected: false })) };
    const props = ["x", "y", "size", "build", "alpha", "mix"];
    const moving = animate && jobs.some(({ from, to }) => props.some((k) => from[k] !== to[k]));
    const duration = !moving ? 0 : handoff ? 320 : 230;
    const start = performance.now();
    function draw(time) {
      m.motion = 0;
      if (RIVE.live[m.name] !== m) return;
      try {
        const u = duration ? Math.min(1, Math.max(0, (time - start) / duration)) : 1;
        for (const { e, from, to, exit, enter } of jobs) {
          const t = exit ? Math.min(1, u * 2.15) : enter && handoff ? Math.max(0, (u - 0.38) / 0.62) : u;
          const f = t * t * (3 - 2 * t);
          e.now = {};
          for (const k of props) e.now[k] = t === 1 ? to[k] : from[k] + (to[k] - from[k]) * f;
          if (t < 1 && Math.abs(to.x - from.x) > 6) e.now.y += Math.sign(to.x - from.x) * Math.sin(f * Math.PI) * 3;
          frame.players[e.index] = place(e, m.color);
          if (exit && t === 1) e.el.remove();
        }
        RIVE.feed = { ...RIVE.feed, depth: frame };
        rvPush(m);
        if (m.missing.size) throw Error("Incomplete Formation bindings");
        if (u < 1 && m.visible) m.motion = requestAnimationFrame(draw);
        else m.finish = null;
        reveal(m);
      } catch (e) { rvFail(m, e); }
    }
    if (moving) m.finish = () => draw(start + duration);
    draw(start);
  }

  // The runtime pauses its canvas. Pause the HTML transition and first-paint
  // check too. On return, show the latest lineup without replaying old moves.
  function visibility(m, visible) {
    if (!visible) {
      cancelAnimationFrame(m.motion);
      cancelAnimationFrame(m.probe);
      m.motion = m.probe = 0;
    } else if (m.finish) m.finish();
    else reveal(m);
  }

  function dispose(m) {
    visibility(m, false);
    m.finish = null;
    m.host.classList.remove("ready");
    m.host.setAttribute("inert", "");
    if (RIVE.feed) delete RIVE.feed.depth;
  }
  return { file: "scenes/Formation.riv", artboard: "Formation", stateMachine: "Field",
    viewModel: true, nativeControls: true, pixelRatio: 2, park: 10 * 60 * 1000, slots, out: {}, assets, present, visibility, dispose };
})();
