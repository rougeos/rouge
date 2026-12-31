---
id: T2950
title: File dialogs: on in the TEST image, for apps in and outside a sandbox
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T12:16Z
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
