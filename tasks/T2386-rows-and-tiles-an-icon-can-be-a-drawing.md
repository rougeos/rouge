---
id: T2386
title: Rows and tiles: an icon can be a drawing in colors
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T13:29Z
parent: T775
---

## Goal

Files shows the new folders, and after them the icons for kinds of file, in its list, its columns and its grid.

Today a row of Table, a row of List and a tile of IconGrid take a sign in one color, or a picture whose corners are rounded and which has a hairline around it, as a thumbnail has. The new folders (T1907) and the kinds of file (T1128) are neither: they are drawings in several colors, with their own outline.

The owner chose the folders on 2026-12-28 and wants them in the dock and in Files.

## Done when

- [ ] A row of Table, a row of List and a tile of IconGrid draw an icon in colors, such as a folder or a kind of file, at 16, 64 and 96 points, with no corner and no hairline of a thumbnail
- [ ] On a selected row the icon has the look that its drawing names for it, and a thumbnail or an app's picture is as before
- [ ] A long list scrolls as smoothly as with today's icons, measured on both, and a check goes red with the change taken out

## Log

- 2026-12-28T13:24Z assigned: t2386-drawn-icons
- 2026-12-28T13:25Z started
- 2026-12-28T13:29Z Read how a row gets its icon and its picture today, and how the new folders are drawn (T1907).
  - a row's record holds an icon in one ink by a shared number, or decoded pixels by theirs. A file's bytes cannot stand in it: they are decoded after the row is drawn, and a row is whole in its first frame
  - the folders are an SVG with gradients, masks and soft shadows, written in the accent. So something has to make their pixels before the rows are drawn
  - a trial on a hosted runner measures how long that takes for the four folders at each size
  - the form in which a drawing is handed over is with t224-icons: one object a kind, asked for its SVG by size, accent and whether it lies on the accent
