---
id: T2882
title: Permissions: match first-open folder prompt and grant to the exact folder requested (e.g. Downloads)
status: in-progress
owner: t2882-folders
area: os
created: 2026-12-31
updated: 2026-12-31T07:21Z
parent: T2540
---

## Goal

The first-open app permission dialog is too coarse for folder access: when a Flatpak app only requests access to the Downloads folder, the user is asked to grant wide document/folder access instead.

Owner, 2026-12-30 (M1 Air on Image 34):

I don't think the permission is precise enough on first open: when an app just wanted access to the downloads folder, I got the dialog asking if I wanted provide wide document access.

Review how Flatpak filesystem requests (such as xdg-download, xdg-documents, xdg-pictures, xdg-music, xdg-videos, home/host) map to first-open permission switches and effective Flatpak overrides in os/services/apps and Kit's first-launch dialog (T2540), so an app asking only for Downloads asks for and receives only Downloads rather than wide folder access.

## Done when

- [ ] Audit the current Flatpak filesystem-to-permission mapping and identify why a Downloads-only request presents wide document access.
- [ ] Propose (or ask the owner if a policy choice is needed under specs/03-app-model.md / D443) and implement precise per-folder permission grants (at minimum distinguishing Downloads from wide user folder access) across OS overrides and Kit's first-open dialog.

## Log

- 2026-12-31T07:20Z assigned: t2882-folders
- 2026-12-31T07:21Z started
- 2026-12-31T07:21Z Reading the whole way of a folder request on main; finding and design first, no code.
