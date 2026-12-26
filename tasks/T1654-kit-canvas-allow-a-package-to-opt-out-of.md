---
id: T1654
title: kit-canvas: allow a package to opt out of default sidebar discovery
status: queued
owner: unassigned
area: kit
created: 2026-12-26
updated: 2026-12-26T13:07Z
parent: T1653
---

## Goal

Add an option in a workspace package's package.json "kit" block that keeps its *.canvas.tsx entries out of kit-canvas's default workspace-wide sidebar discovery.

When kit-canvas or kit-canvas snapshot is pointed directly at that package folder, its entries still load and render as usual.

Needed by T1653 so the website's reproducible screenshot entries can live in a workspace package (resolving @rouge-kit/* and real first-party app screens cleanly) without cluttering the default component canvas sidebar.

## Done when

- [ ] Package.json "kit" block supports opting a package out of default kit-canvas sidebar discovery
- [ ] Pointing kit-canvas or kit-canvas snapshot directly at that package still discovers and renders its entries
- [ ] Documented and verified on main
