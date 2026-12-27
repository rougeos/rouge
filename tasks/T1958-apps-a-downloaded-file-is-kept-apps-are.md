---
id: T1958
title: Apps: a downloaded file is kept: apps are told where the person's folders are
status: in-progress
owner: t1138-app-names
area: os
created: 2026-12-27
updated: 2026-12-27T04:59Z
parent: T1910
---

## Goal

A file that a browser from the store downloads is still there after the browser has closed.

Today it is not. The account has a Downloads folder, and a file in its settings says where it is (D407). An app in the sandbox is not given that file. So it takes "Downloads" to be a folder of its own Home, which lies in memory and is gone when the app closes.

Tried on the test PC on 2026-12-27 inside the sandbox of an app from Flathub: a file saved to its Downloads was gone at the next start, and nothing was left of it in the person's folders. Found by the reading for T1910.

The app can already reach the person's folder; it is only not told where Downloads, Documents and the others lie in it. Flatpak has the step that tells it, for apps with the whole Home; ours need the same.

## Done when

- [ ] An app that may reach the person's folder is told where the standard folders are, read only, and an app that may not is told nothing
- [ ] An image test saves a file where the app takes Downloads to be, ends the app, and finds the file in the person's Downloads
- [ ] Tried on the test PC with a real browser: a downloaded file is there after the browser has closed

## Log

- 2026-12-27T04:59Z started
- 2026-12-27T04:59Z Patch 0012 and image check F26 written and committed on base/app-names; tried on the Linux machine with the built Flatpak: an app given ~/user reads Downloads and saves there, cannot write the file; one without is told nothing. Goes out with the next push.
- 2026-12-27T04:59Z Read by the coordinator and accepted (686025f33): one condition more in the step that Flatpak has already, and image test F26. It is pushed with T1138 and T1916 as soon as main has stored its images.
