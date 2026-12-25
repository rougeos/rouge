---
id: T585
title: Crate source: a fetch with cached crates does not check the digest again
status: in-progress
owner: t585-crates
area: os
created: 2026-12-22
updated: 2026-12-25T09:57Z
---

## Goal

Found while moving the desktop's pin (T519): 'bst source fetch' passes without recomputing a crate source's digest when the vendored crates are already in the local cache, so a digest that no longer matches its lock file can pass a local check and only fail (or pass wrongly) elsewhere.

Our crate source is os/plugins/cargo-vendor.py. Every input is pinned, so a digest that is not checked is a hole in that rule.

## Done when

- [ ] It is shown, on a small case, whether a stale digest passes a fetch with a warm cache, and whether it passes in a workflow run with a cold one
- [ ] A fetch of a crate source checks the digest every time, or the docs say exactly which command does and the lint job runs it
- [ ] os/docs/cargo-source.md says what was found

## Log

- 2026-12-25T09:57Z assigned: t585-crates
- 2026-12-25T09:57Z started
