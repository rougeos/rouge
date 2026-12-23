---
id: T950
title: Files — Check a failed window refresh while a rename finishes
status: queued
owner: Files window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:51Z
parent: T903
---

## Goal

A successful rename or new folder selects its result only if the person has not moved on. The live window query can fail while handling a committed change. Check whether that can hide a visit to another folder or prevent other views from hearing about the change.

Kit T514 isolates a reader error from a saved write. Verify Files’ own subscribers under that behavior. A logged reader failure must never prompt a duplicate filesystem operation.

## Done when

- [ ] Simulate an external update during a pending edit, an error while reading the new row and a subsequent recovery. Check both selection and notification. Report whether a stale update is possible.
- [ ] Keep a saved change separate from a failed observation. Check ordinary navigation, sort-only changes, cancellation and a second reader. If a change is needed, review the regression test and run both Linux targets.
