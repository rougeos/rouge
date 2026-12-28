---
id: T2283
title: Files — Release a queued copy’s held files when a volume starts closing
status: queued
owner: apps-disk-holds
area: apps
created: 2026-12-28
updated: 2026-12-28T02:25Z
parent: T2031
---

## Goal

Use Kit T2035 with generated folders and the delayed copy from T2255. A copy can wait for a slot while someone ejects the disk. Find out when Files must release the selection and whether a later busy response leaves the same opening usable for a new action.

## Done when

- [ ] Compare ordinary access, closing during a wait, busy and a later use of the same opening, then replacement. No stale selection should start a copy or outlive its authorized opening.
- [ ] Give a repeatable nonvisual trial with Kit’s public signal. Distinguish a real held entry from a substituted host. Do not mount or eject physical media.
