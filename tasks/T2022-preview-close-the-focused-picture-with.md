---
id: T2022
title: Preview — Close the focused picture with the standard shortcut
status: in-progress
owner: Preview commands agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:59Z
parent: T1417
---

## Goal

The two-window study in T2020 accepted a close event, but the shortcut did not request one. Compare the standard action in Files (T1770) with the private viewer entry.

Check which window receives the request and what remains open using generated inputs. Keep the live Preview design, native host and installed package unchanged.

## Done when

- [ ] Reproduce the missing close request on the private two-window baseline. Compare the standard command used by Files in a separate copy.
- [ ] Exercise the focused shortcut, acknowledgement and stale events in both orders. Keep other commands and the surviving viewer working.
- [ ] Replay the comparison with the reviewed reader. Record the remaining native shortcut, focus and exit checks.

## Log

- 2026-12-27T09:59Z started
