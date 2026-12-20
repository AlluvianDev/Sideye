"use strict";
const sizing = (() => {
  let values = [],
    epoch = 0,
    signature;
  function area() {
    const m = monitor();
    return settings.full_display
      ? m.bounds
      : settings.preferences.hide_taskbar && !m.primary && m.bar_area
        ? m.bar_area
        : m.safe_area;
  }
  function floor(i) {
    const min = values[i];
    return min?.measured ? min : { w: 0, h: 0 };
  }
  function dimensions(r) {
    const a = area(),
      edge = (n, x) => Math.round((n * x) / 1e6);
    return {
      w: edge(a.w, r.x + r.w) - edge(a.w, r.x),
      h: edge(a.h, r.y + r.h) - edge(a.h, r.y),
    };
  }
  function tooSmall(i) {
    const r = profile().frames?.[i],
      l = values[i];
    if (!r || !l) return false;
    const d = dimensions(r);
    return d.w < l.w || d.h < l.h;
  }
  function note(i) {
    const l = values[i];
    if (!l || (!l.w && !l.h)) return "";
    return (
      (l.measured ? "Tested " : "Hint ") + (l.w || "—") + " × " + (l.h || "—")
    );
  }
  function paint() {
    if (!monitor()) return;
    const p = profile();
    let warning = "";
    [...$("apps").children].forEach((row, i) => {
      row.querySelector(".limit")?.remove();
      const small = tooSmall(i);
      row.classList.toggle("under", small);
      if (!note(i)) return;
      const label = el("small", "limit", note(i));
      label.title = values[i].measured
        ? "Smallest verified size for this display scale"
        : "Size suggested by Windows. This app may accept less.";
      row.insertBefore(label, row.lastElementChild);
      if (small && !warning) warning = info(p.apps[i])[0] + " · " + note(i);
    });
    if (p.pattern === "custom") {
      $("fitSizes").hidden = !p.apps.some(
        (_, i) => tooSmall(i) && values[i]?.measured,
      );
      if (warning) $("fit-note").textContent = warning;
    } else $("fitSizes").hidden = true;
  }
  async function read() {
    const m = monitor();
    if (!m) return;
    const apps = profile().apps;
    const key = JSON.stringify([m.id, m.scale, apps]);
    if (signature !== key) values = [];
    signature = key;
    const id = ++epoch;
    const result = await invoke("app_limits", { apps, scale: m.scale });
    if (id !== epoch) return;
    values = result || [];
    paint();
  }
  function fit() {
    const p = profile(),
      a = area();
    const result = p.frames.map((r, i) => {
      const l = floor(i);
      const w = Math.max(r.w, Math.ceil((l.w * 1e6) / a.w)),
        h = Math.max(r.h, Math.ceil((l.h * 1e6) / a.h));
      if (w > 1e6 || h > 1e6)
        throw Error(info(p.apps[i])[0] + " needs a larger display.");
      return { x: Math.min(r.x, 1e6 - w), y: Math.min(r.y, 1e6 - h), w, h };
    });
    // Transfer space across shared edges before accepting a new overlap.
    for (let i = 0; i < result.length; i++) {
      const old = p.frames[i],
        r = result[i];
      for (let j = 0; j < result.length; j++) {
        if (i === j) continue;
        const adjacent = p.frames[j],
          n = result[j];
        for (const [axis, length, other, span] of [
          ["x", "w", "y", "h"],
          ["y", "h", "x", "w"],
        ]) {
          if (
            old[length] >= r[length] ||
            adjacent[other] >= old[other] + old[span] ||
            old[other] >= adjacent[other] + adjacent[span]
          )
            continue;
          if (
            adjacent[axis] + adjacent[length] <= old[axis] &&
            n[axis] + n[length] > r[axis]
          )
            n[length] = r[axis] - n[axis];
          if (
            adjacent[axis] >= old[axis] + old[length] &&
            n[axis] < r[axis] + r[length]
          ) {
            const end = n[axis] + n[length];
            n[axis] = r[axis] + r[length];
            n[length] = end - n[axis];
          }
        }
      }
    }
    result.forEach((r, i) => {
      const size = dimensions(r),
        min = floor(i);
      if (size.w < Math.max(80, min.w) || size.h < Math.max(60, min.h))
        throw Error(
          "These minimum sizes do not fit together. Move a neighboring zone or remove an app.",
        );
    });
    p.frames = result;
    change();
    render();
    status("Check for overlap before applying");
  }
  async function verify() {
    if (profile().pattern !== "custom") return;
    await read();
    const i = profile().apps.findIndex(
      (_, i) => tooSmall(i) && values[i]?.measured,
    );
    if (i >= 0) {
      const r = dimensions(profile().frames[i]);
      throw Error(
        info(profile().apps[i])[0] +
          " needs at least " +
          values[i].w +
          " × " +
          values[i].h +
          ". Zone " +
          num(i) +
          " is " +
          r.w +
          " × " +
          r.h +
          ". Choose Fit sizes under Apps and review the layout.",
      );
    }
  }
  return { area, read, paint, floor, note, fit, verify };
})();
