---
id: T473
title: Optimize APFS inner-node binary search and bound peak RSS in rouge-apple-fwextract (N2, N6)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T12:35Z
---

## Goal

Follow up on two non-blocking DoS worst-case items accepted during T462 outside review: (N2) avoid linear unpacking of all keys in APFS B-tree inner nodes, and (N6) tighten peak memory footprint under the service's 128M MemoryMax limit on adversarial images.

## Done when

- [ ] Use binary search over B-tree TOC entries in apfs.py without linearly unpacking every inner-node key
- [ ] Bound peak RSS comfortably below 128M across adversarial compressed/cached APFS images and add regression tests
