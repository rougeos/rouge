---
id: T800
title: Files — Copy between open folders with progress and safe cancellation
status: queued
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T12:18Z
parent: T797
---

## Goal

Files needs byte progress for copy and move dialogs. T726 and T727 cover a fast same-volume rename. For copying, start with generated local files, exact names and two already open directories. Keep the UI responsive.

Propose the smallest cancellable Kit operation. Detect conflicts, preserve existing destinations and distinguish bytes written from the final commit. Leave any source deletion for a separate move decision.

## Done when

- [ ] Report completed bytes, total if known, final success and failure. Check interruption, unsupported entries, conflict, partial writes and source changes.
- [ ] Agree with Apps on what can be shown safely and measure progress overhead on generated data. No new access or privileged service.

## Log

- 2026-12-23T12:18Z assigned: t641-rename
