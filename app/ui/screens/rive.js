// Rive scenes (Rive lane R1): a .riv file the screens draw, fed by the game.
//
// The rule: the game decides, Rive only draws what the game says. A scene is
// one entry in RV_SCENES: the file, the artboard and state machine it plays,
// the slots the game fills (view model properties, or state machine inputs for
// older files) and the names the file may call back with (a Rive event, or a
// view model trigger of the same name), each mapped to one game action. The
// contract and how to check a scene: docs/reference/how-it-works/rive.md.
//
// Cost: nothing loads until Settings has animated scenes on and a screen
// draws a scene's host. Then the runtime (vendor/rive, one WebGL context for
// every scene, `useOffscreenRenderer`) and the file load once; a scene draws
// only while its host is on screen and the window is showing, and is cleaned
// up the moment a screen draws without its host.

const RIVE = {
  lib: null, // the runtime's promise
  broken: "", // why scenes are off for this session, "" while they work
  live: {}, // scene name -> the running scene
  feed: null, // the last feed a screen built
  watching: false,
};

// Every scene the game knows. `slots`: [name, type, reader(feed), via] with
// via "vm" (a view model property, the default) or "input" (a state machine
// input); type is number, string, boolean, enum, color or trigger. `out`: a
// name the file calls back with -> what the game does.
const RV_SCENES = {
  ground: groundAtlas.scene,
  // The test scene on Home: Rive's free example "vehicles" (the Jeep that
  // runs its wipers in the rain), the sky behind it set by the hour.
  sky: {
    file: "scenes/vehicles.riv",
    artboard: "Jeep",
    stateMachine: "weather",
    slots: [
      ["Raining", "boolean", (f) => !!(f.weather && f.weather.rain), "input"],
      // A designed scene (a file with a view model) gets these by name.
      ["hour", "number", (f) => f.hour + f.minute / 60],
      ["month", "number", (f) => f.month],
      ["day", "number", (f) => f.day],
      ["temp", "number", (f) => f.weather && f.weather.temp],
      ["wind", "number", (f) => f.weather && f.weather.wind],
      ["rain", "boolean", (f) => f.weather && f.weather.rain],
      ["snow", "boolean", (f) => f.weather && f.weather.snow],
      ["lightning", "boolean", (f) => f.weather && f.weather.lightning],
      ["severe", "boolean", (f) => f.weather && !!f.weather.severe],
      ["place", "string", (f) => f.weather && f.weather.place],
      ["when", "string", (f) => f.when],
    ],
    out: {
      openCalendar: () => go("calendar"),
    },
  },
};

const rvOn = () => prefs.rive === "on" && !RIVE.broken;

// ---------- the runtime ----------
function rvLib() {
  RIVE.lib ||= new Promise((res, rej) => {
    const el = document.createElement("script");
    el.src = "vendor/rive/rive.js";
    el.onload = () => {
      try {
        const r = window.rive;
        r.RuntimeLoader.setWasmUrl(new URL("vendor/rive/rive.wasm", document.baseURI).href);
        r.RuntimeLoader.setWasmFallbackUrl(null); // never the CDN
        // The free example's inputs and a file's Rive events are the older kind (the
        // runtime says so on every load); a designed scene uses view models and triggers.
        r.Rive.suppressDeprecationWarnings = ["state-machine-inputs", "rive-events"];
        res(r);
      } catch (e) { rej(e); }
    };
    el.onerror = () => rej(new Error("missing vendor/rive/rive.js"));
    document.head.appendChild(el);
  });
  return RIVE.lib;
}

// ---------- the feed ----------
// Today's date and hour on your clock and the weather over your town (the
// game's `sky`), plus the words the panel shows. Only reads.
async function rvFeed() {
  const s = await api("sky");
  const h = s.hour;
  s.phase = h < 5 || h >= 21 ? "night" : h < 8 ? "dawn" : h < 17 ? "day" : "dusk";
  s.when = (S.status && S.status.clock) || "";
  const w = s.weather;
  s.line = w ? `${w.temp}°F · ${w.severe ? w.severe : w.snow ? "snow" : w.rain ? "rain" : "dry"}${w.lightning ? " and lightning" : ""} · wind ${w.wind} mph · ${w.place}` : "No town on your seat, so no weather.";
  return s;
}

// ---------- Home's panel ----------
{
  const home0 = screens.home;
  screens.home = async (a) => {
    const html = await home0(a);
    if (typeof html !== "string" || !rvOn()) return html;
    const at = html.indexOf('<div class="home-grid">');
    if (at < 0) return html;
    let f;
    try { f = await rvFeed(); } catch (e) { return html; }
    RIVE.feed = f;
    return html.slice(0, at) + rvPanel("sky", f) + html.slice(at);
  };
}
function rvPanel(name, f) {
  return `<section class="panel rvs" data-rive="${esc(name)}" data-phase="${esc(f.phase)}" aria-label="The scene over your town">
    <div class="rvs-stage"></div>
    <div class="rvs-cap"><div class="st-label">Test scene</div><b>${esc(f.when)}</b><small>${esc(f.line)}</small><small class="rvs-note muted"></small></div>
  </section>`;
}

// ---------- a screen drew: start, move or stop the scenes ----------
function rvAfter() {
  const hosts = [...document.querySelectorAll("[data-rive]")];
  for (const name of Object.keys(RIVE.live)) {
    if (!rvOn()) rvStop(name);
    else if (!hosts.some((h) => h.dataset.rive === name)) rvPark(name);
  }
  if (!rvOn()) return;
  for (const h of hosts) rvStart(h);
}

function rvNote(m, text) {
  const n = m.host && m.host.querySelector(".rvs-note");
  if (n) n.textContent = text || "";
}

function rvStart(host) {
  const name = host.dataset.rive, def = RV_SCENES[name];
  if (!def) return;
  let m = RIVE.live[name];
  if (m && m.kit !== host.dataset.kit) {
    rvStop(name);
    m = null;
  }
  if (m) {
    // The same scene on a page drawn again, or one parked since you left: it keeps
    // its loaded file and last frame, its canvas moves to the new host.
    m.back = performance.now();
    if (m.parked) { m.parked = false; clearTimeout(m.parkT); }
    rvAttach(m, host);
    if (m.ready) {
      try { rvPresent(m); } catch (e) { rvFail(m, e); }
    }
    return;
  }
  m = RIVE.live[name] = { name, def, host, kit: host.dataset.kit, t0: performance.now(), canvas: document.createElement("canvas"), missing: new Set(), last: {}, seen: !def.visibility, visible: false, inputs: {}, vm: null, rive: null, calmUntil: 0 };
  m.canvas.className = "rvs-canvas";
  m.canvas.setAttribute("aria-hidden", "true");
  rvAttach(m, host);
  rvNote(m, "Loading the scene…");
  rvLib().then((lib) => RIVE.live[name] === m && rvOpen(m, lib)).catch((e) => rvFail(m, e));
}

function rvAttach(m, host) {
  m.host = host;
  const stage = host.querySelector(".rvs-stage");
  if (stage && m.canvas.parentNode !== stage) stage.appendChild(m.canvas);
  if (m.io) { m.io.disconnect(); m.io.observe(m.canvas); }
  if (m.ro) { m.ro.disconnect(); m.ro.observe(m.canvas); }
  if (m.note) rvNote(m, m.note);
}

// A scene with moving HTML hit targets can present its own frames via rvPush.
function rvPresent(m) {
  if (m.def.present) m.def.present(m);
  else rvPush(m);
}

async function rvOpen(m, lib) {
  const d = m.def;
  const assets = d.assets ? await d.assets(m) : null;
  if (RIVE.live[m.name] !== m) return;
  return new Promise((ok, no) => {
    m.rive = new lib.Rive({
      ...(assets?.buffer ? { buffer: assets.buffer } : { src: d.file }),
      enableRiveAssetCDN: false,
      assetLoader: assets?.loader,
      canvas: m.canvas,
      artboard: d.artboard,
      stateMachine: d.stateMachine,
      autoplay: !d.visibility,
      shouldDisableRiveListeners: !!d.nativeControls,
      autoBind: !!d.viewModel,
      useOffscreenRenderer: true, // one WebGL context for every scene
      automaticallyHandleEvents: false, // a file never opens a link by itself
      layout: new lib.Layout({ fit: lib.Fit.Cover, alignment: lib.Alignment.Center }),
      onLoad: ok,
      onLoadError: (e) => no(new Error((e && e.data) || "the scene file did not load")),
    });
  }).then(async () => {
    if (assets) await assets.ready();
    if (RIVE.live[m.name] !== m) return;
    const r = m.rive;
    for (const i of (d.stateMachine && r.stateMachineInputs(d.stateMachine)) || []) m.inputs[i.name] = i;
    m.vm = r.viewModelInstance || null;
    // The file calling back: a Rive event, or a view model trigger of the same name.
    r.on(lib.EventType.RiveEvent, (e) => rvOut(m, e.data && e.data.name, e.data && e.data.properties));
    for (const key of Object.keys(d.out || {})) {
      const t = m.vm && m.vm.trigger(key);
      if (t) t.on(() => rvOut(m, key));
    }
    m.io = new IntersectionObserver((es) => {
      const last = es[es.length - 1];
      m.seen = last.isIntersecting && last.intersectionRatio >= 0.01;
      rvGate(m);
    }, { threshold: 0.01 });
    m.ro = new ResizeObserver(() => rvSize(m));
    rvAttach(m, m.host);
    rvWatch();
    rvNote(m, "");
    m.ready = true;
    m.tLoaded = performance.now();
    rvPresent(m);
    rvGate(m);
  });
}

// What the file calls back with: only a name the scene lists does anything.
function rvOut(m, name, props) {
  const fn = name && m.def.out && Object.prototype.hasOwnProperty.call(m.def.out, name) ? m.def.out[name] : null;
  if (!fn) return;
  try { fn(props || {}); } catch (e) { console.warn("scene call-back failed:", name, e); }
}

// Fill the slots from the feed. A slot the file doesn't have is noted once
// and skipped; a value that did not change is not written again.
function rvPush(m) {
  // A page can keep its own drawing values with its host.
  const f = m.host.riveFeed || RIVE.feed;
  if (!f || !m.rive) return;
  for (const [name, type, read, via] of m.def.slots) {
    let v;
    try { v = read(f); } catch (e) { v = null; }
    if (v == null) continue;
    const key = (via || "vm") + ":" + name;
    if (m.last[key] === v && type !== "trigger") continue;
    if (via === "input") {
      const i = m.inputs[name];
      if (!i) { m.missing.add(key); continue; }
      if (type === "trigger") { if (v) i.fire(); } else i.value = v;
    } else {
      // A file with no view model takes the state machine inputs only.
      if (!m.vm) continue;
      const p = m.vm[type] ? m.vm[type](name) : null;
      if (!p) { m.missing.add(key); continue; }
      if (type === "trigger") { if (v) p.trigger(); } else p.value = v;
    }
    m.last[key] = v;
  }
  // A still scene (reduced motion) draws for a moment after a change, then rests.
  m.calmUntil = performance.now() + 1500;
  rvGate(m);
}

// ---------- draw only when it can be seen ----------
// Moving the canvas into a redrawn screen fires the observer even if the
// size is unchanged. Rive's resize reallocates the surface and draws a frame.
function rvSize(m) {
  if (!m.visible || !m.ready || RIVE.live[m.name] !== m) return;
  const { width, height } = m.canvas.getBoundingClientRect();
  const ratio = m.def.pixelRatio || Math.min(window.devicePixelRatio || 1, 2);
  if (!width || !height) return;
  if (m.canvas.width === Math.floor(width * ratio) && m.canvas.height === Math.floor(height * ratio)) return;
  m.rive.resizeDrawingSurfaceToCanvas(ratio);
}

function rvGate(m) {
  if (!m.ready || RIVE.live[m.name] !== m) return;
  const visible = m.seen && !document.hidden && m.host.isConnected;
  const changed = visible !== m.visible;
  m.visible = visible;
  // A scene that loaded out of view still needs its first reduced-motion frame.
  if (visible && changed) {
    m.calmUntil = performance.now() + 1500;
    rvSize(m);
  }
  const calm = document.documentElement.classList.contains("calm");
  const run = visible && (!calm || performance.now() < m.calmUntil);
  if (run && !m.rive.isPlaying) m.rive.play();
  else if (!run && m.rive.isPlaying) m.rive.pause();
  clearTimeout(m.calmT);
  if (run && calm) m.calmT = setTimeout(() => rvGate(m), Math.max(50, m.calmUntil - performance.now() + 20));
  if (changed && m.def.visibility) {
    try { m.def.visibility(m, visible); } catch (e) { rvFail(m, e); }
  }
}
function rvWatch() {
  if (RIVE.watching) return;
  RIVE.watching = true;
  document.addEventListener("visibilitychange", () => { for (const m of Object.values(RIVE.live)) rvGate(m); });
}

// A scene that asks to be parked (`park`: milliseconds) is not torn down when you
// leave its screen: loading the file and starting its renderer again is what made
// coming back slow. It pauses, lets go of the old page and waits; if you do not
// return in time it is released like any other.
function rvPark(name) {
  const m = RIVE.live[name];
  if (!m) return;
  if (!m.def.park || !m.ready) return rvStop(name);
  if (m.parked) return;
  m.parked = true;
  m.seen = false;
  if (m.io) m.io.disconnect();
  if (m.ro) m.ro.disconnect();
  m.canvas.remove(); // the canvas keeps its last frame, and lets the old page go
  rvGate(m); // pauses the scene and the scene's own hooks
  m.host = document.createElement("div"); // a stand-in, not the page that is gone
  clearTimeout(m.parkT);
  m.parkT = setTimeout(() => { if (RIVE.live[name] === m && m.parked) rvStop(name); }, m.def.park);
}

function rvStop(name) {
  const m = RIVE.live[name];
  if (!m) return;
  delete RIVE.live[name];
  if (m.def.dispose) m.def.dispose(m);
  clearTimeout(m.calmT);
  clearTimeout(m.parkT);
  if (m.io) m.io.disconnect();
  if (m.ro) m.ro.disconnect();
  try { if (m.rive) m.rive.cleanup(); } catch (e) { /* already gone */ }
  m.canvas.remove();
}

function rvFail(m, e) {
  if (RIVE.live[m.name] !== m) return;
  rvStop(m.name);
  console.warn("scene off:", e);
  const gone = /WebGL|wasm|WebAssembly|vendor/i.test(String(e && e.message));
  if (gone) RIVE.broken = String(e.message); // no WebGL2 or no runtime: scenes stay off this session
  m.note = gone ? "Animated scenes can't run on this computer. Turn them off in Settings." : "This scene's file did not load.";
  rvNote(m, m.note);
}

// What the scene is doing, for the check page and for measuring: frames drawn
// a second need a Draw listener, so it is added only when asked.
function rvStats(name) {
  const m = RIVE.live[name];
  if (!m) return null;
  // ms: from the page asking to the file loaded, to the first picture shown, and
  // the last time you came back to it (parked) to its picture shown again.
  const ms = { load: m.tLoaded && Math.round(m.tLoaded - m.t0), shown: m.tShown && Math.round(m.tShown - m.t0), back: m.tBack };
  return { running: !!m.ready && m.rive.isPlaying, parked: !!m.parked, viewModel: !!m.vm, missing: [...m.missing], size: [m.canvas.width, m.canvas.height], ms };
}
