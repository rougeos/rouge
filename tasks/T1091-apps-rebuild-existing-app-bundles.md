---
id: T1091
title: Apps — Rebuild existing app bundles against the checked framework interface
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:47Z
parent: T117
---

## Goal

Kit T427 now checks the first line of a bundle before starting the app. Audit the existing app builds and delivery tools. Check that rebuilding Files works with the current framework and that nothing still generates an unreadable bundle.

Use private build outputs. Keep installed behavior and preview windows separate.

## Done when

- [ ] Identify each existing first-party bundle producer and caller. Check custom builders and saved artifacts against the new interface and record which apps still have no launch build.
- [ ] Build the existing Apps launch targets with the current Kit in isolation. Check the interface line and identify any stale input. Give reproducible evidence and route problems before release.

## Log

- 2026-12-23T22:47Z started
