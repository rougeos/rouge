---
id: T018
title: Scrollers can bounce when not overflowing
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-16T23:58Z
---

## Goal

The owner: "scrollers should have an option to bounce scroll even when not overflowing." Per axis, off by default.

## Done when

- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:46Z started
- 2026-12-16T23:58Z the owner confirmed: the bounce prop on List, Table and Sidebar is off by default ("Default false is fine."); the option also covers the virtual lists, as a second commit
