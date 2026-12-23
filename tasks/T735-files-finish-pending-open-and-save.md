---
id: T735
title: Files — Finish pending Open and Save requests when the process ends
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:47Z
parent: T707
---

## Goal

The Files session already owns the browser, database and folder cache. Give it the lifetime of each in-process dialog request as well. Ending the session should resolve unfinished requests exactly once, even while a folder read or confirmation is pending.

Keep the dialog separate from browser windows. Let a session with no browser serve requests without saving a browser window or changing the next activation. Leave the transport, timeout and portal permissions in T692 and T625.

## Done when

- [ ] Check a dialog-only start and two concurrent requests sharing one cache. Closing the browser or losing one caller must leave the other request usable and its draft intact.
- [ ] End the session during preparation and confirmation. Fail each outstanding request once without returning a target. Preserve earlier cancellation or confirmation, release subscriptions and reject any later request.
- [ ] Check generated folders on Linux, review the lifecycle against Kit and land after both architectures pass. Keep the designs and desktop connections separate.

## Log

- 2026-12-23T10:47Z started
