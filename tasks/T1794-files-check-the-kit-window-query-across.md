---
id: T1794
title: Files — Check the Kit window query across startup and a delayed restore
status: done
owner: Files window agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:24Z
parent: T1678
---

## Goal

The public JavaScript call for T1771 is now committed on the Kit branch. T1792 used a simulation. Compare the actual exported function with Files on generated records, including what happens between the reply and the continuation that reads it.

Keep manual recovery open in Q540. Use a generated host and temporary database only. Leave all real records alone.

## Done when

- [x] Exercise the exported call with a held restore, unknown answer, a newly mentioned or rendered window and a local restore that begins while the answer is pending. Confirm that a stale reply cannot affect a replacement or a new session.
- [x] Compare the application’s own remaining duties with the Kit example. Give a repeatable replay with exact revisions and the boundary of the simulated host. No expiry or cleanup policy.

## Log

- 2026-12-26T21:20Z started
- 2026-12-26T21:21Z Confirmed that 45f999dea exports forgottenWindows and that its Files subtree matches 29a9b5617. The function filters known IDs when the host answers. The Kit example also checks app use after the await.
  - I will compare both orders around that boundary using generated host events, the real client and the Files database. No cleanup policy will be applied.
- 2026-12-26T21:23Z Used the actual Kit client and Files startup on 45f999dea with a generated host. Asking about 2, 3 and 4 while a restore named 2 and 3 gave two different answers.
  - If the launch came before the host reply, Kit returned just 4. If it came after the reply but before the app continued, Kit returned 2, 3 and 4. Files had already begun loading 2. The trial’s same-turn app guard retained 2 and 3 in both orders.
  - This tests a generated JavaScript ordering. It does not establish that a real compositor could offer a forgotten ID.
- 2026-12-26T21:23Z Replayed eight scenarios with the exported client from 45f999dea, a generated host and the actual Files launcher and database. When the host answered before a restore arrived in the same JavaScript turn, the reply still included both names. The final app check protected both. Starting a local restore and failing before the answer also required an app check.
  - The reused position and a closed session both rejected the late answer. The test substituted a read for deletion in Kit’s example. These observations describe JavaScript timing, not a native desktop offering a forgotten placement.
- 2026-12-26T21:23Z The exported call matched the T1792 control with 45 placements submitted, four held and 41 returned. Unknown and an older host that rejected the request both gave undefined. The generated host also confirmed the client remembers two IDs rendered earlier in this run.
  - A local open needed the Files guard both before and after the host reply. The same guard retained a failed start. The query still returned the old ID after a close and reuse. Checking the original key and placement excluded the replacement. Session end excluded both early and late replies.
- 2026-12-26T21:23Z checked: Exercise the exported call with a held restore, unknown answer, a newly mentioned or rendered window and a local restore that begins while the answer is pending. Confirm that a stale reply cannot affect a replacement or a new session.
- 2026-12-26T21:24Z The expanded replay matched all ten scenarios, including a fresh process reading the previous session’s database and a reply received after close. The client returned 41 of the 45 queried placements, matching T1792. The only changes to generated data were ordinary window lifecycle operations. Kit has the result.
- 2026-12-26T21:24Z Ten final scenarios agreed twice under the Apps lock. A fresh process on the previous session’s database passed over an unknown ID and restored the held folder. A late answer after session end did not reach the old database.
  - Run bash build/t1794/replay. The private adapter used the exact Kit documentation example, projected Files’ key and placement columns and recorded matches without deletion. It checked session lifetime separately. No native transport, older backup restore or actual recovery policy ran. Q540 stays open.
- 2026-12-26T21:24Z checked: Compare the application’s own remaining duties with the Kit example. Give a repeatable replay with exact revisions and the boundary of the simulated host. No expiry or cleanup policy.
- 2026-12-26T21:24Z done

## Result

The public Kit client, Files launcher and SQLite passed ten generated scenarios. Files must still check the session, any local starts and every offered placement when the answer arrives. Rechecking the original window key and placement protected a replacement window after close.

A generated host supplied the events. Native delivery and the manual recovery choice in T1678 remain open. No cleanup was enabled.
