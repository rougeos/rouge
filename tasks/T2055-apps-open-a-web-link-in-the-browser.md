---
id: T2055
title: Apps: open a web link in the browser, right after a press
status: done
owner: t2055-links
area: os
created: 2026-12-27
updated: 2026-12-29T18:29Z
parent: T1733
---

## Goal

An app in a sandbox may open a web link in the person's browser, only right after a press in that app. The owner decided this on 2026-12-27 (D255).

Example: you press a link in a chat, and the page opens in the browser.

The system's part is the request an app makes for this. It is refused today.

- Web links alone, http and https. A mail address and other kinds of links are not covered.
- A press that is a moment old counts, as for the Settings links of D234. Without one, nothing opens.
- Opening files through the same request is not decided by this and stays closed.
- It waits for our work on the program that takes such requests (T1701).

## Done when

- [x] A sandboxed app opens a web link in the browser after a press, shown on an image; without a press, with another kind of link or with a file, nothing opens
- [x] Kit and Apps know how an app asks

## Log

- 2026-12-29T04:53Z started
- 2026-12-29T04:53Z assigned: t2055-links
- 2026-12-29T04:53Z A person meets: a sandboxed app cannot open a web link, so a sign-in in the browser cannot finish.
  - A design page with a container trial is being written; nothing is built into the image.
- 2026-12-29T04:53Z Moved to the front of the permission work.
  - Seen with a real app on the test PC: a link to its sign-in page opens nothing, so nobody can sign in through the browser. It is so in every sandboxed app.
  - The rule is decided (D255): web links only, and only right after a press. The design comes first, since switching the request on by itself would not keep that rule.
- 2026-12-29T04:55Z The work is shared out with Kit.
  - The base: the program that takes such requests refuses everything but web links, and always asks the desktop first.
  - The desktop: says yes only when the app had a press a moment ago, and names the person's browser.
  - It is switched on in the image only when both halves are there and have been read.
  - The way back from the browser into the app is the second step.
- 2026-12-29T05:00Z Settled with Kit: which press counts for a web link.
  - The app had the last press, it is less than 10 seconds old, and it counts for one link.
  - So an app that asks its own server first can still open its sign-in page.
  - Tried with the real program: it needs a change of ours, which is being written. Everything but web links is refused before the desktop is asked.
- 2026-12-29T05:21Z Patch for the portal's front end written and checked in a trial: web links go to the desktop to judge, everything else is refused.
  - The element's build waits for a free slot.
- 2026-12-29T05:31Z Patch is committed on a local branch and read. The element is not built yet; GitHub builds it.
  - Design page written: the cut, the way back, how a browser could be known, rows for the image test.
- 2026-12-29T05:32Z The base's half is written and read by the coordinator: a change to the portal's front end by which an app may open web links alone, and the desktop judges each one.
  - It passed a trial on a build in a container. It has not been built into an image yet.
  - Decided by the lead coordinator: a browser is the system's own, or an app that the person has chosen for web links (added to D473).
- 2026-12-29T07:12Z The build for links opened right after a press waits for image 25; nothing is asked of its agent. Image 25's first run is green, its full run follows once image 24 is on main.
- 2026-12-29T08:52Z The system's half is in the twenty-fifth image, whose full run is under way (run 52484854570). The question which app opens a link comes with the desktop's seventieth build, in the twenty-sixth.
- 2026-12-29T10:15Z Image rows for web links written (G46, local branch); not run on an image yet, waiting for image 26's test image.
- 2026-12-29T10:16Z The image's test for web links (G46) is written and read by the coordinator; it has not run on an image yet. It runs on the twenty-sixth's image as soon as that is built (run 52497626092), each row seen red once, and joins that branch if it is right.
- 2026-12-29T11:22Z Two apps with one kind of link, and keys as presses, are decided (D473). The way back into an app is a task of its own now, T2597, and the desktop's half is T2596.
- 2026-12-29T13:02Z The call is on main, and its test for the image is written. The test runs once image 27 is built, in a virtual machine.
- 2026-12-29T14:44Z The rows for web links run on image 27 in a virtual machine; two mistakes of the test's own are repaired and the third trial is under way.
- 2026-12-29T14:54Z Image rows for web links (G46) passed on the twenty-seventh image in a trial on a hosted runner, about 40 s; the run inside the integrity tests is still to come.
- 2026-12-29T14:55Z All eleven rows are green on image 27 in a virtual machine: a web link opens in the chosen browser, and what is no web link does not. The rows go in with image 28.
- 2026-12-29T16:35Z The rows are in image 28, whose full run is in its tests now.
- 2026-12-29T17:25Z Image 28's second full run is in its tests, none red at 17:25Z; the task goes on when that image is on main.
- 2026-12-29T18:24Z checked: A sandboxed app opens a web link in the browser after a press, shown on an image; without a press, with another kind of link or with a file, nothing opens
- 2026-12-29T18:29Z checked: Kit and Apps know how an app asks
- 2026-12-29T18:29Z On main with images 27 and 28; the note for app authors is in kit/docs/changes/2026-12-29-T2055.md, and Apps and Kit are told.
- 2026-12-29T18:29Z done
