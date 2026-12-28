---
id: T2368
title: Developer starter template, agent skills, and launching GUI apps from dev environments
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T11:12Z
---

## Goal

Part of the Kit vision (owner, 2026-12-28):

"we need to provide agent skills and a starter template so that it's very easy to start building a new app in a dev environment. We should also allow desktop apps to be launched from dev envs so that seamless dev is possible."

Two linked pieces for building apps smoothly on Rouge:

- Starter template and agent skills: a minimal ready-to-run Kit app template plus agent skills teaching coding agents how to scaffold, structure (component style, controller hooks, localization, commands, canvas previews), run, and package a Rouge app inside a dev environment.
- Launching desktop apps from dev environments (with OS, spec 37 / D409): let a developer or agent working inside a dev environment launch and iterate on GUI apps whose windows appear seamlessly on the desktop, without leaving the dev environment.

## Done when

- [ ] A starter template lets a developer or agent scaffold and run a new Kit app in one step inside a dev environment
- [ ] Agent skills cover Kit component style, app structure, localization, commands, canvas previews, and packaging
- [ ] Desktop (GUI) apps launched from inside a dev environment open and render seamlessly on the Rouge desktop (coordinated with OS on Wayland/GPU/isolation rules in spec 37)
