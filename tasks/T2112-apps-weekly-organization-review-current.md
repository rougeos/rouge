---
id: T2112
title: Apps weekly organization review — Current apps and incoming changes
status: done
owner: apps-structure-review
area: apps
created: 2026-12-27
updated: 2026-12-27T15:41Z
parent: T118
---

## Goal

Review the application folders and their integration points with Kit following T718. Include active previews and the incoming work for build 42 where it overlaps. Find specific duplication, misplaced code or stale guidance that makes shipping the apps harder.

Keep working previews and branches intact. Distinguish problems on main from changes that have only been proposed.

## Done when

- [x] Cover each app on main, the shared boundaries and relevant incoming changes. Check whether the earlier findings in T718 still apply.
- [x] Rank the concrete issues. For each proposed change give a small first step, the check for unchanged behavior and any overlap to avoid. No refactor during this review.

## Log

- 2026-12-27T15:27Z started: Taking 996bfa20d as the main snapshot. Comparing all five Apps folders and Kit boundaries with T718, then checking build 42 and active previews for integration overlap only.
- 2026-12-27T15:29Z Five root app workspaces are present. All now have npm tests. Files has the image entry, Preview has a component and a typecheck, and Software, Settings and Task Manager have controller work.
  - T722 centralized typed and stored names. Files and Preview now use Kit picture types. The image glyph reads the exact key, but archive and document glyphs still test the display label in main and 8976cc914.
- 2026-12-27T15:31Z In a private manifest-only replay the image resolver linked all 34 current workspaces. Adding Notes from T496 linked 35. Adding Onboarding T497 or Cosmos T2058 separately failed because each preview lacks its package.json. This affects future integration only.
  - A generated raw byte name and its literal escape twin got different document or archive glyphs for six extensions on both main and the List candidate. Four image extensions kept matching glyphs.
- 2026-12-27T15:35Z The e55da100c joint snapshot has 34 tracked locks. The Software catalog reader is the only one missing from settings-notices.toml. Kit staging 2d1012ca0 includes the entry. All 34 are listed at 1bf799527 with identical apps/ bytes. Preserve this fix when landing and check final notices. This was a path comparison only.
  - The 19 changed Files source, locale and test files match the earlier combined trial. Of 21 registered active previews, 12 touch both files.tsx and its canvas, six touch filesTable.tsx. T1709 also touches the startup path and table test.
- 2026-12-27T15:36Z Replayed the normal Kit lock check beside the image resolver. The lock check passes with 34 workspaces when either unmanifested preview appears. The resolver rejects the same tree. Notes is the positive control with its manifest and two lock entries, 35 linked.
  - Software publication still exists as a test fixture. Task Manager tests reach a private Kit source. Settings provider tests and the queued native reader tests need commands outside the normal npm globs.
- 2026-12-27T15:36Z checked: Cover each app on main, the shared boundaries and relevant incoming changes. Check whether the earlier findings in T718 still apply.
- 2026-12-27T15:37Z Ranked follow-ups for integration
  - 1. After 42 use suffix(entry.name) for the six document and archive glyph extensions. Test collision twins, ordinary names and unchanged thumbnail requests. Keep the T775 and T659 copies separate.
  - 2. When landing T497 or T2058 include manifests and root locks. Ask Kit to flag a missing app manifest early. Check both resolvers with Notes and a missing-manifest control.
  - 3. Give Software one complete catalog writer when adding the importer. Use it from storeIndex tests alongside cancellation, old-key rollback, peer and restart checks. Keep T508 samples separate.
- 2026-12-27T15:37Z Smaller follow-ups
  - 4. Map workspace tests and separate Linux checks in apps/README.md. Compare each command with its script and job, including the Settings provider and Software native reader. Leave T1709 startup guidance intact.
  - 5. Ask Kit for a generated-slice observer through system/testing. Replace the private Task Manager test import. Run both runningApps suites through exit, replacement and late labels.
  - 6. Share only Software’s three repeated test bundle setups after the importer work. Run each module alone and together. Keep Files and Preview lifetimes separate.
- 2026-12-27T15:37Z checked: Rank the concrete issues. For each proposed change give a small first step, the check for unchanged behavior and any overlap to avoid. No refactor during this review.
- 2026-12-27T15:37Z Review complete for coordinator verification. Private report and measured results in build/t2112. Replay from root with python3 -B build/t2112/inventory.py and python3 -B build/t2112/probes.py.
  - No app, preview or branch edits. Probes used generated names and manifest copies. Full suites, installation, visual behavior and CI were outside this review.
- 2026-12-27T15:39Z My inventory and isolated probes matched both saved reports exactly. T2114 covers the missing workspace check. T2115 covers six icon mismatches after the List lands. Keep the staged reader notice in 42.
- 2026-12-27T15:41Z done

## Result

The weekly review covered all five app packages, 21 active previews and the incoming changes in build 42. My replay matched the inventory and both sets of probes.

Kit T2114 covers the fast manifest check. T2115 covers Files icon classification after the List lands. T2069 records how to share the catalog writer with tests. The ranked follow-ups are in specs/apps-review-2026-12-27.md.
