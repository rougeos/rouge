---
id: T093
title: Cursors: a review of open cursor sets for the owner to pick one
status: done
owner: cursors agent
area: kit
created: 2026-12-17
updated: 2026-12-22T00:15Z
---

## Goal

The owner, 2026-12-17: "We're also going to need to do a choice of cursors at some point. Have an agent run a review of open cursor sets like we did for icons so that I can pick one." and "Let's also include the macOS cursor set so that I can compare."

The desktop needs a pointer cursor set (arrow, hand, text, resize, wait and the rest).

Open sets are reviewed (licence, upkeep, source format, sizes and high density, coverage, look), and the owner compares them in the canvas, beside the macOS set, and picks.

## Choice

The cursor review is ready as a private page (the link is in the coordinator's message): six open sets beside the macOS set, at 1x and 2x on light and dark, with pads where the pointer becomes each set's cursor.

Which set do we take as the desktop's cursors?

1. Adwaita 51.0 (recommended): closest to the classic Mac without copying it; drawn at 24, 36 and 48 px; LGPL-3.0 or CC-BY-SA-3.0; lacks two kinds we would add; frozen upstream, so we keep our own copy
2. Phinger 2.2: the only set with all 36 kinds, actively released, SVG; modern and flat; CC-BY-SA-4.0
3. Breeze, Bibata or Hackneyed: say which (GPL-2.0, GPL-3.0, MIT)
4. None of these: comments first, or draw our own later

## Answer

- 2026-12-17T23:14Z wrote: Recorded by the coordinator from the owner's words in conversation, not picked in the app: "Not a fan of the open [cursor] sets so far. They all look quite outdated compared to the Apple one. Could we draw a new one in svg that we would then render? Maybe inspired by the more rounded nature of Apple's, and with the accent color for the spinners." "Unless you found others to add to the compare?" None of the six is taken; more sets are added to the page and a draft of our own is drawn (T101).

## Done when

- [x] A written review of the open sets in kit/design, with licence, upkeep, formats, sizes, coverage of the cursor kinds we need, and what each lacks.
- [ ] A canvas entry that shows the shortlisted sets side by side at 1x and 2x on light and dark, with the macOS set to compare against (none of Apple's artwork in tracked files).
- [ ] Put to the owner as a choice in the inbox.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:12Z started
- 2026-12-17T22:14Z coordinator: delivery changed by the owner (2026-12-17): the review is a web page published as a private artifact, as the icon review was, not a canvas entry;
  - the tracked note and the fetch script stay. The owner also allowed Apple's cursor images in that page ("a private throwaway doc"); they still never enter a tracked file, a commit, a branch or CI.
- 2026-12-17T22:14Z Delivery changed by the owner: the comparison is a self-contained page (published by the coordinator as a private artifact), not a canvas entry; note and fetch script stay.
  - Found: the framework has no cursor style on views (the compiler refuses cursor-* but cursor-default; only surfaces set a cursor), while the renderer supports every CSS kind and image cursors.
- 2026-12-17T22:18Z macOS cursors read on the macOS test VM through public AppKit (NSCursor image and hotSpot, macOS 27.0.1): 26 kinds at 1x/1.5x/2x into the gitignored build/cursors/macos;
  - no public cursor for help, progress, wait, cell, move, all-scroll, the four one-way diagonals. Script: kit/design/cursors/macos-cursors.swift.
- 2026-12-17T22:28Z Survey done (about 23 sets; 8 fetched and measured from their released Xcursor files: Adwaita 51.0, Breeze 6.8.4, Bibata 2.0.7, Phinger 2.2, Hackneyed 0.9.3, apple_cursor 2.0.1, Yaru 27.04.0, Posy 1.6).
  - Shortlist of six; recommendation Adwaita 51.0, runner-up Phinger. Note written: kit/design/cursors.md.
- 2026-12-17T22:28Z checked: A written review of the open sets in kit/design, with licence, upkeep, formats, sizes, coverage of the cursor kinds we need, and what each lacks.
- 2026-12-17T22:31Z Page built at build/t093-page (index.html, page.js, data.js, 21 sprites, 1.6 MB); checked in headless Chromium in rouge-de-web: every file 200 by relative path, no console errors, light and dark read.
  - Note, scripts and page template committed on kit/t093 (d917f55); CI run 50173576416.
- 2026-12-17T22:54Z CI run 50173576416 on kit/t093 (d917f55) passed on arm64 and x86_64. Work finished; waiting on the coordinator to publish the page and put the choice to the owner.
- 2026-12-17T22:55Z asked: The cursor review is ready as a private page (the link is in the coordinator's message): six open sets beside the macOS set, at 1x and 2x on light and dark, with pads where the pointer becomes each set's cursor.
  - Which set do we take as the desktop's cursors?
  - (1: Adwaita 51.0 (recommended): closest to the classic Mac without copying it; drawn at 24, 36 and 48 px; LGPL-3.0 or CC-BY-SA-3.0; lacks two kinds we would add; frozen upstream, so we keep our own copy;
  - 2: Phinger 2.2: the only set with all 36 kinds, actively released, SVG; modern and flat; CC-BY-SA-4.0;
  - 3: Breeze, Bibata or Hackneyed: say which (GPL-2.0, GPL-3.0, MIT);
  - 4: None of these: comments first, or draw our own later)
- 2026-12-17T22:56Z The note, the fetch script and the page template are on main (kit/design/cursors.md, kit/design/cursors/; run 50173576416 green on its branch).
  - Reviewed by the coordinator: no cursor files or images in the commit, the macOS script uses AppKit's public calls only.
  - The page, built with the macOS row, was read file by file and given to the owner as a private page; the choice of set is in the owner's inbox.
  - The framework gap the review found (no cursor on a view) is T100.
- 2026-12-17T23:14Z Owner, in conversation (2026-12-17), after looking at the page: "Not a fan of the open [cursor] sets so far. They all look quite outdated compared to the Apple one.
  - Could we draw a new one in svg that we would then render?
  - Maybe inspired by the more rounded nature of Apple's, and with the accent color for the spinners." and "Unless you found others to add to the compare?" So: none of the six is taken.
  - Next: the surveyed sets that were not on the page are added to it, and a first draft of a set of our own is drawn (T101).
- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z Second round: adding the remaining current-looking surveyed sets to the page (branch kit/t101).
- 2026-12-17T23:14Z unblocked
- 2026-12-17T23:14Z answered: Recorded by the coordinator from the owner's words in conversation, not picked in the app: "Not a fan of the open [cursor] sets so far.
  - They all look quite outdated compared to the Apple one. Could we draw a new one in svg that we would then render?
  - Maybe inspired by the more rounded nature of Apple's, and with the accent color for the spinners." "Unless you found others to add to the compare?"
  - None of the six is taken; more sets are added to the page and a draft of our own is drawn (T101).
- 2026-12-17T23:20Z Page with the added sets is ready in build/t093-page (18 open sets in three groups plus macOS; hero shows arrow, hand and spinner of every set; 57 sprites, 3.8 MB; headless Chromium: all files 200, no console errors, readable at 400 px and in dark).
  - Added and measured: Yaru, Posy, Pop, elementary (SVGs rendered), Fluent, BreezeX, Vimix, Google Dot, Volantes (SVGs rendered), capitaine (SVGs rendered), WhiteSur, McMojave.
  - Not shown: Simp1e (no pinnable archive; needs its generator submodule). None stands clearly above the first shortlist.
  - Coordinator may republish now; going on to T101.
- 2026-12-17T23:41Z Owner, 2026-12-17: "Can you also add the Windows cursors to the page as reference?"
  - "(Windows 11)". Handed to the agent: Windows 11's default scheme as a reference row beside macOS's, Microsoft's artwork kept out of every tracked file like Apple's, built from files supplied locally.
- 2026-12-17T23:44Z Windows reference row added (owner's ask):
  - Windows Default (aero) files from a public copy of Windows 10's C:\Windows\Cursors (archive.org, checksums and cross-checks in build/cursors/windows/SOURCE.txt, untracked), read by our own .cur/.ani parser (kit/design/cursors/wincur.mjs), opt-in with --windows DIR.
  - 23/36 kinds; rows show the 32/48/64 px images. Grouped with macOS as 'Reference: not ours to ship'.
  - Page rebuilt in build/t093-page (87 sprites, 4.3 MB; headless check: no console errors, all files 200). Pushed 2ba2171 to kit/t101.
- 2026-12-17T23:48Z Coordinator:
  - the page was refreshed for the owner with the Windows reference row (Windows Default scheme, 23 of 36 kinds; the I-beam and crosshair are not files in the scheme's folder and are not shown; the files are a public copy of Windows 10's folder, not checked against a Windows 11 install) and the redrawn hands.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
The review is kit/design/cursors.md. The comparison page's scripts are on main, and the page itself was shared privately.
The owner took none of the sets and asked for our own, drawn in SVG. That was T101, now done.
The framework gap found on the way, a cursor style on views, is T100.
