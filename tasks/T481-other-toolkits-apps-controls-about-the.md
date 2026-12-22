---
id: T481
title: Other toolkits' apps: controls about the same size as ours (GNOME looks gigantic beside macOS)
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-22
updated: 2026-12-22T14:08Z
---

## Goal

The owner, 2026-12-22, answering T378 on how far other toolkits' apps should look like ours:

"The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS."

T378's study found that our shapes cannot be held in libadwaita apps by a stylesheet: its buttons are 34 px high against our 24 pt, its header bar is taller than ours, and its layouts assume those sizes. It did not look for other ways to bring sizes close. This task does.

The aim is rough parity of size, not our look: a button, a text field, a header bar, a list row and a menu item in a GTK or Qt app about as large as ours on the same display.

## Done when

- [ ] Measured, on our compositor at scale 1 and 2: the height and the text size of a button, a text field, a header or tool bar, a list row, a menu item and a window's title area, in a libadwaita app, a plain GTK 4 app, a GTK 3 app and a Qt 6 app, beside ours; each as a ratio to ours.
- [ ] Every way of bringing them close, tried and measured where it can be: the font size and text scale alone; a smaller display scale told to those apps by the compositor (a different fractional scale for each client by its toolkit, and how the toolkit is known); the toolkits' own density or compact settings; heights and paddings by stylesheet, with what T378 found about it; for Qt, its style's own metrics. For each: the ratios it gives, what it blurs or breaks (text sharpness, hit areas, layouts), and what it costs to keep.
- [ ] Pictures of the same apps beside ours, before and after each way, in a folder and a page the owner can open.
- [ ] A recommendation, and the question for the owner with options; what the base system or the compositor would have to do, said to their coordinators.

## Log

- 2026-12-22T13:19Z started
- 2026-12-22T13:31Z Started. Branch kit/t481-toolkit-size from main.
  - Ours, from kit/design and the canvas's layout trees: button and text field 24, menu item 24, list row 24, title bar 38 (44 with a toolbar of large controls), text 13 px.
  - libadwaita's own stylesheet (1.9): button and entry 34, header bar 46 to 47, boxed list row 50, sidebar row 36, menu item 32. It has no density or compact setting (its one 'compact' is a status page's class).
  - Smithay, at our pin, has a per-client scale (set_client_scale, 'a value of 2.0 will make the windows appear smaller'), documented as guaranteed only for the protocols Xwayland uses.
  - Flatpak names the app to the compositor through wp_security_context_v1 (sandbox engine, app id, instance id); our compositor does not implement it yet.
  - The measuring run (a GTK 4, libadwaita, GTK 3 and Qt 6 window measured by the toolkits themselves, at output scales 1, 0.75, 2 and 1.5) is queued on the remote machine: both slots busy.
- 2026-12-22T13:34Z Waiting on the remote machine: its two slots are busy with other kit runs (an idle-caret check and an app-lifetime build); my run is queued (20261222-132919-4cbb). Writing the document meanwhile; nothing else can run these apps (nothing on the Mac).
- 2026-12-22T14:08Z First table (our compositor, headless; ratios to ours, same at scale 1 and 2):
  - libadwaita: button and field 34 (1.42x), header bar 46 (1.21x our title bar), boxed row 55 (2.29x), sidebar row 36 (1.29x our 28), menu item 32 (1.33x), text 14.7 px (1.13x).
  - Our font alone: text 1.00x, heights unchanged (GTK's heights are fixed min-heights). Same in plain GTK 4 and GTK 3 (button 34).
  - Qt 6 Fusion: 1.04x at defaults, 1.00x with our font through kdeglobals.
  - Told the coordinator: the font alone does not close the gap for GTK; it does for Qt.
