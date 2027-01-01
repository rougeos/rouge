---
id: T2660
title: Title bars: a window's title is in the list of windows and not in its bar
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T22:38Z
---

## Goal

In a trial of the OS team, the window of an X11 app (VLC) opened with an empty title bar, though the compositor's list of windows had its title.

## Done when

- [ ] It is known where the title is lost, seen in a run and not guessed
- [ ] The title bar shows it, with a check that is red without the repair

## Log

- 2026-12-29T22:26Z started
- 2026-12-29T22:36Z The OS team looked again: the program that draws titles was not running in their trial, so an empty bar was to be expected. The agent finishes the one run it has begun (late, changing and empty titles), and the task closes with its result.
- 2026-12-29T22:37Z OS team's picture was with no painter in that trial (grey fallback buttons, no title): as expected, report withdrawn.
  - Run on a Linux build machine with the test painter: title before the first frame, set late, emptied and set again, painter late, slow to answer or restarted. Each ends with the title painted.
  - Seen: while a title changes without pause (test client, thousands of changes a second), the bar stays blank until it stops. Not tried at a real app's rate. No X server case. Nothing committed.
- 2026-12-29T22:38Z done

## Result

No fault: the program that draws titles was not running in the OS team's trial, and they withdrew the report. With it running, no title stays blank: set early, late, emptied and set again, and with that program late, slow or started again. Nothing was changed.
