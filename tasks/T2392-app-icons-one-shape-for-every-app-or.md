---
id: T2392
title: App icons: one shape for every app, or each as its maker drew it
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-31T02:24Z
waiting: the owner
parent: T2330
preview: canvas kit/t2392-border: App icons: the standard border
---

## Goal

Today only an icon that fills its whole square is cut to our rounded square. A round icon stays round, and one with see-through parts is drawn as it is.

The owner's word for now (2026-12-28, through the coordinator of the store's catalog): no see-through icons. Every icon is cut to our shape, and an old one with see-through parts gets a plain background. The final choice is asked here.

The catalog draws its icons a little larger than our shape, so that cutting them leaves no fringe, and so that other desktops still show a clean tile.

## Choice

Should every app's icon be shown in the same rounded square, or may an app keep the shape its maker gave it?

This is about the dock, the launcher and every other place that shows an app. Our own icons are rounded squares already. Apps from other makers come in many shapes: a circle, a bare drawing with nothing behind it, a square with sharper corners.

You said today to assume one shape for now, so choice 1 is being built. You can still switch to 2 later, at little cost.

How it is today: only an icon that fills its whole square is cut to our shape. Every other icon is shown as its maker drew it.

With choice 1, a circle, a bare drawing or a square with other corners is shown whole, a little smaller, on a plain rounded square. The dock looks even, as on an iPhone. The cost: some well-known icons get a plain background that their makers did not draw.

With choice 2, nothing is added to anybody's icon, as on a Mac until a few years ago. The cost: the dock looks uneven, and icons of different shapes also seem to be of different sizes.

It makes no difference for apps that you install from our store, whoever made them: their icons are drawn as full rounded squares. It shows on apps that come from anywhere else.

1. One shape for all: other shapes are put on a plain rounded square
2. Each as its maker drew it

Lean: 1

## Answer

- 2026-12-31T02:08Z option 1: One shape for all: other shapes are put on a plain rounded square; Not juste a rounded square, we also add a standard border.

## Thread

- 2026-12-28T14:32Z agent: What the answer means, in one small picture: build/t2392/today-and-one-shape.png
  - The same eight icons today and in one shape, in light and in dark.
  - From the left: round, a bare drawing, a square with other corners, a wide one, a dark one, a white one, a full square, one of ours.
- 2026-12-31T02:09Z agent, state: Seen: one shape for all, and a standard border on it. Drawing the border now, on every kind of icon and at every size, for you to look at.
- 2026-12-31T02:24Z agent, iteration 1: Every app icon has the same thin border now, also the ones that already fill the square. Press Open Preview.
  - It is one pixel, 10 percent: black in light, white in dark. It is the line that the plate for an app with no icon already has.
  - You see it in a list, in the dock over a light and a dark wallpaper, and at the App Store's sizes, light and dark side by side.
  - It helps most where an icon has the color of what is behind it: a white icon on a white window, a black one on a dark window.
  - On the light dock over a dark wallpaper it helps least; there the shadow does the work.
  - Border at the top switches to none, as today, and to a stronger one. On switches to a border only for icons that we put on a square.
  - The third-party icons are made up. I looked at it in pictures, not in a window.
  - your turn: Is this the border you meant? (my pick: the thin one, on every icon. The stronger one looks like an outline drawn around the small icons)

## Done when

- [x] Every place that shows an app's icon shows it in our rounded square, whoever made the app
- [x] An icon that is not a full square, or has see-through parts, is shown whole on a plain tile, and nothing of it is cut off
- [x] Our own icons and those of the store's catalog look as they were drawn: no fringe, no second edge, one shadow
- [ ] The owner has said which it is to be, and kit/design/app-icons.md and a decision record hold it

## Log

- 2026-12-28T13:58Z asked: Should every app's icon be shown in the same rounded square, or may an app keep the shape its maker gave it? This is about the dock, the launcher and every other place that shows an app. Our own icons are rounded squares already. Apps from other makers come in many shapes: a circle, a bare drawing with nothing behind it, a square with sharper corners. You said today to assume one shape for now, so choice 1 is being built. You can still switch to 2 later, at little cost. How it is today: only an icon that fills its whole square is cut to our shape. Every other icon is shown as its maker drew it. With choice 1, a circle, a bare drawing or a square with other corners is shown whole, a little smaller, on a plain rounded square. The dock looks even, as on an iPhone. The cost: some well-known icons get a plain background that their makers did not draw. With choice 2, nothing is added to anybody's icon, as on a Mac until a few years ago. The cost: the dock looks uneven, and icons of different shapes also seem to be of different sizes. It makes no difference for apps that you install from our store, whoever made them: their icons are drawn as full rounded squares. It shows on apps that come from anywhere else. (1: One shape for all: other shapes are put on a plain rounded square; 2: Each as its maker drew it)
- 2026-12-28T14:02Z Sheet of eight shapes on a plain tile (three grays, three sizes) is being drawn in hosted job gh-52310595583; no code change yet.
- 2026-12-28T14:12Z Sheet drawn (hosted job gh-52312152879, pictures in the t2330-app-icon worktree under build/hosted-jobs/gh-52312152879/files/sheet: t2392--in-light.light.png and t2392--in-dark.light.png).
  - Proposed to the coordinator: plain tile #ebecef in light and #3a3b40 in dark, the picture's box at 80% of the tile.
  - No code change yet. The sheet's job script is build/t2392/sheet-job.sh in that worktree. Next: the coordinator's yes, then a branch from kit/joint-61a.
- 2026-12-28T14:16Z started
- 2026-12-28T14:16Z The coordinator's yes (14:13Z): plate #ebecef / #3a3b40, picture at 80% of the tile, a picture opaque over our whole shape is cut to it. Implemented on kit/t2392-icon-shape from kit/joint-61a at b791f3d1e. The veil is now always the tile (useAppIconVeil removed). Hosted job with types, tests, faults and the launcher's check started.
- 2026-12-28T14:46Z gh-52316030846 on kit/joint-62-main judged little: no kit run had built those sources, so no native module (types ok, the control's seven faults caught; the rest not judged). Same two commits rerun on eb12d5516, whose kit and desktop are the same: gh-52318439893.
- 2026-12-28T14:58Z Head for the 63rd: f79402fc4 on kit/t2392-icon-shape-62 (on kit/joint-62-main).
  - gh-52318439893 (the same two commits on eb12d5516): types ok; npm test 3170 pass, 0 fail, 7 skipped; seven faults put back, all caught; behavior parts launcher, notices, switcher, dock, column, questions 184 PASS, 1 FAIL.
  - The one red is launcher.right-at-another-scale, with the same values in the whole run of kit/joint-62 (52313311149, behaviour-7), which has none of this.
  - Not proven: x86_64, macOS, the other behavior parts, what the added shadow costs a first frame.
- 2026-12-28T14:59Z Kit coordinator: in the 63rd joint build. I looked at the picture: every app has the same shape, in light and dark. The owner's answer to the question may still change it.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z checked: Every place that shows an app's icon shows it in our rounded square, whoever made the app
- 2026-12-28T16:00Z checked: An icon that is not a full square, or has see-through parts, is shown whole on a plain tile, and nothing of it is cut off
- 2026-12-28T16:00Z checked: Our own icons and those of the store's catalog look as they were drawn: no fringe, no second edge, one shadow
- 2026-12-31T02:08Z answered: option 1 (One shape for all: other shapes are put on a plain rounded square); Not juste a rounded square, we also add a standard border.
- 2026-12-31T02:08Z The owner, 2026-12-31: one shape for all, and "Not juste a rounded square, we also add a standard border."
  - the shape is on main since the 63rd build; there is no border yet, only the shared shadow
  - next: a round that shows the border on every kind of icon, then the page and the decision record (D489)
- 2026-12-31T02:11Z Border round started (kit/t2392-border from kit/joint-83): canvas entry 'App icons: the standard border' written; types pass. Building its macOS module on a hosted runner to look at it.
- 2026-12-31T02:16Z The border's decision will be D490: D489 went to the apps' menus (T741)
- 2026-12-31T02:24Z Border round ready for the coordinator to look at, not shown to the owner yet: kit/t2392-border at e70aa8a2e, entry 'App icons: the standard border'.
  - It opens on a one-pixel line at 10% (dark in light, light in dark) on every icon; knobs for none, a stronger one, and only on a plain tile.
  - Looked at off screen at 1440 x 900, scale 1 and 2: no fringe, sizes unchanged, clear at 16 pt. TypeScript only, no Rust needed. Types and the component structure test pass.
- 2026-12-31T02:24Z preview: canvas kit/t2392-border: App icons: the standard border
- 2026-12-31T02:24Z The border round is posted: kit/t2392-border at e70aa8a2e2, looked at by the coordinator in light and dark
  - one pixel at 10 percent over the icon's edge, inside its outline, so no size changes; the same line as the plate for an app with no icon
  - after the word: it goes into the library's icon picture (not twice on the plate), then app-icons.md, D490, a change note and the picture checks
  - not seen yet: Linux, a real display
