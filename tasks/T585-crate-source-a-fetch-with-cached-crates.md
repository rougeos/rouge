---
id: T585
title: Crate source: a fetch with cached crates does not check the digest again
status: done
owner: t585-crates
area: os
created: 2026-12-22
updated: 2026-12-25T12:25Z
---

## Goal

Found while moving the desktop's pin (T519): 'bst source fetch' passes without recomputing a crate source's digest when the vendored crates are already in the local cache, so a digest that no longer matches its lock file can pass a local check and only fail (or pass wrongly) elsewhere.

Our crate source is os/plugins/cargo-vendor.py. Every input is pinned, so a digest that is not checked is a hole in that rule.

## Done when

- [x] It is shown, on a small case, whether a stale digest passes a fetch with a warm cache, and whether it passes in a workflow run with a cold one
- [x] A fetch of a crate source checks the digest every time, or the docs say exactly which command does and the lint job runs it
- [x] os/docs/cargo-source.md says what was found

## Log

- 2026-12-25T09:57Z assigned: t585-crates
- 2026-12-25T09:57Z started
- 2026-12-25T09:59Z Shown: warm mirror + moved lock + old ref: fetch and build exit 0, old crate staged; cargo build --offline --frozen compiles it silently (git dep). Cold: mismatch. Hole is the plugin's mirror (trees/<ref>); not cargo's cache; BuildStream then caches the stale combination.
- 2026-12-25T09:59Z checked: It is shown, on a small case, whether a stale digest passes a fetch with a warm cache, and whether it passes in a workflow run with a cold one
- 2026-12-25T10:02Z checked: A fetch of a crate source checks the digest every time, or the docs say exactly which command does and the lint job runs it
- 2026-12-25T10:02Z checked: os/docs/cargo-source.md says what was found
- 2026-12-25T10:02Z Fixed on base/crate-digests (472f5913a): cached only once vendored and matched in this process. Test fails before, passes after. bst show keys identical (x86_64, aarch64 apple); all 11 crate refs match on a cold fetch. Not pushed. ci-keys KIT_KEY/KIT_TOOLS_KEY names change.
- 2026-12-25T10:02Z Read and accepted (472f5913a, on base/crate-digests). It goes into the next full run, together with the sleep rules and the list of what an app is offered (T090, T611), and lands with them.
  - To read in that run: the two caches of the desktop's module are renamed by it, and are to be restored from the old names without a compile.
- 2026-12-25T11:42Z Finished, and on the combined branch (T1549), whose full run is going. It lands with it.
- 2026-12-25T12:25Z done

## Result

On main since 2026-12-25. Each fetch of a Rust program's crates checks their digest, also when the crates are cached. No build key changed.
