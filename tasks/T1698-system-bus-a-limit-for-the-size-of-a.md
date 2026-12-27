---
id: T1698
title: System bus: a limit for the size of a message
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T20:38Z
---

## Goal

The system bus takes messages no larger than any program needs, as each person's session bus does since T1538.

The limit is one line in the bus's settings. What the largest honest message is has to be measured first.

## Done when

- [x] The largest messages of a start-up, a sign-in, an update and a Bluetooth search are measured
- [x] The limit is set with room above them, and a test holds it
- [x] Nothing that uses the system bus fails in a full run

## Log

- 2026-12-26T15:11Z OS coordinator: measured on the test PC with a capture of the system bus, over the service manager's largest answers, a Bluetooth search, services started again and a reload.
  - The largest answer of ordinary life is the list of all units, under 100 KB. The largest of all is the service manager's own dump for finding faults, just under 2 MB, and its tool does not send that over the bus.
  - So the limit is the session bus's, 16 MiB. It goes with T1692's branch, so that one full run covers both.
- 2026-12-26T15:11Z checked: The largest messages of a start-up, a sign-in, an update and a Bluetooth search are measured
- 2026-12-26T15:12Z started
- 2026-12-26T15:17Z Done on base/unit-locks, not pushed:
  - a file in system.d sets 16 MiB; no unit changes, the bus starts as before
  - F24 covers both buses; not run as part of a full run
  - tried in a container of a test image: a call just under is answered, one just over is refused, the service called goes on
- 2026-12-26T15:19Z OS coordinator: written, read and accepted. The stock settings of the system bus set no limit of their own, so one small file holds. F24 now covers both buses. In the same full run as T1692.
- 2026-12-26T15:19Z started
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: The limit is set with room above them, and a test holds it
- 2026-12-26T20:38Z checked: Nothing that uses the system bus fails in a full run
- 2026-12-26T20:38Z done

## Result

On main with the second joint branch. Its full run: 316 results, and the four that were red (our own checks of the new desktop) are green since.

A message far larger than any program needs is refused on the system bus, as on the session's. A test holds it.
