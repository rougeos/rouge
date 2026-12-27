---
id: T2121
title: Files — Check an early reply while Show waits for an unwatched folder
status: in-progress
owner: apps-show-read
area: apps
created: 2026-12-27
updated: 2026-12-27T15:57Z
parent: T1920
---

## Goal

During the List review a held read in the unwatched Show check occasionally received an early reply. The original and candidate both showed the failure on the Mac.

Determine which answer arrived and why. Separate test timing from an incorrect response in the app. Keep the rule that a positive answer needs the right item, visit, read and frame.

## Done when

- [ ] Reproduce or isolate the cause with controlled timing. Compare the current app and the List candidate and record which answer arrived.
- [ ] Show how to check both event orders and a replacement deterministically. Propose a focused correction if needed and preserve the original deadline and guarantees.

## Log

- 2026-12-27T15:57Z started: Tracing the answer to Show while the folder read is still held. Comparing the combined List before and after the first-row change.
