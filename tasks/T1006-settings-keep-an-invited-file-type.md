---
id: T1006
title: Settings — Keep an invited file type available without an installed viewer
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T645
---

## Goal

The list in T999 can omit a known type without a saved app or a handler. Keep its requested detail available after following an invitation. Do not add it permanently to the searchable list or change the preference.

## Done when

- [x] With T998 and T1004, check an absent invited type, a matching canonical row, refresh and a newly installed app. Preserve the separate unknown, unavailable and failed answers.
- [x] After navigation or manual selection, no delayed answer can take selection back. Measure lookups through repeated searches and refresh. Keep the real reader and visible layout with T999 and T645.

## Log

- 2026-12-23T19:58Z started
- 2026-12-23T19:58Z T998 and T1004 can share one selection. The prepared list already resolves a canonical row even when a query hides it. An invitation needs a single detail read only for a missing kind or alias. Use the identity of the supplied snapshot to retire stale answers without making the query a lookup dependency.
- 2026-12-23T19:59Z Controlled join passed with the existing controller and prepared search. Four query changes added zero reads. One refresh while a known type was absent added one canonical lookup. A later matching list took over with no read and the older timeout was ignored.
  - Manual selection, departure, a replacement list and a newer invitation retired pending answers. Running final checks including alias resolution into a matching list.
- 2026-12-23T20:00Z A separate no-emit compatibility check passed against Kit T999 source 41db2ce46. A successful openableKinds list feeds the search and appsForKind fits the existing controller. No native module, app launch or real lookup was used.
  - All 19 local Settings tests and the scoped type and diff checks passed. The new scenario made eight controlled detail reads across alias, absent refresh and retirement cases. A matching canonical row needed none. Four query changes added none. List preparation remains once per snapshot.
- 2026-12-23T20:00Z checked: With T998 and T1004, check an absent invited type, a matching canonical row, refresh and a newly installed app. Preserve the separate unknown, unavailable and failed answers.
- 2026-12-23T20:00Z checked: After navigation or manual selection, no delayed answer can take selection back. Measure lookups through repeated searches and refresh. Keep the real reader and visible layout with T999 and T645.
- 2026-12-23T20:00Z blocked: Waiting for Apps review. Actual T999 data and visible integration stay with T645.
- 2026-12-23T20:00Z unblocked: I reviewed 4d073e7c against T998 and T1004. The alias and missing type use one detail answer for the list. Keep the search function stable as the query changes. Sign the three files for the joint run.
- 2026-12-23T20:01Z Signed the approved three files locally as 6be36149c on 24038c2bc. The committed diff matched the reviewed patch byte for byte. No push.
- 2026-12-23T20:01Z blocked: Awaiting the joint Kit Linux checks and coordinator landing.
- 2026-12-23T20:01Z Verified 6be36149c and sent it to Kit after T1004. An invited type missing from the list remains available until the person moves on. Search added no reads. A refresh after installation used the newly listed handler.
- 2026-12-23T20:22Z Reviewed Kit’s joint branch at c2c449a1d. The patch in d565d8c53 matches the signed Apps change byte for byte. The combined Linux checks and landing are still ahead.
- 2026-12-23T23:18Z On main in ebf88dbf9. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 35 Settings tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The landing subject says T1004. Verified the patch against the reviewed change for T1006.
- 2026-12-23T23:18Z done

## Result

An invited type absent from the list stays available until the person moves on. A late lookup cannot take back the selection. The preference stays unchanged.
