---
id: T479
title: Touchpad, stage 2: the glide and the scroll distance tried on real GTK, Qt, Chromium and Firefox windows
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-22
updated: 2026-12-22T14:08Z
---

## Goal

Stage 2 of the touchpad pipeline (the design is desktop/compositor/docs/proposals/touchpad.md, section 7.4; D222): a test only, before anything is built on it.

The design's riskiest part is the compositor's own glide for apps of other toolkits: it is sent as more finger movement, and the protocol's stop is held back until the glide ends. Whether GTK, Qt, Chromium and Firefox take that without adding a glide of their own is read from their code so far, and not tried.

The owner, 2026-12-22, added to it: "we need solutions for the scroll distance differing per toolkit." The design measured that the same movement scrolls a Qt list 1 point, a GTK 4 list 2.5 and a browser up to 12, and had leaned to accepting it. That lean is gone.

## Done when

- [ ] Real GTK 4, Qt 6, Chromium and Firefox windows run under our headless compositor in a check, each showing a long list or page whose scroll position the check can read.
- [ ] For each toolkit: fed a glide as finger deltas with the stop held back as section 7.4 says (both axes' stops in one frame, three frames of value 0, a quiet gap), does it add a glide of its own, start a new scroll, or behave; the result as a table, with what each rule of 7.4 turned out to be needed for.
- [ ] For each toolkit: the points its content moves for the same finger movement, measured; and the solutions for making them agree, each tried where it can be: a correction by the compositor for each client by its toolkit (how the toolkit is known without a list of app names), the high-resolution scroll values, a setting the toolkit itself reads, a patch we would carry. For each: what it fixes, what it breaks, what it costs to keep.
- [ ] A recommendation to the owner for the glide (does the lean hold, toolkit by toolkit) and for the distance (which solution), as a question in their inbox, before stage 3 starts.
- [ ] Read by the coordinator; the check kept in the desktop workflow if it is cheap enough, with its measured time; on main.

## Log

- 2026-12-22T13:31Z started
- 2026-12-22T13:31Z Started. How the three limits are met (accepted by the kit coordinator):
  - The toolkits come from Fedora 44's own prebuilt packages, unpacked without root on the remote build machine's kit container, as the compositor's libraries are there now: GTK 4 with PyGObject, Qt 6 with PyQt6, Firefox, and Chromium (Fedora's binary package, never built by us). Nothing on the Mac.
  - Clean room: the toolkits' public code is read only to understand what they do with the protocol; nothing of it is copied.
  - Sizes and times are measured and sent to the coordinator before anything goes near the desktop workflow.
  - Each version is recorded, with where the Flatpak runtimes' versions could differ. Electron is treated as Chromium unless found to differ.
- 2026-12-22T13:41Z First pieces on kit/t479-toolkits (bf2b0c02), no run yet:
  - The compositor's test input gets test_axis: one axis frame sent as given, past the feel, so a finger frame of value 0 can be sent without being a stop, and stops can go alone or together.
  - desktop/compositor/test/toolkits/: fetch.sh (Fedora's packages, unpacked without root), a GTK 4, a Qt Widgets and a Qt Quick window and a page for the browsers, each reporting its own scroll position, and the driver toolkits.py with the cases of section 7.4 and each rule taken away in turn.
  - The packages' download, measured on the remote machine: GTK 4 19 MB, PyQt6 and Qt Quick 105 MB, Firefox 232 MB, Chromium 214 MB (about 570 MB in all, under a minute).
- 2026-12-22T14:08Z Measured on the remote machine, headless at scale 1, through the new test_axis. Versions: GTK 4.22.5, Qt 6.11.3 (PyQt6 6.11.0), Firefox 162.0, Chromium 159.0.8154.107, all Fedora 44's.
  - Content points per protocol point: GTK 4 2.5; Qt Widgets 6 (a scroll area); Qt Quick 1, but it drops a stroke's first three frames; Firefox 4; Chromium 12.
  - Their own glide after a stop at the lift (360 points sent): GTK 4 1,860 points; Qt none; Firefox about 6,000; Chromium 1,330.
  - Our glide sent as finger frames, its stop held back as in section 7.4: no toolkit adds a glide when the glide ends slowly. Each rule taken away changes nothing then.
  - When a touch catches our glide at speed (about 1,400 points a second), the quiet gap before the stop is what matters. GTK 4 with no gap glides 800 points on its own, 96 after 100 ms, none after 200 ms. Firefox glides 2,800 with no gap, none from 100 ms. Chromium glides 1,330 in 1 of 3 tries at 200 ms, and in none of 3 at 300 or 400 ms. Qt never glides.
  - The three zero frames help no toolkit. They do not stop Chromium's glide, in this build.
  - A correction by toolkit (what is sent divided by its factor) brings 100 points sent to 100 points moved in GTK 4, Qt Widgets, Firefox and Chromium, within 0.2%. Qt Widgets keeps the fractions.
  - Each toolkit is known from its pid by the libraries its process maps (libgtk-4, libQt6Widgets or libQt6Quick, libxul, the Chromium binary). The two browsers also map GTK 3, so the browser wins.
