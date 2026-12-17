---
id: T062
title: Canvas: clicks stopped working while the window stayed up
status: in-progress
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-17T05:08Z
---

## Goal

The owner (2026-12-16, evening): "In the canvas app, I can't click on sidebar items anymore." "I can't click on anything actually." The canvas on the owner's Mac had been open about 95 minutes, on main, in dev mode with the app's JavaScript on a worker. The process was alive at 0% CPU, its log had no error, the renderer's inspect socket still answered (title and a picture), but the canvas's control socket files (live-*.json and .sock) had disappeared from its run folder and no thread of the app's worker showed in a sample of the process. The last log lines were hot updates for two test files (one reported 22 minutes from save to frame, one 15 seconds). A restart fixed it. Find the cause, make it reproducible, fix it, and make the failure visible if the app's side ever stops again (a log line, and the window's busy state rather than a window that silently ignores input). The coordinator's evidence is in the gitignored build/kit-mac/incidents/ (the log and a two-second thread sample).

## Done when

- [ ] The cause, stated with evidence; a check that reproduces it and fails before the fix.
- [ ] If the app's worker stops or stops answering, the log says so and the window shows it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T05:08Z started
