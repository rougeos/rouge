---
id: T321
title: CI: cache entries named from their own inputs
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-25T21:28Z
---

## Goal

Cache entries are named from their own inputs, from the weekly review (T259).

Measured over 39 commits of main: the kernel's entry name moved 13 times against 4 real changes of its inputs, Node's 6 against 2; a commit that declared a plugin moved freedesktop-sdk's and left two copies of 9 GB in the cache; the services' elements and one test element are rebuilt every run (36 s and 21 s) for want of a line in the cache list; the 'missing artifacts' entry (2.8 and 1.9 GiB) grows without limit.

The exact form proposed: the name from bst show's full key of the element, not from files around it.

## Done when

- [ ] The kernel's, Node's and the desktop module's entry names move only when their own inputs do, shown over the commits of a week freedesktop-sdk's entry is named from its own pin alone Every element of ours that is slow to build is in the cache list, and the lint job says when one is not

## Log

- 2026-12-25T21:28Z Looked at again on 2026-12-25: the kernel's entry still gets a new name when the kernel did not change (four names in a day), but the build finds the older entry and compiles nothing. What is left costs about 110 MB a name. Low, waits.
