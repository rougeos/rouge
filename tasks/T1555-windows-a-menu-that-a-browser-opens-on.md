---
id: T1555
title: Windows: a menu that a browser opens on the press brings its window forward at once
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T16:53Z
parent: T275
---

## Goal

A press on a window that is not in front goes to its app first, and the window comes forward when the button is let go, or at once if the app answers the press with a menu (D213).

The compositor knows such a menu by its grab. A browser built on Chromium takes no grab for the menu of its page, so its window comes forward only at the release: with the button held, the menu stands over a window that looks inactive, and the menu bar names another app or none.

Found on the test PC on 2026-12-25 by the OS coordinator, with the log of the grabs on. Nothing is lost by it: the menu works, held and clicked.

A design to try: a popup that the window's own app shows while the press is still held counts as the answer, grab or none. A tooltip and the start of a drag are the cases to keep out.

## Done when

- [ ] With the button still down, a window behind whose app opens a menu without a grab is in front, looks active and is named in the menu bar
- [ ] A drag out of a window behind still leaves it behind, and a tooltip brings no window forward
- [ ] Checked with a real browser on the test PC
