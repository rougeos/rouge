---
id: T1334
title: Test PC: Apps' reading check of the Store and Settings services
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T09:27Z
parent: T516
---

## Goal

The Store and Settings screens read what is installed through the apps service. Apps has a check of that which only reads: one list, two watches, no change (T1330).

It runs on the test PC with the first published image that can install apps, as the disposable test account, outside a sandbox.

## Done when

- [x] The check has run on the test PC and its counts and the image's version are with Apps
- [x] Its file and output are gone from the test PC

## Log

- 2026-12-24T08:26Z The check is read by the coordinator: one list and two watches over the account's own socket, no write, ends by itself in 34 s. It runs with the first published image that has the install step.
- 2026-12-24T09:13Z From Apps (09:13Z): run the reading check once, with nobody changing a setting meanwhile. An answer of "different" is kept as not conclusive and not repeated: two readers can be a moment apart during a change, which Apps looks at on its side.
- 2026-12-24T09:20Z Apps' corrected check replaces the first one, which has not run here: b1fd00f864c9b2c5, read by the coordinator.
  - Two readings that differ now start the 120 ms wait again, and only a difference that lasts is reported.
  - What it may ask the service is unchanged: one List and two Watch, nothing that changes anything.
- 2026-12-24T09:27Z Ran once on the test PC, 09:28Z, with nobody at the account: matched, exit 0. Image 1.20261224.4875, x86_64.
  - 4 apps installed, no job, updates on in both readings; one List and two Watch.
- 2026-12-24T09:27Z checked: The check has run on the test PC and its counts and the image's version are with Apps
- 2026-12-24T09:27Z checked: Its file and output are gone from the test PC
- 2026-12-24T09:27Z done

## Result

Matched on the test PC; Apps has the counts and the image's version. The file went in through a pipe and was never stored there.
