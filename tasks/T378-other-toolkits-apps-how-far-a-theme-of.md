---
id: T378
title: Other toolkits' apps: how far a theme of ours can bring GTK and Qt toward our look
status: in-progress
owner: toolkit look agent
area: kit
created: 2026-12-22
updated: 2026-12-22T01:04Z
---

## Goal

The owner, 2026-12-21:

"Think to check: to what extend we can pass a custom theme to GTK apps so that they match our design a little more (font size, colors)."

A study, with pictures: how far the look of other toolkits' apps (GTK 4 with and without libadwaita, GTK 3, and Qt in short) can be brought toward ours from outside the app, on our desktop and inside Flatpak's sandbox.

What it must answer:

- what each toolkit takes from the system today: the font and its size, light or dark, the accent color, the cursor, the icon theme, the scale of text, and through which channel (the settings portal, files in the account, the environment)
- what a theme of ours can change beyond that (colors, radii, control sizes, the header bar), how much each toolkit allows, and what its developers say about it
- what breaks: apps that ship their own styles, updates of the toolkit, the sandbox
- what it costs to keep up

## Done when

- [ ] A written study in desktop/docs/proposals/, every claim marked with its source, with the options and a recommendation
- [ ] Pictures of the same few real apps before and after, under our compositor, at scale 1 and 2, light and dark, from a build machine
- [ ] The questions that are the owner's, each with options
- [ ] What the base system would have to ship or set, said to its coordinator

## Log

- 2026-12-22T01:02Z Started: reading the design tokens, the portal specs and the remote machine docs; branch kit/t378-toolkit-look.
- 2026-12-22T01:04Z Base system's answer (os coordinator, read on main's image): no portal backend at all (nothing serves the Settings portal); GTK 3 and gsettings schemas in the image, no GTK 4, libadwaita, Qt or dconf (gsettings is in-memory only); no settings.ini, no toolkit variables, no kdeglobals; icons hicolor only; Inter not installed; one Flatpak global override (our file policy) under the D190 ceiling.
