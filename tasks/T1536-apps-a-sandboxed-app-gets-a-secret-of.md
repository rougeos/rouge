---
id: T1536
title: Apps: a sandboxed app gets a secret of its own
status: done
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-26T16:29Z
parent: T402
---

## Goal

A sandboxed app that asks the system for a place to keep the key to its saved sign-ins gets one: 64 random bytes of its own, the same every time, which no other app can read.

The design is T402's: a small service of ours for each person, behind the portal every Flatpak already knows. The bytes lie beside the app's data, so they go, come back and move with it. No password and no question, ever.

Only the TEST and development images carry it at first, as the other portal service.

## Done when

- [x] An app from Flathub that saves a sign-in through the portal still has it after a restart of the machine
- [x] Another app, and the same app of another person, get other bytes; no sandboxed app can read the file or call the service itself
- [x] Deleting an app with its data deletes the secret; restoring its folder brings it back
- [x] Both outside readings, and the decision record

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
- 2026-12-25T09:19Z Run 51756814836 read (OS coordinator): 19 of the group's 21 tests pass, F23 and F8 are red. One cause is real, two are in the test's script.
  - Real: the portal's front end takes its name before it offers this interface, so the very first call after its start is refused. It is started with the session now, before any app.
  - The test counted 48 of 64 bytes, and used a name that F8's script already had.
- 2026-12-25T09:25Z First image run: the secret part and one older check of the same part came back red, for a timing fault at the front end's start and two faults of the test itself.
  - The front end and the secrets service now start with the session.
  - The test counts every byte, shares no name with the older check, and reads the service's own journal lines (it read only the manager's before).
  - All commits pushed together; the second image run is running.
- 2026-12-25T09:50Z Run 51762559730 stopped at the image's check of its files, before any test: the check asked for a line in a file of the desktop's that only comes with its next build. The check is taken back, and the line goes to the desktop.
- 2026-12-25T09:51Z Second image run stopped before any test: the service checker asked for a key in the desktop's portal file, which the image takes from the desktop's pinned commit.
  - The requirement and the edit of the desktop's file are taken out.
  - Main is merged, local checks pass, and the third image run is started.
- 2026-12-25T10:33Z Third image run is green, the whole run.
  - F23 passes on all its 26 verdicts, and the rest of its part passes.
  - The service holds about 0.3 MB of private memory at rest on the image.
  - Its element builds in a little over 2 minutes.
  - The new start of the test machine adds under half a minute.
  - Left before the merge: the two outside readings.
- 2026-12-25T10:33Z Its test is green on the image (51765940841), and I have read it: each sandboxed app gets a secret of its own through the portal, the same one after a kill, a restart of the service and a start of the computer; another app and another person get a different one; with nobody signed in nothing is written.
  - It lands after the second outside reading, which waits for the owner's answer in T1487. After that, a real app is tried by hand on the test PC.
- 2026-12-25T10:33Z blocked: Finished and green. It lands after the second outside reading, which waits for the owner's answer in T1487.
- 2026-12-26T12:04Z The repairs from the first of the two late readings are committed (8860b87a6) and read by the OS coordinator: nothing an app hands over can hold the service up, a damaged secret has its own line in the journal, and a secret is on the disk before any app gets it.
  - An extra trial that was asked for beside them is left out; the repair does not need it.
  - Left: Codex's reading, then a full run and the landing.
- 2026-12-26T13:31Z unblocked
- 2026-12-26T13:31Z Both readings are done and their points repaired. The full run to land on is 51947220017: nothing red so far. The decision record (D418) is written.
- 2026-12-26T13:38Z It lands on main: full run 51947220017 green (262 tests pass, none fail), both outside readings repaired, the record is D418.
  - Left for this task: a real app from the big catalogue, tried by hand on the test PC with an image from main.
- 2026-12-26T13:38Z checked: Another app, and the same app of another person, get other bytes; no sandboxed app can read the file or call the service itself
- 2026-12-26T13:38Z checked: Deleting an app with its data deletes the secret; restoring its folder brings it back
- 2026-12-26T13:38Z checked: Both outside readings, and the decision record
- 2026-12-26T15:18Z assigned: os-coordinator
- 2026-12-26T15:18Z blocked: What is left is one hand trial with a real app on the test PC, once main's image of c92d67f16 or later is on it
- 2026-12-26T16:29Z checked: An app from Flathub that saves a sign-in through the portal still has it after a restart of the machine
- 2026-12-26T16:29Z Tried by hand on the test PC with main's image of e2fc3c92d (OS coordinator).
  - Chromium from Flathub, with its keys from the portal switched on: it signed in to a page of the trial's own, its saved sign-in on the disk was sealed with the portal's key, and after a restart of the machine it was still signed in.
  - A second app's sandbox kept a word through the same portal and read it back after the restart.
  - Chromium does not use the portal for new sign-ins by itself yet in this version; both switches are its own.
- 2026-12-26T16:29Z done

## Result

A sandboxed app gets a secret of its own through the portal and still has it after a restart, tried with a real app on the test PC. Only the TEST and development images carry it so far.
