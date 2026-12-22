---
id: T566
title: Core: a node's props cost 3.4 KB each; rare groups behind a pointer
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T18:46Z
---

## Goal

A node of the core's tree is 3,456 bytes, of which its props are 3,360, stored inline whatever the node uses (measured in T541: size_of of the map's entry is 3,464). A window of 3,000 nodes holds 10 MB in props alone while it is open, and every app pays it.

What is asked: the props a node rarely has (found by counting, over our own apps' trees, which groups are set on what share of nodes) move behind a pointer that is empty for most nodes, so that a plain node costs a few hundred bytes. It is a change across the core's readers, so it comes with frame times before and after.

## Done when

- [ ] A count, over the canvas's and the first apps' trees, of which groups of props are set on what share of nodes
- [ ] A node's size before and after, and the private memory of a window of 3,000 nodes before and after
- [ ] Layout, paint and commit times before and after on the conformance timings: no check slower beyond its noise
- [ ] A unit test pins the node's size so that it does not grow back unnoticed
