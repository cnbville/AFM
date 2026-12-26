// Lane screens: faces (docs/final-build/plan.md; faces F7-F11, F14, S4, X4).
// - The player page's portrait in the hero's round face slot: your photo, his
//   made portrait (screens/portraits.js), his drawn head, or the silhouette
//   with his initials until a drawn face exists; a quiet row
//   with "Change photo" (a crop box), "Copy AI prompt", "Remove your photo",
//   the "new team photo" note and his looks.
// - Small round faces in the squad, depth chart, recruiting, training and
//   contracts lists, in every other table that lists only your own men, and
//   head-and-shoulders on the trade screen's cards.
// - Any place that shows one man (`data-man`: a talk, the hover card, compare,
//   the Hall): it names him, and his picture is chosen and put in here.
// - The "Faces and portraits" page: a folder import with a review table and
//   undo, "Export AI prompts", one file per player, and the drawn heads switch.
// - Drawn heads (F14, on unless that switch turns them off): a face with no
//   photo is drawn in the page from his recipe the first time a screen shows
//   it (screens/heads/heads.js), then kept in the save's folder.
"use strict";
(() => {
  const LISTS = new Set(["roster", "depth", "recruiting", "training", "contracts", "fo_trades"]);
  const cache = new Map(); // id -> face for lists
  const waiting = new Set();
  // A face holds for the day it was read: a man who changed teams overnight
  // has another jersey, or no portrait, and another career has other men
  // under the same ids.
  let readOn = "", readFor = "";
  function fresh() {
    const s = S.status || {};
    const who = `${s.you || ""}|${s.save_name || ""}`, day = `${who}|${s.today || ""}`;
    if (day === readOn) return;
    readOn = day;
    cache.clear();
    if (who !== readFor) { readFor = who; drawing.clear(); }
  }

  // ---------- pictures ----------
  function silhouette(f, cls) {
    const [c1, c2] = f.colors || ["#3a3f4b", "#9aa3b2"];
    const id = "fg" + Math.random().toString(36).slice(2, 8);
    return `<svg class="${cls}" viewBox="0 0 160 200" aria-label="${esc(f.initials || "")}" role="img">
      <defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${c1}" stop-opacity=".95"/><stop offset="1" stop-color="${c1}" stop-opacity=".55"/></linearGradient></defs>
      <rect width="160" height="200" fill="#16181d"/><rect width="160" height="200" fill="url(#${id})" opacity=".55"/>
      <path d="M80 30c-19 0-33 15-33 37 0 15 6 28 15 35v10c-21 4-40 12-50 22-6 6-8 14-8 22v44h152v-44c0-8-2-16-8-22-10-10-29-18-50-22v-10c9-7 15-20 15-35 0-22-14-37-33-37z" fill="rgba(0,0,0,.42)"/>
      <path d="M8 170c0-8 2-16 8-22 10-10 29-18 50-22h28c21 4 40 12 50 22 6 6 8 14 8 22v30H8z" fill="${c2}" opacity=".35"/>
      <text x="80" y="181" text-anchor="middle" font-size="26" font-weight="800" fill="#fff" fill-opacity=".92" letter-spacing="1">${esc(f.initials || "")}</text></svg>`;
  }
  function dot(f) {
    if (f.photo) return `<img class="fce-dot" src="${f.photo}" alt="">`;
    if (f.portrait) return `<span class="fce-dot fce-dz fce-made"><img src="${f.portrait}" alt=""></span>`;
    // a drawn head is a head-and-shoulders picture: the dot shows his face
    if (f.drawn) return `<span class="fce-dot fce-dz"><img src="${f.drawn}" alt=""></span>`;
    const [c1, c2] = f.colors || ["#3a3f4b", "#9aa3b2"];
    return `<span class="fce-dot fce-ini" style="background:${c1};box-shadow:inset 0 0 0 2px ${c2}66">${esc(f.initials || "")}</span>`;
  }

  // The picture he shows, from `face` or from `faces`: your own photo, then his
  // made portrait, then his drawn head. Every place that shows a man asks
  // here, so none of them chooses for itself.
  function still(f) {
    if (!f) return null;
    const mine = typeof f.photo === "string" ? f.photo : f.mine && f.mine.mode !== "team" ? f.mine.data : null;
    const made = f.portrait && (typeof f.portrait === "string" ? f.portrait : f.portrait.pic && f.portrait.pic.data);
    const src = mine || made || f.drawn;
    return src ? { src, kind: mine ? "photo" : made ? "made" : "drawn" } : null;
  }
  // One man's place (`data-man`), over the initials or the silhouette it holds.
  function paint(el, f) {
    const p = still(f);
    if (!p) return;
    el.classList.remove("photo", "fce-made");
    el.classList.add("fce-man", "fce-dz");
    if (p.kind !== "drawn") el.classList.add(p.kind === "made" ? "fce-made" : "photo");
    el.innerHTML = `<img src="${p.src}" alt="">`;
  }
  // His picture everywhere on the page it has a place.
  function show(f) {
    document.querySelectorAll(`.fce-slot[data-face-id="${f.id}"]`).forEach((s) => (s.innerHTML = dot(f)));
    document.querySelectorAll(`[data-man="${f.id}"]`).forEach((el) => paint(el, f));
  }

  // ---------- drawn heads ----------
  // The drawing code and its data (about 20 MB) load the first time a head is
  // drawn. A head holds the page's only thread while it is drawn (a fifth of a
  // second to seconds), so heads give way to you (the app froze on clicks
  // while a list's hundred heads drew, 2026-10-30): one at a time, newest ask
  // first, only a face on screen, never while a screen loads or just after a
  // click, a key or a scroll, with a pause as long as the last head took. A
  // face whose page you left is dropped, and asked again when it shows again.
  // A computer without WebGL keeps the silhouettes.
  let headsP = null, broken = false;
  const loadScript = (src) => new Promise((res, rej) => {
    const el = document.createElement("script");
    el.src = src;
    el.onload = res;
    el.onerror = () => rej(new Error("missing " + src));
    document.head.appendChild(el);
  });
  function heads() {
    if (window.AFMHeads) return Promise.resolve(window.AFMHeads);
    headsP ||= (window.THREE ? Promise.resolve() : loadScript("screens/views/three.min.js")).then(() => loadScript("screens/heads/heads.js")).then(() => window.AFMHeads);
    return headsP;
  }
  const drawing = new Map(); // man and headshot -> promise of the drawn picture
  const headOf = (id, key) => `${id}|${key || ""}`;
  let jobs = []; // heads asked for, newest last: {id, key, spec, done}
  let running = false, timer = 0, lastInput = 0;
  const QUIET = 800; // ms after your last click, key or scroll
  for (const ev of ["pointerdown", "keydown", "wheel", "scroll", "touchstart"]) {
    document.addEventListener(ev, () => { lastInput = performance.now(); }, { capture: true, passive: true });
  }
  function drawHead(id, key, spec) {
    if (broken || !spec) return Promise.resolve(null);
    // the promise is kept here too: pump() can drop a face that has no slot
    // on the page yet, and drawing.get() is then empty
    let p = drawing.get(headOf(id, key));
    if (!p) {
      p = new Promise((done) => jobs.push({ id, key, spec, done }));
      drawing.set(headOf(id, key), p);
      pump();
    }
    return p;
  }
  // Where each asked face is: 2 on screen (or nearly), 1 on the page but out
  // of sight (scrolled away, a closed tab), absent when its page is gone.
  function places() {
    const at = new Map();
    for (const el of document.querySelectorAll(".fce-slot[data-face-id], .fce-portrait[data-id], [data-face], [data-man]")) {
      const id = Number(el.dataset.faceId || el.dataset.man || el.dataset.face || el.dataset.id);
      if (at.get(id) === 2) continue;
      const r = el.getBoundingClientRect();
      const seen = (r.width || r.height) && r.bottom > -150 && r.top < innerHeight + 150 && r.right > 0 && r.left < innerWidth;
      at.set(id, seen ? 2 : 1);
    }
    return at;
  }
  function pump() {
    clearTimeout(timer);
    timer = 0;
    if (running || broken || !jobs.length) return;
    const wait = Math.max(QUIET - (performance.now() - lastInput), apiBusy > 0 || document.hidden ? 250 : 0);
    if (wait > 0) { timer = setTimeout(pump, wait); return; }
    const at = places();
    for (const j of jobs) if (!at.has(j.id)) { drawing.delete(headOf(j.id, j.key)); j.done(null); }
    jobs = jobs.filter((j) => at.has(j.id));
    let i = jobs.length - 1;
    while (i >= 0 && at.get(jobs[i].id) !== 2) i--;
    if (i < 0) { if (jobs.length) timer = setTimeout(pump, 500); return; }
    const j = jobs.splice(i, 1)[0];
    running = true;
    const t0 = performance.now();
    heads()
      .then(async (H) => {
        // a logo from an installed pack on the jersey (lane 15)
        if (j.spec.logo && !j.spec.logo.img && typeof logoImageById === "function") j.spec.logo.img = await logoImageById(j.spec.logo.id);
        return H.draw(j.spec);
      })
      .then(async (r) => {
        await api("face_drawn_store", { id: j.id, key: j.key || "", data: r.url }).catch(() => {});
        j.done(r.url);
      })
      .catch((e) => {
        broken = true;
        console.warn("drawn heads off for this session:", e);
        for (const x of [j, ...jobs]) x.done(null);
        jobs = [];
      })
      .finally(() => {
        running = false;
        timer = setTimeout(pump, Math.min(1500, Math.max(60, performance.now() - t0)));
      });
  }

  // ---------- the player page ----------
  // His picture goes in the hero's round face slot; the photo tools sit in a
  // quiet row under the page's own buttons.
  async function portrait(hero, id) {
    hero.classList.add("fce-has");
    const box = document.createElement("div");
    box.className = "fce-portrait";
    box.dataset.id = id;
    const copy = hero.querySelector(".copy") || hero;
    copy.appendChild(box);
    try {
      const f = await api("face", { id });
      fill(box, f);
    } catch (e) {
      box.remove();
    }
  }
  function fill(box, f) {
    if (!box.isConnected) return;
    const mine = f.mine && f.mine.mode !== "team" ? f.mine : null;
    const made = (f.portrait && f.portrait.pic) || null;
    const src = (still(f) || {}).src;
    const round = box.closest(".hero").querySelector(".phero-in > .face");
    if (round) {
      if (!round._sil) round._sil = round.innerHTML;
      // a made portrait opens large
      round.innerHTML = !src ? round._sil : made && !mine
        ? `<button type="button" class="fce-open" data-fact="open" data-id="${f.id}" aria-label="Show ${esc(f.name)}'s portrait large"><img class="fce-round" src="${src}" alt=""></button>`
        : `<img class="fce-round" src="${src}" alt="${esc(f.name)}">`;
      round.classList.toggle("fce-pic", !!src);
      round.title = f.heritage_words || "";
    }
    const cap = mine
      ? `Your photo${mine.set ? ` · ${esc(mine.set)}` : ""}`
      : made
        ? `${esc(f.team || "")} portrait · ${made.joined ? "joined " : ""}${made.year}`
        : f.photo && src
        ? `${esc(f.team || "")} photo · ${f.photo.joined ? "joined" : f.photo.why} ${f.photo.year}`
        : "No picture yet";
    const note = f.mine && f.mine.new_team_photo && f.mine.mode !== "team"
      ? `<span class="fp-note">New team photo (${esc(f.photo.why)} ${f.photo.year}). <a data-fact="team" data-id="${f.id}">Show it</a></span>`
      : f.mine && f.mine.mode === "team"
        ? `<span class="fp-note"><a data-fact="mine" data-id="${f.id}">Show your photo again</a></span>`
        : "";
    const next = window.AFMPortraits && !mine ? AFMPortraits.line(f) : "";
    box.innerHTML = `<span class="fp-cap">${cap}</span>${next}${note}
      <button class="fce-link" data-fact="change" data-id="${f.id}">Change photo</button>
      <button class="fce-link" data-fact="prompt" data-id="${f.id}" title="An image prompt from his looks, for your own AI pictures">Copy AI prompt</button>
      ${f.mine ? `<button class="fce-link" data-fact="clear" data-id="${f.id}">Remove your photo</button>` : ""}
      <details class="fce-looks"><summary>Looks</summary><div>${[f.looks.hair, f.looks.beard, ...f.looks.marks.map((m) => m[0].toUpperCase() + m.slice(1)), `${f.looks.build[0].toUpperCase()}${f.looks.build.slice(1)} build, ${f.looks.skin}, ${f.looks.eyes}`].map((t) => `<span>${esc(t)}</span>`).join("")}</div></details>`;
    box._face = f;
    if (!src && f.drawn_on && f.spec) {
      drawHead(f.id, f.drawn_key != null ? f.drawn_key : f.photo ? f.photo.key : "", f.spec).then((url) => {
        if (url && box.isConnected) fill(box, { ...f, drawn: url, spec: null });
      });
    }
  }
  async function refresh(id) {
    cache.delete(id);
    const box = document.querySelector(`.fce-portrait[data-id="${id}"]`);
    if (box) fill(box, await api("face", { id }));
  }

  // ---------- small faces in lists ----------
  const LINKS = ".st-table td a.link.name[data-go=player]:not([data-face-dot])";
  // Your own men's ids, read once a screen, for the tables outside `LISTS`.
  let squad = null, squadFor = null;
  // The names to put a face before on any other screen: a table's name column
  // when every man in it is yours. A name inside a sentence gets none.
  function ownLinks(view) {
    const names = [...view.querySelectorAll(LINKS)];
    if (!names.length) return names;
    if (squadFor !== S.route) {
      squadFor = S.route;
      squad = null;
      api("faces_squad", {}).then((x) => { squad = new Set(x.ids); scan(); }).catch(() => {});
    }
    if (!squad || !squad.size) return [];
    const tables = new Map();
    for (const a of names) {
      const t = a.closest("table");
      if (!tables.has(t)) tables.set(t, []);
      tables.get(t).push(a);
    }
    const out = [];
    for (const [t, list] of tables) {
      if (!t || ![...t.querySelectorAll("td a.link.name[data-go=player]")].every((a) => squad.has(Number(a.dataset.id)))) continue;
      out.push(...list.filter((a) => {
        const td = a.closest("td");
        return td.querySelectorAll("a[data-go=player]").length === 1 && td.textContent.trimStart().startsWith(a.textContent.trim());
      }));
    }
    return out;
  }
  function decorate(view, route = S.route) {
    // Marked data-face-dot, never data-fc: that is the recruiting desks'
    // click (fo-college.js), which swallowed every click on a name in a
    // table (Cain, 2026-11-02).
    const all = LISTS.has((route || {}).screen);
    const links = all ? [...view.querySelectorAll(LINKS)] : ownLinks(view);
    // A screen may leave a place of its own for a face (the squad's and the
    // depth chart's side panel).
    const own = [...view.querySelectorAll(".fce-slot[data-face-id]:empty")];
    const men = [...view.querySelectorAll("[data-man]:not([data-man-on])")];
    if (!links.length && !own.length && !men.length) return;
    fresh();
    const need = [];
    const put = (span, id) => {
      const f = cache.get(id);
      if (f) {
        span.innerHTML = dot(f);
        if (f.spec) askHead(f);
      } else if (!waiting.has(id)) need.push(id);
    };
    for (const span of own) put(span, Number(span.dataset.faceId));
    for (const el of men) {
      el.dataset.manOn = "1";
      const id = Number(el.dataset.man), f = cache.get(id);
      if (f) {
        paint(el, f);
        if (f.spec && draws(id)) askHead(f);
      } else if (!waiting.has(id)) need.push(id);
    }
    for (const a of links) {
      a.dataset.faceDot = "1";
      const id = Number(a.dataset.id);
      const span = document.createElement("span");
      span.className = "fce-slot";
      span.dataset.faceId = id;
      put(span, id);
      a.parentNode.insertBefore(span, a);
    }
    if (need.length) load([...new Set(need)]);
  }
  async function load(ids) {
    ids.forEach((i) => waiting.add(i));
    for (let k = 0; k < ids.length; k += 200) {
      const part = ids.slice(k, k + 200);
      try {
        const x = await api("faces", { ids: part });
        for (const f of x.faces) {
          cache.set(f.id, f);
          show(f);
          if (f.spec && draws(f.id)) askHead(f);
        }
      } catch (e) { /* the list still works without faces */ }
      part.forEach((i) => waiting.delete(i));
    }
  }
  // A list face still to draw (again, when its page was left before its turn).
  function askHead(f) {
    drawHead(f.id, f.key, f.spec).then((url) => {
      if (!url) return;
      const g = { ...f, drawn: url, spec: null };
      cache.set(f.id, g);
      show(g);
    });
  }
  // Whether a head is drawn for him now: not for the hover card alone, which
  // is gone before a head is done. It shows a picture he has already.
  const draws = (id) => !![...document.querySelectorAll(`.fce-slot[data-face-id="${id}"], [data-man="${id}"]`)].find((el) => !el.closest(".peek"));

  // ---------- picking and cropping a photo ----------
  function pickFile(accept, dir) {
    return new Promise((done) => {
      const inp = document.createElement("input");
      inp.type = "file";
      inp.accept = accept;
      if (dir) { inp.webkitdirectory = true; inp.multiple = true; }
      inp.style.display = "none";
      inp.addEventListener("change", () => { done(dir ? [...inp.files] : inp.files[0] || null); inp.remove(); });
      inp.addEventListener("cancel", () => { done(null); inp.remove(); });
      document.body.appendChild(inp);
      inp.click();
    });
  }
  const ACCEPT = "image/png,image/jpeg,image/webp,image/heic,image/heif,.heic,.heif,.png,.jpg,.jpeg,.webp";
  function loadImage(file) {
    return new Promise((done, fail) => {
      const url = URL.createObjectURL(file);
      const img = new Image();
      img.onload = () => done(img);
      img.onerror = () => {
        URL.revokeObjectURL(url);
        fail(new Error(/heic|heif/i.test(file.name) ? "This computer can't read HEIC pictures here. Export it as JPEG first (Photos: File, Export)." : `Can't read ${file.name} as a picture.`));
      };
      img.src = url;
    });
  }
  // Where the face probably is: the middle of the skin-coloured part of the
  // picture's upper three quarters (YCbCr skin rule), for the first crop box.
  function faceGuess(img) {
    const W = 96, H = Math.max(1, Math.round((96 * img.naturalHeight) / img.naturalWidth));
    const c = document.createElement("canvas");
    c.width = W; c.height = H;
    const g = c.getContext("2d", { willReadFrequently: true });
    g.drawImage(img, 0, 0, W, H);
    const d = g.getImageData(0, 0, W, H).data;
    let sx = 0, sy = 0, n = 0;
    for (let y = 0; y < H * 0.75; y++) for (let x = 0; x < W; x++) {
      const i = (y * W + x) * 4, r = d[i], gg = d[i + 1], b = d[i + 2];
      const cb = 128 - 0.169 * r - 0.331 * gg + 0.5 * b, cr = 128 + 0.5 * r - 0.419 * gg - 0.081 * b;
      if (cb > 77 && cb < 127 && cr > 133 && cr < 173) { sx += x; sy += y; n++; }
    }
    if (n < W * H * 0.01) return { x: 0.5, y: 0.38 };
    return { x: sx / n / W, y: sy / n / H };
  }
  // The biggest 4:5 box with the face a little above its middle.
  function autoBox(img) {
    const iw = img.naturalWidth, ih = img.naturalHeight;
    const h = Math.min(ih, (iw * 5) / 4), w = (h * 4) / 5;
    const g = faceGuess(img);
    const x = Math.max(0, Math.min(iw - w, g.x * iw - w / 2));
    const y = Math.max(0, Math.min(ih - h, g.y * ih - h * 0.42));
    return { x, y, w, h };
  }
  function encode(img, b, maxW = 640) {
    const w = Math.min(maxW, Math.round(b.w)), h = Math.round((w * 5) / 4);
    const c = document.createElement("canvas");
    c.width = w; c.height = h;
    const g = c.getContext("2d");
    g.imageSmoothingQuality = "high";
    g.drawImage(img, b.x, b.y, b.w, b.h, 0, 0, w, h);
    return c.toDataURL("image/jpeg", 0.9);
  }
  async function changePhoto(id) {
    const file = await pickFile(ACCEPT);
    if (!file) return;
    let img;
    try { img = await loadImage(file); } catch (e) { toast(e.message); return; }
    const box = autoBox(img);
    const o = document.createElement("div");
    o.className = "overlay";
    o.innerHTML = `<div class="box fce-crop"><b>Crop his photo</b><small class="sub">Drag the box onto his face; the corner handle resizes it. The photo is copied into this save's folder and never leaves your computer.</small>
      <div class="fce-stage"><img alt=""><div class="fce-box"><i></i></div></div>
      <div class="ask-actions"><button class="st-btn glass" data-c="no">Cancel</button><button class="st-btn primary" data-c="ok">Use this photo</button></div></div>`;
    document.body.appendChild(o);
    const stage = o.querySelector(".fce-stage"), pic = stage.querySelector("img"), bx = stage.querySelector(".fce-box");
    pic.src = img.src;
    const scale = () => pic.clientWidth / img.naturalWidth;
    const draw = () => {
      const s = scale();
      Object.assign(bx.style, { left: box.x * s + "px", top: box.y * s + "px", width: box.w * s + "px", height: box.h * s + "px" });
    };
    pic.onload = draw;
    if (pic.complete) requestAnimationFrame(draw);
    let drag = null;
    bx.addEventListener("pointerdown", (ev) => {
      ev.preventDefault();
      bx.setPointerCapture(ev.pointerId);
      drag = { mode: ev.target.tagName === "I" ? "size" : "move", x: ev.clientX, y: ev.clientY, b: { ...box } };
    });
    bx.addEventListener("pointermove", (ev) => {
      if (!drag) return;
      const s = scale(), dx = (ev.clientX - drag.x) / s, dy = (ev.clientY - drag.y) / s;
      const iw = img.naturalWidth, ih = img.naturalHeight;
      if (drag.mode === "move") {
        box.x = Math.max(0, Math.min(iw - box.w, drag.b.x + dx));
        box.y = Math.max(0, Math.min(ih - box.h, drag.b.y + dy));
      } else {
        let w = Math.max(60, drag.b.w + Math.max(dx, (dy * 4) / 5));
        w = Math.min(w, iw - drag.b.x, ((ih - drag.b.y) * 4) / 5);
        box.w = w; box.h = (w * 5) / 4;
      }
      draw();
    });
    bx.addEventListener("pointerup", () => (drag = null));
    const end = () => { o.remove(); URL.revokeObjectURL(img.src); };
    o.querySelector("[data-c=no]").onclick = end;
    o.querySelector("[data-c=ok]").onclick = async () => {
      try {
        const f = await api("face_photo_set", { id, data: encode(img, box) });
        end();
        cache.delete(id);
        const el = document.querySelector(`.fce-portrait[data-id="${id}"]`);
        if (el) fill(el, f);
        toast("Photo set. It shows everywhere he appears.");
      } catch (e) { toast(e.message); }
    };
  }

  // His portrait at its full size, over the page. Escape, the button or a
  // click beside it closes it.
  function openLarge(id) {
    const box = document.querySelector(`.fce-portrait[data-id="${id}"]`);
    const f = box && box._face, made = f && f.portrait && f.portrait.pic;
    if (!made) return;
    const o = document.createElement("div");
    o.className = "overlay fce-large";
    o.innerHTML = `<div class="box" role="dialog" aria-label="${esc(f.name)}"><img src="${made.data}" alt="${esc(f.name)}"><div class="ask-actions"><b>${esc(f.name)}</b><button type="button" class="st-btn glass">Close</button></div></div>`;
    const keys = (ev) => { if (ev.key === "Escape") { ev.preventDefault(); end(); } };
    const end = () => { o.remove(); document.removeEventListener("keydown", keys, true); };
    o.addEventListener("click", (ev) => { if (ev.target === o || ev.target.closest("button")) end(); });
    document.addEventListener("keydown", keys, true);
    document.body.appendChild(o);
    o.querySelector("button").focus();
  }

  async function copyText(text) {
    try { await navigator.clipboard.writeText(text); return true; } catch (e) { /* fall back below */ }
    const t = document.createElement("textarea");
    t.value = text;
    t.style.position = "fixed"; t.style.opacity = "0";
    document.body.appendChild(t);
    t.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch (e) { ok = false; }
    t.remove();
    return ok;
  }
  async function copyPrompt(id) {
    const box = document.querySelector(`.fce-portrait[data-id="${id}"]`);
    const text = box && box._face ? box._face.prompt : (await api("face_prompt", { id })).prompt;
    if (await copyText(text)) { toast("AI prompt copied."); return; }
    const { f } = dialog(`<b>AI prompt</b><small class="sub">Copy it into your image tool.</small><textarea rows="9" readonly>${esc(text)}</textarea>`, "Done", () => true);
    f.querySelector("textarea").select();
  }

  document.addEventListener("click", async (ev) => {
    const el = ev.target.closest("[data-fact]");
    if (!el) return;
    // Its control says it is busy while the game works on it (`acting`).
    await acting(el, ev, async () => {
      ev.preventDefault();
      const id = Number(el.dataset.id);
      const act = el.dataset.fact;
      try {
        if (act === "change") await changePhoto(id);
        else if (act === "prompt") await copyPrompt(id);
        else if (act === "open") openLarge(id);
        else if (act === "clear") {
          if (!(await sure("Remove your photo?", "Your photo of him is deleted from this save's folder, and his team picture shows again.", "Remove photo"))) return;
          const f = await api("face_photo_clear", { id });
          cache.delete(id);
          fill(document.querySelector(`.fce-portrait[data-id="${id}"]`), f);
        } else if (act === "team" || act === "mine") {
          const f = await api("face_photo_mode", { id, mode: act === "team" ? "team" : "photo" });
          cache.delete(id);
          fill(document.querySelector(`.fce-portrait[data-id="${id}"]`), f);
        } else if (act === "faces-page") go("faces", el.dataset.kind ? { kind: el.dataset.kind, id: Number(el.dataset.tid) } : {});
        else if (act === "import") await importFolder(el.dataset.dir === "1");
        else if (act === "import-go") await importApply();
        else if (act === "import-cancel") {
          IMP.rows.forEach((r) => URL.revokeObjectURL(r.url));
          IMP.rows = null;
          render();
        }
        else if (act === "undo") {
          if (!(await sure("Undo this import?", "Every photo it set is removed, and any photo it replaced comes back.", "Undo import"))) return;
          const x = await api("faces_import_undo", { batch: Number(el.dataset.batch) });
          cache.clear();
          toast(`${x.undone} photo${x.undone === 1 ? "" : "s"} undone.`);
          render();
        } else if (act === "export") await exportPrompts();
        else if (act === "reveal") await api("reveal", { path: el.dataset.path });
        else if (act === "drawn") {
          const on = el.dataset.on !== "1";
          await api("face_settings_set", { drawn: on });
          cache.clear();
          drawing.clear();
          broken = false;
          toast(on ? "Drawn heads on. Each face is drawn the first time a screen shows it." : "Drawn heads off. Silhouettes show again.");
          render();
        }
      } catch (e) { toast(e.message || String(e)); }
    });
  });

  // ---------- the Faces and portraits page ----------
  const IMP = { rows: null };
  const HOW = { id: "By id", name_team: "By name and team", name_year: "By name and year", name: "By name", ambiguous: "Pick one", none: "No match" };
  async function importFolder(dir) {
    const files = dir ? await pickFile(ACCEPT, true) : await new Promise((done) => {
      const inp = document.createElement("input");
      inp.type = "file"; inp.accept = ACCEPT; inp.multiple = true; inp.style.display = "none";
      inp.addEventListener("change", () => { done([...inp.files]); inp.remove(); });
      document.body.appendChild(inp); inp.click();
    });
    const list = (files || []).filter((f) => /\.(png|jpe?g|webp|heic|heif)$/i.test(f.name));
    if (!list.length) { if (files) toast("No pictures in that folder."); return; }
    const x = await api("faces_import_match", { files: list.map((f) => f.name) });
    IMP.rows = x.files.map((m, i) => ({ ...m, file: list[i], url: URL.createObjectURL(list[i]), pick: m.match ? m.match.id : null, on: !!m.match }));
    render();
  }
  async function importApply() {
    const rows = IMP.rows.filter((r) => r.on && r.pick);
    if (!rows.length) { toast("Nothing picked to import."); return; }
    showBusy(`Cropping and keeping ${rows.length} photo${rows.length === 1 ? "" : "s"}…`);
    let batch = null, kept = 0, bad = [];
    try {
      for (let k = 0; k < rows.length; k += 8) {
        const items = [];
        for (const r of rows.slice(k, k + 8)) {
          try { const img = await loadImage(r.file); items.push({ id: r.pick, data: encode(img, autoBox(img)) }); URL.revokeObjectURL(img.src); } catch (e) { bad.push(r.file.name); }
        }
        const x = await api("faces_import_apply", batch ? { batch, items } : { items });
        batch = x.batch;
        kept += x.kept;
        bad = bad.concat(x.errors.map((e) => String(e.id)));
      }
    } finally { hideBusy(); }
    IMP.rows.forEach((r) => URL.revokeObjectURL(r.url));
    IMP.rows = null;
    cache.clear();
    toast(`${kept} photo${kept === 1 ? "" : "s"} imported${bad.length ? `; ${bad.length} could not be read` : ""}. Undo from this page.`);
    render();
  }
  async function exportPrompts() {
    const x = await api("roster", {});
    const out = await api("faces_export_prompts", { ids: x.rows.map((r) => r.id), label: x.team.name });
    const { f } = dialog(`<b>${out.count} AI prompts written</b><small class="sub">One text file per player in<br>${esc(out.folder)}</small>`, "Show the folder", () => true);
    f.addEventListener("submit", () => api("reveal", { path: out.folder }).catch((e) => toast(e.message)));
  }
  screens.faces = async () => {
    const b = await api("faces_import_batches");
    const st = await api("face_settings").catch(() => ({ drawn: false }));
    let review = "";
    if (IMP.rows) {
      const n = IMP.rows.filter((r) => r.on && r.pick).length;
      const rows = IMP.rows.map((r, i) => {
        const who = r.match
          ? `${playerLink(r.match.id, r.match.name)} <small class="muted">${esc(r.match.pos)} · ${esc(r.match.team || "no team")} · class of ${r.match.class_of}</small>`
          : r.candidates
            ? stMenu(`class="small" data-imp="${i}" aria-label="Which player"`, [["", "Pick the player…"], ...r.candidates.map((c) => [c.id, `${c.name} · ${c.pos} · ${c.team || "no team"} · ${c.class_of}`])], (id) => id === r.pick)
            : `<span class="muted">${esc(r.why || "No match")}</span>`;
        return `<tr><td><input type="checkbox" data-imp-on="${i}" ${r.on ? "checked" : ""} ${r.pick ? "" : "disabled"}></td><td><img class="fce-thumb" src="${r.url}" alt=""></td><td class="l">${esc(r.file.name)}</td><td class="l">${who}</td><td class="l"><span class="st-pill ${r.how === "none" ? "" : r.how === "ambiguous" ? "gold" : "good"}">${HOW[r.how] || r.how}</span></td></tr>`;
      }).join("");
      review = `<div class="panel"><h2>Review <small>${IMP.rows.length} picture${IMP.rows.length === 1 ? "" : "s"} · ${n} to import</small></h2>
        <p class="sub">Each picture is cropped to his face automatically (4:5). Untick any you don't want; pick the player where a name is shared.</p>
        ${stTable("", `<tr><th></th><th></th><th class="l">File</th><th class="l">Player</th><th class="l">Matched</th></tr>`, rows)}
        <div style="display:flex;gap:10px"><button class="st-btn small primary" data-fact="import-go">Import ${n} photo${n === 1 ? "" : "s"}</button><button class="st-btn small glass" data-fact="import-cancel">Cancel</button></div></div>`;
    }
    const past = b.batches.length
      ? b.batches.map((x) => `<div class="item"><span class="when">${esc(x.date || "")}</span><span>Import ${x.batch}: ${x.count} photo${x.count === 1 ? "" : "s"}</span><button class="st-btn small glass" data-fact="undo" data-batch="${x.batch}">Undo</button></div>`).join("")
      : stEmpty("", "No imports yet.");
    return `<div class="film"><div class="pad"><div class="h1">Faces and portraits</div>
      <p class="sub">Give players your own pictures: one at a time with "Change photo" on his page, or many at once from a folder. Files are matched by name: <b>41234.jpg</b> (his id), <b>Jalen Smith - Alabama.png</b> (name and team), <b>Jalen Smith 2027.jpg</b> (name and class or draft year), or just his name when only one active player has it. Photos are copied into this save's own folder and never leave your computer.</p>
      ${window.AFMPortraits ? await AFMPortraits.panel() : ""}
      <div class="grid2"><div class="panel"><h2>Import photos</h2><div class="sub">PNG, JPEG, WebP, and HEIC where this computer reads it.</div>
        <div style="display:flex;gap:10px;flex-wrap:wrap"><button class="st-btn small primary" data-fact="import" data-dir="1">Choose a folder…</button><button class="st-btn small glass" data-fact="import" data-dir="0">Choose pictures…</button></div></div>
      <div class="panel"><h2>Drawn heads <small>${st.drawn ? "On" : "Off"}</small></h2><div class="sub">The game draws each player without a photo itself: his face from his heritage and his own features, his haircut, beard and build this season, in his team's jersey under a studio light. A face is drawn the first time a screen shows it (a moment each) and kept in this save's folder; a new team photo draws him again. Your photos always come first.</div>
        <div><button class="st-btn small ${st.drawn ? "glass" : "primary"}" data-fact="drawn" data-on="${st.drawn ? 1 : 0}">${st.drawn ? "Turn drawn heads off" : "Turn drawn heads on"}</button></div></div>
      <div class="panel"><h2>AI prompts</h2><div class="sub">One text file per player on your squad, written from his looks (heritage, age, size, position, team colours, hair, beard and marks), ready for your own image tool.</div>
        <div><button class="st-btn small glass" data-fact="export">Export AI prompts</button></div></div></div>
      ${review}
      <div class="panel"><h2>Past imports</h2><div class="items">${past}</div></div></div></div>`;
  };
  CRUMBS.faces = "Faces and portraits";
  document.addEventListener("change", (ev) => {
    const t = ev.target;
    if (!IMP.rows) return;
    if (t.dataset.imp !== undefined) {
      const r = IMP.rows[Number(t.dataset.imp)];
      r.pick = t.value ? Number(t.value) : null;
      r.on = !!r.pick;
      render($(".view") && $(".view").scrollTop);
    } else if (t.dataset.impOn !== undefined) {
      IMP.rows[Number(t.dataset.impOn)].on = t.checked;
      const n = IMP.rows.filter((r) => r.on && r.pick).length;
      const btn = document.querySelector("[data-fact=import-go]");
      if (btn) btn.textContent = `Import ${n} photo${n === 1 ? "" : "s"}`;
    }
  });

  // ---------- watching the screens ----------
  let queued = false;
  function scan() {
    queued = false;
    // the screen, and the page open beside it (core.js, `openBeside`)
    scanPane(document.querySelector(".view"), S.route || {});
    if (S.beside) scanPane(document.querySelector(".beside-body"), S.beside);
  }
  function scanPane(view, r) {
    if (!view) return;
    if (r.screen === "player") {
      const hero = view.querySelector(".hero");
      if (hero && !hero.querySelector(".fce-portrait")) portrait(hero, Number(r.args.id));
    }
    decorate(view, r);
    if (r.screen === "roster") {
      const filters = view.querySelector(".filters");
      if (filters && !filters.querySelector("[data-fact=faces-page]")) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "st-btn small glass";
        b.dataset.fact = "faces-page";
        b.textContent = "Faces and portraits";
        filters.appendChild(b);
      }
    }
  }
  new MutationObserver(() => {
    if (!queued) { queued = true; requestAnimationFrame(scan); }
  }).observe(document.body, { childList: true, subtree: true });

  // Pictures for any screen (the Home hero's plates, team photo and wall):
  // put(id, src) for each face as it comes, from the cache, the save's
  // folder, or drawn now; a face without one keeps its initials.
  async function pics(ids, put) {
    fresh();
    const need = [];
    for (const id of ids) {
      const f = cache.get(id);
      if (f && (f.photo || f.portrait || f.drawn)) put(id, f.photo || f.portrait || f.drawn);
      else if (f && f.spec) drawHead(f.id, f.key, f.spec).then((url) => url && put(id, url));
      else if (!f) need.push(id);
    }
    for (let k = 0; k < need.length; k += 200) {
      let x;
      try { x = await api("faces", { ids: need.slice(k, k + 200) }); } catch (e) { return; }
      for (const f of x.faces) {
        cache.set(f.id, f);
        if (f.photo || f.portrait || f.drawn) put(f.id, f.photo || f.portrait || f.drawn);
        else if (f.spec) {
          drawHead(f.id, f.key, f.spec).then((url) => {
            if (!url) return;
            cache.set(f.id, { ...f, drawn: url, spec: null });
            put(f.id, url);
          });
        }
      }
    }
  }

  // A head drawn live for a talk (dialogue D1): his face for a tell, kept for
  // the session, never stored. Null when heads are off or can't be drawn. It
  // takes its turn like any head: after a quiet moment, never beside another.
  const live = new Map();
  const turn = () => new Promise((go) => {
    const t = () => (running || apiBusy > 0 || performance.now() - lastInput < QUIET ? setTimeout(t, 120) : go());
    t();
  });
  // One man's head as the portraits' service gets it (AFMHeads.framed), in
  // its turn like a talk's. Null when heads can't be drawn here.
  async function framedHead(spec, frame) {
    if (broken) return null;
    try {
      const H = await heads();
      await turn();
      running = true;
      const t0 = performance.now();
      try {
        return await H.framed(spec, frame);
      } finally {
        // the page gets as long a rest as the head took, as after a list's
        await new Promise((go) => setTimeout(go, Math.min(1500, Math.max(60, performance.now() - t0))));
        running = false;
        pump();
      }
    } catch (e) {
      broken = true;
      console.warn("drawn heads off for this session:", e);
      return null;
    }
  }

  // Portraits made since a face was last asked for: the lists on screen and
  // the open player page take them on where they stand.
  async function renew() {
    const ids = [...cache.values()].filter((f) => !f.photo && !f.portrait).map((f) => f.id).slice(-400);
    const x = ids.length ? await api("portraits", { ids }) : { small: {} };
    for (const [k, src] of Object.entries(x.small)) {
      const id = Number(k), g = { ...cache.get(id), portrait: src, spec: null };
      cache.set(id, g);
      show(g);
    }
    const box = document.querySelector(".fce-portrait[data-id]");
    if (box && box._face && box._face.portrait && box._face.portrait.next && box._face.portrait.next.state !== "have") await refresh(Number(box.dataset.id));
  }

  function liveHead(key, spec) {
    if (broken || !spec) return Promise.resolve(null);
    if (!live.has(key)) {
      live.set(key, heads()
        .then(async (H) => {
          if (spec.logo && !spec.logo.img && typeof logoImageById === "function") spec.logo.img = await logoImageById(spec.logo.id);
          await turn();
          running = true;
          try {
            return await H.draw(spec);
          } finally {
            running = false;
            pump();
          }
        })
        .then((r) => r.url)
        .catch((e) => {
          broken = true;
          console.warn("drawn heads off for this session:", e);
          return null;
        }));
    }
    return live.get(key);
  }

  window.AFMFaces = { decorate, still, refresh, silhouette, dot, liveHead, pics, framedHead, renew };
})();
