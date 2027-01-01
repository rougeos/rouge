---
id: T2674
title: Dev environments: their test runs with every image
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T00:43Z
---

## Goal

The test of the development environments' engine is long and good, but no workflow runs it: only an agent does, by hand, with a prepared machine. A change can break the environments and nobody hears of it.

It should run on the image like the other rows. What it needs today and an image lacks: a container image to start from, a few tools, and a folder in memory for the test's account.

## Done when

- [ ] The test's rows run on the TEST image in the regular suite, on both architectures, with no download
- [ ] One row is seen red on a broken engine
