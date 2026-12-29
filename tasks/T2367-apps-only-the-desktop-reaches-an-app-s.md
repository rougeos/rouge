---
id: T2367
title: Apps: only the desktop reaches an app's menu
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T12:50Z
parent: T741
---

## Goal

Only the desktop can read or press the menu of an app. No other app in a sandbox can.

The owner decided on 2026-12-28 (through the lead coordinator) that our own apps show their menus the way other Linux apps do, over the message bus (T741, D151). So the base has to hold that one app never reaches another app's menu.

Example: a game must not be able to press "Delete account" in the menu of your mail app, nor read the names of the files in its "Open recent".

Kit's page is kit/docs/proposals/app-commands-on-the-desktop.md on its branch kit/t741-dbusmenu.

## Done when

- [x] The five questions of Kit's author are answered from the source of the versions we ship, each with the file it was read in
- [x] Seen on an image: an app in a sandbox tries another app's menu by its own name and by its connection's number, and is refused; the desktop's own way works
- [x] Seen on an image: only the desktop can own the name under which menus are registered
- [x] What a permission to talk with another app gives over its menu is written down, and what our list of permissions does about it

## Log

- 2026-12-28T11:11Z started
- 2026-12-28T11:13Z Kit's five questions and the three further ones are answered from the sources at our pins, in build/t2367/answers.md (read, not tried). An image test is proposed there and not begun; waiting for the OS coordinator.
- 2026-12-28T11:24Z Image test G36 written on base/menu-reach (commit 928345fcf, local, not pushed): in G3's machine, with a control ceiling. check-sources (36 passed, 3 need Linux) and test_harness pass; G36 itself has not run. Waiting for the OS coordinator to read the diff before the push.
- 2026-12-28T11:26Z checked: The five questions of Kit's author are answered from the source of the versions we ship, each with the file it was read in
- 2026-12-28T11:26Z The five questions are answered from the source, and the desktop's author has the answers: an app's menu on a connection without a name is out of other apps' reach, and no patch is needed for it.
  - The image test (G36) is written: another app reaches the menu neither by a name nor by a number, and with the boundary opened the same calls are answered.
  - It runs now for the first time.
- 2026-12-28T12:06Z Waiting on run 52285191665 (G36 only): slower than usual because the image job built the framework's native module from nothing (21 min); its main build step started 11:54 UTC.
- 2026-12-28T12:27Z Run 52285191665 is past the wait's end (usual length plus ten minutes): at 12:27 UTC, 61 min in, both image jobs still run, nothing red, G36 not started. Handed back to the OS coordinator.
- 2026-12-28T13:09Z assigned: t2367-menu-reach
- 2026-12-28T13:25Z G36's first run: nine checks true, two false, both faults of the test (the signal's wording; the registering app asked for no permission to talk). Repaired and committed locally on base/menu-reach; not yet run on an image.
- 2026-12-28T13:27Z Both red checks of G36 were the test's: it read the signal in another tool's wording, and its app had not asked for the permission that registering needs.
  - Repaired (d9e0d704d), read and pushed. Run 52304751178 tests it on the image that is already built.
- 2026-12-28T13:30Z The by-hand run 52304751178 stopped at once: G36 runs inside G3, and I had asked for it by its own name. Started again as run 52305250909.
- 2026-12-28T13:50Z G36 is green on an image (run 52305250909): only the desktop reaches an app's menu. It goes into the next joint branch.
- 2026-12-28T15:30Z Landing: its rule and test are in the nineteenth joint branch, whose image is being built now.
- 2026-12-28T17:10Z In both whole runs of tonight (52339641444, 52339767119); their tests come from about 17:45Z.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z checked: Seen on an image: an app in a sandbox tries another app's menu by its own name and by its connection's number, and is refused; the desktop's own way works
- 2026-12-28T19:13Z checked: Seen on an image: only the desktop can own the name under which menus are registered
- 2026-12-28T19:13Z On main (c679471ad, run 52346729081): G36 shows on an image that only the desktop reaches an app's menu.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T06:43Z Still right on the twenty-fourth image (G36). Left: the written page on what a permission to talk with another app means for its menu.
- 2026-12-29T08:24Z Writing the page on what a permission to talk with another app gives over its menu (branch base/menu-page).
- 2026-12-29T08:26Z The page is written (os/docs/flatpak-ceiling.md, 'Talking with another app, and its menu'), committed on base/menu-page, not pushed. Waiting for the OS coordinator to read it.
- 2026-12-29T08:26Z The page is written and read: 'Talking with another app, and its menu' in os/docs/flatpak-ceiling.md. It lands with the twenty-fifth image; then this task is done.
  - What it says of other makers' apps is as accepted before: an app that is given the right to talk with one of them also reaches its menu.
- 2026-12-29T10:07Z In the twenty-fifth image; its page is on that branch. Closes when the image is on main and its rows are read.
- 2026-12-29T11:47Z Done in image 25, whose repaired full run is going now (52512914129). It closes when that image is on main.
- 2026-12-29T12:50Z checked: What a permission to talk with another app gives over its menu is written down, and what our list of permissions does about it
- 2026-12-29T12:50Z Image 25 is on main, with the page. Its full run was green.
- 2026-12-29T12:50Z done
