---
id: T2536
title: Files: remove toolbar Rename button and support inline rename in all views
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T04:42Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Files app doesn't need a rename button. It's either through context menu or Enter. Also, renaming changes the view. We need to support renaming in all views.'

Update Files:
- Remove the Rename button from the toolbar (keep Rename in the context menu and on Enter).
- Remove the temporary workaround that switches Icons/Columns to List during rename; wire true inline renaming across Icons, List, and Columns views using Kit's T2382 (already landed on main).

## Done when

- [ ] Toolbar Rename button is removed; renaming works via context menu and Enter
- [ ] Inline renaming works directly in Icons, List, and Columns without switching views
- [ ] Verified in tests and on the running Files app
