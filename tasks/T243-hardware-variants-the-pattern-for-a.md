---
id: T243
title: Hardware variants: the pattern for a machine family's kernel, firmware and boot pieces as elements
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T04:59Z
---

## Goal

A written, working way to add a machine family (its kernel, modules, firmware and boot pieces) as a hardware variant of the image, that another project can follow without the OS coordinator: the Mac hardware project is the first user

## Done when

- [ ] Options for where a variant's elements live and how a variant image is selected and built, with a recommendation, read and chosen by the coordinator before anything is built
- [ ] The chosen form works: a variant image with a kernel that is not ours is built by the same workflow, sealed, and started in a VM; the Nvidia image is expressed the same way or the difference is explained
- [ ] A guide (os/docs/hardware-variant.md) that the Mac project's coordinator can follow with its own list of elements, and its answer that it could
- [ ] What a variant may not change (the shared user space, disk formats, the sealing chain) is written and checked by a lint

## Log

- 2026-12-19T04:58Z started
- 2026-12-19T04:59Z started
