---
id: T1043
title: Settings — Save only the default app the person chose
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T645
---

## Goal

Use the saveDefaultApp proposal from Kit T625 with the T1012 Default Apps controller. A person explicitly chooses a handler from the current list. Following a link, opening a page, searching or refreshing must leave preferences alone.

Keep the page design, reset and installed tests separate. Exercise the public reader and writer with a controlled host and generated replies. Never change a real preference in this check.

## Done when

- [x] Accept an explicit choice only for the current kind and an app it offers. Check stale presses, double submission, switching types and a new invitation while saving. A late answer must never change another selection.
- [x] Read back the current list after a save, including the web choice. Distinguish a removed handler, unknown type, unreadable choices, failure, unavailability and uncertain delivery. Never automatically write twice. No invitation alone can write.
- [x] Review controller tests and types against the proposed interface. Verify the agreed Kit writer and Settings changes together on both Linux architectures before landing.

## Log

- 2026-12-23T21:04Z started
- 2026-12-23T21:05Z Read D506, D234 and T625 at 6a43907ff. Explicitly saving a sole handler is valid. HTTPS is the only browser write. A timed-out write may still land and a failed browser save can be partial. Will replace any earlier pending list with a fresh read after completion, never retry the write automatically.
- 2026-12-23T21:07Z The new cases catch an important distinction. The writer can detect an unreadable choice list even when the reader still returns an inferred default. The initial check failed there, as expected. Keeping the write disabled across selection changes until an explicit refresh can reassess the choices.
- 2026-12-23T21:08Z checked: Accept an explicit choice only for the current kind and an app it offers. Check stale presses, double submission, switching types and a new invitation while saving. A late answer must never change another selection.
- 2026-12-23T21:08Z checked: Read back the current list after a save, including the web choice. Distinguish a removed handler, unknown type, unreadable choices, failure, unavailability and uncertain delivery. Never automatically write twice. No invitation alone can write.
- 2026-12-23T21:08Z All 33 Settings tests, scoped no-emit types, controller structure and diff checks passed on arm64 at 561377b63 with the 6a43907ff public JS package and host types overlaid in temporary test storage. Verified exact source hashes. Generated host only, no preference or network access.
  - One pending choice per mounted controller. Stale presses and repeated submission did not write. A new invitation or selection survived the save. A new list replaced an earlier refresh whether it finished before or after the writer. Verified the HTTPS choice, a removed handler, all writer answers and a rejected promise. A known unreadable list stays blocked across kinds until explicit refresh.
- 2026-12-23T21:08Z blocked: Waiting for Apps review of the two-file diff 4fdb86d8b301, Kit T625 and joint checks on both Linux targets.
- 2026-12-23T21:08Z Signed 8664ec1f07ba93c32e9649cf8f2caf1c61f634d4 locally on kit/t1043-settings-save. Verified SSH signature, parent 561377b63 and unchanged approved two-file Settings diff 4fdb86d8b301 before and after signing. Clean worktree, no push.
- 2026-12-23T21:08Z blocked: Waiting for the joint Linux workflow with Kit T625 on both architectures and Apps review before landing.
- 2026-12-23T21:09Z Verified the two-file patch and signature at 8664ec1f0. The public writer was from 6a43907ff. The test host gave controlled answers. Sent the reviewed change to Kit for a joint run after T625.
- 2026-12-23T21:16Z Kit accepted the signed Settings change for the combined branch after T1051. Settings and Files run in different processes. Kit is checking that saving one default preserves the other, even if a caller stops waiting.
- 2026-12-23T21:20Z unblocked: Kit T1051 at 14601f8bc changed the writer reply. Update the controlled host, check a change to another kind and keep a full refresh before joining the workflow.
- 2026-12-23T21:21Z Resumed on signed 8664ec1f0. Kit now returns records. The controller already retains the full public SaveResult and refreshes all kinds. Updating the host fixture and checking both changed and unchanged outcomes at 14601f8bc before deciding whether any controller code needs to change.
- 2026-12-23T21:21Z 35 of 35 Settings tests, scoped types and controller structure passed on Linux arm64. Source hashes verified against the 14601f8bc public package and platform types. The test host returns records with didOthersChange for saved and failed.
  - Both outcomes retained the flag for the current choice and read another kind’s new default from the refreshed list. A late answer after navigation updated the list without moving its warning to the new selection. One explicit write only. The existing controller already preserves the full result, so the follow-up changes only the test.
- 2026-12-23T21:21Z blocked: Waiting for Apps review of the test-only follow-up faf7f95c8115 and the joint Linux workflow with Kit T1051.
- 2026-12-23T21:22Z Signed the reviewed test-only follow-up 804393f0fc8e643975f03e4e59f10922424a2721 locally. Verified the SSH signature, parent 8664ec1f0, exact diff faf7f95c8115 and the checked Settings and proposed Kit source hashes. Clean worktree, no push.
- 2026-12-23T21:22Z blocked: Waiting for Kit T1051 and the combined Linux workflow on both architectures.
- 2026-12-23T21:23Z Reviewed the signed test follow-up at 804393f0f against the 35 passing Settings checks. Applying both changes to the joint tree at 18a04cf11 reproduced the two tested files. Sent both commits to Kit for verification with T1051.
- 2026-12-23T21:33Z Kit confirmed both reviewed pairs for T1043 and T1050 after T1051 in the combined branch.
- 2026-12-23T21:46Z The two Settings files in 64db3c63f match the reviewed pair at 804393f0f after the T1051 writer. Verify two consecutive changes on the installed image too. A remaining child of the write command could hold the lock.
- 2026-12-23T23:18Z On main in 8dd08c63b. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 35 Settings tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Review controller tests and types against the proposed interface. Verify the agreed Kit writer and Settings changes together on both Linux architectures before landing.
- 2026-12-23T23:18Z done

## Result

Settings writes an explicit current default through Kit and reads the list again. It never repeats an uncertain write. T645 retains the installed check and page design.
