---
id: T2319
title: Checks: the linter for Rust passes on macOS too
status: queued
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T06:49Z
---

## Goal

The linter for our Rust code passes on Linux, where it runs with every build. On macOS it stops on main's own code: code that only Linux uses, in popups.rs, launches.rs, shape.rs, closing.rs and graphics_drivers.rs, and one place in the renderer's backend. What comes after them was not reached.

So nobody sees a warning that is about macOS alone.

## Done when

- [ ] The linter passes on macOS for the framework's Rust code, with nothing silenced that is a real warning
- [ ] It runs in the macOS part of the checks, and the page on the checks says how long it takes
