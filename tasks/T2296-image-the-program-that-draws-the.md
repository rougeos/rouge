---
id: T2296
title: Image: the program that draws the approved locked screen gets its element
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T13:56Z
parent: T2218
---

## Goal

The compositor's side is on `main` since the fiftieth: a line to a program that draws the locked screen (T2218). The program itself, `kit/apps/lock`, comes with the next build of the desktop. An image needs an element for it. Until then the plain cover is seen, as today, and the password opens it.

**The model** is `kit/painter.bst`: the same six build tools, and `kit/launcher.bst` to run. No new package, no helper, no unit, no `.desktop` file, no bus name.

**The build**, in `kit/apps/lock`:

- `cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css`
- `cli.mjs shell-piece --name lock --installed "%{appsdir}/lock" --order 30 --out ../../../lock.shell`
- The element looks for `lock = yes` in the file it wrote. Without that line the program is a piece like any other and never seen on a locked screen.
- Order 30 is a proposal: after the desktop's own program, before the strip.

**What it installs:** the app under `/usr/lib/rouge/apps/lock` (its declaration, `dist/app.mjs`, seven language files) and `/usr/share/rouge/shell.d/lock.shell`.

**What the session offers it:**

- its display connection and its line, both from the compositor;
- the session bus, for the accessibility bus and for light or dark and reduced motion;
- three files it only reads: the person's name, whether there is a network, the battery. Where one is missing, that sign is left out;
- a Vulkan device, as for the painter.

The sign-in screen is not touched: its compositor starts without the shell's folders and keeps the cover.

**The lists that name it:** `oci/test/stack.bst`, `files/product-absent`, `tools/own-elements`, `docs/apps.md`, and in `base.yml` what no product image may carry.

**In the image's tests,** beside the painter: the piece `lock` runs and is the compositor's child; `lock_state` says its program runs and has drawn; after `lock` it is shown; ended, the screen stays locked and the cover is seen, then the program again. Its first answer came between half a second and 3.3 s after the compositor's start on machines without a graphics card.

**What to look at:** the session has one Node program more, about 170 MB without a graphics card. Tests with a limit on memory want a look for that.

The element has not been built yet.

## Done when

- [x] `os/elements/kit/lock.bst` builds at a pin that has `kit/apps/lock`, and is in the test image's stack and in the lists that name the painter
- [x] On the test image the locked screen is drawn by the program; with the program ended the cover is seen, and the program again once it is back
- [x] Seen red once with `lock.shell` taken away

## Log

- 2026-12-28T06:57Z Kit's fifty-second is on its way with the program that draws the locked screen, switched off until this element is there. It is meant for the eighteenth joint branch. Kit sends the commit when it lands, and what the element needs beyond the text we have.
- 2026-12-28T07:14Z Kit's fifty-second, 651375f88, is on main and has the lock screen's program. The element comes with a pin at that commit, in the eighteenth.
- 2026-12-28T07:15Z started
- 2026-12-28T07:15Z Worktree joint-18 from joint-17, main merged (signed). Pin moved in 16 elements to 651375f88. The renderer's pin moved in that range, so vendored trees are fetched next.
- 2026-12-28T07:27Z Committed on base/joint-18 (not pushed): the pin, then kit/lock.bst with its lists. Only the framework's vendored tree changed (node-host and web-engine refs). Local checks green: check-sources 34 passed, 0 failed; the separate checks; ci-plan self-test. Next: the image tests.
- 2026-12-28T07:34Z Pushed base/joint-18 at 270d5004c: run 52248824955, words [image] [integrity:G7]. Those words skip aarch64 and lint, so this run does not check them. New G7 checks for the locked screen; the guest script was tried against a fake control socket (green with a program, red without). Next: wait for x86_64.
- 2026-12-28T08:52Z x86_64 is green: run 52248824955 (image, products, G7). G7's five new checks passed; its picture shows the program's screen (password field, time, name). Next: see the check red with lock.shell hidden, by hand on the same image.
- 2026-12-28T08:57Z Coordinator accepted the diff at 270d5004c. Added step: after the red proof, move the pin to 4646f0429 once run 52253806882 is green. Red trial 52260489731 is running (lock.shell hidden in the guest; the trial commit is reverted on the branch).
- 2026-12-28T09:01Z The image with the new lock program is green (run 52248824955, all 23 jobs). The check that would notice a missing lock program is being seen red now.
  - Next on this branch: the desktop's fifty-fourth version (934a62375), once its own runs on main have ended. With it comes a test that a locked session is marked as locked for the login service.
  - The version after that adds one line to the desktop's own list, for the system menu's key. The element that checks the list has to know it then.
- 2026-12-28T09:07Z Moved on to Kit's fifty-fourth (934a62375), main merged; only the node-host feature list changed, no vendored digest. Added G27 phase locked-mark. The TEST image's sessions start open after a crash too, so the last check expects no mark. Red run of G27 on the fifty-second's image started by hand. The push with job words waits for main's kit, desktop and kit-mac-module runs.
- 2026-12-28T09:12Z Red proof: G7 by hand with lock.shell hidden in the guest (run 52260489731, image of 52248824955) failed on exactly the four checks that need the program; the other 50 passed. With the piece there all 54 passed.
- 2026-12-28T09:12Z checked: Seen red once with `lock.shell` taken away
- 2026-12-28T09:12Z checked: On the test image the locked screen is drawn by the program; with the program ended the cover is seen, and the program again once it is back
- 2026-12-28T09:20Z G27 red proof (run 52262800873, image of 52248824955, the fifty-second): 'locked: the mark: False no' is the one failed check; every other one passed, the new phase's three others included.
- 2026-12-28T09:33Z Pushed base/joint-18 at 1da1d5eb8 (pin 934a62375, main merged): run 52266899053, [image] [integrity:G7,G27]. Main's kit, desktop and mac module runs at that commit were green first. The words take both names. Waiting for the run.
- 2026-12-28T10:49Z Run 52266899053 (fifty-fourth, 1da1d5eb8) is green: images x86_64, G7 54 of 54, G27 49 of 49 (the lock mark among them). Now: pin to the fifty-fifth (58f22078d), menu line in launcher.bst, a holds.json look in G29. Diff goes to the coordinator before any push.
- 2026-12-28T11:32Z The fifty-fifth commits (to 97f3b83f1) are read by the coordinator and go into base/joint-17, whose run stands for them. joint-18 is not pushed. Waiting for that run's number to read G7, G27 and G29.
- 2026-12-28T11:32Z The desktop's fifty-fifth version is in the seventeenth joint branch now, no longer in the eighteenth, so it reaches people one landing earlier. Its image run is 52286085375.
- 2026-12-28T11:33Z Following joint-17's run 52286085375 (fb3d9765e). Red proof for the two holds rows started by hand: G29 on the fifty-fourth's image, run 52286145982.
- 2026-12-28T11:41Z Run 52286085375 was stopped by two tool commits on joint-17. Following 52287428152 (38a4b7dd7) instead.
- 2026-12-28T11:47Z Red proof for the holds rows (run 52286145982, G29 on the fifty-fourth's image): holds-file and holds-ended are the only two answers not as wanted; holds.json is not there. Waiting for 52287428152.
- 2026-12-28T11:49Z The new check of a disk that an app holds can fail: against a desktop without the function, exactly its two answers were wrong. The run on the next version's branch is still going.
- 2026-12-28T13:08Z The seventeenth joint branch is green on an image (run 52287428152): the locked screen is drawn by its program, seen in the picture too, and with the program ended the cover holds until it is back. Two people signed in at once and external disks passed with it.
  - The last full run, with the rehearsal of the publishing, is started. Then it lands.
- 2026-12-28T13:09Z The full run is 52301693198, started by hand: the last push changed nothing that starts one by itself. The rehearsal of the publishing is the one on the image names' branch (run 52237446835, green in every job); nothing of what seals, signs or tags has changed since.
- 2026-12-28T13:56Z checked: `os/elements/kit/lock.bst` builds at a pin that has `kit/apps/lock`, and is in the test image's stack and in the lists that name the painter
- 2026-12-28T13:56Z done

## Result

On main with the seventeenth joint branch (run 52301693198). The locked screen is drawn by its own program; while that is gone, the plain cover holds.
