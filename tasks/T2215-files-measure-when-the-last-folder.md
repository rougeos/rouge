---
id: T2215
title: Files — Measure when the last folder reader releases a disk on Linux
status: queued
owner: apps-files-version
area: apps
created: 2026-12-27
updated: 2026-12-27T21:49Z
parent: T2031
---

## Goal

T2139 stopped a folder watch before a pending metadata read gave up its folder. Measure the gap on Linux with the current Kit folder interface and disposable files. Compare the final close with the one-second target after a simulated closing notice.

An ordinary idle reader should give up its folder promptly. A delayed reader must stay accounted for until its last use finishes. Keep an unrelated folder usable. No real volume or service is needed.

## Done when

- [ ] Measure from notice to final descriptor release in an idle case and with a deliberately delayed read. Separate injected delay from measured cleanup and check for any descriptor still open in the retired folder.
- [ ] Check that a late read cannot update a replacement visit. Leave a small reproducible example, its limits and the result for the installed check.
