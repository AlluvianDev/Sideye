"use strict";
// Geometry uses the same millionth-of-display coordinates as Custom captures.
const design = (() => {
  const unit = 1000000;
  let original,
    wasDirty,
    selected = 0,
    steps = [],
    gesture;
  const clamp = (n, a, b) => Math.max(a, Math.min(b, n));
  const copy = (p) => structuredClone(p);
  const active = () => Boolean(original);
  function mark() {
    steps.push(copy(profile()));
    if (steps.length > 60) steps.shift();
  }
  function begin() {
    if (active() || busy) return;
    const p = profile();
    if (p.pattern !== "custom") {
      // Derive the starting boxes from the unadjusted preset, even if auto-fit shares a pane.
      preview();
      const zones = [...$("zones").children];
      if (zones.length !== p.apps.length) return;
      const screen = $("screen").getBoundingClientRect();
      const edge = (v, d) => Math.round((v / d) * unit);
      original = copy(p);
      p.frames = zones.map((z) => {
        const r = z.getBoundingClientRect();
        const x = clamp(edge(r.left - screen.left, screen.width), 0, unit);
        const y = clamp(edge(r.top - screen.top, screen.height), 0, unit);
        return {
          x,
          y,
          w: Math.min(unit, edge(r.right - screen.left, screen.width)) - x,
          h: Math.min(unit, edge(r.bottom - screen.top, screen.height)) - y,
        };
      });
      p.pattern = "custom";
      p.gap = 0;
    } else original = copy(p);
    wasDirty = dirty;
    steps = [];
    selected = 0;
    toggle(true);
    render();
  }
  function toggle(on) {
    document.body.classList.toggle("designing", on);
    $("tools").hidden = !on;
    for (const selector of [
      "nav",
      "header",
      "#patterns",
      "footer",
      "#full",
      "#launch",
    ]) {
      document.querySelector(selector).inert = on;
    }
    $("design").replaceChildren(
      icon("pencil"),
      on ? "Designing" : "Design layout",
    );
  }
  function finish(keep) {
    if (!active()) return;
    if (keep) change();
    else {
      settings.profiles[settings.active] = original;
      dirty = wasDirty;
      status(dirty ? "Unsaved changes" : "");
    }
    original = null;
    gesture = null;
    steps = [];
    toggle(false);
    render();
  }
  function select(i) {
    selected = i;
    [...$("zones").children].forEach((z, j) =>
      z.classList.toggle("picked", j === i),
    );
    [...$("apps").children].forEach((b, j) =>
      b.classList.toggle("selected", j === i),
    );
  }
  function update() {
    const p = profile();
    selected = Math.min(selected, p.apps.length - 1);
    $("backStep").disabled = !steps.length;
    $("removeZone").disabled = p.apps.length <= 1;
    $("addZone").disabled = p.apps.length >= 12;
    select(selected);
  }
  function box(z, r) {
    const pct = (n) => n / 10000 + "%";
    Object.assign(z.style, {
      left: pct(r.x),
      top: pct(r.y),
      width: pct(r.w),
      height: pct(r.h),
    });
    const area = sizing.area();
    const dims =
      Math.round((r.w * area.w) / unit) +
      " × " +
      Math.round((r.h * area.h) / unit);
    z.querySelector("small").textContent = dims;
    $("fit-note").textContent =
      "Zone " +
      num(selected) +
      " · " +
      dims +
      (sizing.note(selected)
        ? " · " + sizing.note(selected)
        : " · Drag to move or resize a corner");
    sizing.paint();
  }
  function move(r, dx, dy, corner, free) {
    const area = sizing.area();
    const min = sizing.floor(selected);
    const mw = Math.ceil((Math.max(80, min.w) * unit) / area.w),
      mh = Math.ceil((Math.max(60, min.h) * unit) / area.h);
    let x = r.x,
      y = r.y,
      right = x + r.w,
      bottom = y + r.h;
    const snap = (n) => (free ? n : Math.round(n / 10000) * 10000);
    if (!corner)
      return {
        ...r,
        x: clamp(dx ? snap(x + dx) : x, 0, unit - r.w),
        y: clamp(dy ? snap(y + dy) : y, 0, unit - r.h),
      };
    if (corner.includes("w"))
      x = clamp(snap(x + dx), 0, Math.max(0, right - mw));
    else right = clamp(snap(right + dx), Math.min(unit, x + mw), unit);
    if (corner.includes("n"))
      y = clamp(snap(y + dy), 0, Math.max(0, bottom - mh));
    else bottom = clamp(snap(bottom + dy), Math.min(unit, y + mh), unit);
    return { x, y, w: right - x, h: bottom - y };
  }
  function zone(z, i) {
    z.dataset.zone = i;
    z.title = "Drag to move · Drag corners to resize · Alt for fine motion";
    z.onclick = () => select(i);
    for (const c of ["nw", "ne", "sw", "se"]) {
      const grip = el("div", "corner " + c);
      grip.dataset.corner = c;
      z.append(grip);
    }
    z.onpointerdown = (e) => {
      if (e.button !== 0 || gesture) return;
      e.preventDefault();
      select(i);
      z.focus();
      z.setPointerCapture(e.pointerId);
      gesture = {
        x: e.clientX,
        y: e.clientY,
        r: profile().frames[i],
        corner: e.target.dataset.corner,
        screen: $("screen").getBoundingClientRect(),
      };
    };
    z.onpointermove = (e) => {
      if (!gesture || !z.hasPointerCapture(e.pointerId)) return;
      const g = gesture;
      if (!g.moved) {
        if (Math.hypot(e.clientX - g.x, e.clientY - g.y) < 3) return;
        mark();
        g.moved = true;
      }
      const r = move(
        g.r,
        Math.round(((e.clientX - g.x) * unit) / g.screen.width),
        Math.round(((e.clientY - g.y) * unit) / g.screen.height),
        g.corner,
        e.altKey,
      );
      profile().frames[i] = r;
      box(z, r);
    };
    z.onlostpointercapture = () => {
      gesture = null;
      update();
    };
    z.onkeydown = (e) => {
      if (!e.key.startsWith("Arrow")) return;
      e.preventDefault();
      select(i);
      mark();
      const dx = (e.key === "ArrowRight") - (e.key === "ArrowLeft"),
        dy = (e.key === "ArrowDown") - (e.key === "ArrowUp");
      const r = move(
        profile().frames[i],
        dx * 10000,
        dy * 10000,
        e.shiftKey ? "se" : null,
        true,
      );
      profile().frames[i] = r;
      box(z, r);
      update();
    };
  }
  function row(b, i) {
    let drop = null,
      moved = false;
    const click = b.onclick;
    b.onclick = () => {
      if (!moved) {
        select(i);
        mark();
        click();
      }
      moved = false;
    };
    b.onpointerdown = (e) => {
      if (e.button !== 0) return;
      moved = false;
      select(i);
      b.setPointerCapture(e.pointerId);
    };
    b.onpointermove = (e) => {
      if (!b.hasPointerCapture(e.pointerId)) return;
      drop?.classList.remove("drop");
      drop = document
        .elementFromPoint(e.clientX, e.clientY)
        ?.closest("[data-zone]");
      if (drop) {
        moved = true;
        drop.classList.add("drop");
      }
    };
    b.onpointercancel = () => {
      drop?.classList.remove("drop");
      drop = null;
    };
    b.onpointerup = () => {
      if (!drop) return;
      const j = Number(drop.dataset.zone);
      drop.classList.remove("drop");
      drop = null;
      if (j === i) return;
      mark();
      const a = profile().apps;
      [a[i], a[j]] = [a[j], a[i]];
      selected = j;
      render();
    };
  }
  function init() {
    $("design").onclick = begin;
    $("finishDesign").onclick = () => finish(true);
    $("discardDesign").onclick = () => finish(false);
    $("backStep").onclick = () => {
      if (steps.length) {
        settings.profiles[settings.active] = steps.pop();
        render();
      }
    };
    $("removeZone").onclick = () => {
      mark();
      const p = profile();
      p.apps.splice(selected, 1);
      p.frames.splice(selected, 1);
      selected = Math.max(0, selected - 1);
      render();
    };
    $("addZone").onclick = () => {
      const p = profile(),
        t = Object.keys(catalog).find((t) => !p.apps.includes(t));
      if (!t) {
        status("Choose a running app for one zone first.");
        $("fit-note").textContent =
          "Assign a running app to free a preset before adding another zone.";
        return;
      }
      mark();
      selected = p.apps.length;
      p.apps.push(t);
      p.frames.push({ x: 300000, y: 300000, w: 400000, h: 400000 });
      render();
    };
    document.addEventListener("keydown", (e) => {
      if (!active() || dialog.open) return;
      if (e.key === "Escape") finish(false);
      if (e.ctrlKey && e.key.toLowerCase() === "z") {
        e.preventDefault();
        $("backStep").click();
      }
    });
  }
  return { init, active, row, zone, update, finish, mark };
})();
