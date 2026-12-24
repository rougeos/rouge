---
id: T1463
title: Files — Decode the current Quick Look selection on the installed image
status: in-progress
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:12Z
parent: T650
---

## Goal

Earlier checks covered timings and the Preview package. Follow the Files directory reader and Quick Look selection through the installed picture helper with generated images. Measure the request and the completed resource independently of drawing.

## Done when

- [ ] Use an isolated test folder with two visibly different images. Verify selected identity, dimensions or content and release or reuse after switching and dismissing. Distinguish actual native operations from host simulation.
- [ ] One bounded disposable arm64 TEST guest only if supported. No preview window, user content, persistent thumbnail policy, network or extra permissions. Keep an offline replay and record the first unsupported step if blocked.

## Log

- 2026-12-24T13:10Z started
- 2026-12-24T13:10Z The installed Kit and current source match for the native file reader, image reader and Quick Look picture controller. Files has later cache changes, but the Quick Look acquisition and recheck methods match. I will run the current Files controller on the installed module and compare the selected file descriptor, helper output, registered pixels and cleanup through a switch and dismissal.
- 2026-12-24T13:12Z A local negative control closed all three selected handles and reported unsupported without a helper. It used a Node stand-in for the file opener. The guest will use the installed native reader and helper and will compare every decoded byte stream with the registered pixels.
