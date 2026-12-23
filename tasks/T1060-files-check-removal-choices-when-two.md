---
id: T1060
title: Files — Check removal choices when two installed versions share app data
status: done
owner: Files inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:35Z
parent: T771
---

## Goal

In T807 the installed list reports the version that runs. T803 counts the saved data once for the app. Find out whether the evidence available to Files can distinguish one installed version from two sharing the same data.

Use generated inputs and a controlled recipient. Leave the actual removal policy and any new service contract open.

## Done when

- [x] Compare one account version with two, a change in which version starts, an account copy over a built-in app and a reinstall. Use the existing Files controller and compare the visible fields with T807 and T770.
- [x] Identify which changes invalidate the confirmation and which only the recipient could catch. Give a reproducible example of any missing information and report the smallest question for OS or the owner. No actual removals.

## Log

- 2026-12-23T21:32Z started
- 2026-12-23T21:32Z T807 List chooses just one installed account branch per app ID and flags an image copy. Access identifies that current branch but does not enumerate others. T803 proposes the full set for storage. Neither the present Files launch row nor the current List includes T770 installation evidence.
- 2026-12-23T21:34Z Linux arm64 passed 9 existing and 2 generated checks with the real Files controllers and Kit decoders. Adding beta without changing the current stable app produced identical List, Access and removal requests. One saved-data entry served both versions.
  - A changed installation ID or image overlap closed the question when observed. The controlled recipient caught either after the last read. A matching stable removal record could coexist with another branch at the later erase step.
  - Ask OS whether removal guarantees a single account ref and checks for ambiguity at both steps. If multiple refs are supported, the scope of Trash needs clarification. No app was started or removed.
- 2026-12-23T21:34Z checked: Compare one account version with two, a change in which version starts, an account copy over a built-in app and a reinstall. Use the existing Files controller and compare the visible fields with T807 and T770.
- 2026-12-23T21:34Z checked: Identify which changes invalidate the confirmation and which only the recipient could catch. Give a reproducible example of any missing information and report the smallest question for OS or the owner. No actual removals.
- 2026-12-23T21:34Z blocked: Waiting for Apps review and coordination with OS on shared app data.
- 2026-12-23T21:35Z unblocked: Replayed 11 checks on Linux arm64 and matched the generated results. Confirmed the current-version rule in the T807 source at b79265a0b. OS has the question in T770.
- 2026-12-23T21:35Z done

## Result

Adding a second version left the visible app and both proposed removal requests unchanged. An installation ID on the starting version alone cannot resolve shared data ownership.

Only generated app records were used. T770 must address the full set of installations before removal. Files does not enable live removal with the present evidence.
