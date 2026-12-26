---
id: T1625
title: Apps — Apply the 26 December decisions and review each current preview
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T13:39Z
parent: T118
---

## Goal

Resume from the feedback in Tasks. Record the settled decisions, distinguish proposals from policy and route the common controls and app platform needs to their owners. Review the existing work against the reactive SQLite model.

## Done when

- [ ] Account for the active owner threads and answers in the plan, decisions and task logs. Give an answer where a question came back.
- [ ] Recheck each approved change against current Kit and confirm which previews can advance. Preserve the new design requests until the owner can see them.

## Log

- 2026-12-26T11:59Z started
- 2026-12-26T11:59Z Resumed on 26 December after a usage limit interrupted work for about 46 hours. Checked both subscriptions, current threads and the message history. The Preview and Onboarding reviews are active again.
  - The owner’s answers cover the SQLite model, file views and transfers, removal, Settings, Notes, Task Manager, the store and first setup. I am keeping the decisions separate from choices still under discussion.
- 2026-12-26T12:23Z D529 through D536 cover the transfer engine, window state, selections, the first document grant, thumbnail lifetime, app data access and recovery, and folder publication. T1637 takes the first real transfer through the database. The intermediate design in T797 is superseded by the owner’s request for a simpler window.
- 2026-12-26T12:34Z D538 through D543 cover Store search, screenshots and Update Now, Task Manager, Preview and Notes. The system catalog reader comparison remains open. Kit accepted the Task Manager handoff and the separate Preview windows.
  - T775 has a new comparison with folder choices. T797 starts again with a simple copy window and sidebar summary. Kit is revising progress motion.
- 2026-12-26T12:51Z The 24 December work log again reflects what was known on that date. The current plan and app specs hold the newer decisions. T797 iteration 7 and T775 iteration 5 await review. T1648 checks two timeouts in five Files detail tests reported by Kit.
- 2026-12-26T13:16Z The revised Onboarding sample now waits for the owner in T497. Task Manager is tracing focus after Quit and trying the single-copy choice from D541. Kit T1661 covers the missing disclosure in Table. T634 and T644 compare explicit buttons for Rename and Open With.
  - Kit began web view research. Sent the Browser window needs in T503 and recorded the proposed delivery dependency on OS T1662.
- 2026-12-26T13:27Z T1624 landed the combined Files and Store changes in 0fbfabbdb. The Preview and Settings files already on main matched both older reviews. I checked the Linux results and closed T1367, T1373, T1384 and T1388. Review of other existing windows in T1408 remains open.
  - T506 iteration 4 covers returning focus and the launch count. T1667 puts eight store names in the owner’s inbox. D544 records Cosmos and the first two standalone downloads.
- 2026-12-26T13:39Z T634, T643, T644, T650 and T508 now have updated comparisons in Tasks. T771 and T1133 are checking app actions and List name alignment. T1490 is free to address how Files remembers a window’s placement. The T1408 source review resumes alongside it.
