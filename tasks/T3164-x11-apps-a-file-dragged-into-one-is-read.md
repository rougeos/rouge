---
id: T3164
title: X11 apps: a file dragged into one is read when it is dropped, not while the drag is over it
status: done
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T08:34Z
parent: T3142
---

## Goal

The owner said yes to dragging files from Files into any app (T3142). The desktop now answers an app's reads only once the files are dropped (T3147).

Apps that speak X11 reach the desktop through a translator (xwayland-satellite, with a patch of ours). Today it waits two seconds for an answer and then gives up, so an X11 app that reads while the drag is still over it gets nothing, and the drop fails.

The translator holds such a read until the drop, and refuses it when the drag leaves. It goes in the same image as T3147, never later.

## Done when

- [x] an X11 app that asks as the drag comes over it gets the content at the drop, also after more than two seconds
- [x] a drag that leaves or is cancelled gives it nothing, and the next drag works
- [x] nothing of a drag is read before the drop
- [x] the translator's own tests and ours pass on both processors

## Log

- 2027-01-02T00:36Z started
- 2027-01-02T01:22Z X11 translator: checked today's program, it asks the source when the X app asks and gives up after 2 s of silence. Now held requests (64) are read and answered at the drop, before XdndDrop; patch 0004 written, being verified.
- 2027-01-02T01:37Z Committed on the local branch base/satellite-drop, not pushed. The translator's tests on arm64: 84 unit, 41 with a real Xwayland (3 failed on a loaded machine at Xwayland's start, passed alone); each repair seen red; check-sources 55/0. Not tried: x86, the image, the compositor together.
- 2027-01-02T01:38Z The first form is built and read: an X11 app gets the content at the drop and never before.
  - One thing goes back: some apps, Chrome and Electron apps among them, say that they accept a drop only after they have read it. They would have got nothing.
  - The translator can wait for them: it lets the drop happen, hands over the content, and then asks the app once more whether it takes it.
- 2027-01-02T02:26Z Apps that accept only after reading (GTK 3 in drag-motion, Chromium) are now served. 16 drag tests pass on arm64, new repairs seen red. Joint trial with the compositor at 1a95403e9c: Chromium 159 on X11 took a dropped file. Committed locally, not pushed; x86 and the image not tried.
- 2027-01-02T02:38Z Read from outside, and judged. The review's points go back in one round: limits on memory and time for what a dragging app sends, more time for an app that is still reading after the drop, and a drag never mixed up with the one before it. It goes into an image after that, together with the desktop's half.
- 2027-01-02T03:10Z Review points repaired, committed locally on base/satellite-drop. Satellite tests pass on arm64, and real Chromium on X11 takes a file through Kit's half.
- 2027-01-02T03:11Z Read by the coordinator after the repairs, and accepted. It is ready for image 47, where it goes in together with the desktop's half.
  - Real Chromium as an X11 app received a dropped file again. GTK 3, Qt and Electron apps are tried once on that image.
- 2027-01-02T04:51Z assigned: os-coordinator
- 2027-01-02T04:51Z The building agent has finished. The change is in the joint image 46 and 47, together with the desktop's half, and its full run is going.
  - Left: dragging a file into real apps of several kinds, on a virtual Mac with that image.
- 2027-01-02T06:57Z checked: a drag that leaves or is cancelled gives it nothing, and the next drag works
- 2027-01-02T06:57Z checked: nothing of a drag is read before the drop
- 2027-01-02T06:57Z checked: the translator's own tests and ours pass on both processors
- 2027-01-02T06:57Z On main with images 46 and 47 (fa61d2fd1a), together with the desktop's half.
  - Left: a file dragged into real apps of several kinds, on a virtual Mac with this image.
- 2027-01-02T06:57Z unchecked: the translator's own tests and ours pass on both processors
- 2027-01-02T07:15Z checked: the translator's own tests and ours pass on both processors
- 2027-01-02T07:15Z The translator's own tests pass on x86_64 too: 85 and 63, none failed (hosted run 53263721203). On Arm they passed before; the desktop's half is tested on both processors in the desktop's own run.
  - Left: a file dragged into real apps of several kinds, on a virtual Mac.
- 2027-01-02T08:23Z Virtual Mac (arm64), image of main fa61d2fd1a, files dragged from Files with synthetic input, pointer resting over 2 s: X11 apps pass (GTK 3 Mousepad, GTK 4 Text Editor without folder access, Qt KWrite, Chromium): content arrives at the drop, a drag that leaves gives nothing, the next one works.
  - Not working: Chromium as it starts by default (Wayland) receives nothing from such a drag, tried repeatedly; GTK 4 on Wayland receives it. Cause being looked at. Electron not tried.
- 2027-01-02T08:34Z The X11 side is done: four real apps get the file at the drop. Chromium on Wayland does not; that is the desktop's side, T3212.
- 2027-01-02T08:34Z checked: an X11 app that asks as the drag comes over it gets the content at the drop, also after more than two seconds
- 2027-01-02T08:34Z done

## Result

A file dragged from Files into an app that speaks X11 arrives when it is dropped, also after resting over the app for more than two seconds.

Tried on a virtual Mac with the image on main (fa61d2fd1a): GTK 3, GTK 4, Qt and Chromium, each on X11. A drag that leaves gives the app nothing.

Chromium on Wayland gets nothing yet; that is the desktop's side, T3212.
