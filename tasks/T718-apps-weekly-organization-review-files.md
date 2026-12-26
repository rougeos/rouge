---
id: T718
title: Apps weekly organization review — Files, Preview and shared app boundaries
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:24Z
parent: T118
---

## Goal

Read the current app workspaces, tests, entry points and documentation. Compare the new Files and Preview controllers with the structure of the main branch.

Focus on duplication that slows implementation or makes changes behave differently. Keep the current design examples and integration branches untouched.

## Done when

- [x] Inventory application code, tests, packaging and documentation. Separate what is on main from active branches.
- [x] Identify duplication, hard-to-change modules and mismatches with the app conventions. Give concrete examples and note when sharing would be premature.
- [x] Rank small independent changes with their tests, expected benefit and safest order around work in progress. Make each accepted change a separate follow-up.

## Log

- 2026-12-23T10:22Z started: Inventorying the main app workspaces and comparing the signed Files and Preview branches that are awaiting integration. Reading only, apart from this task log.
- 2026-12-23T10:23Z Inventory at cdc9a1f75. Files has 14 source files, seven test and benchmark files, a manifest, icon, tsconfig and a README with offline build and launch details. main.tsx enters startFiles.tsx. The image element installs the declared manifest and bundle.
  - Settings is a test-only workspace with provider and Flatpak trials, no app entry. Preview is not on main. Draft 092de9429 adds the loader and tests only. The window and canvases remain on T643. Files visual work is separate from the T706 to T716 controller branches.
- 2026-12-23T10:23Z checked: Inventory application code, tests, packaging and documentation. Separate what is on main from active branches.
- 2026-12-23T10:23Z Found three places where the same input can get different treatment.
  - windowState.validName allows an unpaired surrogate. folderCache.isTextName and the staged useOpenItem.filePath reject it. Save imports this plain-name rule from the cache while restore also accepts internal byte keys.
  - FilesTable chooses icons from the display label. A Linux byte name with a collision suffix loses the apparent extension. T711 fileKinds reads the exact key for thumbnail scheduling, preview identity and MIME hints.
  - The temporary T710 and T711 reader types differ. Preview requires image on a successful result. The thumbnail boundary permits a string kind and missing image. Use the Kit declaration once available.
- 2026-12-23T10:23Z Pressure points and boundaries to keep
  - folderCache.ts grows from 483 lines on main to 677 in T711. It owns the watch, listing, edits and selected-file checks. Keeping row identity and the accepted directory stamp together protected both Save and Quick Look.
  - The 543-line windowState.test.mjs grows by 42 and 151 lines in T707 and T715. The branches now merge cleanly after T715 moved its tests. New cases for T713 and T716 already live in separate suites.
  - Keep transient dialog drafts out of saved browser state. Preview releases images it owns. A listing may share an image with Quick Look, so it must not use the same release rule. No common scheduler or cross-app utility package is justified here.
- 2026-12-23T10:23Z checked: Identify duplication, hard-to-change modules and mismatches with the app conventions. Give concrete examples and note when sharing would be premature.
- 2026-12-23T10:23Z Ranked independent follow-ups for Apps review
  - 1. After the current Files branches join, put typed name and stored key validation in byteNames.ts. Use them in restore, editing, the chooser and opening once. Check unpaired surrogates, dot segments, NUL, literal escapes and raw byte keys. This prevents restoring a choice the next operation refuses.
  - 2. In the approved listing integration, classify icons by exact row key through T711 fileKinds. Preserve GIF and WebP icons and test collision suffixes, mixed case, JPEG aliases and PDF without enabling new thumbnail kinds.
  - 3. When T681 exports its types, retire the two temporary reader declarations. Typecheck both callers with Kit and keep the existing cancellation and late-release tests. Keep one background queue in Files and the page budget in Preview.
  - 4. Keep future selection-edit and dialog tests in focused suites. Share only repeated Files test bundling after the current integrations settle. Verify each test module alone and under the workspace test command. This avoids editing the same long test file for independent changes.
  - 5. Add a short test map for Settings and Preview at their next landing. Settings has no npm test script. The provider trial runs through test/provider/check.sh. Preview’s current build typechecks the loader, and T643 still owns the UI. Check the listed commands and the offline workspace resolver before advertising an app build.
- 2026-12-23T10:23Z checked: Rank small independent changes with their tests, expected benefit and safest order around work in progress. Make each accepted change a separate follow-up.
- 2026-12-23T10:24Z Confirmed the filename mismatch, icon classification by label and the temporary picture interfaces. T722 covers the mismatch. Recorded the other cases on the pending integrations in T524 and T711. T716 and T720 use separate test modules. Hold broader package changes until there is a shared implementation.
- 2026-12-23T10:24Z done

## Result

Reviewed the application workspaces and the incoming Files and Preview changes. The highest priority is consistent filename handling in T722. Keep the different picture lifetimes in Files and Preview. Check icon classification and the shared Kit picture types during the existing integrations.
