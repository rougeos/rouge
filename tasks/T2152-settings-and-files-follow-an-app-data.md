---
id: T2152
title: Settings and Files — Follow an app data change across separate readers
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:40Z
parent: T498
---

## Goal

Connect the Settings controller trial from T2145 and the Files admission check from T2146 to the Kit account interface on ff24632d0. Use the public testing service with generated rows and two independent readers.

See what a pending Files edit does when Settings turns editing off, including when Files only observes the subsequent on revision. Separate the service response from the moment each reader learns of a change. No live service or UI change.

## Done when

- [ ] Use the Kit call and watch with no manually added switch fields. Check an ordinary change and a rapid off and on. Record which revisions the two readers see before a pending edit could be sent.
- [ ] Exercise a delayed or lost reply, check that it cannot trigger a retry or authorize a retired edit, and report what needs an installed check. Leave a small repeatable example.

## Log

- 2026-12-27T17:40Z started
