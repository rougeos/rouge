---
id: T1144
title: Files — Recheck the original file before carrying out a delayed rename
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:11Z
parent: T634
---

## Goal

Keep the original window, visit, parent folder and chosen item with a rename that waits. Use the existing Files and Kit identity checks for a local move. Refuse a stale choice before making the change. Never replace a destination.

Apply the findings of T1143 to the nonvisual writer only. Keep the T634 design isolated and the current browser read-only.

## Done when

- [ ] Check replacement under the same name, another visit to the same folder, a competing destination, successful changes, conflicts and no usable identity. Preserve byte names and the selection behavior of T715.
- [ ] Cover a completed change whose result cannot be confirmed. Keep it completed without an automatic retry or undo. Document the final limits of the check.
- [ ] Review the change and run the relevant Linux checks on both architectures before landing.

## Log

- 2026-12-24T01:11Z started: Reviewing the writer for a delayed rename using the existing Kit move and Files transfer checks.
