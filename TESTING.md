# Sideye 1.0 · Windows test guide

Disable startup in older copies of Sideye and quit them before launching 1.0. Confirm that the latest saved 0.9 or beta layouts appear on first launch. Sideye 1.0 saves its own settings in `%APPDATA%\app.sideye.layout`.

Start with a few spare windows you can move. Save any documents first. Disable **Launch missing apps** if you want to use only open apps. Open the sliders icon beside Refresh for **Sideye settings**.

| Area | Test | Expected result |
| --- | --- | --- |
| Desktop | Apply a layout, then click **Undo** or press Ctrl + Alt + Z. | The same windows return to their previous positions. Newly opened apps stay open. |
| Desktop | Click Close. Confirm Sideye stays in the tray and sends a notification. Open the Sideye tray menu. Try Ctrl + Alt with E, H, Enter, Left or Right. | The editor, hotbar and layout actions work when another window has focus. **Shortcuts** lists any conflicts. |
| Designer | Copy a layout with **New layout**. Click **Design layout**, drag zones, resize a corner, drop one app onto another zone. Try Ctrl + Z, Add, Remove, Cancel and Done. Save and reopen. | Cancel discards the draft. Done and Save preserve positions. Overlap is allowed. |
| Designer | Click a zone, then **Choose executable**. Choose a trusted local application whose window uses that filename. Enable **Launch missing apps**, quit that program, then apply. | The selected executable opens and its window moves. Remove the path under **Settings → Launchers**. |
| Displays | Assign distinct apps per secondary monitor in **Settings → Displays**. Select **Apply all** then Undo. | Each display gets its own layout. Undo covers the batch. A window cannot occupy two displays. |
| Displays | Enable reconnect, save and reconnect the display while Sideye is idle. | The assigned layout returns after a scan. Reassign if Windows renumbers the display. Unsaved changes and open dialogs pause scans. |
| Games | Open **Settings → Games** with a supported game running. Pick its companion layout and save. Exit the game. | The game is marked Running. Its saved layout applies automatically and the previous layout returns after two checks. League and TFT share a process. |
| Games | Turn on **Streaming mode** under Appearance, close a layout app, and apply. Inspect a private recording preview. | The hotbar masks names and Sideye skips launching missing apps. Capture protection applies to Sideye only and depends on capture software. Check before broadcasting. |
| Gallery | In **Gallery**, import `examples/After-hours.sideye.json`. Click its card, edit, save and export. Import the exported file. | The left window takes half the display, the right two split the height. Paths, game rules and display IDs are excluded. App names can still be visible. |
| Gallery | Choose **Browse GitHub**. | The gallery reads public issues tagged `sideye-layout` from AlluvianDev/Sideye. Only valid built-in app layouts are shown. No uploads occur. The starter collection works offline. |
| Settings | Try each theme and change the hotbar width and position in **Settings → Appearance**. Save, collapse, and restart. | The theme, compact width and chosen top edge position persist. |
| Settings | Use **Settings → Updates → Check now**. | Sideye ignores earlier releases and prereleases. Automatic installation defaults to on for new users. Existing preferences are preserved. A newer signed stable build is required to exercise a real upgrade. |

**Window sizing** — In Design layout, check the Add app button directly under Apps. Try a smaller Spotifast zone. Where a confirmed size is available, the row shows Tested. A Hint is advisory. Fit sizes expands undersized boxes. Verify the side-by-side and stacked previews before applying.

**Secondary taskbar** — Enable Hide Windows taskbar in Settings → Appearance. Save appearance and apply. A 1920 × 1080 display with a 50 px Sideye bar should have 1920 × 1030 usable pixels. Restore the bar via Close, Undo, or the tray menu. Disable the option and apply again to restore the usual work area.

**Sign-in test** — Apply your preferred layout, enable startup in 1.0 only and sign in again. The last manual choice should appear in hotbar mode. Disable startup before removing or moving the executable. Keep only one version registered at sign-in.

**Feedback** — Click Feedback beside Error log. Confirm that your browser opens a public issue draft for AlluvianDev/Sideye with the app version and no personal details. Close the tab without submitting a test issue.

For an unexpected result, open **Error log**. Include the Sideye version, display sizes and scaling, expected result and actual result when reporting. Review the log for private details before sharing.

- Launch or manually install a signed newer release. Confirm the active theme, download, signature check, installation and completion sequence remain on screen for at least three seconds. Confirm the version changes after restart.
- Leave the app in the tray with automatic updates enabled. A new stable release should be installed within one polling cycle (15 minutes plus transfer time). No editor, notifications or foreground switch should appear. Quit, reopen and verify the version. Check that only the matching previous executable and update record are removed after successful startup.
- For recovery testing use an isolated app identifier and a blank test page. Missing startup response triggers recovery after about 24 seconds. A visible, unobstructed white surface triggers recovery after four samples. Confirm the error log reports the trigger and safe mode never repeats the automatic restart.
