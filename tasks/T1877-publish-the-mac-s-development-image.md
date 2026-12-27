---
id: T1877
title: Publish the Mac's development image, signed, from main
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T00:47Z
parent: T1546
---

## Goal

A Mac that runs the system from its own disk gets its updates from the published, signed development images, as other computers do.

Publishing a Mac image for development is decided (D187), and publishing under rouge-dev from main as well (D189). Today no run publishes one: the variant is built by hand only and its image is a file of the run.

## Done when

- [ ] A run on main, started by hand, publishes the Mac image under rouge-dev with a name of its own, signed with the key the image already asks for
- [ ] It holds no firmware of Apple's or of its radio chips' maker (D186), checked before the push
- [ ] A Mac installed on its own disk updates to a newer published one and goes back
