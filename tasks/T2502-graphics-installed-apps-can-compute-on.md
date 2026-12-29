---
id: T2502
title: Graphics: installed apps can compute on the card through OpenCL
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T00:47Z
---

## Goal

Some creative apps compute on the graphics card through OpenCL. Affinity and DaVinci Resolve are two.

The image leaves Nvidia's OpenCL out on purpose: no program of the image uses it. An installed app gets its driver from the extension that Flatpak installs for the card, and that should bring OpenCL too.

A trial on the test computer found no OpenCL, but it ran outside a sandbox. So first it is looked at from inside an app. The same question for cards that use Mesa.

## Done when

- [ ] From inside an installed app on the test computer, OpenCL finds the Nvidia card, or it is said why not
- [ ] The same is known for a card that uses Mesa
- [ ] What is missing is repaired in the way apps get their driver, and an app that needs it is seen computing on the card
