---
id: T2210
title: Framework: the first click on a window behind does not delete or move the caret
status: queued
owner: t2210-first-click
area: kit
created: 2026-12-27
updated: 2026-12-27T21:44Z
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
