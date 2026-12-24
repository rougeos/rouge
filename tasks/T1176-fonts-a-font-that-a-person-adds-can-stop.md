---
id: T1176
title: Fonts: a font that a person adds can stop an older app from starting
status: done
owner: t1176-app-view
area: os
created: 2026-12-24
updated: 2026-12-24T04:17Z
parent: T1169
---

## Goal

A font that a person adds must not stop an older app from starting.

T1169 took the older-version links out of the image's own font lists. The computer's font library writes the same links into the person's own list of fonts, and Flatpak shows that list to every app. An app on an older platform reads it and can crash at its start.

Seen on aarch64 with 685 added font faces: Firefox stayed up in 0 of 6 starts, and in 6 of 6 without the links. With six faces of one plain family it was fine, so it depends on the font.

## Done when

- [x] An older app does not get the person's own font list; it makes its own
- [x] A font that a person adds is still found by an app on an older platform and by one on the newest
- [x] The time and the space that an app's own list costs are measured

## Log

- 2026-12-24T02:15Z Queued behind the landing of base/font-dates. T1138's VM disk is kept for it: it has Firefox and Zen on the 25.08 platform, where the crash with a person's own fonts was seen (0 of 6), so the patched Flatpak can be tried on the same case. It is deleted when that trial is done.
- 2026-12-24T02:40Z assigned: t1176-app-view
- 2026-12-24T02:40Z How to set up the crashing case again, from T1169's trial. The scripts are own.sh and ff.sh, beside the guest scripts of T1138 (build/t1138/guest, untracked).
  - The VM:
  - T1138's v.sh starts and stops it, s.sh runs a command in it as root. /run is empty at each start: copy the scripts there again.
  - 'rouge-session start dev' first. Without a desktop every app ends at once, which looks like the crash.
  - Its image is older than T1147 and T1169, so Firefox crashes on the image's own caches too (0 of 5). Lay the repaired set over it first, or the person's fonts prove nothing: 'ff.sh repaired' does it with bind mounts and leaves them until the VM stops. It needs os/files/oci/font-dates.py as /run/font-dates.py.
  - The person's fonts ('own.sh', which expects ff.sh as /run/ff.sh and the folder /run/t1169 that it makes):
  - Into /home/dev/config/xdg/data/fonts, as the user dev: the .ttf files of /usr/share/fonts/dejavu, all of gnu-free, and the folder noto. 685 faces.
  - Then 'fc-list' as dev on the host. That writes the caches with the links into /home/dev/config/cache/fontconfig; without this step there is nothing to crash on.
  - Six files of Noto Sans Mono alone do not crash.
  - Asking:
  - Quick and without a window: flatpak run --command=sh org.mozilla.firefox -c 'fc-list : file lang'. Exit 139 is the crash. The languages must be asked for: a plain fc-list passes.
  - Whole app: fresh data (/home/dev/apps/<id> removed), 'timeout 7 flatpak run', and exit 124 means it was still up.
  - Remove the fonts and the cache folder afterwards; own.sh does.
- 2026-12-24T03:07Z started
- 2026-12-24T03:07Z On T1138's VM, 685 own faces, system caches without links: Firefox and Zen alive 0 of 6 each today, 10 of 10 each with patch 0009. A font added later is found by a 25.08 and a GNOME 51 app.
  - An app's own list: first 0.5 s (newest) to 5 s (25.08), then 12 to 190 ms; 1.4 MB, 2.7 MB for Firefox. Image test F20.
  - build/t1138/vm (14 GB) deleted after the trial.
- 2026-12-24T03:13Z Coordinator's repair made (a link in the account's settings is not followed; F19 has two more verdicts). Pushed base/app-view at 41c40bf85, run 51498333371.
- 2026-12-24T04:14Z Run 51498333371 at 41c40bf85 passed: all of part FP (F8 recorded), F4 and RT-FP; F19 eleven of eleven, F20 true. x86_64 tests; aarch64 built only.
- 2026-12-24T04:14Z checked: An older app does not get the person's own font list; it makes its own
- 2026-12-24T04:14Z checked: A font that a person adds is still found by an app on an older platform and by one on the newest
- 2026-12-24T04:14Z checked: The time and the space that an app's own list costs are measured
- 2026-12-24T04:17Z OS coordinator: on main since 19d5c1992 (run 51498333371: 188 passed, 6 recorded, none failed).
- 2026-12-24T04:17Z done
