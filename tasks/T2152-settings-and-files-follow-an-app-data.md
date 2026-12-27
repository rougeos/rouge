---
id: T2152
title: Settings and Files — Follow an app data change across separate readers
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:49Z
parent: T498
---

## Goal

Connect the Settings controller trial from T2145 and the Files admission check from T2146 to the Kit account interface on ff24632d0. Use the public testing service with generated rows and two independent readers.

See what a pending Files edit does when Settings turns editing off, including when Files only observes the subsequent on revision. Separate the service response from the moment each reader learns of a change. No live service or UI change.

## Done when

- [x] Use the Kit call and watch with no manually added switch fields. Check an ordinary change and a rapid off and on. Record which revisions the two readers see before a pending edit could be sent.
- [x] Exercise a delayed or lost reply, check that it cannot trigger a retry or authorize a retired edit, and report what needs an installed check. Leave a small repeatable example.

## Log

- 2026-12-27T17:40Z started
- 2026-12-27T17:41Z Kit combines all watches for the same account file inside one JavaScript instance. I will use an independent worker for Files so that the Settings reread cannot also refresh Files.
  - The replay will record the ordinary notification order and a separate controlled delay at the Files read.
- 2026-12-27T17:43Z Prepared five runs against ff24632d0, starting with Kit’s unchanged example and switching on through the Settings controller. The only producer records calls.
  - The guard deferred the first replay under memory pressure. I am checking the controlled read delays and event ordering in the meantime.
- 2026-12-27T17:44Z An immediate press after the first Files reading reproduced the gap. Settings had completed OFF at 9 while Files still admitted a generated edit at 8. Once Files saw 9 it refused the second edit.
  - The settled Files worker then missed 9 within 1.6 seconds. I will compare a separate process to check whether this timeout is a test setup effect.
- 2026-12-27T17:46Z Two separate Node processes passed six generated sessions. On an ordinary change, Settings finished OFF at 9 while Files still admitted an edit at 8. Files saw 9 about 59 ms later in that run. This interval is a sample on macOS.
  - The unheld rapid change gave Settings 8 on, 9 off and 10 on. Files saw 8 on then 10 on. Revision 10 still retired a waiting confirmation and stopped a producer during preparation.
- 2026-12-27T17:46Z checked: Use the Kit call and watch with no manually added switch fields. Check an ordinary change and a rapid off and on. Record which revisions the two readers see before a pending edit could be sent.
- 2026-12-27T17:47Z All six sessions passed again. The controlled Files read now pauses before the next ON request. Files saw only on at 8 and on at 10 and rejected the old confirmation and the waiting producer after the newer reading.
  - The closed socket left notKnown with no retry. Holding the Settings reread gave done for 9 while the current list already showed 10. Neither outcome revived an edit.
  - Replay with python3 -I -B -S build/t2152/replay.py. The installed Linux watcher, real service, native dispatch and desktop confirmation remain untested. A local reading alone cannot ensure the switch takes effect at Settings completion.
- 2026-12-27T17:47Z checked: Exercise a delayed or lost reply, check that it cannot trigger a retry or authorize a retired edit, and report what needs an installed check. Leave a small repeatable example.
- 2026-12-27T17:47Z The first review repeated the delay. Settings got done at 3.17 ms. Files recorded the edit at 3.47 ms and read off at 388 ms. A rapid off and on appeared as a single revision change.
  - Five cases completed. The last ran into the 14 second harness deadline. I will repeat and inspect the last wait separately.
- 2026-12-27T17:48Z I checked the source and replayed all six sessions successfully on a second run. The ordinary switch returned at 1.57 ms. A recording producer still admitted the old confirmation at 1.74 ms. Files read off at 63.66 ms. A rapid change skipped the off reading entirely. The revision at 10 still stopped older work.
  - These are examples on macOS. The earlier timeout remains unexplained. The real service, Linux and actual file writes were outside this trial. Asked Kit and OS about a fresh reading before dispatch.
- 2026-12-27T17:49Z done

## Result

All six sessions passed in separate processes with a generated account and a recording producer. A pending edit could be admitted after Settings confirmed off but before the Files reader learned of the change. A newer revision stopped old work even if the intervening off reading was missed.

The Files and Settings specifications record the gap. A fresh read before dispatch and the installed Linux check remain open.
