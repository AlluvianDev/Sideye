# Sideye 1.0.2

**Arrange your second monitor once. Get it back every time you sign in.**

Put Discord beside Spotify, give YouTube half the screen, or keep your game stats in the corner. Sideye (pronounced “side eye”) remembers where your windows go. Switch setups from a compact hotbar, or let Sideye switch when your game opens.

[Download for Windows x64](https://github.com/AlluvianDev/Sideye/releases/download/v1.0.2/Sideye-windows-x64.exe) · [Release notes](https://github.com/AlluvianDev/Sideye/releases/tag/v1.0.2) · [Feedback](https://github.com/AlluvianDev/Sideye/issues/new) · [Testing checklist](TESTING.md)

![Sideye layout editor showing Vesktop and Spotify in a two-column split](docs/editor.png)

## What's new in 1.0

- Choose **Feedback** beside **Error log** to open a public GitHub issue draft in your browser. The draft includes the Sideye version. You decide what to share and when to submit it. No logs, window details or screenshots are attached.

- Close hides the window. The tray menu can reopen the app, restore secondary Windows taskbars or quit. Opening the executable again reopens the existing instance.
- Hold Ctrl + Alt with E, H, Left, Right, Enter or Z. The Shortcuts window lists conflicts.
- Design layout places the highlighted Add app button under Apps. Windows size hints are advisory. Sideye stores per-app and per-DPI observations in `minimums.json`. If a Custom zone is too small for a measured limit, use Fit sizes and check neighboring zones.
- In Settings → Appearance choose any of nine themes. On Windows you can also hide the secondary taskbar on Apply. This does not change Windows auto-hide. Undo, closing to tray, or quitting restores any bars hidden by Sideye. If Explorer or Sideye crashes you may need to restart Explorer.
- Launch at startup checks the actual executable and login flag. Keep the executable at the registered path. Re-enable startup after moving or renaming it. Native Windows launch detection includes Spotifast and the local Vesktop installer path.
- Gallery → Browse GitHub includes [After hours](https://github.com/AlluvianDev/Sideye/issues/1). Community presets use open GitHub issues labeled sideye-layout.

## More features

- Open the sliders icon beside Refresh for **Displays**, **Appearance**, **Launchers**, **Games** and **Updates**. Multiple secondary displays share one hotbar. The display assignments use operating system display names, which can change when a dock or video port changes. Assign distinct apps for each display.
- The optional reconnect scan runs every five seconds when idle. Only assigned secondary displays are restored. **Apply all** groups the moves for Undo. A game-linked layout can temporarily replace the current display layout.
- Launch paths are selected locally through the file picker. They are saved in `launchers.json` and excluded from exports. Only select trusted applications. Launchers that delegate to another process may require manually selecting the running app instead.
- Streaming mode masks the current hotbar label, suppresses launching missing apps and requests OS capture protection for Sideye. Test your recording setup. It cannot protect other apps or guarantee invisibility.
- Gallery exports the selected layout as JSON. You can import up to 24 presets for review. The optional online gallery reads the most recent open issues with the `sideye-layout` label on AlluvianDev/Sideye. Use raw exported JSON or a fenced JSON block in the issue body. The maintainer must assign the label. Online submissions with custom executable names are excluded. Sideye does not publish anything.
- Sideye checks GitHub for a new stable version on launch. **Settings → Updates** controls automatic installation. It defaults to on for new profiles and preserves a saved off setting from earlier builds. When enabled on Windows x64, Sideye checks every 15 minutes even in the tray. It verifies each release against its built-in Ed25519 key before replacing the portable EXE.
- Launch and manual updates show a themed installation sequence for at least three seconds and restart Sideye. Background installs leave the active session and window focus alone. They take effect when you next quit and reopen Sideye. Once the new UI is healthy, Sideye removes the previous executable only if both files still match its update record. Old backups made without a record are left alone. Windows Authenticode signing is separate.
- Maintainers can prepare a stable asset with Windows PowerShell 7 and Node.js using `tools/Sign-Update.ps1 -Tag v1.0.2 -Executable ./Sideye-windows-x64.exe -KeyFile <private-key-path>`. Upload that exact executable and its .sig file under the matching stable tag. The private key is protected by Windows DPAPI, tied to the issuing Windows account and kept outside this repository. Keep the protected key safe. Do not distribute it.

![Display assignments](docs/displays.png)

Built with Rust and Tauri. Tested on Windows. macOS and X11 adapters are included but have not been tested on native hardware. See [platforms and permissions](#platforms-and-permissions).

## Design a layout

Choose **Design layout** on a preset or Custom layout. Drag windows to move them, drag any corner to resize, or drag an app from the right onto another zone to swap assignments. Positions snap to 1% increments. Hold Alt for fine adjustments. The arrow keys move a focused zone and Shift + arrows resize it. Add and remove zones, use Ctrl + Z to undo an edit, then choose **Done** and **Save layout**. Cancel discards the design session. **New layout** makes a copy if you want to keep the original.

![Sideye designer with three movable zones](docs/designer.png)

## Global shortcuts and tray

Minimize sends Sideye to the system tray when available. Use the tray menu to open the editor or hotbar, switch layouts, undo, or quit. Close hides Sideye and sends a tray notification. Choose **Quit Sideye** from the tray to exit. Open **Shortcuts** for key conflicts. Save edits before switching layouts globally.

| Ctrl + Alt plus | Action |
| --- | --- |
| E | Open editor |
| H | Show hotbar |
| Left / Right arrow | Apply previous / next layout |
| Enter | Apply selected layout |
| Z | Undo last arrangement |

**Undo** restores the previous positions of windows moved by the last arrangement in this session. It leaves launched apps open and does not roll back saved preferences. Closed or restarted apps can no longer be restored. On Windows, undo also restores minimized or maximized state.

## Save your current setup

1. Arrange your windows on the second monitor. Select that display in Sideye.
2. Choose **Custom** in the top row. Review the apps, clear any you want to leave out, and name the layout.
3. Click **Save Custom**. Select the new layout and press **Apply layout** whenever you want it back.

Custom saves relative positions and sizes for up to 12 distinct apps or supported sites. It clips windows to the available area, skips windows mostly off the display and keeps one window per target. Background windows may appear in the list. Keep browser sites in separate windows. Captures store app identifiers and geometry locally. Window titles, screenshots, tabs and documents are never saved as part of a layout. Generic apps without a saved executable must already be running when you restore them.

## First run on Windows

1. [Download the portable Windows x64 executable](https://github.com/AlluvianDev/Sideye/releases/download/v1.0.2/Sideye-windows-x64.exe) or [build it yourself](#development). Run it as your normal Windows user. Microsoft Edge WebView2 is required. Windows may warn about an unknown publisher because the EXE lacks an Authenticode signature.
2. Check the display selector. The first start selects a non-primary display if available. With only one monitor, the editor shows the primary display and reports that only one is connected. Connecting or rearranging monitors may change their numbers. Use the refresh button after a change.
3. Start with **Chat + music** for an even split between Vesktop and Spotify. **Game night** opens with YouTube on the left, Vesktop at the top right and a music player at the bottom right. An existing three-app Game night profile with YouTube first keeps its app choices and switches to the 50/50 Sidebar preset on upgrade. Saving or applying persists this change. **Stats** pairs OP.GG with Statlocker.
4. Click a zone or app row to change it. Choose **Choose a running app** for a different player or helper. This stores its process name, so that app must already be open unless you set up a launcher. Selecting a preset already assigned to another zone swaps the two.
5. Drag the divider or use the Split slider. Arrow keys also work. You can change the first split between 20% and 80%. In Sidebar the right side is split equally. Thirds distributes the remaining width equally. Grid splits both columns halfway down. Gap controls spacing between windows in display-scaled pixels. Set it to zero to tile windows edge to edge.
6. **New layout** copies the selected layout. The pencil renames or deletes it. Save up to 12 layouts. **Save layout** saves the whole collection, display and launch preference without moving windows. **Apply layout** arranges the windows, remembers the successful layout and opens the hotbar. Launching Sideye alone does not apply a layout.

## Startup and display coverage

**Launch at startup** is off by default. Keep the portable executable in its intended location before enabling this checkbox in the editor header. It changes sign-in registration immediately for the current user through [Tauri's autostart plugin](https://v2.tauri.app/plugin/autostart/). Uncheck it before moving or removing the executable, then enable it again from a new location if needed. At sign-in, Sideye starts in hotbar mode and restores the last successfully applied manual layout. A temporary game switch does not replace it. If no layout has been applied yet, Sideye tries the selected saved layout. Opening the executable manually still opens the editor.

Sideye waits up to 45 seconds for the saved display and up to 45 seconds for apps. It skips automatic sign-in placement if the saved secondary display is unavailable. Click the warning on the hotbar for details. Once your display and apps are ready, choose the correct display and apply again.

**Upgrading from 0.9 or the 1.4 test build?** Download 1.0 manually. The preview version number is higher, so its updater cannot make this switch. Disable startup in the previous app and quit it from the tray. On first launch, 1.0 imports the most recently saved layouts and any associated launchers and window size measurements into its own folder. Your original files stay in place. Apply your preferred layout and enable startup in 1.0 if desired.

**Reserve hotbar space** is checked by default, including on upgrade. Sideye uses the work area of the selected monitor and subtracts the hotbar height at its display scale. On a 1920 × 1080 Windows monitor with a 48 px taskbar and 50 px Sideye bar, apps get 1920 × 982. Hover over the preview dimensions to see the breakdown. Uncheck this option to use the full panel with an auto-hiding bar. In that mode the taskbar and hotbar can overlap apps. Save or apply to remember this choice across layouts.

When upgrading from before 0.6, profiles with the old 8 px gap switch to zero. Other gap values are preserved. You can restore 8 px with the Gap slider.

## Bringing a layout forward

Each manual or game-triggered application raises the selected windows together after sizing. Applying an already arranged layout brings it back in front. The hotbar stays above the layout. The layout apps retain their ordinary window levels and other apps can cover them again when selected.

Sideye collapses the editor before its final raise. On Windows the raise requests no keyboard focus change. Sideye checks a grid of points inside each tile, so touching borders do not trigger a warning. When an ordinary app covers multiple points, Sideye retries the affected windows, briefly raising eligible windows to the topmost level and immediately returning them to the normal level. It leaves existing pinned windows and dialogs alone. A newly launched app may independently request focus.

A warning icon on the hotbar means the layout was applied but Windows could not confirm visibility. Click the icon for details. A persistent detected overlap names the covering app and the affected app in the warning and the error log. Press Play to reapply. Very small overlaps, disabled controls, windows pinned above normal apps and transparent overlays may not be detected. Missing apps and failed placement still show a separate error dialog.

On macOS, Sideye requests the Accessibility raise action. On X11, the window manager handles activation and may change focus.

## Game switching

Select a layout and open **Game & browser**. Enter the game window's process name (for example `deadlock.exe`) or use **Find running apps**. Choose **Save settings**. Use **Unlink** and save to disable the rule. Existing rules and browser preferences are preserved.

Sideye checks for linked game windows about every four seconds while it is open with multiple displays and no unsaved edits or dialog. The earliest matching layout in the list wins. A manual override lasts until a game transition. After two checks with no linked game window, Sideye reapplies the last manually applied layout, or the previously selected layout if none has been applied this session. Restoring a layout does not close other apps. Set up your normal desktop layout and apply it before starting your game.

## YouTube and YouTube Music

**Game & browser** also sets a global browser preference. Auto reuses a matching visible YouTube window first. For a new window it tries browsers that are already running, then Firefox, Chrome or Chromium, Edge and Brave. A specific choice limits YouTube matching and launch to that family. Keep the target tab active in its own window. Sideye sees the visible title, not background tabs or browsing history. Some installations, localized titles or browser profiles may require manual launch. With launching disabled, it will only use open windows.

## Three visible windows

**Sidebar** always uses three separate rectangles. With the divider at 50%, YouTube gets the left half, and the two windows on the right split the height evenly. The slider changes the divider and the reset button returns it to 50%. With zero gap and 1920 × 982 available, the left window is 960 × 982 and the other two windows are each 960 × 491.

On Windows, Sidebar requests exact bounds using [SetWindowPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos) with SWP_NOSENDCHANGING and checks the visible frames again after resizing. This can fit windows below their usual drag minimum. An app can still reassert its size or clip its own controls at small sizes. Try reducing the app's zoom if available. Keep your player open in a normal desktop window. A custom process such as player.exe must be open before applying unless a launch path is registered.

For presets other than Sidebar, Sideye may adjust the divider to respect Windows sizing hints. If those arrangements cannot fit, the hotbar can switch between overlapping apps.

## Hotbar

The collapse button in the title bar opens the always-on-top bar without arranging anything. The bar stays visible when its space is reserved. In full-display mode it shrinks to a small handle at the top center when idle. Hover over or click the handle to reveal it. The arrows select a layout. Press Play to apply it. The logo, layout name and sliders reopen the editor. The close button exits Sideye. Apps stay where they were placed. Sideye does not continuously enforce sizes or close other apps.

## App matching and launch behavior

- Sideye matches native windows by process and web apps by visible browser title. If several windows match, the first highest-priority match is used. A browser window moves with **all its tabs**. Keep each service visible in a separate window and close unrelated matching windows before applying.
- With **Launch missing apps** enabled, supported desktop installations of Vesktop, Discord and Spotify are tried first when no matching window is open. If no launcher is available, Sideye tries the web app, including Discord web for Vesktop. Other supported sites besides YouTube and YouTube Music use a Chromium browser in app mode. For those sites the Windows order starts with Edge. A working installation, network and sign-in may be needed. Sideye never asks for service credentials.
- Launching supports built-in targets and explicitly chosen local executables. An app selected by process name is never executed by that name. Websites and browser-based players can change their window title while loading or playing media. If matching fails, open the target yourself in its own window and retry. A dedicated player process is more reliable for changing song titles.
- No selected windows are moved until every zone has a distinct match. Launched apps remain open if matching times out after about 15 seconds. If an app refuses placement, other windows may have already moved. Try a larger zone, exit full screen, restore a window from the tray, or run both applications as the same user. Some apps enforce minimum sizes.

## Platforms and permissions

| Platform | Behavior |
| --- | --- |
| Windows x64 | Tested on a mixed-DPI dual-display Windows desktop. Uses Win32 and DWM. No administrator prompt. Elevated apps may refuse movement. |
| macOS | Source adapter uses System Events via osascript. Allow Automation for System Events and Accessibility under System Settings → Privacy & Security when listing or moving windows. Terminal builds may prompt for the launching terminal. Use normal windows on the current Space. Native testing is pending. |
| Linux X11 | Source adapter requires wmctrl and an EWMH-compatible window manager. The window manager may adjust geometry, focus or decorations. Native testing is pending. |
| Linux Wayland | General placement is unavailable. Sideye reports this on listing or applying. Use an X11 session for window control. The compositor also controls the bar position. |

## Troubleshooting

**Automatic recovery on Windows** checks for a missing startup response, a stuck foreground editor and a persistently white window. Sideye tests nine visible points in its own window every three seconds. Four consecutive white checks trigger a single safe-mode restart. No screenshots are saved. Open **Error log** to see the trigger, last startup phase, response age and mode. These observations help narrow down a problem but cannot prove a particular driver or runtime failed. Recovery can discard unsaved edits.

**Blank screen on Windows?** Right-click the Sideye tray icon and choose **Restart in safe mode**. For this launch Sideye uses a separate WebView2 profile, disables hardware acceleration and skips sign-in restore. You can also start the EXE with `--safe-mode`. Your saved layouts are preserved. The next normal launch uses your usual browser profile.

**Quit Sideye** exits directly from the tray even if the editor is blank or busy. Quit and safe-mode restart discard unsaved edits. The window close button still hides Sideye in the tray.

Open **Error log** to see the latest 100 entries and the local file path. The log is created on the first error. It rotates around 512 KiB and retains one previous file. Entries include timestamps, app names and error details. Review before sharing. Sideye keeps these files locally.

- Windows uses `%APPDATA%\app.sideye.layout`.
- macOS uses `~/Library/Application Support/app.sideye.layout`.
- Linux uses `$XDG_CONFIG_HOME/app.sideye.layout` or `~/.config/app.sideye.layout`.

The same directory contains `layouts.json`. Settings are validated and replaced using a temporary file. If a damaged file prevents loading, exit Sideye, rename that file as a backup and reopen to load defaults. Files remain on the machine when you remove the executable.

## Development

Use current stable Rust with the [Tauri 2 build prerequisites](https://v2.tauri.app/start/prerequisites/) for the target OS. Build on each platform. The UI is local HTML, CSS and JavaScript embedded in the Rust executable. No frontend development server or Node installation is required to build or run it.

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
cargo run --locked --release
```

The Windows desktop test is opt-in. It opens a child process with four temporary windows, verifies ownership and places three panes behind a covering window. It checks that all three obstructions are detected, the targeted retry succeeds, each pane comes forward at its intended size, the cover stays in place and keyboard focus stays unchanged. Set SIDEYE_TEST_X and SIDEYE_TEST_Y to the target monitor's physical origin. Both default to zero. The fixture checks both halves and three panes on a 1920 × 1080 display at 100% scaling.

```sh
cargo test --locked --release desktop_placement -- --ignored --nocapture
```

For optional UI tests, run the following from the tests directory. The Playwright suite uses an isolated page with a simulated Tauri bridge. Set BROWSER_CHANNEL to msedge to use installed Edge instead of installing Chromium.

```sh
npm install
npx playwright install chromium
npm test
```

### Code map

- `src/capture.rs` records and scales Custom layouts.
- `src/layout.rs` defines settings, validation, presets and integer rectangle cuts.
- `src/apps.rs` handles matching, launch policy and scheduling.
- `src/platform/` isolates Windows, macOS and X11 behavior.
- `src/fit.rs`, `src/games.rs` and `src/browser.rs` handle adaptive sizing, game rules and YouTube browser discovery.
- `src/storage.rs` handles atomic saves and log rotation.
- `src/main.rs` connects Tauri commands, displays, window sizing and background work.
- `ui/` contains the local editor and hotbar. Fonts and icons are bundled with licenses in `ui/assets`. App marks belong to their respective owners.

### Implementation references

[Windows minimum window sizes](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-getminmaxinfo) · [Windows window placement](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos) · [Tauri monitor geometry](https://docs.rs/tauri/latest/tauri/window/struct.Monitor.html) · [Apple Accessibility trust](https://developer.apple.com/documentation/applicationservices/1459186-axisprocesstrustedwithoptions) · [wmctrl options](https://manpages.ubuntu.com/manpages/jammy/man1/wmctrl.1.html) · [Wayland positioning constraints](https://lwn.net/Articles/1008450/)
