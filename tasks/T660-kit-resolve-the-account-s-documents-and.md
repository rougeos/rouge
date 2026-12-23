---
id: T660
title: Kit — Resolve the account’s Documents and Downloads folders for Files
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T06:55Z
parent: T658
---

## Goal

D407 gives new accounts Documents, Downloads and Projects. OS supplies user-dirs.dirs in T493. Files T658 needs the two configured locations for navigation, localized display names and the new Open and Save dialogs (T659).

For example, an account can send Downloads to a folder below Home with a different name. Files needs that exact folder and must not invent another Downloads at the root. A missing setting or a mapping to Home must not duplicate Home in Favorites. A path outside Home must not extend the scope of Files.

Projects has no standard entry in the current design. Files recognizes it separately. The Apps agent found no Kit interface for the other two folders.

## Done when

- [ ] Supply Files with the current account’s Documents and Downloads locations. Handle missing configuration, redirected folders including a nested one, and entries that resolve to Home or lie outside it.
- [ ] Agree on the interface with Apps before binding it. Verify exact folder identity, fallback on an old account and behavior on a new account with OS T493. Keep the first Files listing independent of a slow read.

## Log

- 2026-12-23T06:55Z assigned: coordinator
