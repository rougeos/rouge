---
id: T2942
title: Fonts: the license text of Caladea, and the SemiBold of three rare scripts
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T11:57Z
---

## Goal

Two small gaps in the image's fonts, found while the default fonts were researched (T2941).

Caladea is in every image and its license text is not. Every other font set has one.

Weight 600 is not found for Sora Sompeng: its SemiBold file names itself as a family of its own. Gunjala Gondi and New Tai Lue have no SemiBold in the image, probably because their files are spelled Semibold and our element looks for SemiBold.

It goes with the next change of the image's fonts (T2934 or T2941), so that computers fetch the font layers once.

## Done when

- [ ] Every font set in the image has its license text
- [ ] Weight 600 of the three scripts gives their SemiBold, or os/docs/fonts.md says why not
