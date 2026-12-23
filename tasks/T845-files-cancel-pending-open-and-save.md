---
id: T845
title: Files — Cancel pending Open and Save requests before a window appears
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:57Z
parent: T659
---

## Goal

Use the request handling in T735 for the Files side of the shared desktop portal chosen in D521. A caller that leaves before its dialog appears must never see a late window or grant. The other caller’s draft and an unrelated copy must survive.

Use controlled requests and real Files sessions. Leave transport, permission decisions, timers and parent windows to Kit and OS. Keep the T659 design separate.

## Done when

- [ ] Check early cancellation, two callers, delayed confirmation, loss and restart of the shared service and orderly Files exit. A new connection must be able to reuse an old number without receiving any earlier result.
- [ ] Review request ownership and cleanup with Kit. Verify the independent Files logic on both Linux targets. Leave actual desktop and image checks to T659, T664 and T341.
