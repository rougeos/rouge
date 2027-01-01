---
id: T2950
title: File dialogs: on in the TEST image, for apps in and outside a sandbox
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T07:00Z
parent: T935
---

## Goal

An app's Open and Save are answered by Files, on the image we develop on.

Until now the dialogs were off in every image, waiting for a patch of ours (T1701). The owner decided on 2026-12-31 to have them on the TEST image before it. Product images wait for T1701.

They come together with a Files that serves them, first in image 37, after a trial on image 36.

## Done when

- [x] On an image, on both processors: a sandboxed app and one outside a sandbox open and save through Files, and Cancel works
- [x] With Files ended or not answering, the app hears so and nothing hangs longer than the 30 s of today
- [x] The build stops when a product image offers the dialogs before T1701 is closed

## Log

- 2026-12-31T12:11Z started
- 2026-12-31T12:12Z The switch is written, with the check that stops a product image from having it: base/file-dialogs, on this computer only, not run on an image yet. The trial waits for image 36 and for Files from Apps.
- 2026-12-31T12:12Z Agreed for the trial: the Files that Apps already tried in private, folders included, Home only.
  - Rows, on both processors, from an app in a sandbox and one outside: open one file, open several, save under a new name, save over a file, choose a folder, Home itself refused, Cancel, and Files ending while the dialog is up.
  - Kit confirms that its half is complete on main.
- 2026-12-31T12:12Z One more row for the trial, from Kit: a sandboxed app that was given a folder cannot reach the folder beside it.
- 2026-12-31T12:16Z Files with Open, Save and folders is up from Apps (kit/t659-86, bd79f34d31). More rows from Apps: a hidden folder of Home and what is in it are refused, and files of mixed rights with Allow changes on and off.
- 2026-12-31T21:27Z Image 36's TEST images are there, so the trial starts. An agent writes the agreed rows as an image test and tries them on arm64, with the Files of desktop 86 laid over image 36. On x86_64 they run with image 37, which has that Files in it.
- 2026-12-31T21:27Z Trial started: writing the image test of the agreed rows (arm64, on image 36).
- 2026-12-31T21:37Z The disk of image 36 is made; the guest half of the test is written. Waiting for room for a virtual machine to try the dialogs by hand first.
- 2026-12-31T21:57Z Trial VM on image 36: newer Files and the switch laid over it, the sandboxed test app installs. Now working out the keys of each row. (Found on the way and fixed by the coordinator: the test repository script was broken on the image 37 branch.)
- 2026-12-31T22:36Z G53 (os/tests/integrity_dialogs.py) passes all rows on image 36 arm64 with the newer Files and the switch laid over the machine: 383 s, 3072 MB. With the switch out every row is red. Now: the run with image 36's own Files.
- 2026-12-31T22:40Z G53 is committed on base/file-dialogs-trial (local), check-sources green. Red with the switch out (all rows) and with image 36's own Files (first rows, run cut short for another test's turn). Left for image 37: the run without the overlay, and x86_64.
- 2026-12-31T22:42Z The file dialogs are on in image 37's branch, for the TEST image alone; the product image's check refuses them until T1701 is closed.
  - Tried on image 36 for arm64 with the newer Files: an app's Open and Save, several files, a folder, Cancel, and Files ended or standing still, from an app in a sandbox and from a program outside one. All 25 rows pass (G53); with the switch out, all are red.
  - Home itself and hidden folders of Home are not given, and an app given one folder does not reach the one beside it.
  - Left: the same rows on a built image, on x86_64, in 37's run. And one look: a dialog once opened behind other windows, without the keyboard, and did not do so the second time.
- 2027-01-01T00:40Z Image 37's full run on x86_64: the file dialogs' own test passes on a built image (G53, all rows). One older check was red: it made an Open that was not well formed, which was enough as long as it had to be refused. Repaired, and running again.
- 2027-01-01T01:52Z All 39 rows for sandboxed apps pass on image 37 (run 53068177072), the file dialog's row with them: an app's question for a dialog is answered at once, and refused within a second where the portal's service is switched off.
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
- 2027-01-01T02:30Z checked: The build stops when a product image offers the dialogs before T1701 is closed
- 2027-01-01T03:25Z checked: On an image, on both processors: a sandboxed app and one outside a sandbox open and save through Files, and Cancel works
- 2027-01-01T03:25Z checked: With Files ended or not answering, the app hears so and nothing hangs longer than the 30 s of today
- 2027-01-01T03:25Z The file dialogs pass on image 37 for arm64 as well, with the Files that the image holds: every row, in a sandbox and outside one. With Files ended or standing still, the app hears of it within 30 s. Left before this closes: a look on the test PC at whether a dialog can open behind other windows, seen once.
- 2027-01-01T07:00Z Tried on the test PC with image 37: a dialog that names no window opens behind the window in use. It is a task of its own in Kit's area.
