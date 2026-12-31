---
id: T2388
title: Tasks: avoid Vite timeouts when opening a website preview
status: done
owner: branding-coordinator
area: branding
created: 2026-12-28
updated: 2026-12-28T13:50Z
parent: T1645
---

## Goal

Make previews start reliably, especially the home page on the owner’s machine under load. Keep the task thread, live edits and cleanup on close.

Owner, 2026-12-28

"I'm getting a vite server timeout when trying to open the homepage from the tasks app."

## Done when

- [x] Measure startup through the Tasks launcher and identify what makes it slow.
- [x] A slow start can open without losing the task, and closing or failing stops the server.
- [x] Check the real homepage off screen, verify the web build and land the fix.

## Log

- 2026-12-28T13:38Z The owner’s latest launch took 39 seconds of the 45 allowed by Electron. It now returns HTTP 200 in 113 ms and shows the expected page. Leaving that session untouched and measuring an isolated copy.
- 2026-12-28T13:38Z Owner, 2026-12-28
  - "It ended up working. Maybe we need a longer timeout."
- 2026-12-28T13:42Z Two startup limits needed to move together. The launcher now allows 150 seconds, including 120 for Vite. The first page request gets that remaining time instead of being abandoned every 1.5 seconds. Testing with a deliberately slow server and a separate crash.
- 2026-12-28T13:44Z Measured the homepage through the off-screen Tasks launcher at 38.8 seconds. Vite accepted the first connection at 22.5 s and replied at 29.0 s. That 6.5 s render exceeded the old 1.5 s request limit. The page returned 200, with its heading and task thread present.
  - A separate tiny page took 67.6 s to open despite a 2.2 s server response. The Mac had load 89 on 10 cores and 10.9 GB of swap in use. Flagged contention to the lead and allowed three minutes for the full launcher including the window.
- 2026-12-28T13:44Z checked: Measure startup through the Tasks launcher and identify what makes it slow.
- 2026-12-28T13:45Z Passed the off-screen checks with a 44 s server start and a 3 s first response. The request completed uninterrupted. A crashing Vite failed within 15 s. Reuse, route change, window close, forced exit, worker cleanup and the hosted page path passed. Signed branch 19be77ae5 is on the web workflow.
- 2026-12-28T13:45Z checked: A slow start can open without losing the task, and closing or failing stops the server.
- 2026-12-28T13:46Z Web run 52307711569 passed the production build, typecheck, help tests and assets on 19be77ae5. Signed merge f65c34ca9 is on main. Running the real homepage once more through the launcher on main.
- 2026-12-28T13:49Z The first run from main reached Vite in 22.5 seconds and received the first response at 30.2 s. Then the hidden Electron shell stalled during renderer startup and hit the outer three-minute guard. Load reached 119. Checking how macOS schedules the hidden renderer before calling this resolved.
- 2026-12-28T13:50Z A timed diagnostic launch took 17.5 s. The unmodified main launcher then took 18.5 s on a fresh task, with the page returning HTTP 200, the expected heading and a readable thread. Both closed cleanly. The lead traced the severe contention to four heavy jobs overlapping on the build machine and asked teams to serialize them. Keeping normal window handling intact.
- 2026-12-28T13:50Z checked: Check the real homepage off screen, verify the web build and land the fix.
- 2026-12-28T13:50Z done

## Result

Landed f65c34ca9. Vite has two minutes for the first response, and the launcher has three minutes including the window. Early exit still reports failure. Confirmed the real homepage and thread from main in 18.5 s. Excessive simultaneous builds can still delay the window.
