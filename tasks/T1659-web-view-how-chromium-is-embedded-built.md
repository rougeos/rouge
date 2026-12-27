---
id: T1659
title: Web view: how Chromium is embedded, built and kept up to date
status: done
owner: t1659-web-engine
area: kit
created: 2026-12-26
updated: 2026-12-26T14:32Z
parent: T1656
---

## Goal

The owner chose our own embedding of Chromium for the browser (D69). What that is exactly is open (Q84).

The desk study of 2026-12-15 says why the ready-made framework is not enough: off-screen pages and Chrome's extensions do not go together there.

This task finds the shape of our own: how large it is, where it is built, how it follows Chromium's releases, and how security updates reach people quickly.

## Done when

- [x] A page compares the ways to build and keep our own embedding of Chromium: which layer, which process holds it, what is patched, what each costs at every release
- [x] What a build needs is stated with sources: machine, disk, time, how often, for each platform and processor, and what can be shared between builds
- [x] It says how the engine runs where our apps run, each in a sandbox, and how one engine on the disk serves the browser and the apps
- [x] It recommends whether ordinary apps get the same embedding or the ready-made framework, and what the first month of work would be
- [x] The questions that are the owner's are listed, each with a recommendation

## Log

- 2026-12-26T13:15Z assigned: t1659-web-engine
- 2026-12-26T13:15Z started
- 2026-12-26T13:16Z Read the briefs, D69, spec 13 section 14, the proof and the desk study; branch kit/t1659-web-engine from 3f91d274b; plan sent to the coordinator
- 2026-12-26T13:18Z Release dates read from Chromium's own dashboard: a new version every two weeks since 2026-09-08, a repair release about every week between; answered t1658 on which questions the engine can wait for
- 2026-12-26T13:20Z Read in Chromium's source: a captured frame stays the consumer's until it says Done(), and it is handed over only when its drawing is finished; the ready-made framework gives it back at once. Told t1660
- 2026-12-26T13:26Z Findings so far, all from public sources
  - Chrome has two production window classes of its own behind one hook, and its extension code now runs without its desktop interface: our own window can be a third
  - The ready-made framework follows only every second version since the two-week rhythm: no build of 159 exists
  - Chromium in a Flatpak keeps all pages' processes in one sub-sandbox, separated from each other by the system call filter alone
  - Two hosted jobs are running: package sizes, and extensions in pages no window shows
- 2026-12-26T13:32Z Both hosted jobs are read
  - Extensions work in pages no window shows: in the prebuilt test browser (159.0.8154.112, its own mode without a window) a content script, its background worker, a blocked script, a download, typed text and the developer tools page all worked; without the extension the same page came out unchanged
  - The engine is 470 to 481 MB unpacked as Chrome ships it, about 400 MB without Google's extras; a weekly repair rewrites 82% of it (395 MB), and as a difference it is about 80 MB to download
  - arm64 programs are laid out for memory pages of up to 64 KiB, so 16 KiB is no obstacle in the files; nothing was started there
  - Read in Flatpak's code: a smaller sandbox asked for after an update gets the NEW engine's files, since the portal holds the app's and the runtime's build but no extension's. That goes to the OS list
- 2026-12-26T13:42Z checked: A page compares the ways to build and keep our own embedding of Chromium: which layer, which process holds it, what is patched, what each costs at every release
- 2026-12-26T13:42Z checked: What a build needs is stated with sources: machine, disk, time, how often, for each platform and processor, and what can be shared between builds
- 2026-12-26T13:42Z checked: It says how the engine runs where our apps run, each in a sandbox, and how one engine on the disk serves the browser and the apps
- 2026-12-26T13:42Z checked: It recommends whether ordinary apps get the same embedding or the ready-made framework, and what the first month of work would be
- 2026-12-26T13:42Z checked: The questions that are the owner's are listed, each with a recommendation
- 2026-12-26T13:42Z The page is written and pushed: kit/docs/proposals/web-view-engine.md on kit/t1659-web-engine, ac656c071. It waits for the coordinator's reading
  - Recommended: Chrome's upper layer with a window class of ours, the engine as a program of its own in each app's sandbox, the interface number on the messages between, one engine for the browser and the apps, updated by itself
  - Not verified: Chromium in a Flatpak sandbox on our image. The page has the trial that settles it; it needs a virtual machine, no build
  - Not found: the time of a build after a small patch, and codec terms for H.265
- 2026-12-26T13:44Z The coordinator read the page and accepts its line; four changes asked: the reason against one shared engine, a machine of our own in the prices, the questions by when they are needed, and what is least sure at the top
- 2026-12-26T13:45Z The coordinator's four changes are in and pushed, 0f88660c2: a bought machine is priced, the questions are under three headings, what is least sure is at the top, and the wrong reason against one shared engine is gone
- 2026-12-26T13:47Z The page is read and accepted (0f88660c2 on kit/t1659-web-engine). It goes on main with the other two pages. The base system's coordinator runs the sandbox trial of section 3; the small probe for it is written here.
- 2026-12-26T14:01Z Told t1660 by which path our own embedding could hand out a film beside the page: with the later no-copy output, through Chromium's overlay planes; read in its source, not tried
- 2026-12-26T14:04Z The sandbox trial's first results are in the page, 222bb44a3: today's way holds on our image, x86_64, with no permission added. The probe's step and the image with 16 KiB pages are still open
- 2026-12-26T14:06Z Corrected in the page: the engine's graphics process and network service do reach the person's files, since every app gets ~/user; a page's own process does not. The probe's step passed on x86_64, and trying Chromium itself in the stricter way moved to the first build
- 2026-12-26T14:09Z Question 8 is in the page, ebac28be2: whether the browser gets the person's files as every app does. The coordinator accepted the page; it lands today
- 2026-12-26T14:32Z done

## Result

The page is on main in fd232c3db: kit/docs/proposals/web-view-engine.md. The engine is a program of its own for each app with an open page, inside that app's sandbox; nothing of it was built here.
- What stays open: the engine itself has not been tried in the stricter sandbox. That is the first month's first step.
