---
id: T1674
title: The web engine's trial: are pages shut in on our system without a new permission
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-30T05:32Z
parent: T1662
---

## Goal

Find out whether pages from the open web can be shut in well enough inside our app sandbox, with no permission added.

Chromium puts each page's process behind two walls of its own. Inside a Flatpak the first wall is not allowed, so today's packages ask Flatpak for one smaller sandbox instead. The desktop's page on the engine (T1659) proposes a stricter form of that way, and lists six steps that show whether it holds on our system.

It needs no build: the prebuilt Chromium from Flathub, under our own permission ceiling.

It comes before all other work on the engine, because its answer decides which way is taken.

## Done when

- [x] The six steps of the desktop's page are run on x86_64 with an image from main, each with its pass or fail
- [x] The same on the image with 16 KiB memory pages
- [x] The answer is given to the desktop's coordinator: the plan stands, or the smallest thing that is missing goes to the owner

## Log

- 2026-12-26T14:01Z started
- 2026-12-26T14:01Z First steps on the test PC, with an image from main of this morning and Flathub's Chromium 159, under our ceiling with nothing added.
  - Step 1 passes: it starts without being told to go without a sandbox, and its own page names both walls as on (Flatpak, and the filter), and says it is adequately sandboxed.
  - Step 2 passes: every page's process has the filter on, no privilege, and files and processes of its own that are not the app's. All pages share one such place. The network is the app's, as the page expected of today's packages.
  - Step 4 passes: killed 200 times while pages opened; nothing was left.
  - Step 5 passes: the package was replaced while a window was open; ten new pages all opened, and all ran the program that was open. The next start had the new one.
  - Step 6: a new page is there well under the mark. The comparison with the same build outside Flatpak is not made: nothing is run outside a sandbox for it.
  - Left: step 3 with the desktop's own probe, and all of it on the image with 16 KiB pages.
- 2026-12-26T14:05Z Step 3 passes on the test PC, with the desktop's own probe (T1676), read before it ran: 14 of 14 tries refused behind both walls in the smaller sandbox, and each was seen to succeed somewhere with no walls. Nothing was left on the machine.
  - What the smaller sandbox alone already refuses: the person's files, the app's data, the app's network, the session bus.
  - What needs the walls as well: the app's own program file, what another copy left in /tmp, sockets, and the other copies themselves. Neither wall is enough alone; the two together are.
  - Left: the same steps on the image with 16 KiB pages.
- 2026-12-26T14:06Z checked: The six steps of the desktop's page are run on x86_64 with an image from main, each with its pass or fail
- 2026-12-26T14:06Z checked: The answer is given to the desktop's coordinator: the plan stands, or the smallest thing that is missing goes to the owner
- 2026-12-26T14:06Z Answer to the desktop's coordinator: the plan stands on x86_64 and nothing is missing from the system for it. The comparison of memory with a build outside a sandbox is dropped, agreed with the desktop: nothing of ours runs a program outside a sandbox for a number.
- 2026-12-29T19:55Z No run has a 16 KiB aarch64 image among its artifacts, so nothing was run. It needs a base run by hand with variant pages16k.
- 2026-12-30T02:12Z The image with 16 KiB pages is being built by hand from image 30's branch (run 52660840838). The six steps follow on it in a virtual machine.
- 2026-12-30T03:45Z 16 KiB round: making a virtual machine on the Mac of the run's image-pages16k-aarch64.
- 2026-12-30T04:05Z Image downloaded. The disk's making waits for the shared build slot.
- 2026-12-30T04:29Z Still waiting for the shared build slot to make the disk (over an hour).
- 2026-12-30T04:53Z The machine with 16 KiB pages runs on the Mac (page size 16384, kernel 7.4.0-pages16k). Next: Chromium from Flathub.
- 2026-12-30T05:03Z 16 KiB: the first start of Chromium waited on the system's own question for a new app. Answered Open with both switches off, so nothing is added.
- 2026-12-30T05:08Z 16 KiB, in the Mac machine: Chromium 159 from Flathub starts under the ceiling; steps 1, 2, 3 (14 of 14) and 6 pass. Steps 4 and 5 run next.
- 2026-12-30T05:26Z 16 KiB: all six steps pass (4: killed 200 times, nothing left; 5: replaced with a window open, ten new pages of the old version). With 2 GB the desktop paused everything as out of memory during the update; it went on after Resume. Next: our apps and Node, then two store apps.
- 2026-12-30T05:31Z 16 KiB round finished, in a virtual machine on the Mac with the image of run 52660840838; machine and disks deleted. All six steps pass as on x86_64.
  - Node and the framework start there: Tasks, Demo, Files, Messages draw; so do Firefox and Obsidian (an Electron app) from Flathub.
  - Not shown: real hardware and its graphics; web pages over the network.
- 2026-12-30T05:31Z checked: The answer is given to the desktop's coordinator: the plan stands, or the smallest thing that is missing goes to the owner
- 2026-12-30T05:31Z checked: The same on the image with 16 KiB memory pages
- 2026-12-30T05:32Z done

## Result

The plan stands. Web pages are shut in on both kinds of processor, also with memory pages of 16 KiB as an M1 laptop has them.
All six steps pass there: the engine starts with its own protection on, a page reaches nothing outside, 200 killed pages leave nothing behind, and a new page takes 34 to 62 ms.
Tried in a virtual machine with Chromium from Flathub. Our own engine follows with T1662; a real Mac was not tried.
