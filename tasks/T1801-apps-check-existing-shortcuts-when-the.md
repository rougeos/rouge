---
id: T1801
title: Apps — Check existing shortcuts when the desktop uses Command
status: in-progress
owner: Apps shortcut review
area: apps
created: 2026-12-26
updated: 2026-12-26T21:39Z
parent: T1796
---

## Goal

Kit reproduced Command-C replacing selected text on the desktop. T1796 is correcting the platform mapping. Check our existing apps for shortcuts and tests that would still expect Control or select the wrong action.

Use the current command tables and generated inputs. Keep the PC key and other applications’ behavior open. Leave changes to shared controls to Kit.

## Done when

- [ ] Compare the command declarations, raw key handlers and relevant tests in the current apps with the proposed desktop mapping. Show which behavior follows Kit automatically and which needs an app change.
- [ ] Exercise the affected cases with generated events where possible. Report the smallest corrections with source locations and distinguish these checks from real text input in the installed desktop.

## Log

- 2026-12-26T21:39Z started
