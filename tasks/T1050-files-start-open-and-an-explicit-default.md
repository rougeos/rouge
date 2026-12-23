---
id: T1050
title: Files — Start Open and an explicit default choice from one press
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:16Z
parent: T644
---

## Goal

T1044 found that a separate call from the view can write twice on a double press, or write after the chooser is gone. Use the same check inside the single-file controller for the chosen viewer and the explicit request to save that choice.

Use the public Kit T625 proposal. Start opening first and save the explicit preference independently, keeping each result. Keep the registered chooser and layout untouched. Real settings and installed launch checks remain in T644.

## Done when

- [ ] Admit one current offered app for the current file and kind, including a sole handler and a missing old choice. Preserve the exact path. No stale callback, duplicate press, unreadable list or ordinary Open Once may write a preference.
- [ ] Keep both outcomes in either order, even if one fails or is uncertain. Preserve explicit cancellation of Open and avoid retrying either request. Retire late results when the selection changes. Use a fresh reading to learn the default on reopening.
- [ ] Review tests through the public Kit calls with controlled replies, types and controller structure. Check the agreed Kit writer and Files together on both Linux targets before landing.

## Log

- 2026-12-23T21:12Z started: Starting on 2307dd7cf. I will apply only the proposed public writer changes to a private test copy and exercise the real Files hook against controlled host replies.
- 2026-12-23T21:13Z Applied only the four public TypeScript changes from Kit 6a43907ff in scratch. This keeps the existing file dialog exports in the joint tree. useOpenItem currently has no mounted Files caller. The test supplies the real Kit calls over a controlled host.
- 2026-12-23T21:15Z The controller now takes its service from the app root. A single guard admits Set Default and Open, starts Open first and keeps the write result separately. Cancel applies only to a pending Open. Existing 31 tests, Files types and controller structure passed on the isolated Kit combination. Adding targeted regressions.
- 2026-12-23T21:16Z Kit T1051 covers simultaneous choices across processes before the shared writer lands. The caller still needs a fresh read after a timeout.
