---
id: T2210
title: Framework: the first click on a window behind does not delete or move the caret
status: in-progress
owner: t2210-first-click
area: kit
created: 2026-12-27
updated: 2026-12-27T23:10Z
---

## Goal

Decided in D213: a click on a window behind another brings it forward; text and destructive buttons do not act on that first click.

The compositor's half is built. The framework's is not: today a Delete button in a window behind acts at once.

The plan is `desktop/compositor/docs/proposals/first-click.md`, section 11, stages F1 to F3.

## Done when

- [ ] A press that brings a window forward is marked as such where presses are dispatched, on Linux under our compositor and on macOS; no app writes the rule
- [ ] Such a press does not act on a destructive button and does not move a text's caret; it does act on what the record names
- [ ] Checks under our compositor and on macOS, each seen failing first; the guide for app authors says what a first click does

## Log

- 2026-12-27T21:44Z assigned: t2210-first-click
- 2026-12-27T22:57Z Read the record, the proposal's section 11 and today's press path. The renderer already classifies an activating press (Tx::press_activation; macOS through acceptsFirstMouse:, ours through the press arriving before the keyboard), so macOS needs no new mark. Page of plan sent to kit-coordinator.
- 2026-12-27T23:04Z started
- 2026-12-27T23:10Z Implemented on a trial: a renderer patch (kit/patches/rune/proposed/activating-press-waits.patch) and the kit changes. Measuring what waits under the rule before writing checks: 10 behavior shards and a types/tests job, hosted (gh-52186056551 and gh-52186071214 to gh-52186135782).
