---
id: T992
title: Store — Check how an app can ship a catalog reader
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T19:26Z
parent: T989
---

## Goal

A Store search matches thousands of local AppStream entries with T987. The T989 trial ran a JavaScript worker beside the app and passed an open file to a private compiled reader. It used local samples and existing Kit lock versions.

Can the signed Store package and start that worker and a per-architecture reader with Kit today? Identify an existing route or the smallest missing support. Keep file access and OS approval in T516. No shared XML API requested.

## Done when

- [ ] Describe the supported path or gap for a second entry point, binary location, stopping a read, limiting resources and app exit. Include both Linux targets.
- [ ] Tell Apps and OS which part belongs to packaging and which can be tested now without changing the app sandbox.
