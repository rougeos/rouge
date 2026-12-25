---
id: T1536
title: Apps: a sandboxed app gets a secret of its own
status: in-progress
owner: t402-secrets
area: os
created: 2026-12-25
updated: 2026-12-25T08:56Z
parent: T402
---

## Goal

A sandboxed app that asks the system for a place to keep the key to its saved sign-ins gets one: 64 random bytes of its own, the same every time, which no other app can read.

The design is T402's: a small service of ours for each person, behind the portal every Flatpak already knows. The bytes lie beside the app's data, so they go, come back and move with it. No password and no question, ever.

Only the TEST and development images carry it at first, as the other portal service.

## Done when

- [ ] An app from Flathub that saves a sign-in through the portal still has it after a restart of the machine
- [ ] Another app, and the same app of another person, get other bytes; no sandboxed app can read the file or call the service itself
- [ ] Deleting an app with its data deletes the secret; restoring its folder brings it back
- [ ] Both outside readings, and the decision record

## Log

- 2026-12-25T08:28Z started
- 2026-12-25T08:28Z Building stage 1 on base/app-secrets, to the coordinator's rulings: the program first, then its packaging, then the image test F23.
- 2026-12-25T08:31Z Program written (os/services/secrets): 10 unit tests and clippy pass on a build machine; a run against the real portal front end there gives 64 bytes, the same for the same app and others for another. At rest it holds 1.3 MB of private memory with one allocator arena set in its unit (3.3 MB without; zbus's blocking use without tokio is worse, 7.4 MB). So it stays running.
- 2026-12-25T08:37Z Packaging is in the branch's working tree: element, units (systemd-analyze 0.5; sees only the apps folder of the person's home), portal files, the image's rouge-portals.conf, the checker's rule for a second portal backend (its own tests pass), the lists, the ceiling line and the docs. The hardened unit answers through the real front end on a build machine. Now the image test F23.
- 2026-12-25T08:38Z Committed on base/app-secrets, not pushed: waiting for the coordinator to read the code first. Unit tests (10) and clippy, the checker's own tests (also as root), the repository's source checks and the harness's rules pass locally. F23 is written and its verdicts are tried on made-up results; it has not run on an image.
- 2026-12-25T08:38Z blocked: The coordinator reads the code before the first push.
- 2026-12-25T08:41Z started
- 2026-12-25T08:53Z The first outside reading's repairs are in a second signed commit on the branch, not pushed: it goes up after run 51756814836 is read, in one push with what that run asks for. Local checks pass (10 unit tests, clippy, checker 212, source checks); the new full-pipe check was seen to fail against a copy of the service that waits on the pipe.
- 2026-12-25T08:56Z unblocked
- 2026-12-25T08:56Z The repairs after the first outside reading are read and accepted (OS coordinator, 2026-12-25; e059e0d0a, not pushed). They go up once run 51756814836 is read.
