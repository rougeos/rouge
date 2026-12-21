---
id: T054
title: A machine that crashes at every start must not restart in a loop
status: queued
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T02:15Z
---

## Goal

The product now restarts by itself after a kernel crash (D157). A machine that crashes at every start would restart in a loop, and nothing in our boot chain counts failed starts today (tracker Q156).

Design the way out: the boot loader's try counter so a bad update falls back to the previous version; a last-resort entry for a hardware fault.

## Done when

- [ ] Design written in the specs
- [ ] Built and tested in a VM
