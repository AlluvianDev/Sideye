"use strict";
const $ = (id) => document.getElementById(id);
const { invoke } = window.__TAURI__.core;
const win = window.__TAURI__.window.getCurrentWindow();
const catalog = {
  vesktop: ["Vesktop", "discord"],
  spotify: ["Spotify", "spotify"],
  discord: ["Discord", "discord"],
  music: ["YouTube Music", "youtubemusic"],
  opgg: ["OP.GG", "gamepad-2"],
  statlocker: ["Statlocker", "chart-no-axes-column"],
  youtube: ["YouTube", "youtube"],
  twitch: ["Twitch", "twitch"],
};
const patterns = {
  columns: ["Columns", 2],
  rows: ["Rows", 2],
  sidebar: ["Sidebar", 3],
  triple: ["Thirds", 3],
  grid: ["Grid", 4],
  single: ["Single", 1],
};
let settings,
  monitors = [],
  compact = false,
  dirty = false,
  busy = false;
const profile = () => settings.profiles[settings.active];
const monitor = () => monitors.find((m) => m.id === settings.display);
const info = (t) =>
  typeof t === "string"
    ? catalog[t]
    : [t.process.replace(/\.exe$/i, ""), "app-window"];
const num = (i) => String(i + 1).padStart(2, "0");
function el(tag, cls = "", text = "") {
  const e = document.createElement(tag);
  e.className = cls;
  e.textContent = text;
  return e;
}
function icon(name) {
  const e = el("i");
  e.style.setProperty("--icon", "url(assets/" + name + ".svg)");
  return e;
}
function btn(label, action, cls = "", symbol) {
  const e = el("button", cls, label);
  if (symbol) e.prepend(icon(symbol));
  e.onclick = action;
  return e;
}
function diagram(key) {
  const e = el("span", "diagram " + key);
  for (let i = 0; i < (patterns[key]?.[1] ?? 0); i++) e.append(el("em"));
  return e;
}
document.querySelectorAll("[data-icon]").forEach((e) => {
  if (e.tagName === "I") e.replaceWith(icon(e.dataset.icon));
  else e.prepend(icon(e.dataset.icon));
  if (e.title) e.setAttribute("aria-label", e.title);
});
const dialog = $("dialog"),
  content = $("content");
function modal(title, ...children) {
  $("heading").textContent = title;
  content.replaceChildren(...children);
  if (!dialog.open) dialog.showModal();
  dialog.scrollTop = 0;
}
const close = () => dialog.close();
$("dismiss").onclick = close;
dialog.onclick = (e) => {
  const r = dialog.getBoundingClientRect();
  if (
    e.target === dialog &&
    (e.clientX < r.left ||
      e.clientX > r.right ||
      e.clientY < r.top ||
      e.clientY > r.bottom)
  )
    close();
};
function status(text) {
  $("status").textContent = text;
}
function change() {
  dirty = true;
  status("Unsaved changes");
}
async function issue(reason) {
  let message = String(reason);
  try {
    await invoke("report", { message });
  } catch (e) {
    message += "\n" + e;
  }
  await win.show();
  if (compact) {
    try {
      await mode(false);
    } catch {
      try {
        await refresh();
      } catch {
        document.body.classList.remove("compact");
        compact = false;
      }
    }
  }
  status("Action failed");
  modal(
    "Couldn’t complete action",
    el("p", "", message),
    btn("Got it", close, "secondary"),
  );
}
window.onunhandledrejection = (e) => {
  e.preventDefault();
  issue(e.reason);
};
window.onerror = (message) => {
  issue(message);
};
$("feedback").onclick = async () => {
  try {
    await invoke("open_feedback");
  } catch (e) {
    await issue(e);
  }
};
$("log").onclick = async () => {
  const [path, text] = await invoke("logs");
  modal(
    "Error log",
    el("p", "", path),
    el("pre", "", text || "No errors recorded."),
  );
};
let integration = { tray: false, warnings: [] };
$("min").onclick = () => (integration.tray ? win.hide() : win.minimize());
$("keys").onclick = () => {
  const rows = [
    ["Open editor", "E"],
    ["Show hotbar", "H"],
    ["Previous / next layout", "← / →"],
    ["Apply layout", "Enter"],
    ["Undo arrangement", "Z"],
  ];
  modal(
    "Global shortcuts",
    ...rows.map(([label, key]) => {
      const row = el("div", "keyrow");
      row.append(el("span", "", label), el("kbd", "", "Ctrl + Alt + " + key));
      return row;
    }),
    el(
      "p",
      "",
      "In Design layout, use the arrow keys to move a zone. Hold Shift to resize, or press Ctrl + Z to undo an edit.",
    ),
    ...integration.warnings.map((w) => el("p", "", w)),
  );
};
async function undo() {
  if (busy || design.active()) return;
  busy = true;
  $("editor").inert = $("bar").inert = true;
  try {
    await invoke("undo_arrangement");
    $("undo").hidden = true;
    $("shared").replaceChildren();
    $("overlap").hidden = true;
    if (compact) await mode(true);
    status("Previous window positions restored");
  } finally {
    busy = false;
    $("editor").inert = $("bar").inert = false;
  }
}
$("undo").onclick = undo;
async function desktopAction({ payload: id }) {
  if (!settings || busy) return;
  if (dialog.open) return;
  if (design.active()) {
    if (id === "undo") $("backStep").click();
    return;
  }
  if (id === "editor" || id === "hotbar") return mode(id === "hotbar");
  if (id === "undo") return undo();
  if (!["previous", "next", "apply"].includes(id)) return;
  if (dirty) {
    await win.show();
    await mode(false);
    status("Save your edits before using global layout shortcuts.");
    return;
  }
  const old = settings.active;
  if (id !== "apply") switchProfile(old + (id === "next" ? 1 : -1));
  try {
    await apply();
  } catch (e) {
    switchProfile(old);
    throw e;
  }
}

async function quitSideye() {
  const exit = () => invoke("quit_app");
  if (!dirty) return exit();
  if (compact) await mode(false);
  modal(
    "Save changes before quitting?",
    actions(
      btn("Discard", exit, "secondary"),
      btn(
        "Save and quit",
        async () => {
          await save();
          await exit();
        },
        "primary",
      ),
    ),
  );
}
document
  .querySelectorAll(".quit")
  .forEach(
    (b) => (b.onclick = () => (integration.tray ? win.close() : quitSideye())),
  );
function actions(...buttons) {
  const row = el("div", "actions");
  row.append(...buttons);
  return row;
}
let hideTimer,
  resizing = false;
function scheduleHide(delay = 1700) {
  clearTimeout(hideTimer);
  if (
    !compact ||
    !settings.full_display ||
    document.body.classList.contains("peek")
  )
    return;
  hideTimer = setTimeout(() => {
    if (
      !compact ||
      $("bar").matches(":hover") ||
      $("bar").matches(":has(:focus-visible)")
    )
      return;
    if (busy || resizing) {
      scheduleHide(500);
      return;
    }
    mode(true, true);
  }, delay);
}
$("bar").onpointerenter = () => clearTimeout(hideTimer);
$("bar").onpointerleave = () => scheduleHide(700);
$("bar").onfocusout = () => scheduleHide();
function reveal() {
  if (compact && !resizing && document.body.classList.contains("peek"))
    mode(true);
}
$("reveal").onpointerenter = reveal;
$("reveal").onclick = reveal;
async function mode(bar, peek = false) {
  clearTimeout(hideTimer);
  resizing = true;
  try {
    if (!bar && compact) {
      monitors = await invoke("displays");
      if (monitor()) render();
    }
    const d = monitor();
    if (!d) throw Error("Choose a connected display.");
    await invoke("resize", {
      id: d.id,
      bar,
      peek,
      position: settings.preferences.position,
      small: !!settings.preferences.compact_bar,
      tabs: $("shared").childElementCount,
    });
    compact = bar;
    document.body.classList.toggle("compact", bar);
    document.body.classList.toggle("peek", bar && peek);
    if (!bar) requestAnimationFrame(preview);
    else if (!peek) scheduleHide();
  } finally {
    resizing = false;
  }
}
$("collapse").onclick = () => mode(true);
$("edit").onclick =
  $("current").onclick =
  $("open").onclick =
    () => mode(false);
function switchProfile(i) {
  settings.active = (i + settings.profiles.length) % settings.profiles.length;
  render();
}
$("prev").onclick = () => switchProfile(settings.active - 1);
$("next").onclick = () => switchProfile(settings.active + 1);
function nameDialog(create) {
  if (create && settings.profiles.length >= 12)
    return modal(
      "Layout limit",
      el("p", "", "Delete one of your 12 layouts to add another."),
    );
  const input = el("input");
  input.type = "text";
  input.maxLength = 30;
  input.placeholder = "Layout name";
  input.value = create ? "" : profile().name;
  const confirm = btn(
    create ? "Create layout" : "Rename",
    () => {
      if (!input.value.trim()) return input.focus();
      if (create) {
        settings.profiles.push(JSON.parse(JSON.stringify(profile())));
        settings.active = settings.profiles.length - 1;
        profile().game = null;
      }
      profile().name = input.value.trim();
      change();
      close();
      render();
    },
    "primary",
    "check",
  );
  input.onkeydown = (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      confirm.click();
    }
  };
  const buttons = actions(confirm);
  if (!create && settings.profiles.length > 1)
    buttons.prepend(
      btn(
        "Delete",
        () => {
          modal(
            "Delete " + profile().name + "?",
            actions(
              btn("Cancel", close, "secondary"),
              btn(
                "Delete layout",
                () => {
                  const last = settings.last_applied;
                  if (last === settings.active) settings.last_applied = null;
                  else if (last > settings.active) settings.last_applied--;
                  studio.remove(settings.active);
                  settings.profiles.splice(settings.active, 1);
                  settings.active = 0;
                  change();
                  render();
                  close();
                },
                "primary",
              ),
            ),
          );
        },
        "secondary",
        "trash-2",
      ),
    );
  modal(create ? "New layout" : "Edit layout name", input, buttons);
  if (create)
    content.prepend(
      el("p", "", "Start with a copy of " + profile().name + "."),
    );
  input.focus();
  input.select();
}
$("add").onclick = () => nameDialog(true);

$("capture").onclick = async () => {
  if (settings.profiles.length >= 12)
    return modal(
      "Layout limit",
      el("p", "", "Delete a layout before capturing another."),
    );
  const id = settings.display;
  const full = settings.full_display;
  const area = sizing.area();
  $("capture").disabled = true;
  let p;
  try {
    p = await invoke("snapshot", {
      id,
      full,
      hideTaskbar: !!settings.preferences.hide_taskbar,
    });
  } finally {
    $("capture").disabled = false;
  }
  if (
    id !== settings.display ||
    full !== settings.full_display ||
    compact ||
    busy
  )
    return;
  const list = el("div", "capture-list");
  const name = el("input", "field");
  name.type = "text";
  name.maxLength = 30;
  name.setAttribute("aria-label", "Layout name");
  let n = 1;
  name.value = "Custom";
  while (settings.profiles.some((x) => x.name === name.value))
    name.value = "Custom " + ++n;
  const checks = p.apps.map((t, i) => {
    const c = el("input");
    c.type = "checkbox";
    c.checked = true;
    const row = el("label"),
      r = p.frames[i];
    row.append(
      c,
      icon(info(t)[1]),
      el("span", "", info(t)[0]),
      el(
        "small",
        "",
        Math.round((area.w * r.w) / 1e6) +
          " × " +
          Math.round((area.h * r.h) / 1e6),
      ),
    );
    list.append(row);
    return c;
  });
  const error = el("p", "inline-error");
  const confirm = btn(
    "Save Custom",
    async () => {
      const keep = (_, i) => checks[i].checked;
      if (!name.value.trim() || !checks.some((c) => c.checked)) {
        error.textContent = "Enter a name and choose at least one window.";
        return;
      }
      const next = {
        ...settings,
        active: settings.profiles.length,
        profiles: [
          ...settings.profiles,
          {
            ...p,
            name: name.value.trim(),
            apps: p.apps.filter(keep),
            frames: p.frames.filter(keep),
          },
        ],
      };
      confirm.disabled = true;
      try {
        await invoke("save", { settings: next });
        settings = next;
        dirty = false;
        close();
        render();
        status("Custom layout saved");
      } finally {
        confirm.disabled = false;
      }
    },
    "primary",
    "save",
  );
  modal(
    "Custom",
    el(
      "p",
      "",
      "Choose windows to save in their current positions. One window per app or supported site. Other running apps need to be open when you restore.",
    ),
    name,
    list,
    error,
    actions(btn("Cancel", close, "secondary"), confirm),
  );
};
function render() {
  const p = profile();
  $("current").textContent = studio.caption();
  $("options").classList.toggle("linked", Boolean(p.game));
  $("options").title = p.game
    ? "Linked to " + p.game
    : "Game and browser settings";
  $("tabs").replaceChildren(
    ...settings.profiles.map((item, i) => {
      const active = i === settings.active;
      const t = el("div", "tab" + (active ? " active" : ""));
      const b = btn(item.name, () => switchProfile(i));
      b.prepend(diagram(item.pattern));
      t.append(b);
      if (active) {
        const edit = btn("", () => nameDialog(false), "rename", "pencil");
        edit.title = "Rename or delete layout";
        t.append(edit);
      }
      return t;
    }),
  );
  $("tabs")
    .querySelector(".active")
    .scrollIntoView({ block: "nearest", inline: "nearest" });
  $("patterns").replaceChildren(
    ...Object.entries(patterns).map(([key, [label, count]]) => {
      const b = btn(
        label,
        () => {
          if (key === p.pattern) return;
          p.pattern = key;
          p.frames = [];
          p.split = key === "triple" ? 33 : 50;
          p.apps = p.apps.slice(0, count);
          for (const name of [
            "vesktop",
            "spotify",
            "opgg",
            "statlocker",
            "music",
            "youtube",
          ]) {
            if (p.apps.length < count && !p.apps.includes(name))
              p.apps.push(name);
          }
          change();
          render();
        },
        p.pattern === key ? "active" : "",
      );
      b.prepend(diagram(key));
      b.setAttribute("aria-pressed", key === p.pattern);
      return b;
    }),
  );
  $("apps").replaceChildren(
    ...p.apps.map((t, i) => {
      const [name, sym] = info(t);
      const b = btn("", () => choose(i), "app");
      b.append(
        el("small", "", num(i)),
        icon(sym),
        el("span", "", name),
        icon("chevron-down"),
      );
      if (design.active()) design.row(b, i);
      b.title = "Change app in zone " + num(i);
      return b;
    }),
  );
  $("gap").value = p.gap;
  $("split").value = p.split;
  $("launch").checked = settings.launch;
  $("full").checked = !settings.full_display;
  const custom = p.pattern === "custom";
  $("gap").disabled = custom;
  const single = custom || p.pattern === "single";
  $("swap").disabled = $("reset").disabled = $("split").disabled = single;
  $("handle").hidden = single;

  preview();
  void sizing.read();
}
$("fitSizes").onclick = () => {
  if (design.active()) design.mark();
  sizing.fit();
};
$("swap").onclick = () => {
  const a = profile().apps;
  a.push(a.shift());
  change();
  render();
};
function choose(i) {
  const grid = el("div", "catalog"),
    list = el("div");
  list.id = "running";
  const current = profile().apps[i];
  const choice = (t) => {
    const [name, sym] = info(t);
    const same = (a) => JSON.stringify(a) === JSON.stringify(t);
    return btn(
      name,
      () => {
        const a = profile().apps,
          j = a.findIndex(same);
        if (j !== -1) a[j] = a[i];
        a[i] = t;
        change();
        close();
        render();
      },
      "app" + (same(current) ? " selected" : ""),
      sym,
    );
  };
  grid.append(...Object.keys(catalog).map(choice));
  invoke("launchers").then((paths) =>
    grid.append(
      ...Object.keys(paths ?? {}).map((process) => choice({ process })),
    ),
  );
  const find = btn(
    "Choose a running app",
    async () => {
      find.disabled = true;
      try {
        const names = await invoke("running");
        list.replaceChildren(...names.map((process) => choice({ process })));
        if (!names.length)
          list.append(el("p", "", "No windows found. Open the app and retry."));
      } finally {
        find.disabled = false;
      }
    },
    "secondary",
    "app-window",
  );
  modal(
    "App for zone " + num(i),
    grid,
    btn(
      "Choose executable",
      async () => {
        const process = await invoke("pick_launcher");
        if (process) choice({ process }).click();
      },
      "secondary",
      "plus",
    ),
    find,
    list,
    el(
      "p",
      "",
      "Running apps are matched by process. Keep each website in a separate window.",
    ),
  );
}
let inspectTimer,
  previewId = 0;
function preview(advice = null) {
  const generation = ++previewId;
  clearTimeout(inspectTimer);
  if (!settings || compact || !monitor()) return;
  const p = profile(),
    d = monitor(),
    single = ["single", "custom"].includes(p.pattern),
    row = p.pattern === "rows";
  for (const id of ["gap", "split"]) {
    const input = $(id);
    input.style.setProperty(
      "--progress",
      (100 * (input.value - input.min)) / (input.max - input.min) + "%",
    );
  }
  $("ratio").textContent =
    p.pattern === "custom"
      ? "Captured"
      : single
        ? "100%"
        : p.split + "% / " + (100 - p.split) + "%";
  $("pixels").textContent = p.gap + " px";
  // Mirror the integer cuts in layout.rs. Leftover pixels go to the last zone.
  const gap = Math.round(p.gap * d.scale);
  const { w: W, h: H } = sizing.area();
  $("size").textContent = W + " × " + H;
  $("size").title =
    "Monitor " +
    d.width +
    " × " +
    d.height +
    " · Work area " +
    d.area.w +
    " × " +
    d.area.h +
    " · Hotbar space " +
    (settings.full_display ? 0 : d.area.h - d.safe_area.h) +
    " px";
  const k = Math.max(
    0.01,
    Math.min(
      ($("stage").clientWidth - 48) / W,
      ($("stage").clientHeight - 48) / H,
    ),
  );
  const w = W * k,
    h = H * k,
    g = gap * k;
  const s = $("screen");
  s.style.width = w + "px";
  s.style.height = h + "px";
  const left = Math.floor(((W - gap) * p.split) / 100);
  const x = left * k,
    y = Math.floor(((H - gap) * p.split) / 100) * k,
    right = w - x - g,
    bottom = h - y - g,
    half = Math.floor((H - gap) / 2) * k,
    middle = Math.floor((W - left - 2 * gap) / 2) * k;
  let cells = {
    single: [[0, 0, w, h]],
    columns: [
      [0, 0, x, h],
      [x + g, 0, right, h],
    ],
    rows: [
      [0, 0, w, y],
      [0, y + g, w, bottom],
    ],
    sidebar: [
      [0, 0, x, h],
      [x + g, 0, right, half],
      [x + g, half + g, right, h - half - g],
    ],
    grid: [
      [0, 0, x, half],
      [x + g, 0, right, half],
      [0, half + g, x, h - half - g],
      [x + g, half + g, right, h - half - g],
    ],
    triple: [
      [0, 0, x, h],
      [x + g, 0, middle, h],
      [x + 2 * g + middle, 0, right - g - middle, h],
    ],
  }[p.pattern];
  let shared = [];
  const notes = [];
  if (p.pattern === "custom") {
    const edge = (n, total) => Math.round((n * total) / 1000000);
    cells = p.frames.map((r) => {
      const a = edge(r.x, W),
        b = edge(r.y, H);
      return [
        a * k,
        b * k,
        (edge(r.x + r.w, W) - a) * k,
        (edge(r.y + r.h, H) - b) * k,
      ];
    });
    notes.push(
      design.active()
        ? "Move zones · Resize corners · Drag apps here to swap"
        : "Custom · Saved positions",
    );
  } else if (Array.isArray(advice)) {
    const [plan, browser] = advice;
    const first = plan.zones[0];
    cells = plan.zones.map((z) => [
      (z.x - first.x) * k,
      (z.y - first.y) * k,
      z.w * k,
      z.h * k,
    ]);
    shared = plan.shared;
    if (browser) notes.push(browser[0].toUpperCase() + browser.slice(1));
    if (p.pattern === "sidebar") notes.push("Three visible windows");
    else if (shared.length)
      notes.push("Auto-fit · Switch shared apps in the hotbar");
    else if (!single && Math.abs(row ? cells[0][3] - y : cells[0][2] - x) > 1)
      notes.push("Split adjusted to fit");
  } else {
    inspectTimer = setTimeout(async () => {
      try {
        const result = await invoke("inspect", { settings });
        if (result && generation === previewId) preview(result);
      } catch (e) {
        if (generation === previewId) $("fit-note").textContent = String(e);
      }
    }, 220);
  }
  $("fit-note").textContent = notes.join(" · ");
  $("zones").replaceChildren(
    ...cells.map(([a, b, c, f], i) => {
      if (shared.includes(i) && i !== shared[0])
        return document.createDocumentFragment();
      const [name, sym] = info(p.apps[i]);
      const z = btn(
        "",
        () => choose(i),
        "zone" + (c < 125 || f < 126 ? " tiny" : ""),
      );
      Object.assign(z.style, {
        left: a + "px",
        top: b + "px",
        width: c + "px",
        height: f + "px",
      });
      const dims = Math.round(c / k) + " × " + Math.round(f / k);
      if (p.pattern === "custom") z.style.zIndex = String(cells.length - i);
      z.title = "Change " + name + " · " + dims;
      z.append(
        el("span", "", num(i)),
        icon(sym),
        el("b", "", name),
        el("small", "", dims),
      );
      if (design.active()) design.zone(z, i);
      if (shared.includes(i)) {
        const panel = el("div", "zone stack");
        panel.style.cssText = z.style.cssText;
        panel.append(el("span", "", "Shared pane"));
        for (const j of shared) {
          const [label, symbol] = info(p.apps[j]);
          panel.append(btn(label, () => choose(j), "stack-choice", symbol));
        }
        panel.append(el("small", "", dims));
        return panel;
      }
      return z;
    }),
  );
  if (design.active()) design.update();
  sizing.paint();
  const grip = $("handle");
  grip.hidden = single || shared.length === cells.length;
  grip.style.left = (row ? w / 2 : cells[0][2] + g / 2) + "px";
  grip.style.top = (row ? cells[0][3] + g / 2 : h / 2) + "px";
  grip.classList.toggle("horizontal", row);
  grip.setAttribute("aria-valuenow", p.split);
  grip.setAttribute("aria-orientation", row ? "vertical" : "horizontal");
}
const grip = $("handle");
grip.onpointerdown = (e) => grip.setPointerCapture(e.pointerId);
grip.onpointermove = (e) => {
  if (!grip.hasPointerCapture(e.pointerId)) return;
  const rect = $("screen").getBoundingClientRect();
  const pos =
    profile().pattern === "rows"
      ? (e.clientY - rect.top) / rect.height
      : (e.clientX - rect.left) / rect.width;
  $("split").value = Math.round(pos * 100);
  $("split").oninput();
};
grip.onkeydown = (e) => {
  if (!e.key.startsWith("Arrow")) return;
  e.preventDefault();
  $("split").value =
    profile().split + (["ArrowRight", "ArrowDown"].includes(e.key) ? 1 : -1);
  $("split").oninput();
};
for (const key of ["split", "gap"])
  $(key).oninput = () => {
    profile()[key] = Number($(key).value);
    change();
    preview();
  };
$("reset").onclick = () => {
  $("split").value = profile().pattern === "triple" ? 33 : 50;
  $("split").oninput();
};
$("full").onchange = () => {
  settings.full_display = !$("full").checked;
  change();
  preview();
};
async function updateStartup(enabled = null) {
  const box = $("startup");
  box.disabled = true;
  try {
    box.checked = await invoke("startup", { enabled });
    if (enabled !== null)
      status(box.checked ? "Startup enabled" : "Startup disabled");
  } catch (e) {
    if (enabled !== null) box.checked = !enabled;
    await issue(e);
  } finally {
    box.disabled = false;
  }
}
$("startup").onchange = () => updateStartup($("startup").checked);
$("launch").onchange = () => {
  settings.launch = $("launch").checked;
  change();
};
new ResizeObserver(() => requestAnimationFrame(preview)).observe($("stage"));
async function save() {
  await invoke("save", { settings });
  dirty = false;
  status("Layout saved");
}
$("save").onclick = save;
async function apply(automatic = false, login = false, batch = null) {
  if (busy) return;
  busy = true;
  $("editor").inert = $("bar").inert = true;
  $("run").disabled = true;
  try {
    monitors = await invoke("displays");
    if (!monitor())
      throw Error("Display disconnected. Refresh the display list.");

    await sizing.verify();
    status("Arranging windows…");
    $("current").textContent = "Applying…";
    const indices = (await invoke("apply", { settings, login, batch })) || [];
    if (!automatic) {
      gameState.paused = false;
      studio.remember();
      settings.last_applied = settings.active;
      await save();
      if (!gameState.active) gameState.lastManual = profile();
    }
    $("undo").hidden = false;
    sharedButtons(indices);
    status(
      indices.length
        ? "Window minimums require a shared pane. Switch apps in the hotbar."
        : "Layout applied",
    );
    $("overlap").hidden = true;
    await mode(true);
    // An obstruction is advisory. Leave the arranged windows and hotbar visible.
    try {
      await invoke("finish_apply");
    } catch (e) {
      let message = "Layout applied. " + String(e);
      try {
        await invoke("report", { message });
      } catch (logError) {
        message += " " + String(logError);
      }
      const warning = $("overlap");
      warning.title = message;
      warning.setAttribute("aria-label", message);
      warning.hidden = false;
      scheduleHide(5000);
      warning.onclick = async () => {
        await mode(false);
        modal(
          "Window visibility",
          el("p", "", message),
          btn(
            "Back to hotbar",
            async () => {
              close();
              await mode(true);
            },
            "secondary",
          ),
        );
      };
      status("Layout applied · See error log for visibility details");
    }
  } finally {
    $("editor").inert = $("bar").inert = false;
    $("current").textContent = studio.caption();
    $("run").disabled = false;
    busy = false;
  }
}
$("apply").onclick = $("run").onclick = () => apply();
async function refresh(login = false, bar = login) {
  monitors = await invoke("displays");
  const previous = settings.display;
  if (login && previous && !monitor()) {
    const same = monitors.find(
      (m) => !m.primary && m.id.split("@")[0] === previous.split("@")[0],
    );
    if (same) settings.display = same.id;
  }
  if (login) {
    for (
      let i = 0;
      i < 45 && (previous ? !monitor() : !monitors.some((m) => !m.primary));
      i++
    ) {
      await new Promise((resolve) => setTimeout(resolve, 1000));
      monitors = await invoke("displays");
      if (previous && !monitor()) {
        const same = monitors.find(
          (m) => !m.primary && m.id.split("@")[0] === previous.split("@")[0],
        );
        if (same) settings.display = same.id;
      }
    }
  }
  if (!monitor())
    settings.display = (monitors.find((m) => !m.primary) || monitors[0]).id;
  $("display").replaceChildren(
    ...monitors.map(
      (m, i) =>
        new Option(
          "Display " + (i + 1) + (m.primary ? " · Primary" : ""),
          m.id,
        ),
    ),
  );
  $("display").value = settings.display;
  await mode(bar);
  render();
  if (previous && previous !== settings.display)
    status("Display changed. Check target.");
  else if (monitors.length === 1) status("Only one display connected");
}
$("display").onchange = async () => {
  settings.display = $("display").value;
  studio.selectDisplay();
  change();
  await mode(false);
  render();
};
$("refresh").onclick = () => refresh();
let phase = "loading settings";
async function pulse() {
  try {
    return await invoke("pulse", { phase });
  } finally {
    setTimeout(() => pulse().catch(() => {}), 4000);
  }
}
async function start() {
  try {
    await window.__TAURI__.event.listen("desktop-action", desktopAction);
    const safe = await pulse();
    settings = await invoke("load");
    studio.initialize();
    const login = Boolean(await invoke("at_login"));
    const target = settings.display;
    if (login) settings.active = settings.last_applied ?? settings.active;
    phase = "detecting displays";
    await refresh(login);
    phase = "checking updates";
    const result = await studio.update(
      !safe && settings.preferences.auto_updates !== false,
    );
    if (result === "Restarting Sideye…") return;
    if (result !== "Up to date.") status(result);
    phase = "restoring layout";
    if (login) {
      await win.show();
      try {
        if (
          settings.preferences.reconnect &&
          monitors.some((m) => !m.primary && studio.link(m) != null)
        ) {
          await studio.restore(monitors);
        } else {
          if (
            !target ||
            target.split("@")[0] !== settings.display.split("@")[0] ||
            monitor().primary
          )
            throw Error(
              "Select a connected secondary display and apply a layout before startup restore.",
            );
          await apply(true, true);
        }
        gameState.lastManual = profile();
      } catch (e) {
        const message = "Startup restore paused. " + String(e);
        const warning = $("overlap");
        warning.hidden = false;
        warning.title = message;
        warning.setAttribute("aria-label", message);
        warning.onclick = () => issue(message);
        gameState.paused =
          !target ||
          target.split("@")[0] !== settings.display.split("@")[0] ||
          monitor().primary;
        await invoke("report", { message });
      }
    }
    integration = (await invoke("integration")) ?? integration;
    if (integration.warnings.length)
      status("Desktop controls unavailable · See Shortcuts");
    await updateStartup();
    await studio.ready(login);
    window.sideyeStarted = true;
    phase = "ready";
    await invoke("pulse", { phase });
    setInterval(checkGame, 4000);
  } catch (e) {
    phase = "error";
    if (!settings) {
      document
        .querySelectorAll(
          "main,nav,#options,#save,#apply,#refresh,#collapse,.display,#startup",
        )
        .forEach((e) => (e.inert = true));
    }
    await issue(e);
  } finally {
    await win.show();
  }
}
function sharedButtons(indices) {
  const panel = $("shared");
  const id = settings.display;
  panel.replaceChildren(
    ...indices.map((i, index) => {
      const [name] = info(profile().apps[i]);
      const button = btn(
        settings.preferences.streaming ? num(i) : name,
        async () => {
          if (busy) return;
          busy = true;
          try {
            await invoke("show_tab", { id, index });
            for (const el of panel.children)
              el.classList.toggle("selected", el === button);
          } finally {
            busy = false;
          }
        },
        index === 0 ? "selected" : "",
      );
      button.title = settings.preferences.streaming
        ? "Switch pane"
        : "Show " + name + " in the shared pane";
      return button;
    }),
  );
}
const gameState = { active: null, restore: null, checking: false, misses: 0 };
const available = () =>
  !busy &&
  !design.active() &&
  !dialog.open &&
  !dirty &&
  settings &&
  monitors.length > 1 &&
  !monitor()?.primary &&
  settings.profiles.some((p) => p.game) &&
  !gameState.paused;
async function checkGame() {
  if (!available() || gameState.checking) return;
  gameState.checking = true;
  try {
    let hit;
    try {
      hit = await invoke("game", { settings });
    } catch (e) {
      gameState.paused = true;
      throw e;
    }
    if (!available()) return;
    const matched = hit == null ? null : settings.profiles[hit];
    if (matched === gameState.active) {
      gameState.misses = 0;
      return;
    }
    // A game can briefly destroy its window during the transition to full screen.
    if (!matched && ++gameState.misses < 2) return;
    gameState.misses = 0;
    let next = matched;
    if (matched) {
      if (!gameState.active)
        gameState.restore = settings.profiles.includes(gameState.lastManual)
          ? gameState.lastManual
          : profile();
    } else {
      next = gameState.restore;
      gameState.restore = null;
    }
    gameState.active = matched;
    if (!next || !settings.profiles.includes(next)) return;
    const previous = settings.active;
    switchProfile(settings.profiles.indexOf(next));
    try {
      await apply(true);
    } catch (err) {
      if (matched) gameState.restore = null;
      switchProfile(previous);
      throw err;
    }
  } finally {
    gameState.checking = false;
  }
}
function setupGame() {
  const p = profile();
  const game = el("input");
  game.type = "text";
  game.placeholder = "Game process, e.g. deadlock.exe";
  game.value = p.game || "";
  game.maxLength = 180;
  game.id = "game";
  const pick = el("select", "field");
  pick.setAttribute("aria-label", "Running games");
  pick.append(new Option("Pick a running window…", ""));
  pick.onchange = () => {
    if (pick.value) game.value = pick.value;
  };
  const load = btn(
    "Find running apps",
    async () => {
      load.disabled = true;
      try {
        const names = await invoke("running");
        pick.replaceChildren(
          new Option("Pick a running window…", ""),
          ...names.map((n) => new Option(n, n)),
        );
        pick.hidden = false;
      } finally {
        load.disabled = false;
      }
    },
    "secondary",
    "app-window",
  );
  pick.hidden = true;
  const clear = btn(
    "Unlink",
    () => {
      game.value = "";
      pick.value = "";
      game.focus();
    },
    "secondary",
  );
  const browser = el("select", "field");
  browser.id = "browser";
  browser.setAttribute("aria-label", "YouTube browser");
  for (const [id, title] of Object.entries({
    auto: "Auto · Prefer a running browser",
    firefox: "Firefox",
    chrome: "Chrome / Chromium",
    edge: "Edge",
    brave: "Brave",
  }))
    browser.append(new Option(title, id));
  browser.value = settings.browser || "auto";
  const error = el("p", "inline-error");
  const confirm = btn(
    "Save settings",
    async () => {
      const name = game.value.trim();
      const norm = (n) => n.toLowerCase().replace(/\.exe$/, "");
      if (name && (!norm(name) || /[\\/]/.test(name))) {
        error.textContent = "Enter the process name without its path.";
        return;
      }
      if (
        name &&
        settings.profiles.some(
          (other) =>
            other !== p && other.game && norm(other.game) === norm(name),
        )
      ) {
        error.textContent = "This game is already linked to another layout.";
        return;
      }
      const changed = p.game !== name;
      gameState.paused = false;
      p.game = name || null;
      settings.browser = browser.value;
      change();
      await save();
      if (changed) {
        gameState.active = null;
        gameState.restore = null;
        gameState.misses = 0;
      }
      close();
      render();
      status(p.game ? "Linked to " + p.game : "Settings saved");
    },
    "primary",
    "check",
  );
  modal(
    "Game & browser settings",
    el("h3", "", "Game for " + p.name),
    el(
      "p",
      "",
      "Link a game to apply this layout when its window opens. Sideye restores the previous layout when it closes. Manual changes last until the game exits.",
    ),
    game,
    actions(load, clear),
    pick,
    el("h3", "", "YouTube browser · All layouts"),
    browser,
    el(
      "p",
      "",
      "Keep YouTube or YouTube Music visible in its own browser window. Moving a window moves all its tabs.",
    ),
    error,
    actions(confirm),
  );
}
$("options").onclick = setupGame;

studio.init();
design.init();
start();
