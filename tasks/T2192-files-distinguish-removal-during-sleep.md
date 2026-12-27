---
id: T2192
title: Files — Distinguish removal during sleep from unplugging a disk across windows
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:36Z
parent: T2031
---

## Goal

Check what two Files windows can tell a person after a disk disappears during sleep, comes back with the same name or is ejected while the reader stays powered. Use the T2034 example records and the T2179 model. Check the latest shared state when replies are delayed or lost.

Identify which facts belong to a particular opening, which belong to an attachment and which can be announced only once across windows. Leave wording, notification ownership and mounting policy open. Work with generated examples only.

## Done when

- [ ] Compare normal removal and loss of power during sleep, including old records, repeated updates, missing state and a fresh connection to an identical drive. Show a failing example for a stale safe-to-remove or mistaken removal warning.
- [ ] Report what Files can infer from the service and what must come from Kit or OS. Leave a repeatable check with its limits for Apps review.
