"use strict";
const studio = (() => {
  const prefs = () => settings.preferences;
  const themes = {
    lime: "Pitch · Lime",
    ice: "Midnight · Ice",
    rose: "Plum · Rose",
    amber: "Graphite · Amber",
    mint: "Forest · Mint",
    iris: "Dusk · Iris",
    cherry: "Carbon · Cherry",
    ocean: "Deep sea · Aqua",
    sunset: "Aubergine · Coral",
  };
  const positions = {
    left: "Top left",
    center: "Top center",
    right: "Top right",
  };
  const games = [
    ["Deadlock", "deadlock.exe", "statlocker"],
    ["League of Legends", "League of Legends.exe", "opgg"],
    ["Valorant", "VALORANT-Win64-Shipping.exe", "opgg"],
    ["Teamfight Tactics", "League of Legends.exe", "opgg"],
    ["Counter-Strike 2", "cs2.exe", "discord"],
    ["Apex Legends", "r5apex.exe", "discord"],
    ["Dota 2", "dota2.exe", "discord"],
  ];
  const normalize = (n) => n.toLowerCase().replace(/\.exe$/, "");
  const idKey = (id) => id.replace(/@-?\d+,-?\d+$/, "");
  const preset = (name, pattern, apps, split = 50) => ({
    name,
    pattern,
    apps,
    split,
    gap: 0,
    frames: [],
    game: null,
  });
  const collection = [
    preset("Watch party", "sidebar", ["youtube", "discord", "music"], 60),
    preset("Match desk", "sidebar", ["twitch", "opgg", "spotify"], 55),
    preset("Deadlock duo", "columns", ["statlocker", "vesktop"], 60),
    preset("Focus", "rows", ["youtube", "spotify"], 70),
    preset("Four corners", "grid", [
      "youtube",
      "vesktop",
      "music",
      "statlocker",
    ]),
  ];
  let known = [],
    checking = false,
    updating = false,
    updateMessage = "",
    pending = [],
    suggested = "",
    tempGallery = [];
  function list(label, values, value) {
    const s = el("select", "field");
    s.setAttribute("aria-label", label);
    for (const [id, text] of Object.entries(values))
      s.add(new Option(text, id));
    s.value = value;
    return s;
  }
  function check(text, value) {
    const l = el("label", "launch");
    const input = el("input");
    input.type = "checkbox";
    input.checked = !!value;
    l.append(input, document.createTextNode(text));
    return l;
  }
  function style(p) {
    document.documentElement.dataset.theme = p.theme;
    document.body.classList.toggle("smallbar", p.compact_bar);
    document.body.classList.toggle("stream", p.streaming);
  }
  function caption() {
    return prefs().streaming
      ? "Layout " + num(settings.active)
      : profile().name;
  }
  function initialize() {
    settings.preferences = {
      bindings: {},
      theme: "lime",
      position: "center",
      ...settings.preferences,
    };
    const p = prefs();
    if (!Object.hasOwn(themes, p.theme)) p.theme = "lime";
    if (!Object.hasOwn(positions, p.position)) p.position = "center";
    style(p);
  }
  async function protect(on) {
    try {
      await invoke("privacy", { enabled: on });
    } catch (e) {
      status("Capture protection unavailable");
      await invoke("report", {
        message: "Capture protection unavailable: " + e,
      });
    }
  }
  function remove(i) {
    for (const [key, index] of Object.entries(prefs().bindings)) {
      if (index === i) delete prefs().bindings[key];
      else if (index > i) prefs().bindings[key]--;
    }
  }
  function link(m) {
    return prefs().bindings[idKey(m.id)];
  }
  function remember() {
    const m = monitor();
    if (m && !m.primary) prefs().bindings[idKey(m.id)] = settings.active;
  }
  function selectDisplay() {
    const i = link(monitor());
    if (i != null) settings.active = i;
    gameState.active = null;
    gameState.lastManual = null;
    gameState.restore = null;
    gameState.paused = false;
  }
  function describe(p) {
    return p.apps.map((t) => info(t)[0]).join(" · ");
  }
  function add(p, linked = false) {
    if (settings.profiles.length >= 12)
      throw Error("Delete a layout before adding another.");
    p = structuredClone(p);
    const base = p.name;
    for (let n = 2; settings.profiles.some((x) => x.name === p.name); n++)
      p.name = base.slice(0, 26) + " " + n;
    if (!linked) p.game = null;
    settings.active = settings.profiles.push(p) - 1;
    close();
    render();
    change();
    status("Review this layout, then save or apply.");
  }
  function card(p) {
    const b = btn("", () => add(p), "preset");
    const text = el("div");
    text.append(el("b", "", p.name), el("small", "", describe(p)));
    b.append(diagram(p.pattern), text, icon("plus"));
    return b;
  }
  async function gallery() {
    const files = el("input");
    files.type = "file";
    files.accept = ".json";
    files.multiple = true;
    files.hidden = true;
    const msg = el("p", "inline-error");
    const grid = el("div", "preset-grid");
    function draw() {
      grid.replaceChildren(...tempGallery.map(card), ...collection.map(card));
    }
    draw();
    files.onchange = async () => {
      const imported = [];
      try {
        if (files.files.length > 24)
          throw Error("Choose up to 24 presets at once.");
        for (const file of files.files) {
          if (file.size > 65536) throw Error(file.name + " exceeds 64 KB.");
          imported.push(
            await invoke("parse_layout", { text: await file.text() }),
          );
        }
        tempGallery = imported;
        draw();
        msg.textContent = "Imported for review. Click a preset to add a copy.";
      } catch (e) {
        msg.textContent = String(e);
      }
    };
    const community = btn(
      "Browse GitHub",
      async () => {
        community.disabled = true;
        msg.textContent = "Loading public community presets…";
        try {
          const presets = await invoke("community");
          tempGallery = presets;
          draw();
          msg.textContent = presets.length
            ? presets.length +
              " community presets loaded. Review before applying."
            : "No shared presets yet. The starter collection is below.";
        } catch (e) {
          msg.textContent = String(e);
        } finally {
          community.disabled = false;
        }
      },
      "secondary",
    );
    const exportButton = btn(
      "Export current",
      async () => {
        if (await invoke("export_layout", { layout: profile() }))
          msg.textContent = "Preset exported.";
      },
      "secondary",
      "arrow-right",
    );
    modal(
      "Community gallery",
      el(
        "p",
        "",
        "Load local presets or browse public GitHub submissions tagged sideye-layout. Click to review a copy before applying.",
      ),
      actions(
        btn("Import presets", () => files.click(), "primary", "plus"),
        community,
        exportButton,
      ),
      files,
      msg,
      grid,
      el(
        "p",
        "",
        "Exports include app names and positions. Paths, game rules and monitor IDs stay local. Imported cards stay here for this session.",
      ),
    );
  }
  function bindPicker(m, i) {
    const names = { "-1": "No assigned layout" };
    settings.profiles.forEach((p, id) => (names[id] = p.name));
    const picker = list(
      "Display " + (i + 1) + " layout",
      names,
      String(link(m) ?? -1),
    );
    return [
      el("h3", "", "Display " + (i + 1) + " · " + m.width + " × " + m.height),
      picker,
    ];
  }
  async function displaysPanel() {
    const pickers = [];
    monitors.forEach((m, i) => {
      if (!m.primary) {
        const [h, s] = bindPicker(m, i);
        pickers.push([m, h, s]);
      }
    });
    const auto = check(
      "Restore on reconnect and at sign-in",
      prefs().reconnect,
    );
    const commit = async () => {
      const bindings = { ...prefs().bindings },
        used = new Set();
      for (const [m, , s] of pickers) {
        const key = idKey(m.id),
          i = Number(s.value);
        if (i < 0) {
          delete bindings[key];
          continue;
        }
        for (const a of settings.profiles[i].apps) {
          const name = JSON.stringify(a);
          if (used.has(name))
            throw Error("Assign each app to only one display.");
          used.add(name);
        }
        bindings[key] = i;
      }
      prefs().bindings = bindings;
      prefs().reconnect = auto.firstChild.checked;
      await save();
      close();
      status("Display assignments saved");
    };
    return [
      el(
        "p",
        "",
        "Assign one layout per secondary monitor. Applying a layout also remembers it for that display. Use distinct apps across displays.",
      ),
      ...pickers.flatMap(([, h, s]) => [h, s]),
      auto,
      actions(
        btn("Save displays", commit, "primary"),
        btn(
          "Apply all",
          async () => {
            await commit();
            await restore(monitors);
          },
          "secondary",
        ),
      ),
    ];
  }
  let batchId = 0;
  async function restore(list) {
    const batch = ++batchId;
    const original = settings.display,
      active = settings.active;
    const targets = list.filter((m) => !m.primary && link(m) != null);
    if (!targets.length) {
      status("No assigned secondary displays");
      return;
    }
    // Leave the user's current monitor as the hotbar target when possible.
    targets.sort(
      (a, b) => Number(a.id === original) - Number(b.id === original),
    );
    const failures = [];
    for (const m of targets) {
      settings.display = m.id;
      settings.active = link(m);
      render();
      try {
        await apply(true, true, batch);
      } catch (e) {
        failures.push(profile().name + " · " + String(e));
      }
    }
    if (failures.length) {
      if (monitors.some((m) => m.id === original)) {
        settings.display = original;
        settings.active = active;
        render();
      }
      throw Error(failures.join("\n"));
    }
  }
  function appearance() {
    const p = prefs();
    const theme = list("Theme", themes, p.theme),
      position = list("Hotbar position", positions, p.position);
    const taskbar = check(
      "Hide Windows taskbar on the secondary display",
      p.hide_taskbar,
    );
    const small = check("Compact hotbar", p.compact_bar),
      stream = check("Streaming mode", p.streaming);
    return [
      el("h3", "", "Theme"),
      theme,
      el("h3", "", "Hotbar position"),
      position,
      small,
      ...(integration.windows
        ? [
            taskbar,
            el(
              "p",
              "",
              "Applies with your layout. Undo, Close to tray or Quit restores the Windows taskbar.",
            ),
          ]
        : []),
      stream,
      el(
        "p",
        "",
        "Streaming mode masks hotbar labels, prevents missing apps from launching and requests capture protection for Sideye. Other windows are still visible to your recording software.",
      ),
      btn(
        "Save appearance",
        async () => {
          Object.assign(p, {
            theme: theme.value,
            position: position.value,
            compact_bar: small.firstChild.checked,
            hide_taskbar:
              (integration.windows && taskbar.firstChild.checked) || false,
            streaming: stream.firstChild.checked,
          });
          if (!p.hide_taskbar && integration.windows)
            await invoke("restore_taskbars");
          await save();
          style(p);
          await protect(p.streaming);
          render();
          close();
        },
        "primary",
      ),
    ];
  }
  async function launchPanel() {
    const paths = await invoke("launchers");
    return [
      el(
        "p",
        "",
        "Choose a trusted program. To assign it to a zone, click an app in the editor and choose the saved program. Launch missing apps must be enabled.",
      ),
      btn(
        "Choose executable",
        async () => {
          if (await invoke("pick_launcher")) await panel("Launchers");
        },
        "primary",
        "plus",
      ),
      ...Object.entries(paths).map(([name, path]) => {
        const r = el("div", "launcher");
        r.append(
          el("p", "", path),
          btn(
            "Remove",
            async () => {
              await invoke("forget_launcher", { name });
              await panel("Launchers");
            },
            "secondary",
          ),
        );
        return r;
      }),
    ];
  }
  async function suggest() {
    const names = (await invoke("running")).map(normalize);
    return games.find(([, n]) => names.includes(normalize(n)));
  }
  function recommend(g) {
    const [title, process, app] = g;
    return btn(
      "",
      () => {
        const existing = settings.profiles.findIndex(
          (p) => p.game && normalize(p.game) === normalize(process),
        );
        if (existing >= 0) {
          close();
          switchProfile(existing);
          return;
        }
        const p = preset(title, "sidebar", ["youtube", app, "spotify"], 55);
        p.game = process;
        add(p, true);
        gameState.paused = false;
      },
      "preset",
    );
  }
  async function companions() {
    const running = await suggest();
    const grid = el("div", "preset-grid");
    for (const g of games) {
      const b = recommend(g);
      const text = el("div");
      text.append(
        el("b", "", g[0] + (running === g ? " · Running" : "")),
        el("small", "", info(g[2])[0] + " · YouTube · Spotify"),
      );
      b.append(icon(info(g[2])[1]), text, icon("plus"));
      grid.append(b);
    }
    return [
      el(
        "p",
        "",
        "Detected games appear here. Pick a companion setup and save it for automatic switching. League and TFT share a process. Existing links open their layout.",
      ),
      grid,
    ];
  }
  async function update(installNow) {
    if (updating) return "An update check is already running.";
    updating = true;
    try {
      const tag = await invoke("check_update");
      updateMessage = !tag
        ? "Up to date."
        : installNow
          ? await upgrade.install(tag)
          : tag + " available. Choose Install update to continue.";
      return updateMessage;
    } catch (e) {
      updateMessage = String(e);
      await invoke("report", { message: updateMessage });
      return updateMessage;
    } finally {
      updating = false;
    }
  }
  function updates() {
    const auto = check(
      "Install signed stable updates automatically",
      prefs().auto_updates !== false,
    );
    const msg = el("p", "", updateMessage);
    return [
      el("h3", "", `Sideye ${integration.version || ""}`.trim()),
      el(
        "p",
        "",
        "Sideye checks GitHub on launch. Automatic installation also checks every 15 minutes. Background updates activate on your next launch. Only verified stable releases are installed.",
      ),
      auto,
      actions(
        btn(
          "Check now",
          async () => {
            msg.textContent = "Checking…";
            msg.textContent = await update(false);
          },
          "secondary",
        ),
        btn(
          "Install update",
          async () => {
            msg.textContent = "Checking…";
            msg.textContent = await update(true);
          },
          "secondary",
        ),
      ),
      msg,
      btn(
        "Save preference",
        async () => {
          prefs().auto_updates = auto.firstChild.checked;
          await save();
          close();
        },
        "primary",
      ),
    ];
  }
  const sections = {
    Displays: displaysPanel,
    Appearance: appearance,
    Launchers: launchPanel,
    Games: companions,
    Updates: updates,
  };
  let generation = 0;
  async function panel(name = "Displays") {
    const id = ++generation;
    const nav = el("div", "studio-nav");
    for (const key of Object.keys(sections))
      nav.append(btn(key, () => panel(key), key === name ? "chosen" : ""));
    modal("Sideye settings", nav, el("p", "", "Loading…"));
    const children = await sections[name]();
    if (id === generation && dialog.open && nav.isConnected)
      content.replaceChildren(nav, ...children);
  }
  const signature = (m) =>
    [m.id, m.primary, m.width, m.height, m.area.w, m.area.h, m.scale].join(":");
  async function poll() {
    if (
      checking ||
      busy ||
      gameState.checking ||
      dialog.open ||
      design.active() ||
      dirty
    )
      return;
    checking = true;
    try {
      const next = await invoke("displays");
      if (busy || dialog.open || design.active() || dirty) return;
      const diff = next.filter((m) => !known.includes(signature(m)));
      if (diff.length || known.length !== next.length) {
        known = next.map(signature);
        pending.push(
          ...diff.filter((m) => !m.primary && link(m) != null).map((m) => m.id),
        );
        const previous = settings.display;
        await refresh(false, compact);
        if (!next.some((m) => m.id === previous)) {
          gameState.paused = true;
          status("Display disconnected · Waiting for reconnect");
        }
      }
      if (pending.length && prefs().reconnect) {
        const matches = next.filter((m) => pending.includes(m.id));
        pending = [];
        if (matches.length) {
          gameState.paused = false;
          await restore(matches);
        }
      }
      if (!compact && !dirty && !busy && !gameState.active) {
        const g = await suggest();
        if (
          g &&
          g[0] !== suggested &&
          !settings.profiles.some(
            (p) => p.game && normalize(p.game) === normalize(g[1]),
          )
        ) {
          suggested = g[0];
          status(g[0] + " detected · Settings → Games");
        }
      }
    } finally {
      checking = false;
    }
  }
  async function ready(login) {
    known = monitors.map(signature);
    if (prefs().streaming) await protect(true);

    setInterval(
      () =>
        poll().catch((e) => {
          status(String(e));
          invoke("report", { message: String(e) });
        }),
      5000,
    );
  }
  function init() {
    $("studio").onclick = () => panel();
    $("library").onclick = gallery;
  }
  return {
    initialize,
    update,
    caption,
    remember,
    selectDisplay,
    remove,
    restore,
    init,
    ready,
    poll,
    link,
  };
})();
