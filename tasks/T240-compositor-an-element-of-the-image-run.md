---
id: T240
title: Compositor: an element of the image, run by the session's unit on the dev image
status: queued
owner: image agent
area: kit
created: 2026-12-19
updated: 2026-12-19T03:21Z
---

## Goal

Our compositor (desktop/compositor/, T236) as an element of the image, so that the dev image's session runs it instead of the example compositor, with nothing copied by hand: a BuildStream element that builds the crate with its crates vendored (the base system's cargo-vendor plugin), installed where the session's unit expects a compositor; the dev and TEST images' session unit pointing at it (the example compositor kept as a named alternative for the base system's own tests if its coordinator wants that); the build's time and memory on the hosted runner measured; and the VM test of the session passing with it. Every change under os/ and to the base workflows is agreed with the base system's coordinator first and made on a base/ branch; nothing is pushed there while a base run is in progress.

## Done when

- [ ] The proposal (element, where it installs, what the unit runs, what the base system's tests need) agreed with the base system's coordinator.
- [ ] A base/ branch builds the image with the element; build time and peak memory logged; the session's VM test passes with our compositor as the unit's program.
- [ ] Checked by the coordinator; merged by the base system's coordinator or with its word.
