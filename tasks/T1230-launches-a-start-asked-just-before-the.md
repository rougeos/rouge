---
id: T1230
title: Launches: a start asked just before the app ends is lost
status: done
owner: t1191-launch-token
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
---

## Goal

An app that asks for another app to be started and quits in the same turn starts nothing: the request has not left the ending app.

It can happen to a person: an app that opens something elsewhere and closes its last window right after. Found in T1191, by a probe in gh-51508769508. It is older than T1191.

Until it is repaired, the docs of startApp say to wait for its answer before quitting.

## Done when

- [x] Where the ending app drops the request is known, and said in the log
- [x] A start asked just before the app ends goes out, with a bound on how long the end waits; a check that fails without the repair
- [x] On main

## Log

- 2026-12-24T05:28Z started
- 2026-12-24T05:42Z Where it is dropped (probe gh-51518288695, the same order in three rounds): the start's own thread has found the app and is on its way to the bus when the quit's cleanup runs; nothing there knows of a start under way, the process ends and the call is never sent. A repair is proposed to the coordinator; nothing changed yet.
- 2026-12-24T05:47Z The coordinator's yes to the repair: a quit waits until requests under way are sent, 3 s at most in all, and not at all when a signal ends the app.
- 2026-12-24T05:52Z Coordinator's yes (#9498). Built on kit/t1230-quit-start (88e47af20): kit_core::apps::UnderWay counts a request until it returns, not only until the call is written (a kit app refuses a caller that has left the bus; said to the coordinator, #9500); closing waits for them 3 s from the quit, not on a signal. New part quit-start. Hosted job gh-51521443618: 20 quits before and after, the parts, two faults.
- 2026-12-24T05:57Z Answer of the coordinator to the changed term (message #9500): yes. A request is counted until it returns, not until it is written, because a kit app refuses a caller that has left the bus. The bound stays 3 s from the quit, over everything the closing waits for; the window is hidden and the name given up at once. The guide says that a quit just after a start of a slow app keeps the process that long.
- 2026-12-24T06:44Z checked: Where the ending app drops the request is known, and said in the log
- 2026-12-24T06:44Z checked: A start asked just before the app ends goes out, with a bound on how long the end waits; a check that fails without the repair
- 2026-12-24T06:44Z Done on kit/t1230-quit-start (4e91ec572), for the coordinator to review and land.
  - gh-51527820105: quit-start 0 failures twice; without the count, app, file, settings and deaf fail; with a signal's end waiting too, signal fails.
  - gh-51521443618 (same product code): 20 quits median 17.1 ms before and after; lifetime, closing, launch-token 0 failures; kit-core 382/0; interface and apps tests ok.
  - Not checked: macOS not compiled.
- 2026-12-24T06:50Z Accepted at 4e91ec572 and in the next tree (4ec556bb3). Read by the coordinator: a request counts until it returns, as agreed; 3 s in all from the quit; a signal's end waits for none. Its first build on macOS is the tree's next full run.
- 2026-12-24T07:44Z checked: On main
- 2026-12-24T07:44Z done

## Result

On main in f5b696c0b; kit run 51534947132 and desktop run 51534951840, read job by job, compiled on macOS for the first time there.
