---
id: T1867
title: Files — Recheck recovery requests after the transfer record commits
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:21Z
parent: T1155
---

## Goal

T1862 found that Retry and Keep Both can start a new lookup with the old proof. It did not include the saved queue. Trace the Files part of this problem through the existing durable handoff. A late action on a conflict or failed job must not open a replacement installation from an obsolete confirmation.

Keep this trial private and independent of Kit T1865. Use generated data and a recording producer. No real file operations, UI, service or schema changes.

## Done when

- [ ] Check what Files can still stop before dispatch if the installation changes during submission, waiting, claim and restart. Include old callbacks from another window, an unrelated request and a restored session. Do not assume an earlier waiting row is still waiting.
- [ ] Identify the smallest place to bind confirmation to the attempt. Show a failing control and a private comparison preserving live results, Stop and ordinary copy behavior. Separate this from the native open ordering that belongs to Kit T1865.
