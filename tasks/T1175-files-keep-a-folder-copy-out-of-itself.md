---
id: T1175
title: Files — Keep a folder copy out of itself during the walk
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:14Z
parent: T797
---

## Goal

Check a Files traversal against the folder creation contract from Kit T1164. A destination can be chosen inside the source, or the whole destination or a child can be moved under the source during a copy.

Use generated trees. Check what happens if a finished child has already been closed when it moves under the source. Identify how to bound open handles while comparing actual source and destination folders. Leave naming and cleanup decisions open.

## Done when

- [x] Exercise the initial and mid-copy changes, ordinary nested and empty folders, a name conflict, and cancellation. Show where the walk stops and how it avoids following links, recopying an output, overwriting an entry or retrying an unproven creation.
- [x] Report maximum live handles and what folder state needs to survive each descent. Distinguish tests with actual Kit operations from controlled creation results and name any remaining dependency.

## Log

- 2026-12-24T02:10Z started
- 2026-12-24T02:10Z Kit T1164 describes a check against still-open outputs. The trial will also move a child after close, compare that approach with keeping output identities, and measure open handles under depth and breadth limits. New folder creation is controlled until the matching native operation arrives.
- 2026-12-24T02:13Z On Linux arm64 the open-folder comparison missed a child moved into the unread part of the source after its handle closed. It copied the seed file twice. Checking only the output root recursed through ten outputs before the trial depth limit.
  - Remembering each created directory identity until the walk ends stopped the whole output, open child and closed child before listing them. No extra handles were needed for the closed folders.
- 2026-12-24T02:14Z Apps repeated all 25 arm64 cases and got identical records. The 97-folder trial held five directory handles at most and 3,201 bytes of identity data before overhead. Twelve levels held 25 handles. These are test bounds, not product limits.
  - A child moved into a previously visited branch went undetected until the trial checked the expected child names and identities again before leaving their parent. This is still a check at one moment. Sent the closed child case to Kit for the T1164 notes.
- 2026-12-24T02:14Z 24 generated Linux arm64 cases passed. The 96-sibling walk peaked at five directory handles and kept 97 output identities totaling 3,201 raw bytes. Twelve levels used 25 handles, with 26 transiently on an over-limit descent. All tracked handles closed.
  - Moving an output to an already visited source branch left a missing result despite reaching the end. A final comparison of expected child identities in the parent caught that move and a substitute. Later changes remain possible.
  - Kit identity and no-replace file copies were native. Folder creation was controlled. The matching T1164 module and Btrfs checks remain separate. Evidence and replay are in build/t1175.
- 2026-12-24T02:14Z checked: Exercise the initial and mid-copy changes, ordinary nested and empty folders, a name conflict, and cancellation. Show where the walk stops and how it avoids following links, recopying an output, overwriting an entry or retrying an unproven creation.
- 2026-12-24T02:14Z checked: Report maximum live handles and what folder state needs to survive each descent. Distinguish tests with actual Kit operations from controlled creation results and name any remaining dependency.
- 2026-12-24T02:14Z Correction to the Apps count above. The 25 matching records are one environment header and 24 test cases. Every case matched, including the two checks on leaving the parent.
- 2026-12-24T02:14Z done

## Result

Reviewed the traversal and replayed 24 cases on arm64 Linux. Remembering a created folder after closing it stopped Files from copying its own output again. Checking child identities on return to their parent detected missing or replaced folders. Later changes remain possible.

The trial used generated folders with controlled creation results and native file copies. A trial with Kit T1164 and a disk filesystem remains open. The Files spec records these limits.
