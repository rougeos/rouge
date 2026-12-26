---
id: T1722
title: Apps: an update that starts when nobody is there gets time before the computer sleeps
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T16:37Z
parent: T1642
---

## Goal

An app update that begins because nobody uses the computer can finish.

Since T1642 the service updates an open app when the login service says that nobody is there. The computer goes to sleep two minutes after that (D430), so a larger update is cut in the middle, and an app that is open all day, such as a browser, may wait a long time for its update.

To find out first: how long real updates take, and what a sleep in the middle does to one. A likely form: while such an update runs and the charger is connected, the service asks the login service to wait with the sleep, for a few minutes at most; on battery it does not.

## Done when

- [ ] Measured: how often an update started at that moment is finished before the sleep, with three apps of different size
- [ ] An update cut by a sleep goes on or starts again by itself after the wake
- [ ] On the charger the sleep waits for a running update, with an end; on battery it does not
