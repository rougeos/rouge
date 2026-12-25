---
id: T1509
title: Apps: an app of ours brings back the windows it had (T426, step 4)
status: in-progress
owner: t1509-restore-launch
area: kit
created: 2026-12-24
updated: 2026-12-24T23:06Z
parent: T426
---

## Goal

After a restart each app of ours is to come back with the windows that were open (T426, D242).

The desktop's half is built (step 3): it keeps which windows were open, and answers an app that asks for its own. This is the framework's half: the question, one launch named `restore`, and the launches that wait for it.

The design is in `kit/docs/proposals/restoring-apps.md`, "What an app of ours writes", "How `restore` reaches it" and "What step 4 finds".

## Done when

- [ ] On our desktop an app of ours that is started again brings back the windows it had, by one launch 'restore' that names them, whoever started it
- [ ] A launch that comes with the start or meanwhile (a file, a link) waits until the windows are back, 3 seconds at most, and opens nothing twice
- [ ] An app that is not told of any window starts exactly as today, and so does every app on another desktop, in a sandbox and on macOS, with no time added
- [ ] Files brings back the windows it had open, on its real start
- [ ] Each check is seen to fail with its fault put back

## Log

- 2026-12-24T22:31Z assigned: t1509-restore-launch
- 2026-12-24T22:31Z started
- 2026-12-24T22:31Z Started on kit/t1509-restore-launch from 53550531c.
- 2026-12-24T22:37Z Read the design and the compositor's side. Plan: the question on a connection of its own (a windowless start has no window yet), brought after a roundtrip on the windows' connection; the launches held in launches.rs; Files shows its window at its first launch.
- 2026-12-24T22:51Z Built and pushed e347975c0 (Rust not compiled before the push): runs started, hosted job 51681433747 and a whole kit run with x86_64 and macOS.
- 2026-12-24T23:06Z Hosted job 51681433747: the Rust builds, kit-core and launches tests pass, React 184 and Files 660 Node tests pass. It had no compositor, so the new checks were not judged there; kit run 51681437881 is in progress.
