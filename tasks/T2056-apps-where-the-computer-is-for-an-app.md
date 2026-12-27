---
id: T2056
title: Apps: where the computer is, for an app the person allows
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T12:51Z
parent: T1733
---

## Goal

An app in a sandbox can learn where the computer is, once the person allows it. Our browser needs this at its first release (D255, the owner on 2026-12-27).

Example: a map in the browser asks where you are.

Nothing in the image answers such a request today.

- First a page: what tells a place on a computer without GPS, what is sent to whom for it, and what works without sending anything.
- The question to the person and the sign of use follow the camera's and the microphone's (D87, T1733). It starts off.
- What is sent outside is the owner's to decide.

## Done when

- [ ] A page says how the place is found, what leaves the computer for it, and what the owner has to decide
- [ ] A sandboxed app gets the place only after the person's yes, shown on an image
