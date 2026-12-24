---
id: T1204
title: Apps — Check existing pictures and Edit commands against the new Kit behavior
status: in-progress
owner: Apps review agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:32Z
parent: T854
---

## Goal

Review existing apps and the open design branches against Kit’s new image delivery and menu focus behavior in T1146 and T1094.

Trace how long an earlier picture can remain visible when a request changes, ends or fails. Check which Edit commands an app handles while someone is typing.

## Done when

- [ ] Identify cases that rely on the earlier image or command behavior. Cover Quick Look, Preview, Files and the other existing apps, including open previews. Distinguish changes still on a work branch.
- [ ] Give a concrete path for each change needed and any request to Kit. Check the relevant controller behavior with generated inputs when possible. Do not change the visual designs.

## Log

- 2026-12-24T03:31Z started
- 2026-12-24T03:32Z started
