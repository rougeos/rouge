---
id: T495
title: Restore the Files window’s working state from SQLite
status: in-progress
owner: Files state agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:36Z
parent: T117
---

## Goal

Keep the folder, selected entries and sorting for each window across restarts. Use a stable window key and saved facts. The directory cache remains the source for current file listings.

Build the storage and test it against fixtures separately from the preview design. See D501, spec 10 and Kit T423.

## Done when

- [ ] Two windows reopened in reverse order recover their own data. Retire a closed window without forgetting one that quit.
- [ ] Show an edit is available immediately after commit. Verify rollback, reopening after interruption, and safe handling of unavailable folders and newer schemas.
- [ ] Integrate with the actual app after the relevant design and Kit work. Check the result on main.

## Log

- 2026-12-22T13:35Z started
- 2026-12-22T13:36Z The current window tracks a Home-relative path, selected names and Name sort direction. Using one SQLite row per open window with a stable key. The folder cache still decides which selected names exist. The current Kit live query package supplies transactions and synchronous notifications.
