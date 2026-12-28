---
id: T2392
title: App icons: one shape for every app, or each as its maker drew it
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-28T14:32Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2330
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

## Thread

- 2026-12-28T14:32Z agent: What the answer means, in one small picture: build/t2392/today-and-one-shape.png
  - The same eight icons today and in one shape, in light and in dark.
  - From the left: round, a bare drawing, a square with other corners, a wide one, a dark one, a white one, a full square, one of ours.

## Done when

- [ ] Every place that shows an app's icon shows it in our rounded square, whoever made the app
- [ ] An icon that is not a full square, or has see-through parts, is shown whole on a plain tile, and nothing of it is cut off
- [ ] Our own icons and those of the store's catalog look as they were drawn: no fringe, no second edge, one shadow
- [ ] The owner has said which it is to be, and kit/design/app-icons.md and a decision record hold it

## Log

- 2026-12-28T13:58Z asked: Should every app's icon be shown in the same rounded square, or may an app keep the shape its maker gave it? This is about the dock, the launcher and every other place that shows an app. Our own icons are rounded squares already. Apps from other makers come in many shapes: a circle, a bare drawing with nothing behind it, a square with sharper corners. You said today to assume one shape for now, so choice 1 is being built. You can still switch to 2 later, at little cost. How it is today: only an icon that fills its whole square is cut to our shape. Every other icon is shown as its maker drew it. With choice 1, a circle, a bare drawing or a square with other corners is shown whole, a little smaller, on a plain rounded square. The dock looks even, as on an iPhone. The cost: some well-known icons get a plain background that their makers did not draw. With choice 2, nothing is added to anybody's icon, as on a Mac until a few years ago. The cost: the dock looks uneven, and icons of different shapes also seem to be of different sizes. It makes no difference for apps that you install from our store, whoever made them: their icons are drawn as full rounded squares. It shows on apps that come from anywhere else. (1: One shape for all: other shapes are put on a plain rounded square; 2: Each as its maker drew it)
- 2026-12-28T14:02Z Sheet of eight shapes on a plain tile (three grays, three sizes) is being drawn in hosted job gh-52310595583; no code change yet.
- 2026-12-28T14:12Z Sheet drawn (hosted job gh-52312152879, pictures in the t2330-app-icon worktree under build/hosted-jobs/gh-52312152879/files/sheet: t2392--in-light.light.png and t2392--in-dark.light.png).
  - Proposed to the coordinator: plain tile #ebecef in light and #3a3b40 in dark, the picture's box at 80% of the tile.
  - No code change yet. The sheet's job script is build/t2392/sheet-job.sh in that worktree. Next: the coordinator's yes, then a branch from kit/joint-61a.
- 2026-12-28T14:16Z started
- 2026-12-28T14:16Z The coordinator's yes (14:13Z): plate #ebecef / #3a3b40, picture at 80% of the tile, a picture opaque over our whole shape is cut to it. Implemented on kit/t2392-icon-shape from kit/joint-61a at b791f3d1e. The veil is now always the tile (useAppIconVeil removed). Hosted job with types, tests, faults and the launcher's check started.
