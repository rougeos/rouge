---
id: T1503
title: Accounts: the front end over systemd-homed is removed
status: done
owner: t1503-homed-out
area: os
created: 2026-12-24
updated: 2026-12-31T04:34Z
parent: T1389
---

## Goal

The account service is the only one: os/accounts/homed, rouge/accounts-homed.bst, the cargo feature, the project option `accounts`, the workflow input `accounts-service` and the homed branches in the service go. The owner decided the replacement as a whole and its condition is met.

When: after T1305 and T803 have landed, which work in the same crate.

## Done when

- [x] `git grep -i homed` finds only history in specs and decisions, and what keeps systemd-homed itself from starting on the image.
- [x] The decision record and spec 23 say it was removed, when, and the last commit that holds it.
- [x] A full base run and accounts-root are green on the branch.
- [x] The cache key names that carried the option are checked: `main`'s first run after the merge restores our elements rather than building them all.

## Log

- 2026-12-27T23:18Z assigned: t1503-homed-out
- 2026-12-27T23:19Z started
- 2026-12-27T23:19Z Started on branch base/homed-out, cut from base/joint-15. Reading the cache keys before the removal.
- 2026-12-27T23:34Z Removal pushed (c648019642f0). Before the push: check-sources 33 passed, 0 failed, 3 not run here; service-check passes; the crate's unit tests 414 names, the same before and after (331 pass, 83 ignored), with and without the test hook.
  - Cache keys (images, both architectures and the Mac variant): the account service, the machine area and what depends on either, and the images. Kernel, bootc, Node and the framework's native module keep their keys.
- 2026-12-27T23:58Z accounts-root green on c648019642 (run 52188832339): 58 + 21 + 1 + 1 root tests and 6 of metadata-room passed, the same counts as on the branch this was cut from. The full base run (52188832430) is going.
- 2026-12-28T00:43Z Run 52188832430: both images and the aarch64 lint passed; the accounts, integrity and update tests are running.
- 2026-12-28T01:03Z Run 52188832430: integrity boot (S1) and play (G8) red. Cause read: the commit this branch was cut from fails both the same way in its own run (52185682085), and base/joint-15 has fixes for them since. Neither check reads what the removal changes. When this run ends, the newer base/joint-15 is merged in and the full run goes again.
- 2026-12-28T01:15Z Failed job accounts short-6 read: two account creations over the 7 s limit (8.7 s, 9.5 s), every request succeeded. The disk under that runner's test machines was slow (slowest small write 1.9 s, against 0.004 to 0.03 s in two other runs of the same part, one of them the base commit's). Limits left as they are.
  - Caches all restored by prefix on both architectures. Merged base/joint-15 (3a398830e9) as 0155b83dd9; check-sources 33 passed, service-check pass. Pushed for a new full run.
- 2026-12-28T01:29Z Three leftovers taken out in one commit (the mount marker, what the client still sent for the old front end, a comment), pushed with no run of its own: it gets the full run with the next joint branch. Unit tests 331 passed, 0 failed, 83 ignored; check-sources 33 passed; service-check pass.
- 2026-12-28T01:31Z Read whole by the coordinator, and by both outside readers: no change for the image we ship, none for computers installed earlier, and systemd-homed has no way to start. The three leftovers are out (52037cbea).
  - It is in the sixteenth joint branch, whose full run covers it.
  - The notes in D114 and D134 are written, on the same branch.
- 2026-12-28T01:58Z The full run without the old front end (52200953157): every accounts part is green, O and short-1 to short-9.
  - Making an account, one at a time: 3.6 s in the middle, 5.3 s at the slowest, limit 7 s. Two at once: 6.9 s, limit 10 s.
  - The creation that had been over its limit in the run before took 5.3 s on a runner of ordinary speed.
  - The one red group, tamper-2, was our own stopwatch: a kernel line stood in the middle of the word "login" on the console. Repaired with a test on the sixteenth joint branch.
- 2026-12-28T03:08Z blocked: Accepted; lands with the sixteenth joint branch.
- 2026-12-28T06:04Z checked: `git grep -i homed` finds only history in specs and decisions, and what keeps systemd-homed itself from starting on the image.
- 2026-12-28T06:04Z checked: The decision record and spec 23 say it was removed, when, and the last commit that holds it.
- 2026-12-28T06:04Z checked: A full base run and accounts-root are green on the branch.
- 2026-12-28T06:04Z blocked: On main with the sixteenth joint branch. Left: main's first run must restore our elements under the new cache names.
- 2026-12-28T06:46Z Main's first run after the landing (52236522205), read by its steps.
  - x86_64: as wanted. Node, the kernel, the large elements and our other elements were restored in seconds, under the old names' beginnings.
  - aarch64: nothing was restored. Not because of our elements' new names: main had no aarch64 entry left at all.
  - Why: the name for freedesktop-sdk's parts comes from project.conf, and this removal changed that file. So six branches found no entry under the new name and each saved 6 GB that main's older entry already held. The cache's limit is 50 GB, and what was used longest ago went first.
  - Done: the merged branch's 11.8 GB deleted. A branch now saves such a copy only when the one it restored lacks some of the parts (on the seventeenth joint branch, twelve cases tried).
  - Main's run builds the aarch64 side again and saves it. This item is ticked when the run after it restores both sides.
- 2026-12-29T03:30Z Repaired on base/os-plan-short (a78628784a, T2527), not yet on main: os/README.md no longer names the removed option and folder. Until it lands, the ticked item about 'homed' is not quite true.
- 2026-12-31T04:34Z checked: The cache key names that carried the option are checked: `main`'s first run after the merge restores our elements rather than building them all.
- 2026-12-31T04:34Z done

## Result

main restores our elements under the new cache names.
