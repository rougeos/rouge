---
id: T1147
title: Updates: a new font is not found, an old cache hides it
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-29T03:30Z
parent: T373
---

## Goal

After an update that brings a new font, programs do not find it. On the lab PC, updated on 2026-12-24, neither Inter nor Fira Code exists for any program that is not ours, though both are installed for everyone.

fontconfig keeps a cache in each person's folder and trusts it as long as the font folder's date is the same. In our image every folder carries one fixed date, so the date never changes. The image's own cache is right, but the person's older one wins.

With an empty cache folder both fonts are found at once. A fresh account never shows the fault, so no test of ours sees it. A font taken out of the image would be the other half: a cache that names a file that is gone.

## Done when

- [x] A person's old font cache, made under an image with other fonts, does not hide a font of the new image, and does not name one that is gone; the same inside a sandboxed app
- [x] A test starts with such an old cache and is red without the repair
- [x] The first call for a font still builds no cache on a fresh account (T373's test F1), and two builds of the image are still the same
- [x] Other caches that trust a file's or a folder's date are looked for in the image, each with what an update does to it, and those with the same fault are named here
- [x] Seen on the lab PC after an update: a GTK window draws in the system's font

## Log

- 2026-12-24T01:14Z started
- 2026-12-24T01:16Z Read in the source (fontconfig 2.18.4, freedesktop-sdk's build-oci, our own layer steps):
  - A cache is valid when the folder's date is exactly the one written in it. Among several valid ones the newest file wins, so a person's file always beats the image's. The reading in the goal is right.
  - One exception: a folder and a cache both dated 0 win over everything. That is upstream's rule for systems with no dates. It does not help an app whose runtime cannot read the image's cache format: there a folder dated 0 makes the app's old cache valid for ever.
  - build-oci writes one date on every entry of the layer, whatever the tree has. A date of our own must be put in where we rewrite that layer.
  - fc-cache lowers a folder's date to the build's date when it is later, so dates from content must lie before the build's date.
  - Next: a trial of the ways with the real library.
- 2026-12-24T01:38Z Trial, with the real fontconfig 2.18.4 of a dev image. The old cache was made under one set of fonts, then asked under another: two fonts files' folder and three faces added, four faces gone.
  - Number of fonts hidden / named though gone, for a person, an app that reads the image's caches, and an app that cannot:
  - today: 3/4, 3/4, 3/4. 'Inter Variable' gives Noto Sans, as on the lab PC.
  - date from the content of the folder: 0/0, 0/0, 0/0. A fresh account still writes no cache.
  - folders and caches dated 0: 0/0, 0/0, 3/4.
  - only the image's cache files dated far ahead: 0/0, 0/0, 3/4.
  - So the date from the content is the repair.
- 2026-12-24T01:38Z Do the dates reach the machine? Yes. build-oci writes one date on everything; normalize-layers now puts the folders' own back (--folder-dates).
  - Followed over a small tree with the real tools: build-oci, normalize-layers, layerkeep cut, podman, and the composefs listing bootc computes from storage. All 12 folders have the date given at every place, and two builds gave the same index.
  - Not done: a whole image, a boot, a real Flatpak app (the sandbox in the test is bwrap with the folders Flatpak shows).
  - The test is in F1 (os/tests/fonts-old-cache.sh): red on the dev image as it is, green with the repair, 1 to 2 seconds. Committed locally as 45b8ce6da, not pushed.
- 2026-12-24T01:38Z Other caches that trust a date. /etc and /var are new at every start, so only what lies in a person's folders outlives an update.
  - | Cache | Compares | After an update, with our one date | Known from |
  - | --- | --- | --- | --- |
  - | GStreamer's registry (config/cache/gstreamer-1.0) | each plugin's date and size | SAME FAULT, narrower: a changed plugin of the same size keeps its old entry. New plugins and other sizes are seen | tried: same size and date, other content, old name given |
  - | Thumbnails (of files in the image only) | the file's address and date | same fault in principle, only for a file under /usr that changes under one name, such as a wallpaper | the format; not tried |
  - | Mesa's shader cache | the driver's build id; the date only without one | sound: every Mesa driver and LLVM in the image has a build id | source and image |
  - | The renderer's pipeline cache | a hash over adapter, driver and shaders | sound | source |
  - | Nvidia's shader cache | not known, the driver is closed | not judged; not in the image looked at | |
  - | Python's compiled files | 3536 of 3537 by the source's content, one by date and size | sound: they lie in the image, next to their source | read from the files |
  - | Node's compile cache | | not switched on anywhere in the repository | search |
  - | GTK's icon caches | the folder's date is not later than the cache's | equal dates pass; they lie in the image and none is a person's. hicolor's names all 7 icons | source and image |
  - | gdk-pixbuf's loaders | | no such cache in the image (glycin is there) | image |
  - | MIME caches (mime.cache, mimeinfo.cache) | | built with the image; a person's own covers only the person's folder (T564) | T564 |
  - | GIO modules, GTK input modules, gconv, ld.so, hwdb, fwupd, systemd's stamps | | in the image, or in /etc and /var, made new at each start | image, os/docs/service.md |
  - With the same fault: GStreamer's registry; thumbnails of the image's own files as a small case. Nothing repaired.
- 2026-12-24T01:39Z The difference is read by the coordinator and accepted; one full run, then it lands.
  - bwrap with Flatpak's folders is enough for the test; a real Flatpak app is looked at on the lab PC after the update.
  - Nvidia's shader cache, not judged above: seen on the lab PC. It notices a new compositor although every program of our images has the same date, and it keeps its files over updates (T809). So it does not trust the date alone.
  - Cost, accepted: a font folder added or taken out makes each layer with a font new once, and so does the first update with this repair.
- 2026-12-24T01:41Z Accepted by the coordinator. normalize-layers now refuses --folder-dates for an image of more than one layer. main merged, the branch pushed (d823f43e9), one full run: 51484435465. Waiting for it, 90 minutes at most.
  - To read when it ends: F1, lint, the repeat build if it is part of it, and what an update downloads against main's.
- 2026-12-24T02:58Z checked: A person's old font cache, made under an image with other fonts, does not hide a font of the new image, and does not name one that is gone; the same inside a sandboxed app
- 2026-12-24T02:58Z checked: A test starts with such an old cache and is red without the repair
- 2026-12-24T02:58Z checked: The first call for a font still builds no cache on a fresh account (T373's test F1), and two builds of the image are still the same
- 2026-12-24T02:58Z checked: Other caches that trust a file's or a folder's date are looked for in the image, each with what an update does to it, and those with the same fault are named here
- 2026-12-24T02:59Z Read by the coordinator: run 51487610730, 165 checks pass, 6 recorded, none failed. F1 holds with an old list for a person, for an app and for an app with only its own lists. Lands on main now.
  - That two builds of the image are the same was shown on a small tree with the real tools, not yet on the whole image: the daily check (T264) says it for main's image.
  - Left: a look at a GTK window and a real Flatpak app on the x86_64 test machine after its update.
- 2026-12-24T03:00Z Run 51487610730 (8fcdccd3b, T1147 and T1169 together): full, green, 51 minutes.
  - F1: dates 'content'; person, app and app with only its own caches: 716 faces found, 0 hidden, 0 gone. A first call wrote no cache. One cache version's name, 12.
  - Lint: green on both architectures; every image reads cache-version=12.
  - The run has no repeat build. Compared instead with main's run of the same base (51481821788, 745cde586), product image, x86_64: 85 of 94 layers are byte for byte the same, and in the other 9 only font folders and font caches differ.
  - What this update downloads for it, once: 9 layers, 309 MB, about 98 MB compressed (measured with zstd -3, before sealing). They are the 8 layers with fonts and the one with the caches.
  - Later updates fetch none of them for this, unless fonts change. A whole font folder added or removed changes the date of /usr/share/fonts, and those 8 layers again.
- 2026-12-24T03:01Z Landed on main as e9cd1cf26, with T1169. Cleaned up: worktree, local branch, images and scratch in the build machine, and the scratch folders of both tasks. No log file was kept, as neither task names one; the figures are in the logs.
  - os/docs/fonts.md did not yet say what an update downloads. That is one commit on base/font-dates, c818ee147, documentation only and without a run, for the coordinator to take before the branch is deleted.
  - Left in place: T1138's VM disk and its guest scripts, for T1176.
- 2026-12-24T04:43Z assigned: os-coordinator
- 2026-12-24T04:43Z Left: a GTK window and a real Flatpak app on the x86_64 test machine with main's next image, after 06:30Z. The coordinator does it.
- 2026-12-24T06:49Z checked: Seen on the lab PC after an update: a GTK window draws in the system's font
- 2026-12-24T06:49Z On the lab PC, after an update: the image's GTK 3 window has one font file open, InterVariable.ttf, and fc-match finds Inter Variable in the account and in a sandboxed app.
  - A sandboxed GTK 4 app (Calculator) still draws in DejaVu there, for another reason: this image's desktop tells apps the family "Inter", which no font has. The next pin (T1240) says "Inter Variable" (T340).
- 2026-12-24T06:49Z done
- 2026-12-24T06:50Z Correction of the entry before: the next pin (T1240) does not bring the right font name. The image builds the desktop's portal service from a pin of its own (os/elements/services/portal/portal.bst), still at the commit from before T340's correction. A task of its own follows.
- 2026-12-29T03:30Z From the old OS plan (T2527): a look at real apps' fonts on the x86_64 test machine after this repair was still to be done.

## Result

Seen on the lab PC after an update: a GTK window draws in the system's font.
