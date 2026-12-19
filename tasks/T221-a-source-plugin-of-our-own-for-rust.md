---
id: T221
title: A source plugin of our own for Rust crates (MIT), so the renderer builds as an element
status: in-progress
owner: cargo source agent
area: os
created: 2026-12-18
updated: 2026-12-18T23:32Z
---

## Goal

Part of brick 3 (the desktop as an image element; T210, with the desktop's T074). The stock BuildStream source plugin for Rust crates (cargo2, from the plugins freedesktop-sdk pins) fails on our renderer fork: it looks for git crates only among workspace members while the fork keeps patched crates in a folder outside the workspace, and it does not resolve workspace inheritance in some dependency tables. The desktop's agent fixed a local copy, but that plugin is LGPL and our tree is MIT (D122). The owner, 2026-12-18: 'Is that only a build-time thing? Can we just write a new custom plugin to do the same thing under our MIT license?' Yes to both. Wanted: a source plugin of our own, MIT, written from the public documentation of BuildStream's plugin interface and of Cargo (the lock file, vendoring, source replacement), by someone who has not read the LGPL plugin's source. The coordinator's design lean: do not reimplement crate resolution; let Cargo's own vendoring do it at fetch time (cargo vendor --locked, which handles git crates, folders outside the workspace and inheritance), with the result pinned by a digest in the element so that the input is as fixed as any other, and staged for an offline build.

## Done when

- [ ] A source plugin under os/plugins, MIT, with a note on how it was written (from which public documents; the LGPL plugin not read)
- [ ] It fetches and stages the renderer fork's crates at the pinned commit so that cargo builds offline in the sandbox; a changed or missing crate fails the fetch
- [ ] Its ref pins the content: the same ref gives the same staged tree on two machines
- [ ] Registering it does not move the cache keys of freedesktop-sdk's elements, or the cost is measured and said
- [ ] Checked by the coordinator and merged

## Log

- 2026-12-18T23:32Z started
