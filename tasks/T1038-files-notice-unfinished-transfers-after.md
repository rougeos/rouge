---
id: T1038
title: Files — Notice unfinished transfers after the browser closes
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:56Z
parent: T856
---

## Goal

T1035 reproduced a copy joining an empty queue after the last browser closed. Make the need for a dedicated window follow the live queue and the active browser and separate transfer views. Keep the reader available for the entire session, including a windowless start.

Follow D524 without choosing the initial presentation in T797. Work on the nonvisual controller and its session lifetime. T856 covers native display and the Quit prompt after design review.

## Done when

- [ ] Use one existing queue. With no browser, notice an admitted job immediately, even after a dismissal or refused Open. A cancelled or stale preparation creates no work. Ignore completed jobs and count pending conflicts and finalization until the terminal result.
- [ ] Keep visible separate transfers separate. A chooser or a saved database key cannot stand in for a browser. Cover reopening, changing which jobs have their own window, stale callbacks and shutdown. Check that no idle timer or extra producer is left.
- [ ] Exercise the real session with a controlled view and queue. Check the Files suite and both Linux targets before landing. Keep the actual native window test in T856.

## Log

- 2026-12-23T20:55Z started: Building the nonvisual transfer controller and replaying the T1035 late admission with the real Files session.
- 2026-12-23T20:56Z A live session reader needs only a yes or no answer. It can check unfinished queue entries without sampling the speed meter or running a clock.
  - I will mount it around real Files startup in the controlled view, including startup without a window. T856 can mount the same hook with its approved view.
