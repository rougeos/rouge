---
id: T581
title: Core: the node map holds boxed nodes, so that its growth is small
status: queued
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T22:03Z
---

## Goal

The core keeps every node in a map whose slots hold the node itself, 3,464 bytes each. When the map doubles, an app's memory jumps by 13.9 to 27.7 MB at once.

With the map holding a pointer to each node, a doubling costs 8 bytes a slot. The patch is two lines and the template's insert, written during T541 and never built.

It waits on a measurement, the coordinator's condition: conformance timings and the canvas's switching, before and after, at 2 and 4 CPUs, since every node access gains an indirection.

## Done when

- [ ] Conformance timings and canvas switching measured before and after at 2 and 4 CPUs, with the figures in the log
- [ ] If no slower beyond noise: landed, with the memory at a map's doubling measured before and after
- [ ] If slower: the figures and the decision not to, in the log
