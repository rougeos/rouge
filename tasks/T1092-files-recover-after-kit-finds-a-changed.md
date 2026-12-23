---
id: T1092
title: Files — Recover after Kit finds a changed Save destination
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:52Z
parent: T659
---

## Goal

Kit can report that a new file took a free name, or that the listed file changed, while Files still shows the same folder. Try the real chooser and request adapter with a delayed folder update. See whether a person can review the destination and act again without editing the name.

Follow the existing Kit contract for a changed item. Keep the first document grant decision in T929 separate.

## Done when

- [ ] Reproduce a changed reply after Save and after Replace in a generated Home. Distinguish an item change from a timeout. Check if a repeated action submits old evidence or skips a new confirmation.
- [ ] For an observed failure, keep the draft and filter while the current folder is read again. Require deliberate review, Save and any new Replace. Ignore superseded requests. Cover the timeout and cancellation paths.
- [ ] Review the controller and the public Kit contract. Verify any code on both Linux targets before landing. Leave the actual dialog and desktop checks in T659.

## Log

- 2026-12-23T22:51Z started
- 2026-12-23T22:52Z Testing a delayed folder update with the signed T1090 chooser and request adapter. Comparing a changed Save destination with an unanswered pin request, stale replies and cancellation.
