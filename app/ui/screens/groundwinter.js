/* A summer head coach's first Ground page. A route keeps its original
 * destination so links to a person or school still work on opening day. */
"use strict";

I.groundLock = '<rect x="5" y="10" width="14" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3M12 14v3"/>';
I.groundOpen = '<rect x="5" y="10" width="14" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0M12 14v3"/>';

const groundWinter = (() => {
  const handles = screen => ["ground","groundweek","groundleads","groundperson","groundrival",
    "groundreport","groundstaff","groundschool","grounddesk"].includes(screen);
  const clamp = (x, min, max) => Math.max(min, Math.min(max, x));
  const ease = t => t*t*(3-2*t);
  const calm = () => document.documentElement.classList.contains("calm");
  const light = () => Number(document.documentElement.dataset.theme === "light");
  const latest = a => a.contacts.at(-1);
  const tool = (id, text, path) => `<button id="grw-${id}" class="grw-tool" aria-label="${text}" title="${text}">
    <svg viewBox="0 0 24 24" aria-hidden="true">${path}</svg>${id === "reset" ? "" : `<span>${text}</span>`}</button>`;

  function beside(phase) {
    title("The Ground");
    const locked = phase === "locked";
    const text = locked ? "Your staff is handling visits. Open full to see their report." : "Open full to take over the weekly meeting.";
    return `<div class="pad sl grd"><section class="grd-pb grw-panel">${stEmpty("", locked ? "Opens 16 January" : "The Ground is open", text)}</section></div>`;
  }

  async function page(route) {
    const report = await api("ground_winter");
    if (!report) return null;
    const opening = report.phase === "reveal";
    const home = report.states.find(s => s.home);
    const warning = !opening && S.status.ground_retention
      ? '<div><button class="st-btn glass small" data-go="people_staff">An assistant has an offer · Review with staff</button></div>' : "";
    const picker = report.states.length > 1 && !opening
      ? stMenu('class="grd-state" id="grw-mapTitle" aria-label="State"',
        report.states.map(s => [s.code, s.name + (s.home ? " · Home" : "")]), home.code)
      : `<h2 id="grw-mapTitle">${esc(home.name)}</h2>`;
    const [day, month] = shortText(report.opens).split(" ");
    title("The Ground", opening ? "Open" : dateWords(report.opens));
    const html = `<div class="sl grd grw-page"${opening ? " data-opening" : ""}>
      <div class="grw-room">
        <div class="grw-heading">
          <h1 class="sl-h1">The Ground</h1><div class="grd-sp"></div>
          <span class="grw-brief"><b class="st-cond">${report.people}</b> Coaches contacted</span>
          <span class="grw-brief"><b class="st-cond">${report.worked}</b> Areas reached</span>
        </div>
        ${warning}
        <div class="grw-work">
          <section class="grw-atlas" aria-label="Staff map"${opening ? " inert" : ""}>
            <div class="grw-atlasBar">${picker}<div class="grd-sp"></div>
              ${tool("labels","Labels",'<path d="M4 5h16M12 5v15M9 20h6"/>')}
              ${tool("focus","Inspect",'<circle cx="10" cy="10" r="6.5"/><path d="m15 15 6 6M7 10h6M10 7v6"/>')}
              ${tool("reset","Reset map",'<path d="M4 5v6h6M4 11a8 8 0 1 1 2 7"/>')}
            </div>
            <div id="grw-board" tabindex="0" role="group" aria-label="Drag or use arrows to rotate. Home resets the view.">
              <div class="grw-sheet">
                <div class="rvs-stage grw-stage"></div>
                <div id="grw-names"></div>
              </div>
            </div>
            <div class="grw-key"><span class="grw-homeKey"><i></i>${esc(report.city)}</span>
              <span><i></i>Staff contacts</span><div class="grd-sp"></div>
              <span class="grw-gesture"><svg viewBox="0 0 24 24"><path d="M6 9a9 4.5 0 1 1-3 4m-1-5 5 1-2 4"/></svg>Drag to rotate</span>
            </div>
            <div id="grw-history" hidden>
              <div class="grw-timelineTop"><b>Staff contacts</b><span id="grw-asof"></span><div class="grd-sp"></div>
                ${tool("tour","Replay",'<path d="M7 4v16l12-8z" fill="currentColor"/>')}</div>
              <div class="grw-rail"><div class="grw-track"><div></div></div><div id="grw-ticks"></div>
                <input id="grw-scrub" type="range" min="0" step="0.01" aria-label="Explore staff contacts">
              </div>
            </div>
          </section>
          <div class="grw-reports">
            <section id="grw-gate" class="grd-pb grw-panel">
              <div class="grw-release">
                <div class="grw-calendar" aria-hidden="true"><div class="st-label">${esc(month)}</div><strong class="st-cond">${esc(day)}</strong></div>
                <div><h2>${icon(opening ? "groundOpen" : "groundLock")}${opening ? "The Ground is open" : "Opens " + esc(dateWordsYear(report.opens))}</h2>
                  <p>${opening ? "You can now lead meetings and plan visits." : "Your staff is on the road. In January, you’ll lead meetings and plan visits."}</p>
                </div>
              </div>
              ${opening ? '<button id="grw-skip" class="st-btn glass small">Skip animation</button>' : ""}
            </section>
            <section class="grd-pb grw-panel grw-book"${opening ? " inert" : ""}>
              <h2>Staff report <small>Latest contact</small></h2>
              <div id="grw-rows"></div>
            </section>
            <section id="grw-detail" class="grd-pb grw-panel grw-dispatch" aria-live="polite"></section>
          </div>
        </div>
      </div>
    </div>`;
    return {html, mount: () => mount(document.querySelector(".grw-page"), route, report, home, opening)};
  }

  function mount(root, route, report, home, opening) {
    const get = name => root.querySelector("#grw-" + name);
    const stage = root.querySelector(".grw-stage"), board = get("board"), scrub = get("scrub");
    const view = {studio:0, visits:0, opening:0, yaw:0, pitch:0, pick:0, lift:1, zoom:0, light:light()};
    const status = S.status;
    const active = () => root.isConnected && S.route === route && S.status === status;
    let renderer, sheet, areas, current, pins, count, dates, selection, frame, drag, animate;
    let visible = !document.hidden;
    let ready = false, flat = false, labels = true, replay = false, finishing = false;
    root.style.setProperty("--grw-team", report.color);
    // Resizing the drawing surface clears the last frame even if the map is idle.
    const size = new ResizeObserver(() => ready && !flat ? paint() : place());
    const theme = new MutationObserver(() => {
      if (!root.isConnected) return;
      if (opening && calm()) { finish(); return; }
      view.light = light();
      paint();
    });
    const removal = new MutationObserver(() => {
      if (root.isConnected) return;
      cancelAnimationFrame(frame);
      animate = null;
      renderer?.close();
      size.disconnect();
      theme.disconnect();
      removal.disconnect();
    });
    removal.observe(document.querySelector("#app"), {childList:true, subtree:true});
    theme.observe(document.documentElement, {attributes:true, attributeFilter:["data-theme","class"]});
    size.observe(board);

    async function finish() {
      if (!active() || finishing) return;
      finishing = true;
      cancelAnimationFrame(frame);
      animate = null;
      try {
        await api("ground_revealed");
        status.ground_winter = null;
        if (active()) render();
      } catch (error) {
        finishing = false;
        get("skip").textContent = "Open The Ground";
        toast(error.message);
      }
    }
    if (opening) {
      get("skip").onclick = finish;
      if (!rvOn() || calm()) { finish(); return; }
    }

    function stop() {
      cancelAnimationFrame(frame);
      animate = null;
      replay = false;
      get("tour").querySelector("span").textContent = "Replay";
      get("tour").setAttribute("aria-label","Replay contacts");
    }
    function visibility(on) {
      visible = on;
      cancelAnimationFrame(frame);
      if (on && animate) animate();
    }
    function run(ms, step, done) {
      let elapsed = 0;
      // Start a fresh interval on resume. A hidden tab never advances the
      // clock or acknowledges an opening the player couldn't see.
      animate = () => {
        let last = performance.now();
        function tick(now) {
          if (!root.isConnected || !visible || finishing) return;
          elapsed += Math.max(0, now-last);
          last = now;
          const t = calm() || flat ? 1 : Math.min(1, elapsed/ms);
          step(t);
          paint();
          if (t < 1) frame = requestAnimationFrame(tick);
          else { animate = null; done?.(); }
        }
        tick(last);
      };
      if (visible) animate();
    }
    function move(goal) {
      stop();
      const from = {...view};
      run(420, p => {
        for (const key in goal) view[key] = from[key] + (goal[key] - from[key])*ease(p);
      });
    }
    function paint() {
      if (!sheet) return;
      if (flat) flatMap();
      else renderer?.paint(sheet);
      get("focus").setAttribute("aria-pressed", view.zoom > .5);
      stage.style.setProperty("--feather", 9*Math.max(view.zoom, Math.abs(view.yaw)*1.8) + "%");
      place();
    }
    function point(i, z = 0) {
      const raised = view.pick === (i || sheet.home) ? 14*view.lift : 0;
      return groundAtlas.project(view, sheet.sites[i], z+raised);
    }
    function place() {
      if (!pins || !sheet) return;
      const names = get("names");
      names.hidden = !ready || !labels || opening || view.zoom > .14;
      if (names.hidden) return;
      const scale = names.clientWidth/1000 || 1;
      const [cx, cy] = point(0);
      const boxes = [{x:cx, y:cy-33, w:210, h:150}];
      for (let i=1; i<=Math.round(view.visits); i++) {
        const [x,y] = point(i);
        boxes.push({x,y:y-21,w:35,h:62});
      }
      // Prioritize the selected label and home. Hide low-priority labels
      // when space runs out. The complete list stays keyboard accessible.
      for (const i of new Set([selection, ...pins.keys()])) {
        const pin = pins[i];
        pin.hidden = i > Math.round(view.visits) && i <= count;
        if (pin.hidden) continue;
        const [px, py] = point(i), w = pin.offsetWidth/scale, h = pin.offsetHeight/scale;
        const side = px < cx ? -1 : 1;
        const dy = !i ? 93 : i > count ? -39 : -82;
        let placed = false;
        for (const [shift,offset] of [[0,dy],[0,-dy*.82],[side*(w/2+28),-23],[0,dy*1.6],[-side*(w/2+28),-23]]) {
          const x = clamp(px+shift, w/2+6, 994-w/2);
          const y = clamp(py+offset, h/2+4, 676-h/2);
          if (boxes.some(b => Math.abs(x-b.x) < (w+b.w)/2+5 && Math.abs(y-b.y) < (h+b.h)/2+5)) continue;
          boxes.push({x,y,w,h});
          pin.style.left = x/10 + "%";
          pin.style.top = y/6.8 + "%";
          placed = true;
          break;
        }
        pin.hidden = !placed;
        pin.classList.toggle("grw-pick", i === selection);
        pin.setAttribute("aria-pressed", i === selection);
      }
    }

    function flatMap() {
      let svg = root.querySelector(".grw-flat");
      if (!svg) {
        stage.hidden = true;
        stage.insertAdjacentHTML("afterend", '<svg class="grw-flat" viewBox="0 0 1000 680" aria-hidden="true"></svg>');
        svg = root.querySelector(".grw-flat");
      }
      svg.innerHTML = sheet.plates.map((polys,i) => polys.map(poly => {
        const points = [];
        for (let k=0; k<poly.length; k+=2) points.push(groundAtlas.project(view, [poly[k],poly[k+1]], i+1 === view.pick ? 14 : 0));
        return `<polygon points="${points.join(" ")}"/>`;
      }).join("")).join("") + sheet.sites.slice(0, Math.round(view.visits)+1).map((_,i) => {
        const [x,y] = point(i);
        return `<circle class="grw-mark ${i ? "" : "grw-origin"}" cx="${x}" cy="${y}" r="${i ? 9 : 16}"/>`;
      }).join("");
    }

    function detail(i, n) {
      selection = i;
      for (const row of get("rows").querySelectorAll("button")) row.setAttribute("aria-pressed", +row.dataset.index === i);
      const area = areas[i-1], target = get("detail");
      if (!area?.contacts.length) {
        target.innerHTML = `<div class="st-label">${area ? "Area" : "Home field"}</div><h2>${esc(area?.name || report.team)}</h2>
          <p>${area ? "No contacts recorded here since " + esc(report.since) + "." : esc(report.city) + " · " + esc(home.name)}</p>`;
        return;
      }
      const total = area.contacts.length, index = n ?? total-1, c = area.contacts[index];
      target.innerHTML = `<div class="grw-nav"><span class="st-label">${esc(area.name)} · ${esc(c.date)}</span>
        ${total > 1 ? `<div class="grd-sp"></div><button class="grw-tool" aria-label="Previous coach">‹</button>${index+1}/${total}<button class="grw-tool" aria-label="Next coach">›</button>` : ""}</div>
        <div class="grw-person">${gdIni(c.name,40)}<div><h2>${esc(c.name)}</h2>
          <div class="grd-sub grw-school">${esc(c.school)} · ${esc(c.town)}</div></div></div>
        ${c.note ? `<p id="grw-note">${esc(c.note)}</p>` : ""}`;
      target.querySelectorAll("button").forEach((b,j) => b.onclick = () => {
        detail(i,(index+(j ? 1 : -1)+total)%total);
        target.querySelectorAll("button")[j].focus();
      });
    }

    function history(value) {
      view.visits = value;
      const i = Math.round(value);
      scrub.value = value;
      scrub.setAttribute("aria-valuetext", dates[i]);
      get("asof").textContent = dates[i];
      root.querySelector(".grw-rail").style.setProperty("--p", (count ? value/count*100 : 0) + "%");
      for (const tick of get("ticks").children) {
        tick.classList.toggle("grw-past", +tick.value <= value);
        tick.classList.toggle("grw-now", +tick.value === i);
      }
    }
    function seek(value, draw = true) {
      view.zoom = 0;
      view.lift = 1;
      history(value);
      view.pick = Math.round(value);
      if (view.pick !== selection) detail(view.pick);
      if (draw) paint();
    }
    function choose(i) {
      if (opening) return;
      stop();
      if (i && i <= count && i > view.visits) history(i);
      if (selection === i && !flat) { inspect(); return; }
      detail(i);
      const old = {...view};
      run(flat ? 1 : old.zoom ? 700 : 360, p => {
        const out = ease(Math.min(1,2*p)), into = ease(Math.max(0,2*p-1));
        view.pick = p < .5 ? old.pick : i;
        view.lift = old.lift*(1-out)+into;
        view.zoom = old.zoom*(1-out+into);
      });
    }
    function inspect() {
      view.pick = selection;
      move({zoom:view.zoom > .5 ? 0 : 1, lift:1});
    }
    function controls() {
      const row = (a,i) => {
        const c = latest(a), coords = sheet?.plates[i].flat() || [];
        const xs = coords.filter((_,k) => !(k%2)), ys = coords.filter((_,k) => k%2);
        const box = [Math.min(...xs)-10,Math.min(...ys)-10,Math.max(...xs)-Math.min(...xs)+20,Math.max(...ys)-Math.min(...ys)+20];
        const thumb = coords.length ? `<svg viewBox="${box.join(" ")}" aria-hidden="true">${sheet.plates[i].map(p => `<polygon points="${p.join(" ")}"/>`).join("")}</svg>` : icon("gdmap");
        return `<button class="grw-logrow" data-index="${i+1}"><i>${thumb}</i><span><b>${esc(a.name)}</b>
          <small>${c ? esc(c.school) : a.schools ? a.schools + " high schools" : "No contact yet"}</small></span><time>${c ? esc(c.date) : "—"}</time></button>`;
      };
      get("rows").innerHTML = areas.map(row).join("");
      get("rows").querySelectorAll("button").forEach((el,i) => el.onclick = () => choose(i+1));
      const names = get("names");
      names.replaceChildren();
      const short = a => a.nickname && a.nickname.length < a.name.length ? a.nickname.replace(/^the /i, "") : a.name;
      pins = [report.city,...areas.map(short)].map((name,i) => {
        const button = document.createElement("button");
        button.className = "grw-pin" + (i ? "" : " grw-home");
        button.textContent = name;
        if (i) button.title = areas[i-1].name;
        button.onclick = () => choose(i);
        names.append(button);
        return button;
      });
      dates = [report.since,...areas.slice(0,count).map(a => latest(a).date)];
      get("history").hidden = !count || opening || !sheet;
      scrub.max = count;
      const ticks = get("ticks");
      ticks.replaceChildren();
      const step = Math.ceil(count / Math.max(2, Math.floor(board.clientWidth/92)));
      dates.forEach((date,i) => {
        if (i !== 0 && i !== count && (i%step || count-i < step*.65 || date === dates[i+1])) return;
        const tick = document.createElement("button");
        tick.value = i;
        tick.textContent = date;
        tick.style.left = (count ? i/count*100 : 0) + "%";
        tick.onclick = () => { stop(); seek(i); };
        ticks.append(tick);
      });
      history(count);
      detail(count);
    }

    async function show(state) {
      stop();
      current = state;
      const art = await gdArt(state.code);
      if (!active() || state !== current) return;
      areas = [...state.areas].sort((a,b) => (latest(a)?.day ?? Infinity) - (latest(b)?.day ?? Infinity));
      count = areas.filter(latest).length;
      Object.assign(view, {yaw:0,pitch:0,zoom:0,pick:opening ? 0 : count,lift:1});
      sheet = art && groundAtlas.layout(art, {areas,home:state.home}, report);
      controls();
      const missing = !sheet || !sheet.plates.some(p => p.length);
      get("history").hidden ||= missing;
      board.hidden = missing;
      for (const key of ["labels","focus","reset"]) get(key).hidden = missing;
      get("labels").setAttribute("aria-pressed",labels);
      if (missing) {
        if (opening) finish();
        return;
      }
      if (!rvOn() || calm()) return useStillMap();
      if (!renderer) renderer = groundAtlas.renderer(board, view, sheet, () => {
        ready = true;
        if (!opening) { paint(); return; }
        run(2840, p => { view.opening = Math.min(1,p*2840/2420); }, finish);
      }, visibility, useStillMap);
      paint();
    }
    function useStillMap() {
      renderer?.close();
      if (opening) { finish(); return; }
      ready = flat = visible = true;
      root.dataset.flat = "";
      Object.assign(view, {zoom:0, yaw:0, pitch:0});
      paint();
    }

    get("mapTitle").onchange = e => show(report.states.find(s => s.code === e.target.value));
    get("labels").onclick = e => {
      labels = !labels;
      e.currentTarget.setAttribute("aria-pressed",labels);
      place();
    };
    get("focus").onclick = inspect;
    get("reset").onclick = () => move({yaw:0,pitch:0,zoom:0,lift:1});
    scrub.oninput = () => { stop(); seek(+scrub.value); };
    get("tour").onclick = () => {
      if (replay) { stop(); seek(Math.round(view.visits)); return; }
      stop();
      replay = true;
      get("tour").querySelector("span").textContent = "Pause";
      get("tour").setAttribute("aria-label","Pause replay");
      run(count*920, p => {
        const n = Math.floor(p*count);
        seek(n + ease(Math.min(1,(p*count-n)*1.6)), false);
      }, stop);
    };
    function rotate(yaw,pitch) {
      view.yaw = clamp(yaw,-.56,.54);
      view.pitch = clamp(pitch,-.21,.115);
      paint();
    }
    board.onpointerdown = e => {
      if (flat || !ready || !e.isPrimary || e.button !== 0 || e.target.closest("button")) return;
      stop();
      drag = {x:e.clientX,y:e.clientY,yaw:view.yaw,pitch:view.pitch};
      board.classList.add("grw-dragging");
      board.setPointerCapture(e.pointerId);
    };
    board.onpointermove = e => {
      if (!drag || !e.isPrimary) return;
      rotate(drag.yaw+(e.clientX-drag.x)*.002, drag.pitch-(e.clientY-drag.y)*.001);
    };
    board.onpointerup = e => {
      if (!drag || !e.isPrimary || Math.hypot(e.clientX-drag.x,e.clientY-drag.y) > 5) return;
      if (view.zoom > .5) { inspect(); return; }
      const rect = stage.getBoundingClientRect();
      const x = (e.clientX-rect.left)*1000/rect.width, y = (e.clientY-rect.top)*680/rect.height;
      for (const i of pins.keys()) {
        const [px,py] = point(i,i <= view.visits ? 24 : 0);
        if (Math.hypot(x-px,y-py) < (i ? 40 : 79)) { choose(i); return; }
      }
    };
    board.onlostpointercapture = () => { drag = null; board.classList.remove("grw-dragging"); };
    board.onkeydown = e => {
      if (flat || e.target !== board) return;
      if (e.key === "Home" || e.key === "Escape") { e.preventDefault(); get("reset").click(); return; }
      const delta = {ArrowLeft:[-.08,0],ArrowRight:[.08,0],ArrowUp:[0,.04],ArrowDown:[0,-.04]}[e.key];
      if (delta) { e.preventDefault(); stop(); rotate(view.yaw+delta[0],view.pitch+delta[1]); }
    };
    show(home);
  }
  return {handles, page, beside};
})();
