---
id: T228
title: CI: the freedesktop-sdk cache key moved when a second local plugin was declared
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T05:45Z
---

## Goal

Runs of the base workflow restore freedesktop-sdk's 71 unserved elements from GitHub's cache again, instead of building them (about an hour more per run since the source plugin was declared in the project file on 2026-12-19)

## Done when

- [x] The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
- [x] A base run on main after the change restores the entry and its build step is back to minutes
- [ ] The entries saved under the moved key are deleted once no branch computes it

## Log

- 2026-12-19T01:20Z started
- 2026-12-19T01:20Z Found by reading step times of runs in flight: the build step took 6 to 7 minutes in a run on a branch from before the source plugin's merge (50418041313) and more than 65, 43 and 35 minutes in runs on trees with it (50415676180, 50418562494, 50419416254), on both architectures. Cause: the key of the cache family for freedesktop-sdk's unserved elements hashes the project file without the block that declares our local plugins, but the rule that cut the block ended at the one plugin then declared; the second plugin's two lines entered the hash, the key moved from d80a511c to dac51e4b, and that family has no fallback (exact freedesktop-sdk version only). BuildStream's own keys did not move (kernel and our elements compared before and after in the build machine). Fix: the rule cuts the block up to the first junction origin; computed on main it gives d80a511c again, the key of the entries saved on 2026-12-18. Runs in flight are not helped; each saves or finds an entry under the moved key
- 2026-12-19T01:20Z checked: The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
- 2026-12-19T01:52Z Confirmed on main's run 50425448809 (335b21cd, the first with the corrected rule): the entry of freedesktop-sdk's unserved elements was restored (the step took 45 to 56 s instead of 0) and the build step took 7 minutes on both architectures, against 82 minutes on aarch64 in run 50415676180 with the moved key (its x86_64 build was still going after 100 minutes). The two older runs on main (50415676180 and 50419416254), whose commits the newer run covers, cancelled by the coordinator to free their runners. Left: the entries saved under the moved key, to delete once the branches from before the fix (base/pages16k, the desktop's base/kit-element) have merged main or are gone
- 2026-12-19T01:52Z checked: A base run on main after the change restores the entry and its build step is back to minutes
- 2026-12-19T03:46Z A second cost of the moved key, found 2026-12-19 by reading the step times of an arm64 image job that had built for 85 minutes: the one slow run on main that finished its arm64 job under the moved key saved its entries, and the prune step, which kept only the newest entry of the family whatever its key, deleted main's arm64 entry under the right key (the x86_64 one survived, that job having been cancelled before its save). Since then every arm64 image job, on every branch, has missed and rebuilt freedesktop-sdk's 71 unserved elements: 85 to 115 minutes instead of 7 (seen on the runs of T227, T231, T234 and T211); a branch's own save does not help the others. Fixed in d8c149f1: the prune is within the build's own key. A base run on main was started by hand (50439401163) to build and save the entry once for everyone
- 2026-12-19T05:45Z The rebuild measured on three arm64 jobs that finished it: 147 to 148 minutes for the job (about 130 of Build), not the 85 to 115 first estimated. From the desktop's coordinator, noted for later: a branch run started while main is rebuilding a missing entry could wait for main's entry instead of rebuilding the same artifacts beside it
