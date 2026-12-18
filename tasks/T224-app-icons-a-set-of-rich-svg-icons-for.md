---
id: T224
title: App icons: a set of rich SVG icons for the core apps
status: in-progress
owner: app icons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:43Z
---

## Goal

The owner, 2026-12-18: "Let's use Astra, or some other agent, to start building a set of high quality SVG icons for the core apps we'll use. Let's go for a more rich style than the minimalist icons. Different apps can have different color to make it easier to tell apart."

These are the apps' own icons (dock, app grid, launcher, window switcher), not the line glyphs of the icon set (D68). Today the desktop prototype stands in for them with a glyph on a colored tile. Drawn by an outside drawing agent under the direction of one of ours, which looks at every result as a picture; all of it our own drawing, with no other system's icon copied or traced.

## Done when

- [ ] Three style directions, each drawn for the same four apps (Files, Settings, Mail, Browser), on one review page with every size from 16 to 256 in light and dark and in a dock; the owner picks one
- [ ] The chosen style written down as rules (the base shape and its grid, light, depth, color per app, what is allowed in the SVG so that our renderer and a build-time rasterizer both draw it) in kit/design
- [ ] The first set in that style: Files, Settings, Browser, Mail, Calendar, Messages, Photos, Notes, Videos, Music, Passwords, Software, Terminal, Agents, Tasks, Calculator; each an SVG of our own drawing, legible at 16 and 32
- [ ] The icons in the repository with a rule for where they live and how an app names its icon; the desktop prototype's dock, app grid and launcher use them; looked at by the coordinator on main

## Log

- 2026-12-18T23:43Z started
