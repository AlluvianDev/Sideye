# Sideye 1.4 preview · Windows test guide

Quit Sidecar and Sideye 0.9 before opening the preview so they do not compete for shortcuts or windows. The preview uses its own configuration in `%APPDATA%\app.sideye.preview`. It reads a copy of your existing layouts until you save in the preview. Game links start disconnected. Startup registration and update installation are off by default.

Start with a few spare windows you can move. Save any documents first. Disable **Launch missing apps** if you want to use only open apps. Open the sliders icon beside Refresh for **Sideye settings**.

| Version | Test | Expected result |
| --- | --- | --- |
| 0.9 | Apply a layout, then click **Undo** or press Ctrl + Alt + Z. | The same windows return to their previous positions. Newly opened apps stay open. |
| 0.9 | Click Close. Confirm Sideye stays in the tray and sends a notification. Open the Sideye tray menu. Try Ctrl + Alt with E, H, Enter, Left or Right. | The editor, hotbar and layout actions work when another window has focus. **Shortcuts** lists any conflicts. |
| 1.0 | Copy a layout with **New layout**. Click **Design layout**, drag zones, resize a corner, drop one app onto another zone. Try Ctrl + Z, Add, Remove, Cancel and Done. Save and reopen. | Cancel discards the draft. Done and Save preserve positions. Overlap is allowed. |
| 1.0 | Click a zone, then **Choose executable**. Choose a trusted local application whose window uses that filename. Enable **Launch missing apps**, quit that program, then apply. | The selected executable opens and its window moves. Remove the path under **Settings → Launchers**. |
| 1.1 | Assign distinct apps per secondary monitor in **Settings → Displays**. Select **Apply all** then Undo. | Each display gets its own layout. Undo covers the batch. A window cannot occupy two displays. |
| 1.1 | Enable reconnect, save and reconnect the display while Sideye is idle. | The assigned layout returns after a scan. Reassign if Windows renumbers the display. Unsaved changes and open dialogs pause scans. |
| 1.2 | Open **Settings → Games** with a supported game running. Pick its companion layout and save. Exit the game. | The game is marked Running. Its saved layout applies automatically and the previous layout returns after two checks. League and TFT share a process. |
| 1.2 | Turn on **Streaming mode** under Appearance, close a layout app, and apply. Inspect a private recording preview. | The hotbar masks names and Sideye skips launching missing apps. Capture protection applies to Sideye only and depends on capture software. Check before broadcasting. |
| 1.3 | In **Gallery**, import `examples/After-hours.sideye.json`. Click its card, edit, save and export. Import the exported file. | The left window takes half the display, the right two split the height. Paths, game rules and display IDs are excluded. App names can still be visible. |
| 1.3 | Choose **Browse GitHub**. | The gallery reads public issues tagged `sideye-layout` from AlluvianDev/Sideye. Only valid built-in app layouts are shown. No uploads occur. The starter collection works offline. |
| 1.4 | Try each theme and change the hotbar width and position in **Settings → Appearance**. Save, collapse, and restart. | The theme, compact width and chosen top edge position persist. |
| 1.4 | Use **Settings → Updates → Check now**. | The preview ignores earlier releases and prereleases. Automatic installation is opt-in. A newer signed stable build is required to exercise a real upgrade. |

**Beta 2 sizing** — In Design layout, check the Add app button directly under Apps. Try a smaller Spotifast zone. Where a confirmed size is available, the row shows Tested. A Hint is advisory. Fit sizes expands undersized boxes. Verify the side-by-side and stacked previews before applying.

**Secondary taskbar** — Enable Hide Windows taskbar in Settings → Appearance. Save appearance and apply. A 1920 × 1080 display with a 50 px Sideye bar should have 1920 × 1030 usable pixels. Restore the bar via Close, Undo, or the tray menu. Disable the option and apply again to restore the usual work area.

**Sign-in test** — Apply your preferred layout, enable startup in the preview only and sign in again. The last manual choice should appear in hotbar mode. Disable preview startup before removing or moving the executable. Keep only one version registered at sign-in.

For an unexpected result, open **Error log**. Include the preview version, display sizes and scaling, expected result and actual result when reporting. Review the log for private details before sharing.
