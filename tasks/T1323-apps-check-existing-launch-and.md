---
id: T1323
title: Apps — Check existing launch and confirmation paths with the new Kit rules
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:51Z
parent: T118
---

## Goal

Review the existing app code and outstanding design branches after Kit 6dd6c9db3. Follow the original input through a delayed Open and confirmation, including a held button and a caller that exits. Compare what our real app manifests produce with the proposed desktop entry change in T1315.

Start with Files, then check the other apps. Include relevant previews without changing them. Distinguish sample controls, actual handlers and the ordinary navigation that does not confirm a question.

## Done when

- [ ] Check the current T949, T1198 and T1230 requirements against the shipped and pending handlers. Identify anything still missing with the smallest example, expected effect and the task that should own it.
- [ ] Compare the launch files generated for the app manifests on main with the proposed Kit T1315 change. Report any app action, stale guidance or integration gap. Keep the installed launch proof with the system and desktop tasks.

## Log

- 2026-12-24T07:50Z started
- 2026-12-24T07:51Z Files is the only manifest under apps with a Kit app ID on this main revision. The live browser navigates folders. The document-opening controller and guarded portal adapter are present but separate from that route.
  - I am comparing service-files output for all five manifests with the proposed T1315 launcher, then checking the design source inventory without opening any samples.
