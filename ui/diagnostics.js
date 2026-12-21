"use strict";
// Runs before the editor scripts so missing bundles and parse errors are visible.
window.addEventListener(
  "error",
  function startupError(event) {
    if (window.sideyeStarted) {
      window.removeEventListener("error", startupError, true);
      return;
    }
    const source = event.filename || event.target?.src || event.target?.href;
    const file = source?.split(/[?#]/)[0].split("/").pop() || "editor";
    const message =
      "WebView startup · " +
      file +
      ":" +
      (event.lineno || 0) +
      " · " +
      (event.message || "Resource failed to load").slice(0, 300);
    window.__TAURI__?.core?.invoke("report", { message }).catch(() => {});
  },
  true,
);
