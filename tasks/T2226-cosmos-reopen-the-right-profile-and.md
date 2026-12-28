---
id: T2226
title: Cosmos — Reopen the right profile and Favorite after the app exits
status: done
owner: apps-cosmos-restore
area: apps
created: 2026-12-27
updated: 2026-12-27T22:11Z
parent: T503
---

## Goal

D501 calls for resuming work across app restarts. In the Cosmos samples, profiles can both have a tab with the same number at the same site. Compare a cold reopen with an engine restart in T2133.

Use generated pages, both independent layout choices and all three Favorite behaviors from T2189. Check which saved facts let a person return to the right tab without attaching a Favorite to the wrong profile or a later tab that reused its number. Keep the storage design and Q543 open.

## Done when

- [x] In a private data model, reopen the browser in each layout with two profiles at the same site. Follow a link from a Favorite, switch profiles, exit and return. Check the saved home and committed page separately.
- [x] Check closing and reusing a tab number across a restart and an interrupted save. Provide reproducible cases, the minimal saved facts, limits of the trial and questions for Kit. No real browsing data, engine or UI checks.

## Log

- 2026-12-27T22:06Z started: Comparing a cold reopen with the T2133 engine restart. I will keep the sample layouts and three Favorite choices separate and use generated data only.
- 2026-12-27T22:07Z T2189 allocates the next tab number within a profile using its highest open number. Closing the last tabs can therefore recreate Personal 3 while Studio 3 exists. I will also match the committed address across those tabs to see which references can distinguish them after exit.
- 2026-12-27T22:09Z Across all four layouts, the eight linked samples returned to Personal 3 at A winter crossing. The four bookmarks opened The outer islands in a new tab and kept the article. Looking up the link in the active profile instead chose Studio 3 in every linked sample, even with the same article address.
- 2026-12-27T22:09Z checked: In a private data model, reopen the browser in each layout with two profiles at the same site. Follow a link from a Favorite, switch profiles, exit and return. Check the saved home and committed page separately.
- 2026-12-27T22:09Z A fresh process saw all 12 prior snapshots after an interrupted SQLite transaction and all 12 completed replacements in a separate branch. Binding by profile, slot and address accepted all eight obsolete links. Distinct tab identities rejected all eight. This tests generated fixtures only.
- 2026-12-27T22:10Z Two guarded runs matched using python3 -I -B -S build/t2226/run.py. The notes and trace beside it document the saved facts and negative controls.
  - Kit still needs to specify how a fresh process reopens an opaque history record in its original profile, including the committed visit and cursor during a pending load. Layout and Favorite choices, storage and Q543 stay open.
- 2026-12-27T22:10Z checked: Check closing and reusing a tab number across a restart and an interrupted save. Provide reproducible cases, the minimal saved facts, limits of the trial and questions for Kit. No real browsing data, engine or UI checks.
- 2026-12-27T22:11Z I repeated the guarded replay. It matched the saved trace. All 12 interrupted updates kept the prior snapshot and all 12 separate committed replacements survived. The same article in different profiles led Back to different pages.
  - All eight obsolete links matched the replacement by slot and address. A separate tab identity within the original profile rejected all eight. The preview clears links on Close. The trial deliberately put stale ones back.
- 2026-12-27T22:11Z done

## Result

Across four layouts the two linked Favorite models resumed the original article. Bookmarks opened the saved front page. Closing and reusing a tab number required a new identity even at the same address. The trial used generated snapshots. The real browser history interface and the Favorite choice remain open.
