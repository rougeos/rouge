---
id: T1365
title: Files — Follow a removal refused while the Store is updating the app
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:36Z
parent: T1314
---

## Goal

T1314 needed a fresh read after a competing change completed. Check what a person can do in Files when the Store still owns the job and the first subsequent inventory is already out of date.

Use the current controllers and isolated generated replies. Keep the removal choice bound to the exact installation. Never call a real service or remove anything.

## Done when

- [x] Exercise a delayed competing job, changes in a second branch, cancellation, loss of the connection and closing one browser. Check the open question and a new attempt against the service calls and current installation.
- [x] Record the smallest reproducible consequence if a stale action survives, or show why the current checks suffice. Separate what the service guarantees from what the app displays.

## Log

- 2026-12-24T09:32Z started
- 2026-12-24T09:33Z Read the service admission and execution checks. A different active request for the same app can return Busy before the service reads the installation set. Update preserves the IDs. A changed secondary installation is a distinct control, outside the effects of a normal update.
  - Replaying the mounted Store with two Files browsers on be8139882. The controls delay a real List answer in transit and distinguish a new request from resubmitting the original question.
- 2026-12-24T09:34Z assigned: Files actions agent
- 2026-12-24T09:34Z 18 mounted cases passed. A delivered Busy led to refused and a List. A new explicit question while the Store was still preparing could receive Busy a second time, with no automatic retry. A lost answer followed Watch instead.
  - A new post-Busy question survived another browser reading a different secondary installation. Confirming that old question closed the fresh one before the preflight refused the changed target. Checking desktop notifications and the subsequent fresh action.
- 2026-12-24T09:36Z 23 scenarios passed twice with identical records. Even with a same-ID desktop notification, an obsolete question survived another window reading the replacement. An older delayed List could also open the old question after the new one. Choosing it dismissed the fresh question before preflight returned changed. No wrong removal reached the simulated recipient.
  - The narrow follow-up is to retire conflicting questions across visits when an authoritative List changes the target, and prevent an older conflicting read arriving last from re-opening it. Keep the current submission guard, preflight and service checks. A changed build alone should not retire the question.
  - Replay with bash build/t1365/replay. Evidence and OS references are in build/t1365/README.md. The service, delivery order and secondary replacement were generated. A normal Update preserves installation IDs.
- 2026-12-24T09:36Z checked: Exercise a delayed competing job, changes in a second branch, cancellation, loss of the connection and closing one browser. Check the open question and a new attempt against the service calls and current installation.
- 2026-12-24T09:36Z checked: Record the smallest reproducible consequence if a stale action survives, or show why the current checks suffice. Separate what the service guarantees from what the app displays.
- 2026-12-24T09:36Z The coordinator reproduced the same 23 traces. Two different installation sets can leave conflicting choices open. A later preflight prevented a wrong removal, while the current choice still had to be made again.
- 2026-12-24T09:36Z done
