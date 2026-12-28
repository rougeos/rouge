---
id: T2330
title: App icons: one control draws them everywhere, with the same look
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-28T08:42Z
parent: T1734
---

## Goal

The owner, 2026-12-28, in the thread of T1734: "Let's make sure we have a single control shared by dock/store/etc to show app icons so they have the same look everywhere."

And on the store, 2026-12-28 (T508): "Make sure the app icons use curvature continuity, like our dock icons."

The library has `AppIcon`, which the launcher and the notifications use. But each place brings its own drawing for an app with no icon, the store clips its icons by a component of its own, and the new pieces (the app switcher, the dock, the question before a restart) each add something: a plate, a veil for an app that does not answer, icons for the canvas.

What an app's icon looks like belongs in one place. A place that shows one says which app and how large, and nothing else.

## Done when

- [ ] A list of every place that draws an app's icon today (desktop, first-party apps, prototypes that will be built), with what each does by itself
- [ ] One control of the library draws it in all of them: the shape, the icon of an app that has none, an app that does not answer, and the size it is decoded for
- [ ] The launcher, the notifications, the app switcher and the permission dialog use it, and the store's own drawing is replaced with its coordinator
- [ ] Pictures of the same six apps in every one of these places, side by side, light and dark
- [ ] A canvas can show our approved icons as they are, from one shared set

## Log

- 2026-12-28T08:10Z assigned: t2330-app-icon
- 2026-12-28T08:10Z started
- 2026-12-28T08:12Z Part 1 sent to kit-coordinator and apps-coordinator: every place that draws an app's icon (launcher grid and results, notices on main; switcher, dock, session dialog, permission dialogs, store on branches; keep-awake menu and task manager draw a generic glyph) and a ten-line proposal for the control. Waiting for the yes before code.
- 2026-12-28T08:16Z Library control, launcher and notices done on kit/t2330-app-icon; unit test 25/25. Next: canvas entry, shared approved icons, keep-awake menu, docs, one workflow run.
- 2026-12-28T08:22Z Canvas entries, shared approved icons (kit/design/app-icons/pixels.py), app items in menus, docs and the changes entry done; merged main; whole kit run started on the branch at 49a48b8ad.
- 2026-12-28T08:42Z Run 52255967432 on the branch: every job green but conformance-frames (4 of 247), all from the spinners of the new canvas entries; moved to an entry marked as moving. New whole run at d20861e8e. Pictures of that run looked at: full squares in our tile, veils in the icon's shape, 22 and 36 from 48 no different from their own size at scale 1; a dark full square is barely seen on a dark card at 36.
