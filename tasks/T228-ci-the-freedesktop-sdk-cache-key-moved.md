---
id: T228
title: CI: the freedesktop-sdk cache key moved when a second local plugin was declared
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T01:20Z
---

## Goal

Runs of the base workflow restore freedesktop-sdk's 71 unserved elements from GitHub's cache again, instead of building them (about an hour more per run since the source plugin was declared in the project file on 2026-12-19)

## Done when

- [x] The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
- [ ] A base run on main after the change restores the entry and its build step is back to minutes
- [ ] The entries saved under the moved key are deleted once no branch computes it

## Log

- 2026-12-19T01:20Z started
- 2026-12-19T01:20Z Found by reading step times of runs in flight: the build step took 6 to 7 minutes in a run on a branch from before the source plugin's merge (50418041313) and more than 65, 43 and 35 minutes in runs on trees with it (50415676180, 50418562494, 50419416254), on both architectures. Cause: the key of the cache family for freedesktop-sdk's unserved elements hashes the project file without the block that declares our local plugins, but the rule that cut the block ended at the one plugin then declared; the second plugin's two lines entered the hash, the key moved from d80a511c to dac51e4b, and that family has no fallback (exact freedesktop-sdk version only). BuildStream's own keys did not move (kernel and our elements compared before and after in the build machine). Fix: the rule cuts the block up to the first junction origin; computed on main it gives d80a511c again, the key of the entries saved on 2026-12-18. Runs in flight are not helped; each saves or finds an entry under the moved key
- 2026-12-19T01:20Z checked: The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
