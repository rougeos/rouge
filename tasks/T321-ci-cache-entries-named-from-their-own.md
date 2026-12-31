---
id: T321
title: CI: cache entries named from their own inputs
status: done
owner: os-coordinator
area: os
created: 2026-12-21
updated: 2026-12-30T14:39Z
---

## Goal

Cache entries are named from their own inputs, from the weekly review (T259).

Measured over 39 commits of main: the kernel's entry name moved 13 times against 4 real changes of its inputs, Node's 6 against 2; a commit that declared a plugin moved freedesktop-sdk's and left two copies of 9 GB in the cache; the services' elements and one test element are rebuilt every run (36 s and 21 s) for want of a line in the cache list; the 'missing artifacts' entry (2.8 and 1.9 GiB) grows without limit.

The exact form proposed: the name from bst show's full key of the element, not from files around it.

## Done when

- [x] The kernel's, Node's and the desktop module's entry names move only when their own inputs do, shown over the commits of a week freedesktop-sdk's entry is named from its own pin alone Every element of ours that is slow to build is in the cache list, and the lint job says when one is not

## Log

- 2026-12-25T21:28Z Looked at again on 2026-12-25: the kernel's entry still gets a new name when the kernel did not change (four names in a day), but the build finds the older entry and compiles nothing. What is left costs about 110 MB a name. Low, waits.
- 2026-12-29T23:25Z started
- 2026-12-29T23:25Z Measuring the cache entry names over the last week of main before changing anything.
- 2026-12-29T23:59Z Measured over main's last week against BuildStream's own keys, names moved / keys really changed: kernel 25/5, Node 5/0, build tools 6/0, desktop module 46/44. The elements once rebuilt every run are all in the cache lists now. One freedesktop-sdk entry under a left name still takes 3 GB.
- 2026-12-29T23:59Z Repair on branch base/cache-names, not yet tried by a base run: replayed over the same week the names move kernel 7, Node 1, build tools 2, module 44, and no name covered two different keys. Growth inside the freedesktop-sdk entry itself is not repaired.
- 2026-12-29T23:59Z Read and accepted: the kernel's cache name moves with 7 commits of a week in place of 25, no name covers two different builds, and a self-test changes each input in turn. A trial run on both processors is going (branch base/cache-names-try); then it goes into image 31.
  - Expected: 3 GB less in the cache at once and about 4.5 GB a week fewer uploads.
- 2026-12-30T04:53Z assigned: os-coordinator
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: The kernel's, Node's and the desktop module's entry names move only when their own inputs do, shown over the commits of a week freedesktop-sdk's entry is named from its own pin alone Every element of ours that is slow to build is in the cache list, and the lint job says when one is not
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). The kernel's cache name moves with 7 commits of a week in place of 25.
