---
id: T829
title: Compositor: tell an app its new scale before drawing the next picture
status: done
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T13:18Z
---

## Goal

When a window's scale changes (a window shrunk to fit, a move to another display), the compositor draws the next picture first and tells the app its new scale afterwards. The app therefore starts its sharp picture one drawing later than it could.

Measured on a busy Linux machine: the turn that makes the switch takes 45 to 95 ms at the median, and the app hears only after it. Nobody loses anything today; it is a small gain in how soon a window is sharp again.

## Done when

- [ ] The new scale is sent before the next picture is drawn, and the check says by how much sooner the app hears

## Log

- 2026-12-23T13:18Z done

## Result

The same as T830, filed a few minutes apart. T830 stays.
