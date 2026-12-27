---
id: T2163
title: Software — Recognize an update that adds translations without changing the build
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T18:43Z
parent: T851
---

## Goal

OS T2089 can fetch an installed app’s language files with the same app build. Check what Software learns from List and Watch when the app is open and while an automatic update is deferred. Use the actual service contract and generated replies.

Avoid claiming a download finished, a new version arrived or the session language changed without evidence. Keep visible design choices in T508.

## Done when

- [ ] Compare an unchanged app with and without a pending language update. Check what a refresh and the job result change, including an open app.
- [ ] Show which facts Software can report, what stays unknown and whether the existing controller needs a change. Leave a repeatable case.

## Log

- 2026-12-27T18:42Z started
- 2026-12-27T18:43Z List can report an update for the same installed build when the app’s own translations lack a language. A shared runtime alone has no app flag. Watch reports jobs and the automatic setting, with no separate reason for a hold.
  - A round can finish unchanged with the open app still waiting and no job of its own. I will compare the app page with the Updates inventory after that reply.
