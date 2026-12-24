---
id: D175
title: "File search in the quick launcher: names first, contents later, and a result never changes under the user's hand"
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D174]
specs:
  - specs/open-questions.md
---

# D175: File search in the quick launcher: names first, and a result never changes under the user's hand

The quick launcher's file search ([D174](D174-quick-launcher-with-fast-search.md)) searches file names at first; searching inside files comes later, as a separate index that is never in the path of typing. Hidden files are not searched, and known useless files are covered by rules. Removable drives are not indexed at first. What is on screen when the user presses Enter is what opens.

**Status:** decided on 2026-12-18 by the owner, answering six questions put with a measured design (task T144). The index service is not built yet.

## Context

D174 asked for a launcher with "blazing fast search", for apps at first and then for files on disk through an indexing service, and the owner added: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up."

A first design was measured before anything was asked (a folder of 1.08 million entries, set up as a user's folder is, in a shared build machine and not on real hardware): a query of three or more characters answers in about 1 ms at worst, the index is ready about 20 ms after a later sign-in, the first index of a new folder takes under two seconds, and following changes costs almost nothing. Six points of that design are product choices and went to the owner, each with the coordinator's lean.

## The six answers

The owner chose to answer one by one. The questions are the coordinator's; the answers are the owner's words.

1. **Search inside files, or names only?** Lean: names now, contents later as a separate index that never sits in the typing path. Owner: "Names now, content later."
2. **What one or two typed characters show.** Lean: apps and recently used files first, then the best files whose name, or a word in it, starts with those letters. Owner: "Yes to your lean suggestion."
3. **Removable drives.** Lean: not indexed at first. Owner: "Yes."
4. **Hidden files, `.git` internals, `node_modules` and build folders.** Lean: `.git` internals and `node_modules` left out, with a setting to include them; other hidden files indexed but ranked last. Owner: "We won't support hidden files, but yes, we should have rules to include known useless files."
5. **Fuzzy matching** (letters in order, with gaps). Lean: over apps and recent files always; over all files only when little else matches, because over everything it takes 11 to 14 ms, above the target. Owner: "Yes."
6. **The promise.** Lean: 10 ms at worst on the index's side with 1 million files, on the slowest laptop we support; 5 million as a stretch. Owner: "Yes, that sounds good."

To the sixth answer the owner added a rule for the launcher itself: "We also need to make sure we nail the UI interactions. There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed (what Siri does in macOS in 2026)."

## How the fourth answer is read

The fourth answer is short, and this is the coordinator's reading of it, to be corrected if wrong: file search does not return hidden files (names that start with a dot, and what is inside folders so named) at all, which is simpler than the lean of ranking them last; and the folders that are known to hold nothing a person looks for (`node_modules`, build output, caches) are left out by a list of rules that ships with the system. Whether a user can change those rules is not answered and stays with [Q168](../specs/open-questions.md).

## What follows from the last rule

The launcher is the desktop's ([Q168](../specs/open-questions.md), task T143), and the rule binds it: a result that arrives late may not move or replace a row the user can already see and act on. The index's part is to make that easy and cheap:

- Every answer carries the number of the query it answers, and "open" names a row of one numbered answer, so the thing opened is the thing that was shown, whatever has arrived since.
- The index answers within the promise of the sixth answer, so that file results are there with the first picture and not after it. A source that cannot answer in time is not put in the list late.

## Why

The owner's reasons, as given: speed above all (D174), and the frustration of a list that changes at the moment of pressing Enter. The coordinator's reasons for the leans the owner accepted, from the measurements: searching names is what a launcher is used for most and costs a millisecond, while searching contents needs an index many times larger whose upkeep is what makes other systems slow; fuzzy matching over a million names takes longer than the promise allows.

## What it costs

- A file is not found by a word inside it until the contents index exists. No date is set for it.
- A hidden file is not found by the launcher. The Files app is not concerned: what it shows is its own matter.
- A removable drive's files are not found by the launcher at first.
- The promise is a number that is measured in every build once the service exists; a change that breaks it does not land.

## Not verified

The measurements are from a shared build machine, not the slowest laptop, which is not chosen. Names that are not ASCII, and the time to apply a burst of changes, were not measured.

## Links

- [D174](D174-quick-launcher-with-fast-search.md): the launcher.
- [Q168](../specs/open-questions.md): the launcher's form and what remains open.
- Task T144: the index service; its design becomes a spec in the service's first change.
