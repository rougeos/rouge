---
id: T1323
title: Apps — Check existing launch and confirmation paths with the new Kit rules
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:57Z
parent: T118
---

## Goal

Review the existing app code and outstanding design branches after Kit 6dd6c9db3. Follow the original input through a delayed Open and confirmation, including a held button and a caller that exits. Compare what our real app manifests produce with the proposed desktop entry change in T1315.

Start with Files, then check the other apps. Include relevant previews without changing them. Distinguish sample controls, actual handlers and the ordinary navigation that does not confirm a question.

## Done when

- [x] Check the current T949, T1198 and T1230 requirements against the shipped and pending handlers. Identify anything still missing with the smallest example, expected effect and the task that should own it.
- [x] Compare the launch files generated for the app manifests on main with the proposed Kit T1315 change. Report any app action, stale guidance or integration gap. Keep the installed launch proof with the system and desktop tasks.

## Log

- 2026-12-24T07:50Z started
- 2026-12-24T07:51Z Files is the only manifest under apps with a Kit app ID on this main revision. The live browser navigates folders. The document-opening controller and guarded portal adapter are present but separate from that route.
  - I am comparing service-files output for all five manifests with the proposed T1315 launcher, then checking the design source inventory without opening any samples.
- 2026-12-24T07:53Z Real service-files generated Files on both revisions and declined the other four id-less manifests. Files retains --files %F, inode/directory, the bus service and the unit. The proposed desktop entry uses X-Rouge-OnBus=true.
  - On 986308427, the Files element still demands DBusActivatable=true, and the OS desktop key check rejects the proposed entry. I reproduced both in isolation and notified the coordinator. No app manifest change is needed.
- 2026-12-24T07:54Z I checked the exact Files line and allowed key list at 986308427. T1325 asks OS to change both with the pin that takes T1315. Kit and OS have the reproduction. The current image pin stays on the current checks.
- 2026-12-24T07:54Z I replayed generation for both versions. The two results matched the independent run byte for byte, including both refusals. The parser retained five paths, a non-UTF-8 input and the empty argument case.
- 2026-12-24T07:55Z OS accepted T1325 for the first desktop pin with T1315. The image test will exercise both an immediately exiting caller and a direct bus request. No change needed for the eighth group.
- 2026-12-24T07:55Z Main contains T1235 at 45ee72ce7 and T1266 at a59edc9e3. The eight reviewed files still match the original signed work. The live table accepts folders only. The separate desktop chooser calls mayConfirm before checking or pinning and keeps Cancel immediate. The delayed file command takes the original press before layout.
  - All 18 registrations and 387 sampled source paths still match T1269. Comparing 17 draft manifests gave 14 desktop entries with only the bus key changed and three without an ID. The Open With design is a Kit prototype.
- 2026-12-24T07:56Z checked: Check the current T949, T1198 and T1230 requirements against the shipped and pending handlers. Identify anything still missing with the smallest example, expected effect and the task that should own it.
- 2026-12-24T07:56Z checked: Compare the launch files generated for the app manifests on main with the proposed Kit T1315 change. Report any app action, stale guidance or integration gap. Keep the installed launch proof with the system and desktop tasks.
- 2026-12-24T07:56Z Repeated the isolated comparison twice with identical output. See build/t1323/README.md and bash build/t1323/replay. The OS entry check and Files element need coordination before the proposed entry ships. The old launch description in the OS app guide and the checklist in Kit’s app lifetime proposal also need updating.
  - T659 and T948 must bind each Window key, onShown and synchronous confirmation to the same chooser. Keep folder navigation and cancellation immediate. T644 and T650 should preserve the original Open press through a delay and use a fresh input for a later viewer choice.
  - The ordinary quit allowance starts at the Kit call. It cannot send an action deferred until after quit. Actual launchers, portal routing, focus and hardware timing remain separate checks.
- 2026-12-24T07:57Z My expanded comparison matched the recorded output for all 17 app drafts, both launch files and both groups of handlers. Sent Kit the stale checklist and CLI explanation. Confirming a chooser and opening a document still need real window integration.
- 2026-12-24T07:57Z done

## Result

All five current app manifests and 18 preview registrations reviewed. Only the launcher key changed in generated entries. OS accepted both compatibility checks in T1325. Keep T1235 and T1266 when connecting the live windows. No app source change needed.
