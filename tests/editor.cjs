const { chromium } = require("playwright"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    channel: process.env.BROWSER_CHANNEL,
    headless: true,
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 1040, height: 706 },
    });
    page.on("pageerror", console.error);
    page.on("console", (m) => console.log(m.text()));
    await page.addInitScript(() => {
      window.setInterval = (fn, delay) => {
        if (delay === 5000) {
          window.poll = fn;
          return;
        }
        window.tick = fn;
      };
      window.__TAURI__ = {
        event: {
          listen: async (channel, fn) => {
            if (channel === "update-stage") {
              window.stage = fn;
              return () => {};
            }
            window.action = (payload) => fn({ payload });
          },
        },
        core: {
          invoke: async (name, args) => {
            if (name === "app_limits")
              return args.apps.map((app) =>
                app.process === "spotifast.exe"
                  ? { w: 762, h: 552, measured: true }
                  : app === "vesktop"
                    ? { w: 80, h: 60, measured: true }
                    : null,
              );
            if (name === "quit_app") window.quit = true;
            if (name === "privacy") window.protectedBar = args.enabled;
            if (name === "community") return [];
            if (name === "pulse") return location.search.includes("safe");
            if (name === "check_update") {
              window.checked = true;
              return location.search.includes("upgrade") ? "v1.0.3" : null;
            }
            if (name === "install_update") {
              window.started = performance.now();
              window.stage({ payload: "verify" });
              window.stage({ payload: "install" });
              if (location.search.includes("bad"))
                throw Error("Invalid signature");
              return;
            }
            if (name === "restart_updated")
              window.elapsed = performance.now() - window.started;
            if (name === "launchers")
              return { "Radio.exe": "C:/Apps/Radio.exe" };
            if (name === "pick_launcher") return "Radio.exe";
            if (name === "export_layout") {
              window.exported = args.layout;
              return true;
            }
            if (name === "parse_layout") return JSON.parse(args.text).layout;
            if (name === "open_feedback") {
              if (window.feedbackBlocked)
                throw Error("Could not open your browser");
              window.feedbackDraft = { args: args ?? null };
              return;
            }
            if (name === "integration")
              return {
                tray: true,
                windows: true,
                warnings: [],
                version: "1.0.2",
              };
            if (name === "undo_arrangement") window.undone = true;
            const login = location.search.includes("login");
            if (name === "at_login") return login;
            if (name === "snapshot")
              return {
                name: "Custom",
                pattern: "custom",
                apps: ["vesktop", "spotify"],
                split: 50,
                gap: 0,
                frames: [
                  { x: 0, y: 0, w: 600000, h: 1000000 },
                  { x: 600000, y: 0, w: 400000, h: 500000 },
                ],
              };
            if (name === "load")
              return {
                profiles: [
                  {
                    name: "Chat + music",
                    pattern: "columns",
                    split: 50,
                    gap: 0,
                    apps: ["vesktop", "spotify"],
                  },
                  {
                    name: "Game night",
                    pattern: "sidebar",
                    split: 50,
                    gap: 0,
                    apps: ["youtube", "vesktop", { process: "spotifast.exe" }],
                  },
                  {
                    name: "Stats",
                    pattern: "columns",
                    split: 50,
                    gap: 0,
                    apps: ["opgg", "statlocker"],
                  },
                ],
                active: 0,
                display: login ? "1" : null,
                last_applied: login ? 2 : null,
                launch: true,
                full_display: true,
              };
            if (name === "displays")
              return (window.screens || [true, false]).map((primary, i) => ({
                primary,
                id: String(i),
                width: 1920,
                height: 1080,
                bounds: { x: 2560, y: 365, w: 1920, h: 1080 },
                scale: 1,
                area: { w: 1920, h: 1032 },
                bar_area: { x: 2560, y: 415, w: 1920, h: 1030 },
                safe_area: { x: 2560, y: 415, w: 1920, h: 982 },
              }));
            if (name === "startup") {
              if (args.enabled !== null) {
                if (window.denyStartup)
                  throw Error("Could not update launch at startup");
                window.enabled = args.enabled;
              }
              return window.enabled ?? false;
            }
            if (name === "running")
              return ["MusicBee.exe", "My player", "deadlock.exe"];
            if (name === "logs") return ["errors.log", ""];
            if (name === "report") window.reported = args.message;
            if (name === "apply" && window.fail)
              throw Error("No separate window for Spotify");
            if (name === "resize") {
              if (login && !args.bar) throw Error("Editor flashed at login");
              window.isBar = args.bar;
              window.peeking = args.peek;
            }
            if (name === "finish_apply") {
              if (!window.isBar)
                throw Error("Window check ran before collapse");
              if (window.blocked)
                throw Error("explorer.exe still covers part of vesktop.exe.");
            }
            if (name === "game") return window.gameIndex ?? null;
            if (name === "show_tab") window.shown = args.index;
            if (name === "inspect" && args.settings.active === 1)
              return [
                {
                  zones: [
                    { x: 0, y: 0, w: 960, h: 1080 },
                    { x: 960, y: 0, w: 960, h: 540 },
                    { x: 960, y: 540, w: 960, h: 540 },
                  ],
                  shared: [],
                },
                "firefox",
              ];
            if (name === "apply") {
              if (login && (!args.login || !window.isBar))
                throw Error("Expected hotbar before login restore");
              if (location.search.includes("failure"))
                throw Error("Player unavailable");
              (window.batches ??= []).push(args.batch);
              (window.moves ??= []).push([
                args.settings.display,
                args.settings.active,
              ]);
              window.applied = args.settings.active;
              return [];
            }
            if (name === "save") window.saved = args.settings;
          },
        },
        window: {
          getCurrentWindow: () => ({
            hide: () => (window.hiddenToTray = true),
            show: () => {},
            close() {
              window.closeRequested = true;
            },
          }),
        },
      };
    });
    page.setDefaultTimeout(3000);
    await page.route("http://sideye.test/**", (route) =>
      route.fulfill({
        path: require("path").resolve(
          __dirname,
          "../ui/" + new URL(route.request().url()).pathname,
        ),
      }),
    );
    await page.goto("http://sideye.test/index.html");
    await page.waitForSelector(".zone", { timeout: 5000 });
    await page.evaluate(() => document.fonts.ready);
    const shot = (path) =>
      process.env.SCREENSHOTS
        ? page.screenshot({
            path: require("path").join(process.env.SCREENSHOTS, path + ".png"),
          })
        : null;
    await shot("editor");
    assert.equal(await page.evaluate(() => window.enabled), undefined);
    await page.click("#startup");
    assert.equal(await page.evaluate(() => window.enabled), true);
    await page.click("#startup");
    assert.equal(await page.evaluate(() => window.enabled), false);
    assert.equal(await page.innerText("#size"), "1920 × 1080");
    assert.deepEqual(await page.locator(".zone small").allTextContents(), [
      "960 × 1080",
      "960 × 1080",
    ]);
    await page.click("#full");
    assert.equal(await page.innerText("#size"), "1920 × 982");
    assert.equal(await page.isChecked("#full"), true);
    await shot("reserved");
    assert.deepEqual(await page.locator(".zone small").allTextContents(), [
      "960 × 982",
      "960 × 982",
    ]);
    await page.click("#full");
    assert.equal(await page.inputValue("#display"), "1");
    await page.click("#handle");
    await page.keyboard.press("ArrowRight");
    assert.equal(await page.inputValue("#split"), "51");
    await page.click("#reset");
    await page.click("#swap");
    await page.click("#apps .app");
    await page.click("text=Choose a running app");
    await shot("choose");
    await page.click("text=MusicBee");
    await page.click("#add");
    await page.fill("input[type=text]", "Custom");
    await page.keyboard.press("Enter");
    for (const [name, count] of Object.entries({
      Single: 1,
      Sidebar: 3,
      Rows: 2,
      Thirds: 3,
      Columns: 2,
      Grid: 4,
    })) {
      await page.getByText(name, { exact: true }).click();
      assert.equal(await page.locator(".zone").count(), count);
    }
    await page.click("text=Grid");
    await shot("grid");
    await page.click("#apply");
    await page.waitForSelector("#bar");
    assert.equal(
      await page.evaluate(() => saved.profiles[3].apps[0].process),
      "MusicBee.exe",
    );
    await page.setViewportSize({ width: 388, height: 48 });
    await shot("bar");
    await page.evaluate(() => {
      document
        .getElementById("bar")
        .dispatchEvent(new PointerEvent("pointerleave"));
    });
    await page.mouse.move(-30, -30);
    await page.waitForFunction(() => window.peeking);
    await page.setViewportSize({ width: 84, height: 8 });
    await page.mouse.move(42, 4);
    await page.waitForFunction(() => !window.peeking);
    await page.setViewportSize({ width: 388, height: 48 });
    await page.click("#next");
    await page.click("#edit");
    await page.setViewportSize({ width: 1040, height: 706 });
    await page.click("#log");
    await page.click("#dismiss");
    await page.getByRole("button", { name: "Feedback" }).click();
    assert.deepEqual(await page.evaluate(() => window.feedbackDraft), {
      args: null,
    });
    assert.equal(await page.evaluate(() => window.reported), undefined);
    await page.evaluate(() => {
      window.feedbackBlocked = true;
    });
    await page.click("#feedback");
    await page.waitForSelector(
      "#dialog:has-text('Could not open your browser')",
    );
    await page.click("#dismiss");
    await page.getByText("Game night", { exact: true }).first().click();
    await page.waitForSelector("#fit-note:has-text('Firefox')");
    const [left, top, bottom] = await page
      .locator(".zone")
      .evaluateAll((zones) =>
        zones.map((z) => z.getBoundingClientRect().toJSON()),
      );
    assert.equal(await page.locator(".zone").count(), 3);
    assert.equal(left.width, top.width);
    assert.ok(
      Math.abs(left.right - top.left) < 1 &&
        Math.abs(top.bottom - bottom.top) < 1,
    );
    assert.equal(top.left, bottom.left);
    assert.equal(top.top, left.top);
    assert.ok(Math.abs(bottom.bottom - left.bottom) < 1);
    assert.equal(await page.locator(".stack-choice").count(), 0);
    await shot("fit");
    await page.click("#options");
    await page.fill("#game", "deadlock.exe");
    await page.selectOption("#browser", "firefox");
    await shot("game");
    await page.click("text=Save settings");
    await page.waitForSelector("#dialog", { state: "hidden" });
    assert.equal(await page.evaluate(() => saved.browser), "firefox");
    await page.getByText("Stats", { exact: true }).first().click();
    await page.evaluate(async () => {
      window.gameIndex = 1;
      await window.tick();
    });
    assert.equal(await page.evaluate(() => window.applied), 1);
    await page.setViewportSize({ width: 388, height: 48 });
    assert.equal(await page.locator("#shared button").count(), 0);
    await page.click("#next");
    await page.click("#run");
    await page.evaluate(() => window.tick());
    assert.equal(await page.evaluate(() => window.applied), 2);
    await page.evaluate(async () => {
      window.gameIndex = null;
      await window.tick();
      await window.tick();
    });
    assert.equal(await page.evaluate(() => window.applied), 3);
    await page.click("#edit");
    await page.setViewportSize({ width: 1040, height: 706 });
    await page.evaluate(() => {
      window.blocked = true;
    });
    await page.click("#apply");
    await page.waitForSelector("#overlap:visible");
    assert.equal(await page.locator("dialog[open]").count(), 0);
    assert.match(
      await page.evaluate(() => window.reported),
      /explorer.exe.*vesktop.exe/,
    );
    await page.click("#overlap");
    await page.waitForSelector("dialog[open]");
    await page.click("text=Back to hotbar");
    await page.evaluate(() => {
      window.blocked = false;
    });
    await page.click("#run");
    await page.waitForSelector("#overlap", { state: "hidden" });
    await page.click("#edit");
    await page.evaluate(() => (window.fail = true));
    await page.click("#apply");
    await page.waitForSelector("dialog[open]");
    assert.match(
      await page.evaluate(() => window.reported),
      /No separate window for Spotify/,
    );
    await page.click("#dismiss");
    await page.evaluate(() => {
      window.denyStartup = true;
    });
    await page.click("#startup");
    await page.waitForSelector("dialog[open]");
    assert.equal(await page.isChecked("#startup"), false);
    assert.match(await page.evaluate(() => window.reported), /startup/);

    await page.click("#dismiss");
    await page.click("#capture");
    await shot("custom");
    await page.locator(".capture-list input").last().uncheck();
    await page.click("text=Save Custom");
    assert.equal(await page.locator(".zone").count(), 1);
    assert.equal(await page.innerText(".zone small"), "1152 × 1080");
    assert.equal(
      await page.evaluate(() => saved.profiles.at(-1).pattern),
      "custom",
    );
    assert.equal(await page.evaluate(() => saved.last_applied), 3);
    await page.evaluate(() => (window.fail = false));
    await page.click("#apply");
    await page.waitForFunction(() => window.applied === 4);
    assert.equal(await page.evaluate(() => saved.last_applied), 4);
    await page.goto("http://sideye.test/index.html?login");
    await page.waitForFunction(() => window.applied === 2);
    assert.equal(await page.isVisible("#editor"), false);
    await page.goto("http://sideye.test/index.html?login-failure");
    await page.waitForSelector("#overlap:visible");
    assert.equal(await page.isVisible("#editor"), false);
    assert.match(
      await page.evaluate(() => window.reported),
      /Player unavailable/,
    );

    await page.goto("http://sideye.test/index.html");
    await page.waitForSelector(".zone");
    await page.click("#editor .quit");
    assert.equal(await page.evaluate(() => window.closeRequested), true);
    assert.equal(await page.evaluate(() => window.quit), undefined);
    await page.click("#min");
    assert.equal(await page.evaluate(() => window.hiddenToTray), true);
    await page.evaluate(() => window.action("next"));
    assert.equal(await page.evaluate(() => window.applied), 1);
    await page.evaluate(() => window.action("undo"));
    assert.equal(await page.evaluate(() => window.undone), true);
    await page.evaluate(() => window.action("editor"));
    await page.click("#design");
    await page.waitForSelector("#fitSizes:visible");
    const listBox = await page.locator("#apps").boundingBox(),
      addBox = await page.locator("#addZone").boundingBox();
    assert.ok(addBox.y >= listBox.y + listBox.height - 1 && addBox.width > 250);
    await shot("add-app");
    await page.click("#fitSizes");
    await page.waitForSelector("#fitSizes", { state: "hidden" });
    assert.equal(
      await page.locator(".zone small").last().innerText(),
      "960 × 552",
    );
    assert.equal(
      await page.locator(".zone small").nth(1).innerText(),
      "960 × 528",
    );
    await page.click("#addZone");
    assert.equal(await page.locator(".zone").count(), 4);
    await page.click("#backStep");
    assert.equal(await page.locator(".zone").count(), 3);
    await page.click("#discardDesign");
    await page.click("#design");
    const drag = async (loc, dx, dy) => {
      const r = await loc.boundingBox();
      await page.mouse.move(r.x + r.width / 2, r.y + r.height / 2);
      await page.mouse.down();
      await page.mouse.move(r.x + r.width / 2 + dx, r.y + r.height / 2 + dy, {
        steps: 8,
      });
      await page.mouse.up();
    };
    const first = page.locator(".zone").first();
    await drag(first.locator(".se"), -60, -60);
    await drag(first, 25, 25);
    assert.ok((await first.boundingBox()).x > left.x + 10);
    await page
      .locator("#apps .app")
      .first()
      .dragTo(page.locator(".zone").nth(1));
    assert.equal(await first.locator("b").innerText(), "Vesktop");
    await shot("designer");
    await page.click("#finishDesign");
    await page.click("#save");
    const custom = await page.evaluate(() => saved.profiles[1]);
    assert.equal(custom.pattern, "custom");
    assert.ok(
      custom.frames[0].x > 0 &&
        custom.frames[0].w < 450000 &&
        custom.frames[0].h < 900000 &&
        custom.frames[0].y > 0,
    );
    assert.equal(custom.apps[0], "vesktop");
    await page.goto("http://sideye.test/index.html");
    await page.waitForSelector(".zone");
    await page.click("#studio");
    await page.click("text=Appearance");
    assert.equal(await page.locator('[aria-label="Theme"] option').count(), 9);
    await page.check("text=Hide Windows taskbar");
    await page.selectOption('[aria-label="Theme"]', "ice");
    await page.selectOption('[aria-label="Hotbar position"]', "right");
    await page.check("text=Compact hotbar");
    await page.check("text=Streaming mode");
    await page.click("text=Save appearance");
    await page.waitForFunction(() => window.protectedBar === true);
    await page.click("#full");
    assert.equal(await page.innerText("#size"), "1920 × 1030");
    await page.click("#save");
    assert.equal(await page.getAttribute("html", "data-theme"), "ice");
    await page.click("#studio");
    await page.click("text=Launchers");
    await page.waitForSelector("text=Radio.exe");
    await page.click("text=Games");
    await page.waitForSelector("text=Deadlock · Running");
    await shot("companions");
    await page.click("text=Updates");
    await page.waitForSelector("#dialog:has-text('Sideye 1.0.2')");
    await page.click("text=Check now");
    await page.waitForSelector("text=Up to date.");
    await page.click("#dismiss");
    await page.click("#library");
    await page.click("text=Browse GitHub");
    await page.waitForSelector("text=No shared presets yet");
    await shot("gallery");
    await page.click("text=Export current");
    await page.waitForFunction(() => window.exported);
    const json = await page.evaluate(() =>
      JSON.stringify({
        sideye: 1,
        layout: { ...window.exported, name: "Imported" },
      }),
    );
    await page.locator("input[type=file]").setInputFiles({
      name: "share.json",
      mimeType: "application/json",
      buffer: Buffer.from(json),
    });
    await page.click(".preset:has-text('Imported')");
    assert.equal(
      await page.innerText("#tabs .active button:first-child"),
      "Imported",
    );
    await page.click("#apps .app");
    await page.click("text=Choose executable");
    await page.click("#save");
    await page.waitForFunction(
      () => window.saved.profiles.at(-1).apps[0].process === "Radio.exe",
    );
    await page.evaluate(async () => {
      window.screens = [true, false, false];
      await window.poll();
    });
    await page.click("#studio");
    await page.selectOption('[aria-label="Display 2 layout"]', "0");
    await page.selectOption('[aria-label="Display 3 layout"]', "2");
    await page.check("text=Restore on reconnect");
    await shot("displays");
    await page.click("text=Apply all");
    await page.waitForFunction(() => window.moves?.length === 2);
    assert.deepEqual(await page.evaluate(() => window.moves), [
      ["2", 2],
      ["1", 0],
    ]);
    await page.evaluate(async () => {
      window.screens = [true, false];
      await window.poll();
      window.screens = [true, false, false];
      await window.poll();
    });
    assert.deepEqual(await page.evaluate(() => window.moves.at(-1)), ["2", 2]);
    assert.equal(await page.evaluate(() => window.moves.length), 3);
    const batches = await page.evaluate(() => window.batches);
    assert.equal(batches[0], batches[1]);
    assert.notEqual(batches[1], batches[2]);
    await page.goto("http://sideye.test/index.html?upgrade");
    await page.waitForSelector("#upgrade[open]");
    await page.waitForSelector('#upgrade[data-stage="2"]');
    await shot("install");
    await page.waitForSelector('#upgrade[data-stage="3"]');
    await page.waitForTimeout(480);
    await shot("complete");
    await page.waitForFunction(() => window.elapsed >= 3000);
    await page.goto("http://sideye.test/index.html?upgrade-safe");
    await page.waitForFunction(() => window.checked);
    assert.equal(await page.evaluate(() => window.started), undefined);
    await page.goto("http://sideye.test/index.html?upgrade-bad");
    await page.waitForFunction(
      () => window.reported === "Error: Invalid signature",
    );
    assert.equal(await page.evaluate(() => window.elapsed), undefined);
    console.log("UI passed");
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
