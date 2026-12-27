---
id: T2163
title: Software — Recognize an update that adds translations without changing the build
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T18:49Z
parent: T851
---

## Goal

OS T2089 can fetch an installed app’s language files with the same app build. Check what Software learns from List and Watch when the app is open and while an automatic update is deferred. Use the actual service contract and generated replies.

Avoid claiming a download finished, a new version arrived or the session language changed without evidence. Keep visible design choices in T508.

## Done when

- [x] Compare an unchanged app with and without a pending language update. Check what a refresh and the job result change, including an open app.
- [x] Show which facts Software can report, what stays unknown and whether the existing controller needs a change. Leave a repeatable case.

## Log

- 2026-12-27T18:42Z started
- 2026-12-27T18:43Z List can report an update for the same installed build when the app’s own translations lack a language. A shared runtime alone has no app flag. Watch reports jobs and the automatic setting, with no separate reason for a hold.
  - A round can finish unchanged with the open app still waiting and no job of its own. I will compare the app page with the Updates inventory after that reply.
- 2026-12-27T18:45Z With the same open build and unchanged marks, the automatic round ended without a row for the app. Updates read List a second time and saw the pending update. The app page kept its first reading and did not offer Update until a local reread.
  - The later individual job changed something without requiring a restart. Both readers then refreshed and agreed. I will check disabled updates and a small private correction.
- 2026-12-27T18:46Z checked: Compare an unchanged app with and without a pending language update. Check what a refresh and the job result change, including an open app.
- 2026-12-27T18:46Z With automatic updates off, the same open build became eligible on List even when a catalog refresh reported no change. A double press sent one manual update. Download progress at 100 percent was still pending.
  - A failed job left the update available on the next List. A shared job could change the group without an app job. A different installed build with the same version label needed a restart until the old copy closed.
- 2026-12-27T18:48Z A private change reread the installed page when a new group ended. Both inventories then made two reads and agreed, even with a delayed first reply. An app and group finishing together added one read per inventory.
  - Repeated the generated replay twice. A silent change while updates are off still needs a local reread. The replies cannot identify the language, prove a translation download or say that the session changed. No product changes.
- 2026-12-27T18:48Z checked: Show which facts Software can report, what stays unknown and whether the existing controller needs a change. Leave a repeatable case.
- 2026-12-27T18:49Z Reproduced the discrepancy and the private correction against main 993d12960. The delayed initial response also left the app page behind Updates. Both views agreed after one fresh List each with the trial change.
  - No live service or translation download was involved. A silent change with no event still needs a fresh local read.
- 2026-12-27T18:49Z done

## Result

Software can show that an update is available for the same build. It cannot say which translation arrived, why a job was held or which language is active.
Found a stale app page after a group finished without an individual job. A small trial fixed the generated cases. A separate change will check it against the other action tests.
