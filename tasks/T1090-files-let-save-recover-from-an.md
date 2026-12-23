---
id: T1090
title: Files — Let Save recover from an unsuccessful first destination check
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:46Z
parent: T659
---

## Goal

A first read of a typed or suggested Save destination can fail before the folder changes. Find out whether someone can retry it without retyping or navigating.

Keep a failed read from authorizing any write. Reuse the explicit destination review from T1087 if the draft would otherwise be stuck.

## Done when

- [ ] Reproduce the first failed check in a generated Home. Show what the presenter can offer, and keep the name, filter and directory unchanged.
- [ ] If needed, expose a deliberate retry without automatically checking again. Preserve the evidence Kit needs for a listed file. Retain separate Save and Replace decisions and cover delayed replies.
- [ ] Review on the combined controller. Verify both Linux targets before landing any code with Kit. Presentation stays in T659.

## Log

- 2026-12-23T22:46Z started
- 2026-12-23T22:46Z Checking failed and contradictory first reads of both typed and suggested Save destinations. Replaying separately with T1088 on the same generated inputs.
