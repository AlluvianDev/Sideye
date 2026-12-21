"use strict";
const upgrade = (() => {
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const steps = [
    ["Downloading update", "From AlluvianDev / Sideye on GitHub"],
    [
      "Verifying signature",
      "Checking the download against Sideye’s release key",
    ],
    ["Installing Sideye", "Keeping your layouts and preferences in place"],
    ["Update complete", "Restarting Sideye with your saved settings"],
  ];
  const box = document.getElementById("upgrade");
  box.oncancel = (e) => e.preventDefault();
  function stage(n) {
    box.dataset.stage = n;
    $("upgrade-title").textContent = steps[n][0];
    $("upgrade-detail").textContent = steps[n][1];
    box.querySelectorAll(".install-steps i").forEach((element, index) => {
      element.className = index < n ? "done" : index === n ? "active" : "";
    });
  }
  async function install(tag) {
    if (dirty || design.active() || busy)
      return "Save your edits and finish any running actions before installing.";
    busy = true;
    const bar = compact;
    let unlisten;
    try {
      if (bar) await mode(false);
      $("upgrade-version").textContent = tag;
      stage(0);
      box.showModal();
      await win.show();
      const started = performance.now();
      let queue = Promise.resolve();
      const advance = (n) => {
        queue = queue.then(async () => {
          await wait(Math.max(0, started + n * 850 - performance.now()));
          if (box.open) stage(n);
        });
      };
      unlisten = await window.__TAURI__.event.listen(
        "update-stage",
        ({ payload }) => advance(payload === "verify" ? 1 : 2),
      );
      await invoke("install_update", { tag });
      await queue;
      await wait(Math.max(0, started + 2550 - performance.now()));
      stage(3);
      await wait(1100);
      await invoke("restart_updated");
      return "Restarting Sideye…";
    } finally {
      unlisten?.();
      box.close();
      busy = false;
      if (bar) await mode(true);
    }
  }
  return { install };
})();
