---
id: T1244
title: Files — Match a folder conflict to the exact child file
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:20Z
parent: T797
---

## Goal

In T1242 the conflict for a nested file used its two sizes but named the top folder. A Keep Both request would have changed the top folder.

Try the smallest way for a folder transfer to preserve the exact conflict across every view and apply a choice to only that file. Keep folder commands disabled while publication, Stop and recovery remain open.

## Done when

- [x] Reproduce the mismatch in a private trial. Compare two identical child labels in different folders, a non-text name and a changed destination while a choice is pending.
- [x] Demonstrate a safe choice with the existing regular-file operations. Show the final tree and byte counts after a second conflict. Preserve the original request, the other writer’s file and every source.

## Log

- 2026-12-24T05:15Z started
- 2026-12-24T05:16Z The existing queue derives the conflict label, proposal comparison and next target from the root job. Testing an immutable destination and attempted name for the current child.
  - The original producer and Kit no-replace operation stay unchanged. The trial will compare the signed queue with an isolated copy and keep the root request and identity proofs intact.
- 2026-12-24T05:20Z The stock queue confirmed the mismatch. It named Projects and sent the next target to the root. The trial stopped before any second write on that path.
  - In the isolated copy a fresh child object carries the containing folder and exact attempted key. Keep Both sends only that object and the chosen key to the pending leaf. No new Kit call is needed.
  - Another writer took a proposed literal escape spelling. The next choice of raw FE copied the source without replacing either file. An identical conflict in B rejected retained A actions. All three conflicts held work continuously, with 5, 5 and 19 credited bytes, then 37 bytes and one clear.
- 2026-12-24T05:20Z Two Linux arm64 runs matched on all seven generated cases, including replaced parent, ancestor, occupied item of equal size, source and the ordinary file control. Both subscriptions saw the same conflict. Exact trees and source contents matched. Scoped types and 118 existing tests passed.
  - The occupied item proof is a later observation. It cannot identify a change before that look or close the race after a check. Folder publication, recovery, Stop and conflict policy remain open. See build/t1244 for the replay, private probe and limits.
- 2026-12-24T05:20Z checked: Reproduce the mismatch in a private trial. Compare two identical child labels in different folders, a non-text name and a changed destination while a choice is pending.
- 2026-12-24T05:20Z checked: Demonstrate a safe choice with the existing regular-file operations. Show the final tree and byte counts after a second conflict. Preserve the original request, the other writer’s file and every source.
- 2026-12-24T05:20Z blocked: Awaiting Apps review of the nested conflict trial.
- 2026-12-24T05:20Z Coordinator replayed the stock mismatch and the six comparison cases, including a same-size replacement. Outputs matched byte for byte. The private patch passed scoped types and all 118 transfer checks.
  - The occupied item is first observed after the conflict. The proof only covers changes observed since then. The proposal is for the folder producer when it exists.
- 2026-12-24T05:20Z done

## Result

A conflict can carry an exact child folder and attempted name. The private comparison kept Projects unchanged, rejected stale answers and completed both child files after another writer claimed the suggested name. All 37 bytes arrived with one final clear.

No live folder commands were enabled. This trial used real Linux file operations, a controlled walk and a private queue change.
