---
id: T1863
title: Files — Check a restored window when storage cannot fit a fresh one
status: done
owner: Files launch agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:27Z
parent: T1207
---

## Goal

T1206 found that a full database could refuse a fresh browser while a saved window could still open. Kit changed its database lock in T1694 and Files now handles overlapping Open and Restore requests in T1841. Check the current launch path before deciding whether a separate window database is needed.

Use the generated T1206 and launch fixtures and an isolated SQLite page limit under build only. Compare the reviewed T1841 files and the current base. Do not fill a real volume, touch existing databases or open a window.

## Done when

- [x] Measure a fresh launch, a saved launch, an overlapping request and a Close while a write is refused. Check that the saved folder, selection and placement survive and evidence of a failed request is accurate. Distinguish lock refusal from a real SQLite full error.
- [x] After allowing writes, check a fresh explicit launch without repeating a rejected command. Provide a bounded replay and name concrete defects or differences from T1206. Leave the window storage decision and design to T1207.

## Log

- 2026-12-27T00:19Z started
- 2026-12-27T00:20Z Pinned the base at b21f66278. Files differs from 5e39f6fec only in the launch handler and its tests. The Kit packages match.
  - Reusing the T1841 recording host with a null browser view. A per-connection page cap tests SQLite full. A second Kit connection in the same process holds a write lock for the separate busy control.
- 2026-12-27T00:22Z The first bounded run passed 22 cases. With growth capped at eight pages, creating the next short row returned SQLite FULL (13). A held writer gave BUSY (5) on BEGIN. Restore alone needed neither write.
  - Both versions refused the requested Open. The base answered the overlapping Restore without a window. T1841 instead delivered the saved placement and selection after refusing Open, under both failures.
  - An ordinary Close fit at the cap. Forcing growth during DELETE made the transaction roll back. The browser closed and a fresh database read kept the entire saved row.
- 2026-12-27T00:23Z The final 26-case replay uses the unchanged seven-page schema for ordinary checks. Only the forced Close control needs an eighth page for its test table.
  - At the cap, 52 generated rows fit before another short folder failed, or 57 for Home. A fresh explicit Open for a different folder worked in every windowless case after relief. No new attempt or row appeared on release alone.
  - The cold controls still fail before launch registration when a current schema cannot take the writer lock or a new schema cannot fit. Both new sessions started once the restriction was removed.
- 2026-12-27T00:23Z checked: Measure a fresh launch, a saved launch, an overlapping request and a Close while a write is refused. Check that the saved folder, selection and placement survive and evidence of a failed request is accurate. Distinguish lock refusal from a real SQLite full error.
- 2026-12-27T00:24Z Two final runs matched after removing timings. Replay and detailed comparison are in build/t1863. The null view and generated identity replies do not verify native presentation or a full volume.
  - The page cap prevents growth only. An overlapping restore now helps when a saved placement is offered. It cannot replace a failed first insert without such an offer. T1207 remains open.
- 2026-12-27T00:24Z checked: After allowing writes, check a fresh explicit launch without repeating a rejected command. Provide a bounded replay and name concrete defects or differences from T1206. Leave the window storage decision and design to T1207.
- 2026-12-27T00:27Z I replayed all 26 cases and matched each result after excluding timings. At the page limit SQLite returned FULL on growth. A held writer returned BUSY. The saved folder, selection and placement survived both failures.
- 2026-12-27T00:27Z done

## Result

T1841 recovered the overlapping Restore in both cases. All 16 later explicit requests worked after the restriction lifted. A cold start can still fail before Files registers for launches.
The comparison used generated records and a SQLite page limit. A full volume and a visible window remain untested here.
