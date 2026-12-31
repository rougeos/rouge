---
id: T2813
title: Links: the desktop asks before a web page's link opens an app, and gives the answer to the guard
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T04:11Z
parent: T2596
---

## Goal

Signing in to an app through the browser ends with a link that leads back to the app. The guard for such links is on main and opens nothing, since nobody can be asked yet.

This task joins the question to the guard. Its look is chosen by the owner in T2658; what stands behind it is the same for both cards.

## Done when

- [ ] The desktop shows the question for one app and for several, and only the person's own answer opens the app
- [ ] It never shows over the locked screen, one is shown at a time, and a request that ended takes its question away
- [ ] Used by the keyboard alone and heard with the screen reader; no Return typed for the web page answers it
- [ ] Each promise has a check that fails without it, on both processors

## Log

- 2026-12-30T20:51Z started
- 2026-12-30T20:51Z Before this work, the program does this: there is no card, so nobody is asked; it always says the screen is locked; it does read the kept choices from rouge-answers, where nothing is ever saved.
- 2026-12-30T20:51Z The question goes the way the desktop's other questions go: the portal serves a socket in the runtime folder, and the desktop's program follows it and draws the card. Portal and desktop parts are written on kit/link-card; checks are next.
- 2026-12-30T21:01Z The portal and desktop parts and their checks are on kit/link-card. The checks run in a hosted job and on a build machine now; the pictures are being made on the Mac (no kept native module fitted, so one is built).
- 2026-12-30T21:17Z Handover: kit/link-card is at b9091715e1, pushed. The portal socket, the desktop's card and their checks are written; node tests and the first Rust tests passed; pictures are made. Left: read hosted run gh-52839167438, run the portal's whole-way and the desktop's checks (never run yet), show each check red without its rule. Not for landing.
- 2026-12-30T21:18Z assigned: kit-coordinator
- 2026-12-30T21:20Z The first run on the real desktop (gh-52839167438, b9091715e1) failed: the new question does not appear yet, and the check of the question for links from dev environments failed too, perhaps through this change. Not analysed. The portal's unit tests and the other questions' check pass.
- 2026-12-30T21:46Z The red run's job did not build the system helper (it looked for it in the wrong folder), so no app names were read. Merged the integration branch into kit/link-card; two hosted runs are started: the three parts with the helper built, and the environment-link check without and with it on the branch without this work.
- 2026-12-30T22:05Z Cause of the red link-question found: the job had no system helper (kit-system), so app names were never read and no card could be drawn. On the branch without this work (24bdc24fb2) run gh-52847935046 gives the same three FAIL lines without the helper and 22 passes with it. With the helper, link-question and questions pass on kit/link-card (gh-52846532832); web-link-question still has four failures, being looked at.
- 2026-12-30T22:38Z The look changes (one Open With dialog for files and links, drawn elsewhere); here only the behaviour is finished, with the drawing part kept thin so another dialog can take its place. links.py, with its whole-way steps, passed on a hosted runner with the real front end (portal (arm64) of desktop run 52846556976, 66 s for the step); its first try stopped at a timing check of the file dialogs, which passed on the second.
- 2026-12-30T23:14Z The owner wants to be told when this and T2812 are on Station01, to try signing in to Affinity (through flatpak-coordinator, 2026-12-30T23:14Z). Before that: the owner's answer on T2658, both outside readings, the 83rd build, an image.
- 2026-12-30T23:29Z Green on a hosted arm64 runner at 69b2fbf54b: web-link-question 16, link-question 22, questions 73 passes (gh-52860109557); head is e3871d8986, with only the notes changed since.
  - Each new check but one was seen red with its rule taken out; the check that long words push no button off stays green, as the library's dialog holds them.
  - Nothing has run on x86_64. Next: the outside readings.
- 2026-12-30T23:29Z The behaviour is finished at e3871d8986: the three desktop parts and links.py pass on hosted arm64, and each rule taken out turns a check red. Next: both outside readings, x86_64, and the shared Open With dialog (T2658).
- 2026-12-30T23:30Z Both outside readings are under way.
- 2026-12-30T23:40Z Both outside readings are in.
- 2026-12-30T23:41Z Both outside readings are read and judged by the coordinator. Small repairs follow, then the move to the shared Open With dialog, then both processors.
- 2026-12-31T00:29Z The screen's state is told in order, a no is told until it is taken, a full store promises nothing, and the question is now drawn with the desktop's one Open With dialog (kit/link-card, d59d3233c8).
  - Checked on hosted runners, arm64 and x86_64: the three behaviour parts, type check, node tests, the portal's link unit tests. The portal's check with the real front end passed on arm64 (desktop run 52866148851); on x86_64 only its steps without a front end ran.
- 2026-12-31T00:29Z The question for a web link is drawn with the desktop's Open With dialog now, and six repairs are in (kit/link-card, d59d3233c8). Its behavior parts pass on both processors, the whole way with the real portal on arm64. Left: one last reading, and the whole way on x86_64, which the 83rd build's run brings.
- 2026-12-31T01:15Z Rows with names that look the same show their ids, a choice is kept only where the question said that it would be, and the screen is told as locked without the compositor's word (kit/link-card, e2d8540532). Green: desktop run 52874153852 (arm64) and the hosted checks on arm64 and x86_64.
- 2026-12-31T01:26Z In kit/joint-83 (2a747beeac, 5001f7a99b). An app that did not open is said only when no question stands. Quick checks green. Left: the 83rd build's whole runs.
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Its checks pass on both processors, 41 of 41 on x86_64. Left: the whole way on an image, from a real browser to a real app (image 35), and heard with the screen reader
- 2026-12-31T04:11Z The links check failed once in the 84th build's early run (52896822354) and passed in every run before: it counted a question of the step before as one of the 32 it waits for. The check is repaired (kit/joint-84, 73a2b3f42b); the service is unchanged
