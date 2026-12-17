---
id: T001
title: Window frame drawn by the framework
status: done
owner: components agent
area: kit
created: 2026-12-01
updated: 2026-12-04T16:20Z
---

## Goal

A window frame of our own in the manner of the classic Mac frame: three controls, a centered title, a toolbar area that joins the title bar.

## Done when

- [x] The frame and its states on the canvas.
- [x] Snapshots in light and dark.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-01T10:02Z started
- 2026-12-02T15:40Z the controls answer presses in a 20 pt square
- 2026-12-04T16:20Z done

## Result

Built in `kit/packages/components/src/Window.tsx`, with a canvas entry for each state.
