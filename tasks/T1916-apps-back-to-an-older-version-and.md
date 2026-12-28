---
id: T1916
title: Apps: back to an older version and updated again while open, without an error
status: done
owner: t1138-app-names
area: os
created: 2026-12-27
updated: 2026-12-27T08:56Z
parent: T1642
---

## Goal

An app that was put back to an older version and is updated again while it is open is updated without an error.

Seen on the test PC on 2026-12-27, in a trial that put the same old build back twice under a running app. The update was installed, and still reported as failed: "Directory not empty".

Why: Flatpak sets the old build of a running app aside in a folder named after it. When that folder is there already, it means to move it out of the way, but it looks for one error of the file system only, and ours gives another.

It needs an app that stays open over a step back and a new update, so nobody meets it today. It has to be right before the store offers to go back to an older version.

## Done when

- [x] The second time the same build is set aside under a running app, the update ends well, tested on the image
- [x] The patch is a file of its own, and its row is on the list of what our patches would give back to Flatpak

## Log

- 2026-12-27T02:22Z What stays behind after such an update, on the test PC: the old build lies beside the new one in the app's folder and is never cleared away. While it lies there, that older version cannot be put back at all: Flatpak says it is updating and does nothing.
- 2026-12-27T03:23Z assigned: t1138-app-names
- 2026-12-27T03:26Z started
- 2026-12-27T03:34Z Patch 0011 written and pushed (007959921). Reproduced with the unpatched Flatpak (second removal under a running app: Directory not empty); with the patch three rounds end well. Image check F25 is in the same run.
- 2026-12-27T05:14Z blocked: Its repair goes up with T1138 and T1958 in one push, once main has stored its images (run 52053463787).
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:11Z F25 passed on the image (run 52062606156): the same build set aside twice under running copies, both removals well.
- 2026-12-27T07:11Z checked: The second time the same build is set aside under a running app, the update ends well, tested on the image
- 2026-12-27T07:11Z checked: The patch is a file of its own, and its row is on the list of what our patches would give back to Flatpak
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z done

## Result

On main since 2026-12-27 (cea48e6ac). The second update to the same build under a running app ends well (F25 green in 52073455947). The patch is on the list of what we carry; whether it is reported is the owner's call.
