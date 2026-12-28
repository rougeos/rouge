---
id: T1188
title: Flatpak: apps may read the account's two GTK style files
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-28T11:36Z
blocked: Left: an app that is started by another app. No app of ours opens a file in another app yet; it is looked at when the opener is in the image (T625).
parent: T761
---

## Goal

Every sandboxed app may read two small style files of the account, and cannot change them: gtk-4.0/gtk.css and gtk-3.0/gtk.css in the settings folder.

The owner's answer to T761 (2026-12-24): option 1, "Yes to both, GTK 3 included". The files give older apps the right size of text. They say nothing about the person.

This is the base's half. Until the desktop writes the files, no app changes.

It goes in one build with T1176, which changes the same part of Flatpak.

## Done when

- [x] The global override and the ceiling have exactly these two files, read only, and not their folders
- [x] The folder around such a file is made in the app's own data at its start; a link that the app put in its place is not followed
- [ ] It works from every place an app is started: the launcher, another app, the bus
- [x] On the image, a new app started for the first time reads both files, cannot write them, and cannot read gtk-3.0/bookmarks

## Log

- 2026-12-24T02:40Z started
- 2026-12-24T02:40Z Started on base/app-view with T1176: patches 0008 (the two style files) and 0009 (the font list). Reading first.
- 2026-12-24T02:46Z Patches 0008 and 0009 written; apply without fuzz on main's set and after base/reserved-ids' 0007. Element, ceiling, docs and image test F19 written. Building Flatpak for aarch64.
- 2026-12-24T03:07Z Committed on base/app-view, not pushed. Tried on an aarch64 image with the patched Flatpak laid over it: F19's and F13's verdicts all true; unit, bus and portal starts read both files.
  - Point 3: user units, compositor, portals and the bus have the session's XDG_CONFIG_HOME; no repair needed.
  - One matter for the coordinator in build/t1188/private.md.
- 2026-12-24T03:13Z Coordinator's repair made (a link in the account's settings is not followed; F19 has two more verdicts). Pushed base/app-view at 41c40bf85, run 51498333371.
- 2026-12-24T03:13Z Coordinator: the repair is read and accepted (a link in the place of a style file or its folder is not followed, at either place where the file is mounted). Full run 51498333371 on 41c40bf85 is the proof; it lands when F3, F5, F13 to F15, F19 and F20 are green.
- 2026-12-24T04:14Z Run 51498333371 at 41c40bf85 passed: all of part FP (F8 recorded), F4 and RT-FP; F19 eleven of eleven, F20 true. x86_64 tests; aarch64 built only.
- 2026-12-24T04:14Z checked: The global override and the ceiling have exactly these two files, read only, and not their folders
- 2026-12-24T04:14Z checked: The folder around such a file is made in the app's own data at its start; a link that the app put in its place is not followed
- 2026-12-24T04:14Z checked: On the image, a new app started for the first time reads both files, cannot write them, and cannot read gtk-3.0/bookmarks
- 2026-12-24T04:17Z OS coordinator: on main since 19d5c1992 (run 51498333371: 188 passed, 6 recorded, none failed).
  - Starts by a unit, the bus and the portal are shown. A click in the launcher is left; I look at it on the lab PC with the new image.
- 2026-12-24T05:57Z assigned: os-coordinator
- 2026-12-24T05:57Z Nothing is left for the agent. The last item, an app started from the launcher on a real computer, is the coordinator's: it follows once main's image with the launcher is on the lab PC, after the memory reading of about 06:30Z.
- 2026-12-24T06:34Z Tried on the lab PC with main's image of 06:12Z: the launcher cannot start an app that a person installed; the cause is in how the shell's programs look for apps, given to Kit. The last item waits for that.
- 2026-12-24T07:46Z The launcher's repair for installed apps is on main (T1284). The image test that opens one from it comes with the next desktop pin (T1321); it is this task's last item.
- 2026-12-24T09:46Z Seen on the test PC with the image of 09:26Z: the click in the launcher still waits, for the eighth desktop build (T1284's repair, in T1321).
- 2026-12-24T10:19Z On main (T1321): the image's test starts an installed Flatpak app from the launcher by its name, in every build. Left: the same seen on the test PC.
- 2026-12-25T01:26Z On the test PC (lab image of ab7a8fe60): a copy of Calculator started from the launcher, one started with flatpak run and its search helper started by the bus each have both files, read only.
  - Left of item 3: started by another app. No app of ours opens a file in another app yet; it is looked at when the opener is in the image (T625).
- 2026-12-28T11:36Z blocked: Left: an app that is started by another app. No app of ours opens a file in another app yet; it is looked at when the opener is in the image (T625).
