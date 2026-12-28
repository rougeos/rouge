---
id: T2231
title: Apps end while they still have a screen
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T03:50Z
blocked: Both halves are on main. Left is a look on an image that has both, the base's sixteenth: a restart, a shutdown and a sign-out with an app of ours, a program of the image and an app from the store
parent: T486
---

## Goal

When the computer restarts, the apps of today lose their screen before anybody has told them to end. They stop with an error, and one that saves at its end (another maker's editor with its rescue copy) is too late.

Seen on the test PC on 2026-12-27: at a restart our apps ended with status 1, "Connection reset by peer".

The cause is in how they are started. The end of the session first stops what belongs to the graphical session, with the compositor still there. An app that keeps running without a window says that it belongs to it; an ordinary app does not, neither in its own unit nor when our launcher starts it.

## Done when

- [ ] At a restart, a shutdown and a sign-out every app is told to end while the compositor still answers: ours, a program of the image, and an app from the store
- [x] The compositor's record of windows is written before the first app ends, so that they all come back
- [x] A crash of the compositor and its restart do as before; a check seen red without the change
- [ ] Seen on an image: an app that writes something at its end has written it

## Log

- 2026-12-27T22:34Z started
- 2026-12-27T22:37Z The base's half is built and tried on the test PC (image 1.20261227.7154): every unit named app-…, a service or a scope, transient or not, is now part of the desktop's target.
  - Without it a Flatpak app lost its display and ended with an error at the session's end; with it all four apps were asked to end first.
  - It is on the fifteenth joint branch with a check in G3.
- 2026-12-27T22:49Z started
- 2026-12-27T22:49Z Read the three ends against the base's drop-ins (base/joint-15).
  - The login service's word and the account service's Ending freeze the record first; a case for both is written and runs as a hosted job (gh-52183700862).
  - A stop of the session unit alone, and an app's write at SIGTERM, have gaps; both are with the Kit coordinator.
- 2026-12-27T22:50Z The base has built its half (on its next joint branch): every app's unit and scope, however it was started, now ends with the session's target, while the desktop's screen is still there. Tried on the test computer with three of our apps and one Flatpak app.
  - What is left here is small: a check that the record of open windows is written before the first app goes, and an app that is told to end while it still writes to its database waits for that write.
- 2026-12-27T22:58Z Record at an announced end: both new cases pass (windows_come_back 122 PASS, 0 FAIL, hosted gh-52183700862).
  - With the freeze taken out, both are red: the file is empty after the apps end.
- 2026-12-27T23:24Z A database write under way at an app's end is now waited for, 4 s at most, with the window gone (branch kit/t2231-end-with-screen).
  - Hosted run gh-52186575476: the six write cases pass; with the old closing code four are red, and with the count never lowered the failed-write case is red.
  - An app at rest ends in 63 to 64 ms, as before.
  - The whole kit run 52187728258 and the compositor's 52187730945 are under way.
- 2026-12-28T00:15Z checked: The compositor's record of windows is written before the first app ends, so that they all come back
- 2026-12-28T00:15Z Handed to the Kit coordinator: kit/t2231-end-with-screen at c2a895299.
  - Kit run 52187728258 passes on every job after one rerun of behaviour-1 on x86_64 (two edit-menu checks failed once, cause not known); compositor run 52187730945 passes 16 of 16.
  - Not done here: the other Done when items need an image or are the base's; main's forty-sixth is not merged into the branch yet.
- 2026-12-28T00:24Z G8's counter-check was red in the joint branch's full run, as it had to be: it took the session's two lines out of Files' unit alone, and the base gives them to every app now. It takes out both. Being run on the same images.
- 2026-12-28T00:53Z The fifteenth joint branch's first full run (52185682085): G8 was red, and right to be. It takes the two lines away from Files' own unit and expects that Files then no longer follows the desktop. Since the base gives those lines to every app, taking them from one place changes nothing.
  - The test now takes them away in both places; green on the same images (run 52195306806), and without them Files stays down as it should. X2 waits for the closed socket instead of one try.
- 2026-12-28T01:02Z The framework's half is on main with 1df86d3c0: a database write under way is finished before the process ends, 4 s at most, and an app at rest ends as quickly as before. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
  - Left are the image's looks: a restart, a shutdown and a sign-out with ours, a program of the image and an app from the store.
- 2026-12-28T01:45Z The base's half is on main with the fifteenth joint branch: apps are told to end while they still have a screen. The desktop's half was there before.
- 2026-12-28T03:25Z My part is on main (1df86d3c0) with the record cases and the write wait; I have nothing left to do here.
  - What remains needs an image: restart, shutdown and sign-out with ours, a program of the image and an app from the store.
- 2026-12-28T03:26Z checked: A crash of the compositor and its restart do as before; a check seen red without the change
- 2026-12-28T03:26Z blocked: Both halves are on main. Left is a look on an image that has both, the base's sixteenth: a restart, a shutdown and a sign-out with an app of ours, a program of the image and an app from the store
- 2026-12-28T03:26Z assigned: kit-coordinator
- 2026-12-28T03:50Z Looked at on the test PC with the published fifteenth (2026-12-28): a sign-out with two apps of ours and two from the store open.
  - All four ended by themselves within a second, while the compositor was still answering. No broken connection, no crash, nothing ended by force.
  - Left: the same at a restart and a shut-down with the sixteenth's desktop, and an app that writes something at its end.
