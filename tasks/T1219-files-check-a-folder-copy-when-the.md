---
id: T1219
title: Files — Check a folder copy when the destination fills halfway through
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:21Z
parent: T1203
---

## Goal

T1203 covered a single file. A folder can already hold completed files when a later write fails. Repeat the T1182 disk trial with generated nested folders and a real full destination.

Identify what a person can find and safely retry once space returns. Leave the final name and removal choices in T1163 and T1170 open. Keep the trial outside the product.

## Done when

- [x] Force a write to run out of space after a child finishes. Check original bytes, visible output, incomplete paths and progress. Include a hidden file or a name that cannot be represented as plain text.
- [x] Restore space. Check for unsolicited work and for changes to existing files on explicit retry. Record a bounded replay and limits, including which copy machinery is simulated.

## Log

- 2026-12-24T04:16Z started
- 2026-12-24T04:17Z Comparing the T1182 folder traversal and T1203 capacity fixtures on the shared tree. I will keep each successful child visible for inspection, force one later write to fail on a bounded tmpfs, and compare an explicit restart and a targeted child retry. This does not choose a naming or cleanup policy.
- 2026-12-24T04:19Z First arm64 run on a private 8 MiB tmpfs left the completed hidden child and nested literal name intact. The 4 MiB raw-name file failed with noSpace on the destination. Its native counter showed 1 MiB written before cleanup, the final failed row credited zero bytes, and there was no partial file. Checking the unchanged and replacement cases with and without observing native progress.
- 2026-12-24T04:20Z Five Linux arm64 cases repeated with matching public results on 1c040cbc1. A generated walk used real Kit directory creation, identities and Files queued native copies. The destination refused a write after two children. Source bytes survived, both completed children remained and no partial path remained.
  - After room returned the listing and attempts were unchanged over 300 ms. Recreating the same root or recopying the finished first child returned exists. A targeted retry copied the failed child with unchanged siblings or preserved intervening edits. An occupied name, replaced source and replaced parent returned exists, otherItem and ESTALE respectively.
  - A child retry leaves unvisited siblings outstanding. The scratch walk does not choose a folder name, cleanup or resume policy. Replay and limits are in build/t1219/README.md. Each five-case pass took 3–4 seconds.
- 2026-12-24T04:20Z checked: Force a write to run out of space after a child finishes. Check original bytes, visible output, incomplete paths and progress. Include a hidden file or a name that cannot be represented as plain text.
- 2026-12-24T04:20Z checked: Restore space. Check for unsolicited work and for changes to existing files on explicit retry. Record a bounded replay and limits, including which copy machinery is simulated.
- 2026-12-24T04:20Z blocked: Awaiting Apps coordinator review of the bounded Linux replay.
- 2026-12-24T04:21Z unblocked
- 2026-12-24T04:21Z Coordinator replayed the five cases with and without the native progress observer. All ten records matched. A child copied on Retry while a later file never started. No folder-level completion can be inferred from that successful retry.
- 2026-12-24T04:21Z done

## Result

The failed write left no partial file. Two completed children survived. Retrying just the failed child preserved a changed sibling and refused an occupied name, a replacement source or a replacement parent. A later file remained uncopied.

The walk was simulated on Linux arm64. Directory creation, identity checks, the transfer queue, the copy and the full volume were real. The final name and cleanup policy remain open.
