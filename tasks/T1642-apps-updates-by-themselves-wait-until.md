---
id: T1642
title: Apps: updates by themselves wait until the app or the computer is not in use
status: done
owner: t1448-open-builds
area: os
created: 2026-12-26
updated: 2026-12-26T20:38Z
parent: T516
---

## Goal

Automatic updates never get in the way of what a person is doing.

Owner, 2026-12-26 (T1338, D540): "Auto updating will follow some rules to only trigger when the user is either not using the machine, or not using the apps being updated."

Today the service updates once a day, whatever is open. An app that is open goes on with its old build, so nothing is lost, but the download and the unpacking happen while the person works.

## Done when

- [x] The service's own round updates an app at once when it is not open, and one that is open when it is closed or when nobody uses the computer
- [x] What apps share (a runtime) follows the same rule
- [x] Update and UpdateAll of the person's are made at once, as today
- [x] Apps know the commit, and os/docs/apps-service.md says it

## Log

- 2026-12-26T15:27Z assigned: t1448-open-builds
- 2026-12-26T15:43Z started
- 2026-12-26T16:36Z Built on base/apps-sources (local): the service's own update waits for an open app until it is closed or the login service says nobody uses the computer; no end after a number of days (D540). Until the desktop reports that nobody is there (T1552), an app never closed is updated when closed or at the person's request. 104 unit tests, clippy and the service check pass; the image test is not run.
- 2026-12-26T16:36Z checked: The service's own round updates an app at once when it is not open, and one that is open when it is closed or when nobody uses the computer
- 2026-12-26T16:36Z checked: What apps share (a runtime) follows the same rule
- 2026-12-26T16:36Z checked: Update and UpdateAll of the person's are made at once, as today
- 2026-12-26T16:36Z checked: Apps know the commit, and os/docs/apps-service.md says it
- 2026-12-26T16:37Z d7bbb440d read and accepted by the OS coordinator, with one small change asked: an update that is refused is not asked for again each minute. It lands with the second joint branch. What is left after that is one look with the login service's real word, once the desktop gives it (its thirtieth build, T1552).
- 2026-12-26T16:48Z An update that waited is now asked once, whatever the answer (local commit d7a70bf3c). With the rule broken on purpose in three ways, its tests go red each time. 105 unit tests and clippy pass.
- 2026-12-26T16:48Z d7a70bf3c read and accepted: an update that waited is asked once, whatever came of it. Joined into the second joint branch, together with T1707. The branch gets its full run once the first one is on main.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z done

## Result

On main with the second joint branch. Its full run: 316 results, and the four that were red (our own checks of the new desktop) are green since.

An app that is open is updated by itself only once it is closed or nobody uses the computer. The person's own Update goes ahead at once. Apps tries it on the test PC with the new image (T1716).
