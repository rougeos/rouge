---
id: T1681
title: Compositor: drawing tablets and pens (tablet protocol)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:03Z
---

## Goal

An app of another maker asked our compositor for drawing tablet support on the test machine on 2026-12-26 and was told that there is none.

Without it a pen works as a plain mouse at best: no pressure, no tilt, no eraser. The public protocol is the stable tablet protocol, version 2.

Not urgent: no tablet is in the two machines we test on.

## Done when

- [ ] It is written which pens and tablets the image's input layer knows, and what an app loses without the protocol
- [ ] The compositor offers it, or the page says why not yet
