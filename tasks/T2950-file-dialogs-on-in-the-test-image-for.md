---
id: T2950
title: File dialogs: on in the TEST image, for apps in and outside a sandbox
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T21:57Z
parent: T935
---

## Goal

An app's Open and Save are answered by Files, on the image we develop on.

Until now the dialogs were off in every image, waiting for a patch of ours (T1701). The owner decided on 2026-12-31 to have them on the TEST image before it. Product images wait for T1701.

They come together with a Files that serves them, first in image 37, after a trial on image 36.

## Done when

- [ ] On an image, on both processors: a sandboxed app and one outside a sandbox open and save through Files, and Cancel works
- [ ] With Files ended or not answering, the app hears so and nothing hangs longer than the 30 s of today
- [ ] The build stops when a product image offers the dialogs before T1701 is closed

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
