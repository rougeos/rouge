---
id: T2025
title: Files and Task Manager — Distinguish partial app lists from complete ones
status: done
owner: Apps integration agents
area: apps
created: 2026-12-27
updated: 2026-12-27T14:15Z
parent: T118
---

## Goal

Kit distinguishes a partial app list from a complete one (T1832). The Files fixture never gives Kit a complete list and the Task Manager fixture sends just a map of names.

Use the current reader with generated data. Check a partial list, the first whole list, a missing name and a late result. Distinguish a retired action from confirmed removal. Keep the pending designs and installed system unchanged.

## Done when

- [x] Check Files against partial and complete lists. Verify the launch and removal actions do not report a successful removal on missing information.
- [x] Check Task Manager against partial and complete names through the current Kit reader. Keep activity until the running source reports exit.
- [x] Review both existing controllers and the updated fixtures independently. Reproduce the checks and route any changes for the combined run.

## Log

- 2026-12-27T10:20Z started: Review the current readers and use generated app names with the existing controller tests. Keep the two design branches untouched.
- 2026-12-27T10:21Z I traced the two current controllers. Files retires a missing row and its outstanding question. Only a separate installation reading and confirmation can send a removal. Task Manager builds its rows from activity and falls back to the full app ID.
  - The original tests passed on the generated data. I will replay both with partial and complete readings through the current Kit reader.
- 2026-12-27T10:21Z Kit reads only the literal value true as a whole names list. The Files fixture omitted that field on every publication.
  - Files retires a launch or selection when a row disappears. Removal success comes from a separate job and a fresh service inventory. I will check both sources independently.
- 2026-12-27T10:21Z Task Manager uses the activity source to decide which rows exist. Names only change their labels.
  - I will keep the generated units and pass generated app observations through Kit’s reader at the existing subscription boundary.
- 2026-12-27T10:22Z Files passed all 36 installed-app tests, including the original 35. The reader reported false for the image-only list and true for the first whole one. Forcing either value throughout failed the check.
  - When a partial reading dropped an app, the old question closed, its pending inventory stopped and a late successful launch reply stayed retired after the ID returned. Nothing sent Remove.
  - After a matching removal job, an empty inventory with unknown image apps returned unknown. Marking that inventory known changed the answer to completed. The controller needs no change for the tested cases. These were generated inputs with no live service.
- 2026-12-27T10:22Z checked: Check Files against partial and complete lists. Verify the launch and removal actions do not report a successful removal on missing information.
- 2026-12-27T10:22Z The focused Task Manager test passed with Kit’s current names reader. Omitting isWhole in a separate control failed at the first complete list, as intended.
  - Both rows kept CPU and memory through partial, complete, renamed, missing and unavailable names. After exit a late label updated only the surviving row. Restart used a fresh CPU baseline.
  - I found no controller gap. The test used generated units and names without starting an installed app helper.
- 2026-12-27T10:22Z checked: Check Task Manager against partial and complete names through the current Kit reader. Keep activity until the running source reports exit.
- 2026-12-27T10:23Z Both updated files passed together three times. Each run covered 37 tests in under a second. In separate copies I left stale actions active, accepted an incomplete inventory as proof of removal and hid a running app when it lost its name. Each change failed its own check.
  - The signed local commit 4d07a73a6 on kit/t2025-lists changes only the two tests. I verified the signature and sent it to Kit for the next combined run. The controllers and design previews are unchanged.
- 2026-12-27T10:23Z checked: Review both existing controllers and the updated fixtures independently. Reproduce the checks and route any changes for the combined run.
- 2026-12-27T10:23Z blocked: Waiting for Kit to include 4d07a73a6 in its next combined run. Check both Linux unit logs and confirm both files on main.
- 2026-12-27T10:39Z Kit reviewed 4d07a73a6 and confirmed it is in the forty-first group with T2019. A separate launch check in the previous run is still being repeated.
- 2026-12-27T14:14Z unblocked: Kit landed build 41 in d1042e094. Checking the unit results for 52116604929 and the files from the tested commits.
- 2026-12-27T14:15Z Read the successful Linux arm64 and x86_64 unit logs for 52116604929. Both have the partial list removing old actions before the same ID returns, a confirmed removal needing a fresh inventory, and late labels across exit and restart. The three app trees at c27acef22 match d1042e094.
- 2026-12-27T14:15Z done

## Result

Landed the fixtures in b6afb6a30. Files retires actions when a partial result loses an app. Task Manager keeps a running app visible under its ID until a name returns. The controller checks passed on both Linux targets.
