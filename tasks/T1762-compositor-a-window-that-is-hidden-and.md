---
id: T1762
title: Compositor: a window that is hidden and shown again keeps the title bar it asked for
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-26
updated: 2026-12-26T21:05Z
---

## Goal

An app may hide its window by taking its picture away and show the same window again later. After that our title bar is gone, although the app asked for it and took nothing back.

It was seen on 2026-12-26 in the work on T1739, and tried once by hand.

Why: when a window is hidden, the library under the compositor puts the window's role back to its start, the wish for a title bar with it. The compositor sets that wish only when the window is made and when the app asks. So at the next showing the app is told to draw its own bar.

Most toolkits make a new window instead and do not meet it. An app that cannot draw a bar of its own has none then: no close button, and nothing to move it by.

## Done when

- [x] The last wish of the client is kept and put before the next first configure after an unmap, for both decoration protocols
- [x] Checks seen red: hidden and shown again a window has the frame it had, one that asked for none has none, one whose decoration object went meanwhile has none
- [x] Read by the coordinator and on main, after a whole run on both processor types

## Log

- 2026-12-26T19:29Z started
- 2026-12-26T19:29Z Begun on kit/t1762-title-bar: the client's last word is kept with the window and put back at the commit that hides it.
- 2026-12-26T19:35Z ee45f792e on kit/t1762-title-bar. Eleven cases in server_frames, hidden and shown again twice each: five are red with the source as it was.
  - Four faults put in one at a time are each red: put back only at the next first configure (a window maximized while hidden is 28 points too high), KDE's protocol left out, a decoration object that went, and a word said while hidden.
  - What a maximized or a fullscreen window does today, unchanged: hidden and shown again it is a normal window, and its size from before is not kept. With a session's name it comes back maximized.
  - Trials on both processor types are started.
- 2026-12-26T19:35Z checked: The last wish of the client is kept and put before the next first configure after an unmap, for both decoration protocols
- 2026-12-26T19:35Z checked: Checks seen red: hidden and shown again a window has the frame it had, one that asked for none has none, one whose decoration object went meanwhile has none
- 2026-12-26T19:53Z Ready to be read: c49751204, main merged. Trials gh-51997989303 (arm64) and gh-51998000743 (x86_64) green: 451 unit tests, clippy, and nineteen families of the check on pixman.
- 2026-12-26T20:02Z The coordinator read the change (ee45f792e) and both trials' counts, the same on both processor types: accepted. It goes in with the build after the thirty-first; the whole check with both painters runs there.
- 2026-12-26T21:05Z checked: Read by the coordinator and on main, after a whole run on both processor types
- 2026-12-26T21:05Z done

## Result

A window that is hidden and shown again keeps the title bar it asked for, by both ways an app can ask. On main (29a9b5617), after a whole run on both processor types.
