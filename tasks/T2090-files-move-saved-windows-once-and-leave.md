---
id: T2090
title: Files — Move saved windows once and leave the transfer history intact
status: in-progress
owner: apps-window-migration
area: apps
created: 2026-12-27
updated: 2026-12-27T14:31Z
parent: T1207
---

## Goal

Files keeps window state and transfers in one database. D554 puts only the window state in reserved storage. Work out how Files can move existing windows without reviving a closed window or starting work again.

Try the handoff on generated databases. Include an interruption between committing the new state and recording the change in the old database. Keep the current app and design previews unchanged.

## Done when

- [ ] Check both sides of each interruption. Compare window keys, placement, selected files and sidebar sizes, including after closing a migrated window and losing the new state store.
- [ ] Keep pending, claimed and answered transfers in the backed-up store without starting them. Report the replay, where the handoff must stop and any choices needed before integration.

## Log

- 2026-12-27T14:31Z started: Check the existing Files schema and interrupt a trial migration on generated data. Keep it separate from the T1207 launch trial.
