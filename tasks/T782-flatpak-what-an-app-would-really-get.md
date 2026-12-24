---
id: T782
title: Flatpak: what an app would really get here, before it is installed (for the App Store)
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:44Z
---

## Goal

The App Store (T508) shows what an app asks for before it is installed. On our image an app gets less than it asks for: the ceiling (D184, D190) narrows it.

Example, Text Editor from Flathub: it asks for the whole disk (`filesystems=host`); here it gets the person's folder.

Our Flatpak already says what an installed app really gets (`flatpak info --show-permissions`). For an app that is not installed there is no answer, and the store must not work it out by itself: a second copy of the rules would drift from the real one.

Wanted: one answer from the base for an app that is not installed, from the same code that applies the ceiling at a start.

## Done when

- [x] One command prints what an app from a source would get on this machine, without installing it, in the form `flatpak info --show-permissions` has
- [x] It gives the same lines as `flatpak info --show-permissions` once that app is installed: checked on a list of real apps in the VM tests
- [x] What was asked for and is not given can be read from it, for the store's page
- [x] The apps coordinator is told, with an example

## Log

- 2026-12-23T12:02Z Coordinator: placed after T756 in the plan, since both change our patch of Flatpak. The App Store has started and the owner's choice gives it priority
- 2026-12-23T12:22Z Coordinator: its place is settled by T516's design. The Flatpak side (what an app not yet installed would get, and what is refused) is a change to our patch, built after T756's first part. The apps service hands it to the store as Look (T807)
- 2026-12-23T12:22Z started
- 2026-12-23T12:24Z Reading done; the form comes next, then the patch. Work branch base/app-look, on top of base/app-folders, not pushed.
- 2026-12-23T12:25Z The form is sent to the coordinator: one library call (local, over the metadata the library already has), and on top of it flatpak remote-info --show-permissions and --show-refused, the latter for flatpak info too. A patch of its own, 0006. Building it.
- 2026-12-23T12:26Z The form is approved, all ten points, with one addition: the call's own comment says that the answer for an app with no grant is what it gets before the person has answered anything.
- 2026-12-23T12:27Z The patch and its test (F13, a part of its own beside F9) are written, not yet compiled: the build waits for the Mac's shared build lock.
- 2026-12-23T12:38Z Waited 11 minutes for the build lock; the container image now goes through the short lock, as the coordinator says. Compiling Flatpak stays on the long one.
- 2026-12-23T12:51Z First compile: one name of mine was taken in Flatpak's own code. Renamed; compiling again on main's newer ceiling patch.
- 2026-12-23T13:23Z Built and tried in the aarch64 VM of the newest green image, with the patched Flatpak in the place of its own.
  - F13: for seven test apps not installed, the answer before is byte for byte the answer after, in four states: the TEST list, a strict ceiling, that with a grant, and the person's override. What is refused is what was asked less what is given.
  - Real apps, their metadata from Flathub: 19 of 19 the same before and after (11 more of the list have no aarch64 build).
  - Cost for four of them, five calls each: 165 to 230 ms, and 165 to 255 ms for --show-metadata alone, so nothing measurable is added.
  - Next: the whole Flatpak suite again, then the commit.
- 2026-12-23T13:34Z Committed on base/app-look (one commit, not pushed). The whole Flatpak suite in the VM: F1, F2, F3, F5, F6, F7, F9, F10, F11 and F13 pass, F8 is recorded.
  - F12 fails there in two of its ten parts, the cleaning of tmp: the VM's image is older than T756 and has no tmpfiles line. T756's own run checks those.
  - Not run yet: the BuildStream build of patch 0006, and x86_64.
- 2026-12-23T13:35Z Coordinator: the store's reader (T508) needs real examples of the new function's output, from generated test apps: all granted, granted in part (all devices refused, rendering given), all refused.
  - What an app would get at install and what an installed app has now are named apart. Neither says what it asks on its first run.
- 2026-12-23T13:36Z Asked by the apps coordinator: three generated apps with their real answers as files beside F13 (all given, part given, all refused), for the store's reader and T807's types. F13 will compare the real output with the files.
- 2026-12-23T13:38Z The three examples exist, from real output, in os/tests/flatpak-would-get on base/app-look (not pushed): all given, part given, all refused. F13 with them passes in the VM.
  - The names keep apart what an app would get at the install, before any answer, and what an installed app has now with a grant.
- 2026-12-23T13:53Z At the push, base/virtual-keyboard (T838) is merged in first, so that one full run covers both; its check in G7 is read beside F13.
- 2026-12-23T14:14Z Pushed base/app-look at 93a374ee6: main with T756, then base/virtual-keyboard (T838, T844), merged without a conflict. Full run 51353045629, no job named.
  - Checked before the push: the harness's own 40 tests and the self-test of desktop-entries-check. F13, G7's keyboard check and the entries check are read when it ends.
- 2026-12-23T14:23Z Run 51353045629 failed while building the image, before any test: rouge/game-controllers.bst (T838) calls sed, which its build sandbox does not have.
  - Fixed on base/app-look in a commit of its own (34b5beccf), with grep, which the element uses already. The coordinator is told. Pushed again for a full run.
- 2026-12-23T15:13Z Run 51355211636 (34b5beccf, the full run) is green in every job that ran, and read job by job.
  - F8 is recorded, as always: for each of its nine kinds an app reached neither marker, no host process and no device.
  - F9 to F13 pass. F13, the new one, has all eight of its checks true; a question takes 41 ms before the install and 17 ms after.
  - G7's keyboard check (T838) is true: opening /dev/uinput fails, opening the graphics card works.
  - The entries check (T844) passes in all three x86_64 images and both aarch64 ones, with no wrong key of ours; its self-test passes on both.
  - Not seen: the F and G tests run on x86_64 only, so aarch64 is built and linted there. F13 passed on aarch64 in a local machine, earlier and on an older image.
  - The branch merges into main without a conflict. The trigger line in base.yml goes at the merge.
- 2026-12-23T15:14Z checked: One command prints what an app from a source would get on this machine, without installing it, in the form `flatpak info --show-permissions` has
- 2026-12-23T15:14Z checked: What was asked for and is not given can be read from it, for the store's page
- 2026-12-23T15:14Z OS coordinator: read whole, and the full run on both architectures is green. Landing now.
  - The two answers are compared, byte for byte, for ten apps made for the test under four sets of rules. The task asked for real apps: the lab machine shows two or three of them after the landing.
- 2026-12-23T15:14Z checked: It gives the same lines as `flatpak info --show-permissions` once that app is installed: checked on a list of real apps in the VM tests
- 2026-12-23T16:44Z OS coordinator: tried on the lab PC (image of fef56bfad) with four real apps from Flathub: Calculator, Firefox, Chromium, mpv.
  - What each would get before the install and what it gets installed are the same, line for line, and so is what is refused. 0.11 to 0.20 s each. An app that is not there: exit 1.
  - Found: an app that declares names under its own id shows them as refused, although it holds them (seen with Firefox on the running desktop). Repaired with T527's push.
  - Found: with a source in two installations the command asks which, on standard output. A caller names one (--user). The page is corrected with the same push.
  - The apps coordinator is told, with an example.
- 2026-12-23T16:44Z checked: The apps coordinator is told, with an example
- 2026-12-23T16:44Z done
