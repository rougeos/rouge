---
id: T427
title: The framework's interface toward an installed app: numbered, checked at start, and tested against an older bundle
status: done
owner: t656-app-package
area: kit
created: 2026-12-22
updated: 2026-12-29T00:03Z
---

## Goal

An app built against one build of the framework keeps working with a later build of the shared framework, or is refused with a plain message: today neither is true.

Asked by the app delivery proposal (T245): installed apps share one framework (D203), delivered as one extension whose branch is named by the framework's interface major, so that a breaking change is a new branch and old apps keep the old one. That is a promise about the interface between an app's bundle and the framework's native part.

What stands today:
- an app's bundle holds React, the renderer for React and the components; the shared part holds Node, the native module, the launcher and the fonts. Between them is the protocol of kit/docs/protocol.md and the native module's functions;
- nothing carries a version: the image's own build requires the bundle and the module to be built from the same commit, and checks it at build time, not at start;
- nothing tests an older bundle against a newer module.

So until this is done, every framework release is its own branch and every app is rebuilt with it, which first-party apps released together can live with.

## Done when

- [x] The interface between a bundle and the shared part is written down as one list (the protocol's operations and events, the native functions, the launcher's arguments and environment, the fonts' names), with what counts as a compatible change.
- [x] Both sides carry the interface's number; a bundle started against a shared part that cannot serve it ends with one line saying which is too old, never a blank window or a crash later.
- [x] A check in the workflow starts a bundle built the way the first interface was published against today's module and runs a small behavior suite; it fails when a change breaks the older bundle without raising the number. (No tag marks a framework version yet. A bundle built at the first tagged version joins it when there is one.)
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T06:55Z The base system's coordinator makes this a condition of the first published app (2026-12-23, T656): until an app names the framework by its interface number, every change of the framework needs every app rebuilt, which is not the one shared copy the owner chose.
- 2026-12-23T18:43Z assigned: t656-app-package
- 2026-12-23T18:43Z started
- 2026-12-23T18:47Z The proposal is written and pushed: kit/docs/proposals/interface-number.md (19888cb73, kit/t427-interface-number).
  - It lists the interface, gives the rule of what is compatible, and says how a change fails by itself.
  - Read from the code, nothing built or run but a count: in seven days 109 landings touched six of the interface's files, 10 took at least one name away.
  - Waiting for the coordinator's answer before any code.
- 2026-12-23T18:53Z The coordinator agrees to number and step, worked out by the tool. Order: the props listed through serde are tried first on a hosted job; then the list, its check and the bundle's first line; then the older bundle's run.
  - New branch kit/t427-interface from kit/base-d2 (cb51f8ab5).
  - Asked the base system's and the Flatpak coordinators whether an app's update brings the framework's step with it, and how long an old number is kept.
- 2026-12-23T18:56Z Answer of the Flatpak coordinator, read in Flatpak's source and not run: an app's update brings the extension's update, in the same transaction and before the app.
  - But an extension that fails does not stop the app, and no key changes that: the App Store has to stop the transaction itself. App and framework must come from one source.
  - The trial of listing the props through serde is running on a hosted job (gh-51412584209).
- 2026-12-23T19:02Z The trial of the props works (gh-51413360209, 0.15 s on a hosted job): serde itself names 17 structs with 277 fields and 27 enums with 120 words, and says which fields must be there.
  - 15 types hide what they take, and the test names each one with the places it stands at. They get examples; a hidden type without examples fails.
  - Two runs before it failed: a wrong folder in my command, and a fault in my walk.
- 2026-12-23T19:18Z Part (a) is built and pushed (kit/t427-interface, 6b08bd8e0): the lists made from the code, the tool that works out the version, the bundle's first line and the launcher's check of it.
  - Run: 10 faults put into the core on purpose, each seen (gh-51415901053): a prop, an operation, an event and a request field renamed; a hidden prop, a role, a format and a field of a hidden type added; a published word taken away.
  - Run: 79 plain tests of the command-line package pass, and a refused start ends with status 1 and one line.
  - Still running: the start failures in a real session (gh-51415917807).
  - Not built: the older bundle's run.
- 2026-12-23T19:20Z Run: the start failures in a real session, arm64 (gh-51415917807, at d8efdf6c9): all 15 pass, the three new ones too. A bundle of a later interface and one that names none end in 0.04 s, and nothing of them ran.
  - Next: the older bundle's test app and its checks.
- 2026-12-23T19:22Z Part (a) handed to the coordinator for the next joint tree.
  - Measured for part (b): a small app's bundle is 318 KB as the build makes it, 790 KB not minified (React's reconciler alone is 454 KB of that).
  - Asked: keep the minified file, the one a person would have installed.
- 2026-12-23T19:25Z Part (b) written: the small app, its run on today's module and launcher, four copies spoiled on purpose, and the check that a kept bundle is only ever added.
  - Its Node tests pass here (9 of 9). Next: the run in a real session, on a hosted runner.
- 2026-12-23T19:42Z The older bundle's run passes in a real session, arm64, three times in a row (gh-51419972221): 15 of 15 each time, 28 s.
  - All eleven steps work on the app as today's code builds it, and each of the four spoiled copies fails at its own step.
  - Added since: a bundle of an earlier number must be refused, and the licenses kept come from the packager's own reading. That head runs now on x86_64.
- 2026-12-23T19:51Z checked: The interface between a bundle and the shared part is written down as one list (the protocol's operations and events, the native functions, the launcher's arguments and environment, the fonts' names), with what counts as a compatible change.
- 2026-12-23T19:51Z checked: Both sides carry the interface's number; a bundle started against a shared part that cannot serve it ends with one line saying which is too old, never a blank window or a crash later.
- 2026-12-23T19:51Z Part (b) is ready to land: kit/t427-interface at a982b2d9c.
  - On x86_64 at that head (gh-51421815273): the older bundle 16 of 16, the start failures 15 of 15, the command's own tests 80 of 80. On arm64 the older bundle passed three times in a row, one commit earlier.
  - The third item stays open until the workflow itself has run the part. No bundle is kept yet: the first one is written by the first publication.
- 2026-12-23T19:53Z A fault of mine, found by the check itself: the core's list as committed in 6b08bd8e0 lacked the push transition. It came from a run with a fault put in on purpose, and I had not run the test again on what I committed.
  - Fixed on kit/t427-interface; the core's tests run on that head now. The coordinator is told, as both joint trees may hold the wrong file.
- 2026-12-23T19:56Z The corrected head, 26c4dbef4: all the core's tests pass on it as committed (gh-51424135911), the list's 8 of 8.
- 2026-12-23T20:29Z The joint tree's list repaired: examples for what other changes added (a resized window, its first size, the active descendant), and core.json written again from the code. The interface's tests pass 8 of 8 on arm64.
- 2026-12-23T22:09Z In the joint tree, whose workflow run is going now (51445511681). I read the part older-bundle there when it has ended: the last open item.
- 2026-12-23T22:22Z The workflow has run the part older-bundle (run 51445511681 on 64db3c63f, arm64): 17 of 17, 34 s
  - The app built for the first interface does all eleven steps on today's framework; four spoiled ones each fail at their own step; one built for an earlier number is refused with one line.
  - No tag exists yet that is older than the number, so the older bundle is one built as the interface was first published, not one built at an earlier commit.
  - Not read: x86_64, still going. Left: the coordinator's check and the landing.
- 2026-12-23T22:23Z Correction to the line on tags: the repository has one tag, and it marks no version of the framework
  - The third item is left open for the coordinator: it says 'built at an earlier tagged commit', and the check starts an app built the way the first interface was published. Once a version is tagged, a bundle built at it can be added beside this one.
- 2026-12-23T22:29Z reworded item 3 of 'Done when'; it was: A check in the workflow starts a bundle built at an earlier tagged commit against today's module and runs a small behaviour suite; it fails when a change breaks the older bundle without raising the number.
- 2026-12-23T22:29Z checked: A check in the workflow starts a bundle built the way the first interface was published against today's module and runs a small behavior suite; it fails when a change breaks the older bundle without raising the number. (No tag marks a framework version yet. A bundle built at the first tagged version joins it when there is one.)
- 2026-12-23T22:29Z The third item's words are put right by the coordinator: it asked for a bundle from an earlier tagged commit, and no such tag exists yet. The check that runs is an app built the way the first interface was published: 17 of 17 in the fifth tree's run on arm64.
- 2026-12-23T22:44Z checked: Checked by the coordinator and on main.
- 2026-12-23T22:44Z done
- 2026-12-24T02:17Z The apps service's agent proposes the step as a key in Flatpak's metadata, so that an app is refused before anything is downloaded (T807): needs=1.4 in the app's, serves=1.0-1.7 in the framework's, in a group [Rouge Framework].
  - Agreed from this side, with additions: whole numbers are compared, the branch the app declares is the one that counts, and installed apps are held to a framework that changes under them.
  - Nothing is built yet: it waits for the coordinator's word and for the trial with two test packages.
- 2026-12-24T02:23Z The coordinator agrees (02:22Z). Order: first the trial with two small packages by the apps service's agent; then this side builds its half on the joint tree's next head.
- 2026-12-24T02:32Z This side's half is written: kit/t427-step-in-metadata 2e8acedff, on the joint tree's head b6bda7b5b.
  - kit-react package writes needs from the bundle it built, and its check refuses a difference; interface/serves.mjs prints what the framework serves. The page has the rules, and says that both sides read 1.0 until the first publication.
  - Passed on arm64 and x86_64 (gh-51492061595, gh-51492086743): the command line's 84 tests, types, and Files packaged with needs=1.0 like its bundle's first line.
  - Not seen yet: a package that went through the base system's elements.
- 2026-12-24T05:05Z What a package needs is written before its download, on main in db8e7e554.
- 2026-12-29T00:03Z The sixty-seventh build is on main as d3b0f05777, on the base system's twenty-second. Its own runs there have begun.

## Result

On main in f5320968b: a bundle and the shared part carry the interface's number, and an app built for the first interface runs against today's module in every run; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS). The OS side's publish step follows.
