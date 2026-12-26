---
id: T716
title: Files — Share standard folder destinations with Open and Save
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:14Z
parent: T658
---

## Goal

Use the account’s live folder settings from Kit to supply the same destinations to the browser and native dialogs. Reuse the rules staged for the sidebar and test them without opening any window.

Work only with generated account fixtures. Do not change the active design examples, add persistence or modify account folders.

## Done when

- [x] Use the Kit reader for both fresh and existing accounts. Preserve missing settings and redirected folders without guessing by name.
- [x] Check a live mapping change with two consumers. Share preload hints, handle repeated destinations and stay inside the Files access boundary.
- [x] Review the shared nonvisual code and land after both Linux architectures pass.

## Log

- 2026-12-23T10:18Z started: Reusing the account model from the folder design. Checking live Kit settings and nested preload destinations against the real cache with generated account data.
- 2026-12-23T10:19Z Kit T689 already resolves settings, redirects and links inside Home and keeps one observer for both consumers. No parser is needed in Files.
  - Found a preload gap. Files currently checks a whole nested favorite against one child of Home. I will check just its first component there and let the cache open the full exact path using its existing no-link traversal.
- 2026-12-23T10:21Z On Linux, the new-account, missing-settings and legacy account cases passed before the preload change. Both nested cases failed as expected, including an undecodable folder beside a literal lookalike. Correcting the comparison and rerunning with the real Kit observer and Files cache.
- 2026-12-23T10:22Z Local signed 26cd20bd8 passes the Files typecheck, lock check and 43 macOS checks with twelve platform skips. Both git merge-tree checks are clean against the Files reader and dialog merge def540fd8 and one-time opener d29cae876.
  - Waiting for the shared local Linux test slot to verify the observed change and both nested cases.
- 2026-12-23T10:22Z checked: Use the Kit reader for both fresh and existing accounts. Preserve missing settings and redirected folders without guessing by name.
- 2026-12-23T10:22Z checked: Check a live mapping change with two consumers. Share preload hints, handle repeated destinations and stay inside the Files access boundary.
- 2026-12-23T10:22Z All five new cases now pass on Linux arm64. Two mounted consumers shared a single Kit observer and read Home and each redirected listing once. The absent, missing, outside and duplicate destinations caused no extra listings. A nested byte key reached the exact folder.
  - Full Linux Files suite passed 52 checks with three native rename skips. No registered example or account was changed.
- 2026-12-23T10:22Z blocked: Ready for Apps review and a shared verification run on both Linux targets.
- 2026-12-23T10:22Z Reviewed 26cd20bd8 and the before and after Linux results. Both nested destination checks initially failed. After the fix all five account checks passed with the real folder reader. The full arm64 Linux run passed 52 with three native skips. macOS passed 43 with twelve skips.
  - Pushed T716 and T715 together at 8b601d791 for Kit’s next joint workflow. The design samples and existing accounts are unchanged.
- 2026-12-23T10:23Z blocked: Reviewed 26cd20bd8 and submitted it with T715 for Kit’s next joint workflow. Awaiting both Linux targets.
- 2026-12-23T10:24Z Kit started workflow 51308578790 on 6778469aa. Verified that 8b601d791 is in its history, the entire Files tree matches 35bb00901 and the lockfile is unchanged. Check with Kit at 11:08 UTC if still pending.
- 2026-12-23T11:14Z unblocked: All 19 executed jobs passed at 6778469aa in 51308578790. Both unit logs have 60 Files passes and no skips. Compared every added and removed line with the tested branch before landing at b809c65b1.
- 2026-12-23T11:14Z checked: Review the shared nonvisual code and land after both Linux architectures pass.
- 2026-12-23T11:14Z done

## Result

Landed on main as b809c65b1. The browser and dialogs can reuse the same configured folder destinations and preload hints. The sidebar and dialog samples still have separate design reviews.
