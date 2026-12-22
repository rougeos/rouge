---
id: T228
title: CI: the freedesktop-sdk cache key moved when a second local plugin was declared
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T07:35Z
---

## Goal

Runs of the base workflow restore freedesktop-sdk's 71 unserved elements from GitHub's cache again, instead of building them (about an hour more per run since the source plugin was declared in the project file on 2026-12-19)

## Done when

- [x] The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
- [x] A base run on main after the change restores the entry and its build step is back to minutes
- [x] The entries saved under the moved key are deleted once no branch computes it

## Log

- 2026-12-19T01:20Z started
- 2026-12-19T01:20Z Found by reading step times of runs in flight: the build step took 6 to 7 minutes in a run on a branch from before the source plugin's merge (50418041313) and more than 65, 43 and 35 minutes in runs on trees with it (50415676180, 50418562494, 50419416254), on both architectures.
  - Cause: the key of the cache family for freedesktop-sdk's unserved elements hashes the project file without the block that declares our local plugins, but the rule that cut the block ended at the one plugin then declared;
  - the second plugin's two lines entered the hash, the key moved from d80a511c to dac51e4b, and that family has no fallback (exact freedesktop-sdk version only).
  - BuildStream's own keys did not move (kernel and our elements compared before and after in the build machine).
  - Fix: the rule cuts the block up to the first junction origin; computed on main it gives d80a511c again, the key of the entries saved on 2026-12-18.
  - Runs in flight are not helped; each saves or finds an entry under the moved key
- 2026-12-19T01:20Z checked: The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
- 2026-12-19T01:52Z Confirmed on main's run 50425448809 (335b21cd, the first with the corrected rule):
  - the entry of freedesktop-sdk's unserved elements was restored (the step took 45 to 56 s instead of 0) and the build step took 7 minutes on both architectures, against 82 minutes on aarch64 in run 50415676180 with the moved key (its x86_64 build was still going after 100 minutes).
  - The two older runs on main (50415676180 and 50419416254), whose commits the newer run covers, cancelled by the coordinator to free their runners.
  - Left: the entries saved under the moved key, to delete once the branches from before the fix (base/pages16k, the desktop's base/kit-element) have merged main or are gone
- 2026-12-19T01:52Z checked: A base run on main after the change restores the entry and its build step is back to minutes
- 2026-12-19T03:46Z A second cost of the moved key, found 2026-12-19 by reading the step times of an arm64 image job that had built for 85 minutes:
  - the one slow run on main that finished its arm64 job under the moved key saved its entries, and the prune step, which kept only the newest entry of the family whatever its key, deleted main's arm64 entry under the right key (the x86_64 one survived, that job having been cancelled before its save).
  - Since then every arm64 image job, on every branch, has missed and rebuilt freedesktop-sdk's 71 unserved elements: 85 to 115 minutes instead of 7 (seen on the runs of T227, T231, T234 and T211);
  - a branch's own save does not help the others. Fixed in d8c149f1: the prune is within the build's own key.
  - A base run on main was started by hand (50439401163) to build and save the entry once for everyone
- 2026-12-19T05:45Z The rebuild measured on three arm64 jobs that finished it: 147 to 148 minutes for the job (about 130 of Build), not the 85 to 115 first estimated.
  - From the desktop's coordinator, noted for later: a branch run started while main is rebuilding a missing entry could wait for main's entry instead of rebuilding the same artifacts beside it
- 2026-12-19T05:56Z Main's arm64 entry is back: fdsdk-aarch64-d80a511ccf6fdd8594ed-run-50439401163-1, saved 05:54 UTC by the run started by hand. The waiting agents and the desktop's coordinator told.
  - Next: confirm on the first branch run that restores it (the restore a hit, the Build minutes), then delete what is left under the moved key and close
- 2026-12-19T06:06Z First branch run after the entry's return (50451585681, base/variants): the arm64 image job restored freedesktop-sdk's missing artifacts in 31 s (a hit) and the full set in 88 s.
  - The Build's length is read when it ends
- 2026-12-19T06:48Z Cache use read at 06:50 UTC: 54.5 GB reported, over the 50 GB limit, because four branches had each rebuilt and saved their own copy of the arm64 freedesktop-sdk entries (6.9 GB a branch) during the incident.
  - Deleted the five branch copies that main's entries now cover (18.7 GB); what is left is about 32 GB by the entries' own sizes (main 18.4 GB).
  - The entries under the moved key are gone (pruned by the run that rebuilt the right one).
  - Above 50 GB GitHub evicts the least recently used entries, which could have been main's: a second way the same incident could have repeated itself.
  - Confirmed by the desktop's coordinator on its branch run 50452208853: arm64 restore a hit, image job 22.4 minutes
- 2026-12-19T07:35Z Confirmed on run 50451585681 (base/variants, started after the entry's return): the arm64 image job took 20 minutes in all, as before the incident.
  - Closed. What the incident cost: from about 01:40 to 05:54 UTC every arm64 image job rebuilt 71 elements (nine jobs of about 2 h 20 min instead of 20 min), three merges waited on it, and the cache passed its 50 GB limit.
  - What is changed: the key no longer moves with our own plugin list, the prune stays within a key, and branch copies that main covers are deleted
- 2026-12-19T07:35Z checked: The key rule leaves the whole declaration of our local plugins out of the hash, and computes the key the saved entries carry
- 2026-12-19T07:35Z checked: A base run on main after the change restores the entry and its build step is back to minutes
- 2026-12-19T07:35Z checked: The entries saved under the moved key are deleted once no branch computes it
- 2026-12-19T07:35Z done
