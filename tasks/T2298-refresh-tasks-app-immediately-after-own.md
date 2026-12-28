---
id: T2298
title: Refresh Tasks app immediately after own writes
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T06:25Z
---

## Goal

When the owner submits an answer, posts a thread reply, or creates a task in the Tasks app, the UI waits for FolderWatch's fs.watch event before clearing the sending state and updating the view.

Measured on the owner's Mac while macOS fseventsd is under load: tools/task finishes in ~50 ms and stat'ing the folder takes ~6.5 ms, but fs.watch takes ~4.1 seconds to deliver the file event.

Have FolderWatch refresh the written file (or flush a targeted check) immediately after answerWith, replyWith, and createWith succeed, so the app reflects its own writes in milliseconds without waiting on OS file-watch latency.

## Done when

- [x] answerWith, replyWith, and createWith trigger an immediate FolderWatch refresh on success (without breaking the single-writer / read-from-disk rule)
- [x] Automated test verifies the store updates immediately on own write without waiting for fs.watch or the 60 s rescan
- [x] Updated Tasks app restarted for the owner after verification

## Log

- 2026-12-28T05:46Z started
- 2026-12-28T05:46Z The app reads its folder itself as soon as its own write has ended, for an answer, a message and a new task (branch kit/t2298-answer-at-once, 50d81f1dc). The test's window hears nothing from the system: it is green five times of five, and red with the reading taken out. All 61 plain tests of the app pass.
  - The owner's running app gets it as soon as nothing is typed in it and nobody has touched the Mac for 40 seconds. It goes into the next build.
- 2026-12-28T05:46Z checked: answerWith, replyWith, and createWith trigger an immediate FolderWatch refresh on success (without breaking the single-writer / read-from-disk rule)
- 2026-12-28T05:46Z checked: Automated test verifies the store updates immediately on own write without waiting for fs.watch or the 60 s rescan
- 2026-12-28T05:48Z checked: Updated Tasks app restarted for the owner after verification
- 2026-12-28T05:48Z The owner's app runs with it since 05:48Z. The system's file watcher was started afresh too. What is left is the landing with the next build.
- 2026-12-28T05:57Z In the next build, whose whole run is under way (52235475807).
- 2026-12-28T06:25Z done

## Result

On main with the fifty-first build (31662a925). What the owner sends in the Tasks app shows as soon as the file is written, without waiting for the system to tell of the change.

The owner's own Tasks app has it since 2026-12-28T05:48Z.
