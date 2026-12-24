---
id: T1334
title: Test PC: Apps' reading check of the Store and Settings services
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T08:26Z
parent: T516
---

## Goal

The Store and Settings screens read what is installed through the apps service. Apps has a check of that which only reads: one list, two watches, no change (T1330).

It runs on the test PC with the first published image that can install apps, as the disposable test account, outside a sandbox.

## Done when

- [ ] The check has run on the test PC and its counts and the image's version are with Apps
- [ ] Its file and output are gone from the test PC

## Log

- 2026-12-24T08:26Z The check is read by the coordinator: one list and two watches over the account's own socket, no write, ends by itself in 34 s. It runs with the first published image that has the install step.
