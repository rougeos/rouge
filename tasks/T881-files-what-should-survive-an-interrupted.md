---
id: T881
title: Files — What should survive an interrupted copy or move?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T15:13Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T799
---

## Goal

D524 calls for a report when Files restarts after an interruption. The choice here is how much information Files keeps so a person can identify the affected items.

A crash can happen just after the destination appears. An outstanding entry means the result is uncertain. It must never trigger an automatic retry or deletion.

## Choice

After a crash, should Files show which copies or moves might be unfinished?

I recommend saving source and destination paths in the private Files database until each result is confirmed or you dismiss its recovery notice. That lets you check where the file ended up. Backups may retain those names.

Keeping only counts avoids storing paths but leaves you to find the affected files. Neither option automatically repeats a copy or deletes anything.

1. Show each affected transfer with its source and destination.
2. Show only how many copies and moves need checking.

Lean: 1

## Done when

- [ ] Record the recovery and retention choice before adding transfer data to the Files database. Keep ordinary Quit and the running queue independent.

## Log

- 2026-12-23T15:13Z started
- 2026-12-23T15:13Z asked: After a crash, should Files show which copies or moves might be unfinished? I recommend saving source and destination paths in the private Files database until each result is confirmed or you dismiss its recovery notice. That lets you check where the file ended up. Backups may retain those names. Keeping only counts avoids storing paths but leaves you to find the affected files. Neither option automatically repeats a copy or deletes anything. (1: Show each affected transfer with its source and destination.; 2: Show only how many copies and moves need checking.)
