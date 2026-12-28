---
id: T2192
title: Files — Distinguish removal during sleep from unplugging a disk across windows
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:42Z
parent: T2031
---

## Goal

Check what two Files windows can tell a person after a disk disappears during sleep, comes back with the same name or is ejected while the reader stays powered. Use the T2034 example records and the T2179 model. Check the latest shared state when replies are delayed or lost.

Identify which facts belong to a particular opening, which belong to an attachment and which can be announced only once across windows. Leave wording, notification ownership and mounting policy open. Work with generated examples only.

## Done when

- [x] Compare normal removal and loss of power during sleep, including old records, repeated updates, missing state and a fresh connection to an identical drive. Show a failing example for a stale safe-to-remove or mistaken removal warning.
- [x] Report what Files can infer from the service and what must come from Kit or OS. Leave a repeatable check with its limits for Apps review.

## Log

- 2026-12-27T20:36Z started
- 2026-12-27T20:36Z I will compare two generated window visits against the T2034 examples. The checks will keep attachment and opening identity separate from the display name, and compare replies against the latest shared state.
- 2026-12-27T20:37Z The service can report both a failed eject with end gone and a disappearance for one attachment. A sleep disappearance has its own flag. Neither the number of windows nor a newer written value counts events. The file retains at most 20 items per list and has no field saying a person already saw one.
- 2026-12-27T20:39Z The first 20 checks passed on the generated model. The two windows released their old visits and rejected four late callbacks. Home stayed usable. A reader still powered after done remained listed without an open folder.
  - The two deliberate mistakes marked an open replacement safe by name, and would have raised four unplug alarms during sleep from two windows and two updates. The shared view raised none.
- 2026-12-27T20:39Z checked: Compare normal removal and loss of power during sleep, including old records, repeated updates, missing state and a fresh connection to an identical drive. Show a failing example for a stale safe-to-remove or mistaken removal warning.
- 2026-12-27T20:40Z All 23 cases passed. Two pending notices delivered in reverse order yielded one shared claim. A queued notice was rejected on missing, unsupported, older, reopened, replaced or superseding state.
  - A fresh process cannot tell a previously announced event from one it missed. After 20 newer entries in each list, the same file also hid two earlier facts. Exactly-once delivery across restarts would need separate coordination.
  - Replay with python3 -I -B -S build/t2192/replay.py. The report separates the service fields from the generated ordering and conservative display rule. No device, service, UI or delivery system was exercised. Ready for Apps review.
- 2026-12-27T20:40Z checked: Report what Files can infer from the service and what must come from Kit or OS. Leave a repeatable check with its limits for Apps review.
- 2026-12-27T20:42Z Apps replayed all 23 generated cases at 6e327373a. The log matched exactly. Read the observer and the system record format.
  - The proposed display check rejects the stale notice on a same-name replacement. A shared observer suppressed all four false sleep warnings. No real device, live reader or user interface was exercised. Sent the case to Kit for T2035.
- 2026-12-27T20:42Z done

## Result

Two simulated Files windows dropped both old selections and ignored four late results. A stale eject success never applied to a same-name replacement. A sleep disappearance kept the write evidence without an unplug alarm.
The 23 examples distinguish an outcome from advice that is still current. Notices across process restarts and real disk behavior still need Kit and OS.
