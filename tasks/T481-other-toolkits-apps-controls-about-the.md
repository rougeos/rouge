---
id: T481
title: Other toolkits' apps: controls about the same size as ours (GNOME looks gigantic beside macOS)
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-22
updated: 2026-12-22T13:19Z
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
