---
id: T1654
title: kit-canvas: allow a package to opt out of default sidebar discovery
status: done
owner: t1651-web-preview
area: kit
created: 2026-12-26
updated: 2026-12-26T14:14Z
parent: T1653
---

## Goal

Add an option in a workspace package's package.json "kit" block that keeps its *.canvas.tsx entries out of kit-canvas's default workspace-wide sidebar discovery.

When kit-canvas or kit-canvas snapshot is pointed directly at that package folder, its entries still load and render as usual.

Needed by T1653 so the website's reproducible screenshot entries can live in a workspace package (resolving @rouge-kit/* and real first-party app screens cleanly) without cluttering the default component canvas sidebar.

## Done when

- [x] Package.json "kit" block supports opting a package out of default kit-canvas sidebar discovery
- [x] Pointing kit-canvas or kit-canvas snapshot directly at that package still discovers and renders its entries
- [x] Documented and verified on main

## Log

- 2026-12-26T13:09Z assigned: t1651-web-preview
- 2026-12-26T13:10Z started
- 2026-12-26T13:12Z Pushed c8dc61a6b on kit/t1654-canvas-opt-out.
  - canvas 24, cli 89, react 188 node tests pass; tsc -p kit passes; 7 faults each turned a test red.
- 2026-12-26T13:12Z checked: Package.json "kit" block supports opting a package out of default kit-canvas sidebar discovery
- 2026-12-26T13:12Z checked: Pointing kit-canvas or kit-canvas snapshot directly at that package still discovers and renders its entries
- 2026-12-26T14:14Z checked: Documented and verified on main
- 2026-12-26T14:14Z done

## Result

On main in 49a01ff0a: a package can keep its entries out of the canvas's own list, for the website's screenshots; the whole runs 51953988217 (kit) and 51949990269 (desktop) read job by job.
