---
id: T1335
title: Image: the desktop's next pin, at Kit's ninth joint build
status: done
owner: t1335-pin
area: os
created: 2026-12-24
updated: 2026-12-24T21:16Z
---

## Goal

The desktop's next pin after T1321: Kit's ninth joint build (424c7cddf), once Kit has it on main.

It brings the Store's and Settings' first real installs and removals (T1254, T1273, T1279), windows that come back where they were (T426, first step) and GTK 3 apps that come forward when they are opened (T1296).

## Done when

- [x] The image is built at the commit Kit landed, with all suites green
- [x] The Store installs, opens and removes a test app in the image's own test, through the apps service
- [x] The compositor's folder for its state exists with mode 0700 and nothing else of a person is written there
- [x] Apps and Kit are told, with what an app's author notices

## Log

- 2026-12-24T08:49Z The ninth build is on main: 175e31b88 (Kit's #9753). It can start when T1321 is pushed.
  - In it: the compositor's own state folder; the session manager for every app; DESKTOP_STARTUP_ID beside XDG_ACTIVATION_TOKEN in rouge-dev-app; app jobs (T1254) with the Store, Files and Settings that use them.
  - Asked for with it: one real install, update and removal through those jobs in the image's test, since Kit has only tried them against example answers.
  - On the test PC afterwards: kit/tests/bench/launcher_lab.py once more, for the launcher's icons.
  - The renderer's pin does not move.
- 2026-12-24T08:56Z The one real install, update and removal is to go through the Store's own controller. Apps prepares it as one script that prints one JSON line, first offline with F14's replies; then F14's test calls it in the image.
- 2026-12-24T08:57Z What T1321 (Kit's eighth tree) had to change beside the refs, for whoever takes this pin.
  - Twelve refs move together: the desktop's, the delivery's three, desktop-fonts.bst and services/portal/portal.bst. os/tools/own-elements check refuses two commits among them.
  - kit/node-host.bst has a new digest of vendored crates when the lock changed. os/tools/bst source track says it, but writes the ref of the remote's head: put the pin back after it.
  - Do not build kit/system.bst on the Mac: it takes kit/node-host.bst, and that compiles the renderer.
  - portal.bst installs rouge-gtk-style with its unit and link, and os/files/services/portal/allowed-paths names the three. A new file of the portal goes in both places.
  - T1228: the portal's units refuse the calls at the eighth tree. rouge-compositor, rouge-session@ and rouge-dev-apps stay in service-check's table.
- 2026-12-24T08:57Z Which test covers which of Kit's points of the eighth tree (written in T1321, run 51550371743 is their first).
  - T761, the larger text of GTK apps: G3, off as shipped, then on and off by a drop-in. When Kit turns it on, its first reading changes.
  - T1284, a Flatpak app from the launcher: G7, launcher_steps ('zebra'), and the shell's programs without Flatpak's variables.
  - T1119, the screen kept on: G18, os/tests/awake-guest.py. It brings its own piece with awake = yes and order 1, as the desktop's program does not ask for it yet.
  - T1292, the font by the told name: F15. T1277, a player's own folders: G14.
  - Not in a test of the image: the brightness keys with no com.rougeos.Power (T1262), read in the code only.
- 2026-12-24T08:58Z Agreed with Apps for the Store's script (T1349), apps/app-store/test/installed.mjs:
  - F14 starts it after its other tests, with the service's own updates off, as the signed-in person: node --no-warnings /run/as/store.mjs --f14-disposable FIRST. The test app is org.rouge.Test.Jobs.Store, from rouge-test, branch stable; FIRST and SECOND are the full commits of its two builds, read from the repository's refs.
  - It prints ready-for-second-build after the install. F14 checks version 1, publishes the second build and writes: go SECOND. The script ends with one JSON line, within 120 s.
  - It is bundled from the pinned commit itself. So the pin becomes the commit on main that holds the script, if kit/ and desktop/ have nothing between 175e31b88 and it that Kit has not run; otherwise the script waits for the pin after this one.
- 2026-12-24T08:58Z How the Store's script is bundled, from Apps. It uses the packages play.bst already has, and leaves only Node's own modules and bun:* outside.
  - From the repository's root, after node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules":
  - "$ESBUILD_BINARY_PATH" apps/app-store/test/installed.mjs --bundle --platform=node --format=esm --minify --legal-comments=inline '--external:bun:*' '--define:process.env.NODE_ENV="production"' --banner:js="import{createRequire as __kitRequire}from'node:module';const require=__kitRequire(import.meta.url);" --outfile=OUT
  - Apps sends the commit when it is tested.
- 2026-12-24T09:00Z assigned: t1335-pin
- 2026-12-24T09:00Z started
- 2026-12-24T09:00Z base/desktop-pin8, from base/desktop-pin7: the 12 refs at 175e31b88 (own-elements check passes; no Cargo or npm pin moves; the renderer's stays). rouge-dev-app already gives DESKTOP_STARTUP_ID (T1321).
- 2026-12-24T09:00Z New check G19 (os/tests/compositor-guest.py, in G8's second session): the compositor's state folder, 0700, the person's, windows.json alone; xdg_session_manager_v1 version 1 offered to a program and to a Flatpak app. Not run yet: its client was tried against a stand-in only.
- 2026-12-24T09:00Z Not covered: a GTK 3 app coming forward (T1296): the image and its tests have no GTK 3 program the test can drive; Kit's toolkit check covers it on both processors. The Store's real install (T1349) is not at 175e31b88: it needs a later commit, a decision for the coordinator.
- 2026-12-24T09:01Z The branch is read by the coordinator: the checks G19 (a) and (b) and leaving out (c) are accepted. It waits for T1321 on main.
- 2026-12-24T09:02Z (d) prepared in a commit of its own on base/desktop-pin8, not pushed: kit/play.bst bundles apps/app-store/test/installed.mjs into the TEST image (same sources and packages, no 13th ref), F14 runs it (check 61). That commit builds only from a pin that holds the script. Waiting for the coordinator's word.
- 2026-12-24T09:10Z The App Store's test script is on main: 246585f2b, the only change since 175e31b88 besides a task file, nothing of kit/ or desktop/ in it. So this pin moves to 246585f2b and the prepared check of the App Store (F14) goes with it, in the same push, once T1321 is on main.
- 2026-12-24T09:22Z For the pin AFTER this one (Kit's tenth joint tree): the row X-Rouge-OnBus in os/tools/desktop-entries-check and one row of os/docs/apps.md go in the same change as that pin. Kit's patch: build/t1315/os.patch in its agent's folder (T1315).
- 2026-12-24T10:04Z The pin goes straight to the desktop's tenth build, 076c9059f, with the ninth inside it: one image and one full run instead of two. Our apps' entries say X-Rouge-OnBus from then on (T1315), and the check of the entries learns it in the same change.
- 2026-12-24T10:07Z New plan, the coordinator's: straight to Kit's tenth build, 076c9059f, in place of 246585f2b. Committed locally, not pushed: the 12 refs, T1315's row X-Rouge-OnBus (desktop-entries-check, os/docs/apps.md), files.bst checks both keys (only Files says DBusActivatable), and G8 gets T1326's mixed Open. The Store's check needs no change: its script passes Apps' 25 offline cases bundled from 076c9059f. Local checks pass. Waits for T1321 on main.
- 2026-12-24T10:20Z T1321 is on main: main merged, the branch added to base.yml's trigger, pushed at 0f501fc3e. Full run 51564225700, no job words.
- 2026-12-24T18:08Z checked: The image is built at the commit Kit landed, with all suites green
- 2026-12-24T18:08Z checked: The Store installs, opens and removes a test app in the image's own test, through the apps service
- 2026-12-24T18:08Z checked: The compositor's folder for its state exists with mode 0700 and nothing else of a person is written there
- 2026-12-24T19:48Z Its last item waits for main's run 51640776557, which builds the new kernel; its image is expected at about 20:00Z and its tests half an hour later.
- 2026-12-24T21:16Z Main's run 51640776557 is green: 239 pass, 6 recorded as always, 0 fail; F14 passes its 67 checks, with the App Store's own script among them. Its image is on the test PC, and its branch is deleted.
- 2026-12-24T21:16Z checked: Apps and Kit are told, with what an app's author notices
- 2026-12-24T21:16Z done

## Result

The image holds Kit's tenth desktop build (the ninth inside it), published as 1.20261224.5090 after main's run 51640776557 (239 pass, 0 fail).

Kit and Mac have read what an author notices; the message to Apps waits in its mailbox until it listens again.
