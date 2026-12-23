---
id: T737
title: Files — Check relaunch after a folder or window changes while Files is stopped
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:56Z
parent: T495
---

## Goal

Exercise the Files startup path with a saved window key in a generated Home. The database already remembers a folder, selection and order. Verify what the person sees on a new launch if the folder or selected file changes between processes.

Start with an isolated trial. Keep the app’s current behavior for ordinary launches. The desktop restore protocol is open in T423 and T426. Do not expire, reassign or delete old keys.

## Done when

- [ ] Use the real startup controller and SQLite. Compare a session end, an explicit close and a restart with a supplied key. Check the saved selection and descending order alongside the first visible rows.
- [ ] Reopen with the folder temporarily unavailable, with the selected file removed, and after restoring the folder. Include two distinct names with the same display text if supported. Verify no unrelated selection or filesystem write.
- [ ] Count the retained keys in repeated ordinary launches and contrast a supplied key. Report the gaps in desktop support to Kit and identify concrete follow-ups. Make no new policy choice.

## Log

- 2026-12-23T10:56Z started
