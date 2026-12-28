---
id: T1997
title: Task Manager — Measure active readers after each window closes
status: done
owner: Task Manager reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:32Z
parent: T506
---

## Goal

Use the shipped activity controller over generated readings. Check whether two readers of the same service duplicate polling or leave work behind when the last closes.

A new reader must not show an old CPU baseline as current. Keep all work private and avoid live processes or actions.

## Done when

- [x] Count running and name observers or requests with two readers, one survivor and zero readers. Try both close orders, an idle interval and a return after activity changed.
- [x] Review the measurement boundaries, repeat the check and give Kit a small example if an observer stays alive.

## Log

- 2026-12-27T07:29Z started: Check sharing and release of running and name observers on generated readings, including CPU after both windows close.
- 2026-12-27T07:30Z The shipped controller reads running activity and installed names separately. Kit polls in a worker and only publishes changes.
  - I will count observer lifetimes and worker exits against generated files. In-memory helper streams can exercise the real names reader without starting a process.
- 2026-12-27T07:31Z Both close orders shared one running observer, one polling worker and one names stream. The worker exited and Kit closed the simulated helper input after the last close.
  - A new reader saw the updated memory reading with CPU unknown. After an unchanged interval CPU was zero, then positive after new work.
- 2026-12-27T07:31Z The repeated trial passed with two worker starts and two exits per close order, including the return. Both sources reset to unknown. A late name from the old stream was ignored.
  - Run bash build/t1997/replay. Counts cover the real worker and the request to close the names stream. No native names process ran.
- 2026-12-27T07:31Z checked: Count running and name observers or requests with two readers, one survivor and zero readers. Try both close orders, an idle interval and a return after activity changed.
- 2026-12-27T07:32Z I checked the worker implementation and repeated both close orders. The observations matched, including the change after an idle interval, worker exits, the new CPU baseline and rejection of a late name. The test used a 60 ms interval and memory streams for the names helper. No observer stayed behind.
- 2026-12-27T07:32Z checked: Review the measurement boundaries, repeat the check and give Kit a small example if an observer stays alive.
- 2026-12-27T07:32Z done

## Result

Two readers in one process used one activity worker. The last close ended it and closed the names stream. The returning reader saw current memory and waited one interval for CPU. This covers generated inputs and the real worker. The native helper’s exit and the installed window remain untested.
