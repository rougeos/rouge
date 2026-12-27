---
id: T1882
title: Files — Check what the folder cache holds after the last browser closes
status: in-progress
owner: Files cache agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:58Z
parent: T1625
---

## Goal

A Files session can keep running after the last window closes. Check the current folder cache limits when two browsers request details, visit more than sixteen folders and close while a read or refresh is pending.

Use a private generated Home and the code on main. Preserve a live reader. Distinguish a deliberately cached listing from an unbounded queue or a late callback after closing.

## Done when

- [ ] Measure retained folders, watchers and pending reads through repeated visits, both close orders and final shutdown. Include a current folder with a live reader and a changed folder on return.
- [ ] Report a reproducible command and limits. If the check exposes a defect, keep the failing case and compare a narrow private correction. No visual change.

## Log

- 2026-12-27T00:58Z started
