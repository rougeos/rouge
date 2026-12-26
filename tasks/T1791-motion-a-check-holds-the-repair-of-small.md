---
id: T1791
title: Motion: a check holds the repair of small blurs
status: in-progress
owner: t291-motion-round
area: kit
created: 2026-12-26
updated: 2026-12-26T21:07Z
parent: T1714
---

## Goal

An entrance with a blur grows sharp step by step since T1714. The repair is a patch of ours to the renderer, and no check of its own holds it.

When the renderer moves to a newer version in January, the patch could get lost and nothing would turn red. A small check in the pictures or the conformance suite prevents that.

## Done when

- [ ] With the software painter, a panel blurred by 0.1, 0.25 and 0.5 points is sharper than one blurred by 1 point and no sharper than one without a blur, read from pixels
- [ ] Seen red on the renderer's version before the repair, and named in the table of patches in kit/patches/rune/README.md

## Log

- 2026-12-26T21:07Z started
