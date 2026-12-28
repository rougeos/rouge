---
id: T1958
title: Apps: a downloaded file is kept: apps are told where the person's folders are
status: done
owner: t1138-app-names
area: os
created: 2026-12-27
updated: 2026-12-27T13:00Z
parent: T1910
---

## Goal

A file that a browser from the store downloads is still there after the browser has closed.

Today it is not. The account has a Downloads folder, and a file in its settings says where it is (D407). An app in the sandbox is not given that file. So it takes "Downloads" to be a folder of its own Home, which lies in memory and is gone when the app closes.

Tried on the test PC on 2026-12-27 inside the sandbox of an app from Flathub: a file saved to its Downloads was gone at the next start, and nothing was left of it in the person's folders. Found by the reading for T1910.

The app can already reach the person's folder; it is only not told where Downloads, Documents and the others lie in it. Flatpak has the step that tells it, for apps with the whole Home; ours need the same.

## Done when

- [x] An app that may reach the person's folder is told where the standard folders are, read only, and an app that may not is told nothing
- [x] An image test saves a file where the app takes Downloads to be, ends the app, and finds the file in the person's Downloads
- [x] Tried on the test PC with a real browser: a downloaded file is there after the browser has closed

## Log

- 2026-12-27T04:59Z started
- 2026-12-27T04:59Z Patch 0012 and image check F26 written and committed on base/app-names; tried on the Linux machine with the built Flatpak: an app given ~/user reads Downloads and saves there, cannot write the file; one without is told nothing. Goes out with the next push.
- 2026-12-27T04:59Z Read by the coordinator and accepted (686025f33): one condition more in the step that Flatpak has already, and image test F26. It is pushed with T1138 and T1916 as soon as main has stored its images.
- 2026-12-27T06:44Z Waits for its image run (52062606156). Then it goes into the tenth joint branch first, since it is about files that are lost.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:11Z F26 passed on the image (run 52062606156): told where Downloads is, the saved file kept, not writable; without ~/user told nothing. A real browser on the test PC is still to be tried.
- 2026-12-27T07:11Z checked: An app that may reach the person's folder is told where the standard folders are, read only, and an app that may not is told nothing
- 2026-12-27T07:11Z checked: An image test saves a file where the app takes Downloads to be, ends the app, and finds the file in the person's Downloads
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835). Then a real browser's download on the test PC.
- 2026-12-27T08:56Z blocked: On main (F26 green in 52073455947). Left: a real browser's download on the test PC, once the image is published.
- 2026-12-27T13:00Z checked: Tried on the test PC with a real browser: a downloaded file is there after the browser has closed
- 2026-12-27T13:00Z done

## Result

On the published image 1.20261227.6703, on the test PC: Chromium from Flathub downloaded a file of 3 MB. It landed in the person's own Downloads, and after the window was closed by its button it is still there, with the same content.
